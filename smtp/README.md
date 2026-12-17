# smtp

An SMTP submission client (RFC 5321, RFC 6409) for async code: it hands messages to a relay or a provider on port 587
(STARTTLS) or 465 (implicit TLS), with AUTH, and says for each failure whether trying again can help. It is the
sending half of CeeSafe's ADR 0416 (`spec/decisions/0416-smtp-and-mime.md` in CeeSafe/CeeSafe); `mime` writes the
messages. It depends on `tls` (OpenSSL 3, through tls's documented contract), `mime` and `encoding`; no C of its own.

```ceesafe
import mime.MailDate;
import smtp.SmtpClient;
import smtp.SmtpOptions;

let options = SmtpOptions.parse("smtp://user:secret@mail.example.com:587")?;   // STARTTLS required
var client = await SmtpClient.connect(options)?;    // greeting, EHLO, STARTTLS, EHLO, AUTH
let bytes = message.write(MailDate.utcNow())?;      // a mime.MailMessage
let envelope = message.envelope()?;                 // the sender and every recipient, Bcc included
let report = await client.send(envelope, bytes.view())?;
for (i in 0..report.refusedCount()) { … report.refusal(i).recipient() … }
await client.send(otherEnvelope, otherBytes.view())?;   // RSET, then the next one on the same connection
await client.quit()?;
```

## Options

`SmtpOptions.parse(url)` reads `smtp://[user[:password]@]host[:port][?…]` or `smtps://…`; the user and password are
percent-decoded, `[::1]` is an IPv6 host, and the port is 587 for `smtp` and 465 for `smtps`. Parameters:

| Parameter | Values |
|---|---|
| `tls` | `starttls` (the default for `smtp`: fail if the server does not offer it), `opportunistic`, `none` (a local catcher such as Mailpit); not with `smtps` |
| `auth` | `auto` (PLAIN, else LOGIN), `plain`, `login`, `xoauth2` (the password is the OAuth token) |
| `insecure-auth` | `true` lets AUTH send the password without TLS; it is refused otherwise |
| `helo` | the name sent in EHLO (default `localhost`) |
| `timeout`, `data-timeout`, `connect-timeout` | seconds: each command's reply (default 300), the reply to the end of the data (600), connecting and the TLS handshake (30) |

The same can be set with `SmtpOptions.create(host, port)` and `setCredentials`, `setSecurity`, `setAuth`,
`allowInsecureAuth`, `setHelo`, `setTimeouts` and `setTls(config)` (a `TlsConfig` other than the system's roots).
The default timeouts are RFC 5321 §4.5.3.2's (ADR 0416 §2.2 says 5 minutes for the data's end; the RFC's 10 is used).

## What it does

- **TLS.** Implicit TLS, or STARTTLS followed by a second EHLO; the server's certificate and name are checked by
  `tls`. Bytes the server sends after its answer to STARTTLS, which would pass for protected ones, are refused
  (RFC 3207 §6).
- **EHLO**, or HELO when the server does not know EHLO; `supports(keyword)`, `extension(keyword)` and `maxSize()`
  give what the server named.
- **SIZE**: a message over the server's limit fails before MAIL FROM (`TooLarge`); otherwise `SIZE=` is sent.
  `BODY=8BITMIME` is sent for 8-bit data when the server offers it, and `SMTPUTF8` for non-ASCII addresses (an error
  when the server does not offer it).
- **PIPELINING**: MAIL FROM and every RCPT TO go in one write, and the replies are read in order.
- **Recipients refused one by one** (ADR 0416 §2.3): the message goes to the accepted ones, and the report lists
  them and each refusal with its reply. When all are refused, `send` fails with `AllRecipientsRefused`.
- **DATA**: line breaks are sent as CRLF, lines starting with `.` are dot-stuffed, and a final CRLF is added when
  the message lacks one.
- **Bounds**: a reply line is at most 2,048 bytes and a reply at most 100 lines; more is a `Protocol` error, before
  anything is allocated for it.

## Errors

`SmtpError` has `errorKind()` (`Rejected`, `AllRecipientsRefused`, `TooLarge`, `TlsUnavailable`, `AuthUnavailable`,
`InvalidAddress`, `InvalidOptions`, `Io`, `Tls`, `TimedOut`, `Closed`, `Protocol`, `OutOfMemory`), and for a reply
`replyCode()`, `enhancedStatus()` (RFC 3463's `5.1.1`) and `replyText()`. `isPermanent()` is true for a 5xx reply and
for failures of the message, the options or the server's abilities; a 4xx reply and network failures are temporary,
so a queue knows what to retry. `describe(out)` writes a line for a log. After a failure of the connection the client
is broken: later calls fail with `Closed`.

Not in this version (ADR 0416 §2.5): DKIM, CHUNKING/BDAT, LMTP, delivery by MX lookup, and a pool of clients.

## Tests and the oracle

`ceesafec test` runs the client against a scripted fake server in the same process (tests/smtp_tests.cee): every
session is a script of what the server says and what it must read. They cover pipelining and its absence, multi-line
replies, enhanced status codes, a refused recipient, every recipient refused, a refused sender (4xx and 5xx), refused
data, SIZE, HELO fallback, RSET between messages, STARTTLS with AUTH PLAIN, implicit TLS, AUTH LOGIN, XOAUTH2's
failure, no password in the clear, STARTTLS required but not offered, bytes injected after STARTTLS, an untrusted
certificate, a dropped connection, a silent server, malformed and oversized replies, a refusing greeting, a `mime`
message with Bcc, dot-stuffing, URLs and envelope addresses. They run natively only (TLS calls C); the certificates
are tls's test fixtures. `--sweep alloc` passes on the sessions with TLS, AUTH and pipelining.

`tools/oracle/check.py` runs `examples/send` against a real server, Python's aiosmtpd, in five sessions (plain;
STARTTLS with AUTH PLAIN; with AUTH LOGIN; implicit TLS with AUTH; a refused recipient), two messages each, and
checks that the server received each message byte for byte as `mime` wrote it, with the envelope, Bcc included:

    python3 -m venv /tmp/v && /tmp/v/bin/pip install aiosmtpd
    (cd examples/send && ceesafec build)
    /tmp/v/bin/python -I tools/oracle/check.py examples/send/out/send

All five sessions pass.
