"""The oracle for `sigv4`: generates requests and signs each with botocore's SigV4 signers (SigV4Auth,
S3SigV4Auth, SigV4QueryAuth and S3SigV4QueryAuth), at a fixed time, into the file the tests read.

    python3 -m venv venv && venv/bin/pip install botocore==1.45.3
    venv/bin/python -I tools/oracle/sign.py 600 > out/vectors.txt

botocore is Apache-2.0: its output is run, not committed (ADR 0404 §4).
"""
import datetime
import hashlib
import random
import sys
from unittest import mock

import botocore.auth as auth
from botocore.awsrequest import AWSRequest
from botocore.credentials import Credentials

SERVICES = ["s3", "s3", "s3", "sqs", "execute-api", "ses", "dynamodb"]
REGIONS = ["us-east-1", "eu-west-1", "ap-southeast-2", "us-gov-west-1"]
METHODS = ["GET", "PUT", "POST", "DELETE", "HEAD"]
SEGMENTS = ["reports", "a.pdf", "a%20b", "%E2%82%AC", "~user", "a+b", "x=y", "", ".", "..", "UPPER", "f_1-2.txt",
            "%2F", "photos", "2026", "it%27s", "%7Euser", "%25"]
PAIRS = ["a=1", "b=", "c", "list-type=2", "prefix=a%2Fb", "a=0", "X=y", "max-keys=10", "q=a%20b", "uploads",
         "continuation-token=1%2Bx%3D", "versionId=3", "z=%7E", "e=%C3%A9"]
HEADERS = [("Content-Type", "application/pdf"), ("content-type", "text/plain; charset=utf-8"),
           ("X-Amz-Meta-Note", "  two   spaces  "), ("x-amz-meta-r", "1"), ("x-amz-meta-r", "2"),
           ("Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg=="), ("User-Agent", "test/1.0"), ("Cache-Control", "no-cache"),
           ("X-Amz-Date", "20000101T000000Z"), ("x-amz-acl", "private"), ("Range", "bytes=0-9"),
           ("x-amz-target", "AmazonSQS.SendMessage"), ("Accept", "*/*"), ("x-amz-meta-empty", "")]
HOSTS = ["{b}.s3.{r}.amazonaws.com", "s3.{r}.amazonaws.com", "localhost:9000", "Example.COM", "{b}.s3.amazonaws.com:443",
         "sqs.{r}.amazonaws.com", "abc123.execute-api.{r}.amazonaws.com"]
BODIES = [b"", b"hello", b"{\"a\": 1}", bytes(range(256))]


class S3Config:
    def __init__(self, sign):
        self.s3 = {"payload_signing_enabled": sign}


def make(rng):
    service = rng.choice(SERVICES)
    region = rng.choice(REGIONS)
    host = rng.choice(HOSTS).format(b=rng.choice(["bucket", "my.bucket", "acme-1"]), r=region)
    scheme = "http" if host.startswith("localhost") else "https"
    if host.endswith(":443"):
        scheme = "https"
    path = "/" + "/".join(rng.choice(SEGMENTS) for _ in range(rng.randint(0, 4)))
    if rng.random() < 0.2:
        path += "/"
    query = "&".join(rng.choice(PAIRS) for _ in range(rng.choice([0, 0, 1, 2, 3, 5])))
    url = f"{scheme}://{host}{path}" + (f"?{query}" if query else "")
    headers = [rng.choice(HEADERS) for _ in range(rng.randint(0, 4))]
    if rng.random() < 0.1:
        headers.append(("Host", "Custom.Example:8443"))
    token = rng.choice([None, None, "FwoGZXIvYXdzE//token+with/symbols=="])
    at = rng.randint(946684800, 1924991999)
    return {
        "mode": rng.choice(["header", "header", "presign"]),
        "service": service,
        "region": region,
        "method": rng.choice(METHODS),
        "url": url,
        "headers": headers,
        "key": rng.choice(["AKIDEXAMPLE", "AKIAIOSFODNN7EXAMPLE"]),
        "secret": rng.choice(["wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY", "s3cr3t"]),
        "token": token,
        "at": at,
        "payload": rng.choice(["body", "body", "unsigned"]),
        "body": rng.choice(BODIES),
        "expires": rng.choice([1, 300, 3600, 604800]),
    }


def sign(case):
    creds = Credentials(case["key"], case["secret"], case["token"])
    when = datetime.datetime.fromtimestamp(case["at"], datetime.timezone.utc).replace(tzinfo=None)
    request = AWSRequest(method=case["method"], url=case["url"], data=case["body"] or None)
    for name, value in case["headers"]:
        request.headers[name] = value
    service = case["service"]
    if case["mode"] == "presign":
        cls = auth.S3SigV4QueryAuth if service == "s3" else auth.SigV4QueryAuth
        signer = cls(creds, service, case["region"], expires=case["expires"])
        request.data = None
    else:
        cls = auth.S3SigV4Auth if service == "s3" else auth.SigV4Auth
        signer = cls(creds, service, case["region"])
        if case["payload"] == "unsigned":
            if service == "s3":
                request.context["client_config"] = S3Config(False)
            else:
                request.context["payload_signing_enabled"] = False
    with mock.patch.object(auth, "get_current_datetime", return_value=when):
        signer.add_auth(request)
    return request


def main():
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 600
    rng = random.Random(404)
    out = []
    for n in range(count):
        case = make(rng)
        request = sign(case)
        out.append(f"case\t{n}")
        for key in ["mode", "service", "region", "method", "url", "key", "secret", "at", "payload", "expires"]:
            out.append(f"{key}\t{case[key]}")
        out.append(f"token\t{case['token'] or ''}")
        out.append(f"body\t{case['body'].hex()}")
        for name, value in case["headers"]:
            out.append(f"header\t{name}\t{value}")
        if case["mode"] == "presign":
            out.append(f"want-url\t{request.url}")
        else:
            for name in ["Authorization", "X-Amz-Date", "X-Amz-Security-Token", "X-Amz-Content-SHA256"]:
                out.append(f"want-header\t{name.lower()}\t{request.headers.get(name, '')}")
        out.append("end")
    sys.stdout.write("\n".join(out) + "\n")


main()
