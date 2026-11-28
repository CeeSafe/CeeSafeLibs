# rtp

RTP and RTCP (RFC 3550) for WebRTC: `RtpHeader.read` (CSRCs, RFC 8285 one-byte header extensions, padding) and
`RtpBuilder` (sequence numbers that wrap, the marker, extension elements); `isRtcp` tells RTCP from RTP on a muxed
port (RFC 5761); `rtcpParts` walks a compound packet; sender reports, receiver reports, SDES CNAME and BYE are built
and read; `ReceptionStats` keeps what a report block needs (extended highest sequence, cumulative and fractional
loss, interarrival jitter, LSR and DLSR); `ntpOf` makes NTP timestamps.

For video: H.264 over RTP (RFC 6184, packetization mode 1) — `annexBUnits` splits an encoder's Annex B stream,
`h264Payloads` gives an access unit's payloads (single NAL units, FU-A past `H264_MAX_PAYLOAD`), and `H264Assembler`
puts single NAL units, STAP-A and FU-A back into access units in order, holding an incomplete one for its
retransmission (`missing` gives the sequence numbers to NACK), then dropping it and waiting for a keyframe
(`wantsKeyframe`: send a PLI). RTCP feedback: `nack` (RFC 4585's generic NACK), `pli`, `fir` (RFC 5104) and `remb`,
read by `readFeedback`; RTX (RFC 4588) with `rtxPayload` and `rtxOriginalSequence`, and `RtpHistory` for the packets
a NACK asks again; `absSendTime` and `readAbsSendTime` for the abs-send-time header extension.
