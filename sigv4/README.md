# sigv4

AWS Signature Version 4 for S3, SQS, SES and the other services that take it: the canonical request, the string to
sign, the derived key, and the signature in an `Authorization` header or in a presigned URL. It signs as botocore's
`SigV4Auth`, `S3SigV4Auth`, `SigV4QueryAuth` and `S3SigV4QueryAuth` do, and gives the same signatures. It is the
CeeSafeLibs part of CeeSafe's ADR 0404 (`spec/decisions/0404-aws-signature-v4-s3-sqs-ses.md` in CeeSafe/CeeSafe);
the clients for S3, SQS and SES that use it belong in their own repository. It uses lib/std's SHA-256 and
HMAC-SHA-256, with no dependencies and no C.

```ceesafe
import sigv4.Credentials;
import sigv4.PayloadHash;
import sigv4.SignableRequest;
import sigv4.SigV4;

let credentials = Credentials.create(accessKeyId, secretAccessKey)?;   // .withSessionToken(token)? when temporary
var request = SignableRequest.create("PUT", "https://bucket.s3.eu-west-1.amazonaws.com/reports/a.pdf")?;
request.header("Content-Type", "application/pdf")?;
let payload = PayloadHash.ofBody(body[..])?;                           // or PayloadHash.unsigned()?
SigV4.sign(mut request, borrow credentials, "eu-west-1", "s3", Clock.now(), borrow payload)?;
// request now has X-Amz-Date, X-Amz-Content-SHA256 and Authorization (and X-Amz-Security-Token) to send

let url = SigV4.presign("GET", objectUrl, borrow credentials, "eu-west-1", "s3", Clock.now(), 300)?;
```

## API

- `Credentials.create(accessKeyId, secretAccessKey)`, `withSessionToken(token)`, `accessKey()`. The secret is kept
  as bytes and wiped when the value is dropped.
- `SigningKey.derive(credentials, date, region, service)`: the day's key (`YYYYMMDD`), which may be kept and reused
  for that day; `sign(text)` gives the hex signature. It is wiped when dropped, and so are the intermediate keys.
- `PayloadHash.unsigned()` (`UNSIGNED-PAYLOAD`), `PayloadHash.ofBody(bytes)`, `PayloadHash.sha256(digest)` for a
  digest of a body read in parts, `view()`.
- `SignableRequest.create(method, url)`: the URL with its path and query percent-encoded as they are sent;
  `header(name, value)` (a name given twice is signed with its values joined by commas), `value(name)`,
  `headerCount()`, `headerName(i)`, `headerValue(i)`, `urlText()`.
- `SigV4.sign(request, credentials, region, service, at, payload)`: adds `X-Amz-Date`, `X-Amz-Security-Token` with
  a session token, `X-Amz-Content-SHA256` (for S3 always, for another service when the payload is unsigned) and
  `Authorization`, replacing them when the request is signed again (a retry).
- `SigV4.presign(method, url, credentials, region, service, at, expires)` and `presignRequest(request, …)`, which
  signs the request's headers too: the URL with the query's own parameters first (decoded, and encoded again),
  then `X-Amz-Algorithm`, `X-Amz-Credential`, `X-Amz-Date`, `X-Amz-Expires`, `X-Amz-SignedHeaders`,
  `X-Amz-Security-Token` and `X-Amz-Signature`. `expires` is 1 to 604800 seconds (seven days), else
  `SigV4Error.BadExpiry`.
- `SigV4.timestamp(at)`: `YYYYMMDDTHHMMSSZ`, in UTC.
- `SigV4Error`: `BadUrl` (no `scheme://host`), `BadExpiry`, `OutOfMemory`.

The canonical request is botocore's: the method; the path, for S3 as it is and for other services with `.`, `..`
and repeated slashes removed and then encoded once more (`%2F` signs as `%252F`); the query's pairs sorted by name
and value as written; the headers in lower case, sorted, values trimmed with inner runs of space made one, without
those a proxy may change (`User-Agent`, `Connection`, `Expect`, `Transfer-Encoding`, `X-Amzn-Trace-Id` and the rest
of botocore's list); `host` from the URL (its default port left out) unless the request gives one; and the payload
hash.

## Differences from ADR 0404's sketch

- The payload hash is a struct with constructors, `PayloadHash.sha256(digest)`, not an enum case.
- botocore signs the body over plain HTTP even when told not to (except S3's explicit setting); here the caller's
  `PayloadHash` is used as given. aws-chunked uploads are not signed, as the ADR says.

## Tests

`tools/oracle/sign.py` makes 600 random requests (S3, SQS, SES, DynamoDB and API Gateway; headers and presigned
URLs; paths with dot segments, escapes and empty segments; repeated query names, headers given twice, session
tokens, unsigned payloads, a `Host` header given) and signs each with botocore 1.45.3 at a fixed time:

```sh
python3 -m venv venv && venv/bin/pip install botocore==1.45.3
venv/bin/python -I tools/oracle/sign.py 600 > out/vectors.txt
```

botocore is Apache-2.0, so its output is made where the tests run and is not committed (ADR 0404). `ceesafec test`
reads `out/vectors.txt` when it is there, and also checks Amazon S3's documented
examples of a signed `GET` and a presigned URL, the expiry limits, the timestamp and signing a request twice. All 5
tests pass natively, with all 600 botocore cases equal; with `--interp` too, given `--timeout 600` (the 600 cases
take about a minute there). `ceesafec test --sweep alloc` on the example and retry tests finds no failure.
Without the files the botocore test prints `SKIPPED` (shown with `ceesafec test --show-output`) and pass, since
`ceesafec test` has no skipped outcome for a native test; with `CEESAFELIBS_REQUIRE_ORACLE` set it fails.
`tools/oracle_data.sh sigv4` at the repository's root fetches the data, generates the files and runs the tests with
it set.

## Licence

GPL-2.0-only with the OpenSSL exception, as the rest of CeeSafeLibs.
