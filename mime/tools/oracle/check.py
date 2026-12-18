"""Oracle for the mime package: parses every message in tests/samples.txt with Python's `email` package, strictly,
and checks that it reads back what the test wrote.

    python3 -I tools/oracle/check.py tests/samples.txt
"""

import email
import email.policy
import email.utils
import json
import sys


def load(path):
    samples = []
    with open(path, encoding="utf-8") as f:
        text = f.read()
    for chunk in text.split("### ")[1:]:
        name, rest = chunk.split("\n", 1)
        line, message = rest.split("\n", 1)
        assert line.startswith("@@ input "), name
        pairs = json.loads(line[len("@@ input "):], object_pairs_hook=lambda p: p)
        # The test writes each line of the message followed by LF, so the last line break is its own.
        message = message[:-1] if message.endswith("\n") else message
        samples.append((name, pairs, message.replace("\n", "\r\n").encode("ascii")))
    return samples


def field(pairs, key, default=None):
    for k, v in pairs:
        if k == key:
            return v
    return default


def fields(pairs, key):
    return [v for k, v in pairs if k == key]


def strip_newline(s):
    # The writer ends a body with a line break; the input may or may not.
    return s[:-1] if s.endswith("\n") else s


def check(name, pairs, raw):
    problems = []

    def expect(what, got, want):
        if got != want:
            problems.append(f"{what}: got {got!r}, want {want!r}")

    for n, line in enumerate(raw.split(b"\r\n")):
        if len(line) > 78:
            problems.append(f"line {n + 1} has {len(line)} characters")
        if any(b > 127 for b in line):
            problems.append(f"line {n + 1} is not 7-bit")
        if b"\r" in line or b"\n" in line:
            problems.append(f"line {n + 1} has a bare CR or LF")

    policy = email.policy.SMTP.clone(raise_on_defect=True)
    msg = email.message_from_bytes(raw, policy=policy)
    for part in msg.walk():
        if part.defects:
            problems.append(f"defects: {part.defects}")

    for header in ("from", "to", "cc", "reply-to"):
        want = [tuple(a) for a in field(pairs, header, [])]
        got = []
        if msg[header] is not None:
            got = [(a.display_name, a.addr_spec) for a in msg[header].addresses]
        expect(header, got, want)
    expect("bcc", msg["bcc"], None)
    expect("subject", msg["subject"], field(pairs, "subject"))
    expect("mime-version", msg["mime-version"], "1.0")
    if msg["date"] is None or msg["date"].datetime is None:
        problems.append("no date")
    if msg["message-id"] is None:
        problems.append("no message-id")
    for k, v in fields(pairs, "header"):
        expect(k, msg[k], v)

    text = field(pairs, "text")
    html = field(pairs, "html")
    texts = []
    attachments = []
    inlines = []
    for part in msg.walk():
        if part.is_multipart():
            continue
        disposition = part.get_content_disposition()
        if disposition == "attachment":
            attachments.append([part.get_filename(), part.get_content_type(), part.get_payload(decode=True).hex()])
        elif disposition == "inline" or part["content-id"] is not None:
            cid = str(part["content-id"]).strip("<>")
            inlines.append([cid, part.get_content_type(), part.get_payload(decode=True).hex()])
        else:
            texts.append((part.get_content_type(), part.get_content()))
    want_texts = []
    if text is not None:
        want_texts.append(("text/plain", strip_newline(text.replace("\r\n", "\n"))))
    if html is not None:
        want_texts.append(("text/html", strip_newline(html.replace("\r\n", "\n"))))
    got_texts = [(t, strip_newline(c.replace("\r\n", "\n"))) for t, c in texts]
    expect("bodies", got_texts, want_texts)
    expect("attachments", attachments, fields(pairs, "attachment"))
    expect("inline parts", inlines, fields(pairs, "inline"))
    if text is not None and html is not None:
        alternative = [p for p in msg.walk() if p.get_content_type() == "multipart/alternative"]
        expect("one multipart/alternative", len(alternative), 1)
    if inlines:
        expect("multipart/related", any(p.get_content_type() == "multipart/related" for p in msg.walk()), True)
    if attachments and (text is not None or html is not None or inlines):
        expect("top type", msg.get_content_type(), "multipart/mixed")
    return problems


def main():
    failures = 0
    samples = load(sys.argv[1] if len(sys.argv) > 1 else "tests/samples.txt")
    for name, pairs, raw in samples:
        try:
            problems = check(name, pairs, raw)
        except Exception as e:  # a strict parse failure is a finding too
            problems = [f"{type(e).__name__}: {e}"]
        if problems:
            failures += 1
            print(f"FAIL {name}")
            for p in problems:
                print(f"  {p}")
        else:
            print(f"ok   {name}")
    print(f"{len(samples) - failures} of {len(samples)} samples read back as written")
    sys.exit(1 if failures else 0)


main()
