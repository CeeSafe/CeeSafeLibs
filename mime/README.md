# mime

Internet mail messages written as RFC 5322 and MIME (RFC 2045–2049) say: the headers, the addresses, and a body of
plain text, HTML, inline images and attachments, as the bytes an SMTP client sends. It is the writing half of CeeSafe's
ADR 0416 (`spec/decisions/0416-smtp-and-mime.md` in CeeSafe/CeeSafe); the `smtp` package sends what it writes. It
depends on `encoding` (Base64); no C.

```ceesafe
import mime.MailMessage;
import mime.Mailbox;
import mime.MailDate;

var m = MailMessage.create();
m.from(Mailbox.named("Acme Shop", "hello@acme.test")?)?;
m.to(Mailbox.named("Ana Müller", "ana@example.org")?)?;
m.bcc(Mailbox.address("audit@acme.test")?)?;
m.subject("Your order has shipped — № 42")?;
m.text("Grüße!\nTotal: 10 €\n")?;
m.html("<p>Grüße!</p><p><img src=\"cid:logo\"></p>")?;
m.inline("logo", "image/png", logoBytes[..])?;
m.attach("Rechnung für März.pdf", "application/pdf", pdfBytes[..])?;
let bytes = m.write(MailDate.utcNow())?;    // CRLF lines, 7-bit, no Bcc header
let envelope = m.envelope()?;              // MAIL FROM and every RCPT TO, Bcc included, each once
```

## What it writes

- The body's structure follows what was given: `multipart/mixed` around the attachments, `multipart/related` around
  the HTML and its inline parts (`Content-ID`, shown as `cid:<id>`), `multipart/alternative` for text and HTML; a
  message of one part has no multipart around it.
- A text part is `7bit` when it is ASCII in lines of at most 76 characters (and no line starts with `--`, has `=` or
  ends in a space), else quoted-printable. Line breaks become CRLF whatever they were. Other parts are Base64 in lines
  of 76.
- Headers are folded before column 78. A non-ASCII subject or display name becomes RFC 2047 encoded words, `B` or `Q`,
  whichever is shorter, each of whole characters; a subject that is ASCII but has `=?` in it is encoded too, so that it
  reads back as written. A non-ASCII file name is written with RFC 2231 continuations (`filename*0*=utf-8''…`).
- `Date` (from a `MailDate`: Unix seconds and the offset in minutes), `From`, `Sender`, `Reply-To`, `To`, `Cc`,
  `Subject`, `Message-ID` (random, at the From domain, unless `messageId` sets it), `MIME-Version`, then the others
  given with `header`. `Bcc` is never written: it is in `envelope()` only.
- Boundaries are `=_` and 30 random letters and digits, from the system's randomness; `seed(n)` makes them, and the
  Message-ID, repeatable for tests. A boundary cannot occur in a part, so none is searched for: `=_` is never in
  Base64, in quoted-printable (`=` is written `=3D`) or in a `7bit` part (which has no `=`).
- Every line ends in CRLF, the last one included.
- `Date` takes a `MailDate` until ADR 0390's `OffsetDateTime` lands; `MailDate.utcNow()` is the usual one.

## What it refuses (`MimeError`)

- `HeaderInjection`: CR or LF in any header text, address, file name or id.
- `InvalidAddress`: an address that is not `local@domain` with a dot-atom local part and an ASCII domain or a
  `[literal]` (quoted local parts and internationalized addresses are not written).
- `InvalidHeaderName`, `ReservedHeader` (`header` with a name the writer sets itself, or `Content-*`),
  `InvalidContentType`, `MissingFrom`, `NoRandomness`, `OutOfMemory`; `message()` describes each.

## Tests and the oracle

`ceesafec test` writes eight sample messages, seeded, and compares them with `tests/samples.txt`; other tests check
line lengths, CRLF and 7-bit output, header injection, addresses, the envelope and dates. `tools/oracle/check.py` reads
`tests/samples.txt` back with Python's `email` package, under `email.policy.SMTP` with `raise_on_defect`, and checks
that each message has no defects and gives back the addresses, the decoded subject, the bodies, the attachments and
inline parts (names, types and bytes) and the headers it was written from:

    python3 -I tools/oracle/check.py tests/samples.txt

All eight samples read back as written. When the writer changes, the test prints the new samples between `=====BEGIN`
and `=====END` (`ceesafec test --show-output`); check them with the oracle before they replace `tests/samples.txt`.
