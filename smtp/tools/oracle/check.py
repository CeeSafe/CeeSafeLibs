"""Oracle for the smtp package: runs examples/send against a real SMTP server, aiosmtpd, and checks that the server
received each message byte for byte, with the envelope it was given, over the protection and AUTH asked for.

    python3 -m venv /tmp/v && /tmp/v/bin/pip install aiosmtpd
    (cd examples/send && ceesafec build)
    /tmp/v/bin/python -I tools/oracle/check.py examples/send/out/send

The server's certificate is tests/fixtures/localhost.pem, issued by tests/fixtures/ca.pem.
"""

import email
import socket
import email.policy
import os
import ssl
import subprocess
import sys
import tempfile

from aiosmtpd.controller import Controller
from aiosmtpd.smtp import AuthResult, LoginPassword

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURES = os.path.join(HERE, "..", "..", "tests", "fixtures")
USER, PASSWORD = b"ana@example.com", b"p@ss:w/rd"


class Recorder:
    def __init__(self):
        self.envelopes = []

    async def handle_RCPT(self, server, session, envelope, address, rcpt_options):
        if address.startswith("nobody@"):
            return "550 5.1.1 no such user"
        envelope.rcpt_tos.append(address)
        return "250 2.1.5 OK"

    async def handle_DATA(self, server, session, envelope):
        self.envelopes.append((session.ssl is not None, session.authenticated, envelope.mail_from,
                               list(envelope.rcpt_tos), envelope.original_content))
        return "250 2.0.0 queued as X%d" % len(self.envelopes)


def authenticator(server, session, envelope, mechanism, auth_data):
    ok = isinstance(auth_data, LoginPassword) and auth_data.login == USER and auth_data.password == PASSWORD
    return AuthResult(success=ok)


def tls_context():
    context = ssl.create_default_context(ssl.Purpose.CLIENT_AUTH)
    context.load_cert_chain(os.path.join(FIXTURES, "localhost.pem"), os.path.join(FIXTURES, "localhost.key"))
    return context


def run(binary, name, url_template, recipients, implicit=False, starttls=False, auth=False, expect=None):
    recorder = Recorder()
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    kwargs = dict(hostname="127.0.0.1", port=port)
    if implicit:
        kwargs["ssl_context"] = tls_context()
    else:
        kwargs["tls_context"] = tls_context() if starttls else None
        kwargs["require_starttls"] = starttls
    # aiosmtpd counts only STARTTLS as TLS for auth_require_tls, so under implicit TLS it is off (TLS is on anyway).
    controller = Controller(recorder, authenticator=authenticator if auth else None, auth_require_tls=not implicit,
                            auth_required=auth, **kwargs)
    controller.start()
    problems = []
    try:
        url = url_template.replace("PORT", str(port))
        with tempfile.TemporaryDirectory() as tmp:
            written = os.path.join(tmp, "message.eml")
            result = subprocess.run([binary, url, os.path.join(FIXTURES, "ca.pem"), written] + recipients,
                                    capture_output=True, text=True, timeout=60)
            if result.returncode != 0:
                problems.append("exit %d: %s" % (result.returncode, result.stderr.strip()))
            with open(written, "rb") as f:
                sent = f.read()
        output = result.stdout
        if expect is not None and output != expect:
            problems.append("client said %r, want %r" % (output, expect))
        if len(recorder.envelopes) != 2:
            problems.append("server received %d messages, want 2" % len(recorder.envelopes))
        accepted = [r for r in recipients if not r.startswith("nobody@")] + ["audit@acme.test"]
        for secure, authenticated, sender, rcpts, content in recorder.envelopes:
            # aiosmtpd sets session.ssl for STARTTLS only; under implicit TLS the client's "tls" line says it.
            if not implicit and secure != starttls:
                problems.append("TLS: %r" % secure)
            if bool(authenticated) != auth:
                problems.append("authenticated: %r" % authenticated)
            if sender != "shop@acme.test":
                problems.append("MAIL FROM %r" % sender)
            if rcpts != accepted:
                problems.append("RCPT TO %r, want %r" % (rcpts, accepted))
            if content != sent:
                problems.append("content differs from what was written (%d bytes vs %d)" % (len(content), len(sent)))
            message = email.message_from_bytes(content, policy=email.policy.SMTP)
            if message["bcc"] is not None:
                problems.append("a Bcc header")
            if message["subject"] != "Your order has shipped — № 42":
                problems.append("subject %r" % message["subject"])
            body = message.get_body(("plain",)).get_content().replace("\r\n", "\n")
            if not body.startswith("Grüße!\n.\n..a line"):
                problems.append("text %r" % body[:40])
    finally:
        controller.stop()
    print(("ok   " if not problems else "FAIL ") + name)
    for p in problems:
        print("  " + p)
    return not problems


def main():
    binary = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else "examples/send/out/send")
    both = "accepted ana@example.org\naccepted audit@acme.test\n"
    results = [
        run(binary, "plain text, no AUTH", "smtp://127.0.0.1:PORT?tls=none", ["ana@example.org"],
            expect=both * 2),
        run(binary, "STARTTLS and AUTH PLAIN", "smtp://ana%40example.com:p%40ss%3Aw%2Frd@127.0.0.1:PORT",
            ["ana@example.org"], starttls=True, auth=True, expect="tls\n" + both * 2),
        run(binary, "STARTTLS and AUTH LOGIN",
            "smtp://ana%40example.com:p%40ss%3Aw%2Frd@127.0.0.1:PORT?auth=login", ["ana@example.org"],
            starttls=True, auth=True, expect="tls\n" + both * 2),
        run(binary, "implicit TLS and AUTH", "smtps://ana%40example.com:p%40ss%3Aw%2Frd@127.0.0.1:PORT",
            ["ana@example.org"], implicit=True, auth=True, expect="tls\n" + both * 2),
        run(binary, "a refused recipient", "smtp://127.0.0.1:PORT?tls=none", ["ana@example.org", "nobody@example.org"],
            expect=("accepted ana@example.org\naccepted audit@acme.test\nrefused nobody@example.org 550\n") * 2),
    ]
    print("%d of %d sessions as expected" % (sum(results), len(results)))
    sys.exit(0 if all(results) else 1)


main()
