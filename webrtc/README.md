# webrtc

A WebRTC peer for one audio stream and, if asked, one video stream (BUNDLE, rtcp-mux), without I/O, over this repository's `stun`, `ice`, `dtls`,
`srtp`, `sdp` and `rtp`. `PeerSession` makes the offer or the answer (Opus, payload type 111), takes the other side's,
trickles candidates both ways, runs ICE, then DTLS (the answerer is the client, `setup:active`), checks the peer's
certificate against its SDP fingerprint, and protects RTP and RTCP with SRTP. The caller owns the UDP sockets: it
hands every datagram to `receive` (STUN, DTLS and SRTP told apart by their first byte, RFC 7983) and sends what `poll`
and `sendAudio` give; `takeRtp` gives the decrypted packets that came.

Tested in memory (two sessions, audio both ways) and against the MAUI app's own WebRTC (SIPSorcery, MarivilDtls,
Concentus) with Marivil's `tools/cee-peer` and `tools/maui-peer`: each side offering in turn, the MAUI end heard its
own tone back through the port's echo.

Video (`PeerSession.createWith(offerer, true, now)`): H.264 in packetization mode 1 (payload type 96 in an offer, the
offer's in an answer, `profile-level-id=42e01f`), RTX (97, `apt=96`) when both sides have it, `nack`, `nack pli`,
`ccm fir` and `goog-remb`, and abs-send-time; an offered video an audio session cannot take is refused with port 0.
`sendVideo` packetizes an access unit (the encoder's Annex B), stamps the send time, keeps the packets for NACKs and
queues them for `poll`; `takeVideoFrame` gives the other side's access units in order (`rtp`'s `H264Assembler`).
The session answers NACKs (in RTX), sets `takeKeyframeRequest` for a PLI or FIR, keeps the other side's REMB
(`remoteEstimate`) and its loss of this side's video (`videoLoss`); it sends receiver reports every second, a PLI at
the first video packet and while a lost frame waits for a keyframe, and NACKs for the missing packets. Tested in
memory: a keyframe across FU-A, a delta frame repaired by RTX after a NACK, the PLI; and an audio session refusing
video.
