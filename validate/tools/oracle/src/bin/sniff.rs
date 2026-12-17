//! The oracle for `FileType.sniff`: builds a corpus of file beginnings (a sample of each type `infer` 0.19.0 knows,
//! compound files made with `cfb` 0.7.3 for each class id, Office Open XML and OpenDocument archives laid out as zip
//! writes them, then each cut short, changed in a byte or extended at random) and prints, one line per input, its
//! bytes in hex and what `infer::get` says: `mime<TAB>extension`, or `-`.
//!
//!     cargo run --release -j 2 --bin sniff -- ../../out/sniff.txt
//!
//! The samples are written here from the formats' signatures; infer's code is run, not taken (ADR 0409 §4).

use std::io::{Cursor, Write};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn padded(prefix: &[u8], len: usize, rng: &mut Rng) -> Vec<u8> {
    let mut v = prefix.to_vec();
    while v.len() < len {
        v.push(rng.next() as u8);
    }
    v
}

fn at(offset: usize, bytes: &[u8], len: usize, rng: &mut Rng) -> Vec<u8> {
    let mut v = padded(&[], len.max(offset + bytes.len()), rng);
    v[offset..offset + bytes.len()].copy_from_slice(bytes);
    v
}

/// A zip local file header for `name`, followed by `data`, stored.
fn zip_entry(out: &mut Vec<u8>, name: &[u8], data: &[u8]) {
    out.extend_from_slice(b"PK\x03\x04");
    out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // compressed size, at 18
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out.extend_from_slice(name);
    out.extend_from_slice(data);
}

fn zip(entries: &[(&str, usize)], rng: &mut Rng) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, size) in entries {
        let data = padded(b"", *size, rng);
        zip_entry(&mut out, name.as_bytes(), &data);
    }
    out
}

fn compound(clsid: Option<&str>, version: cfb::Version, streams: usize) -> Vec<u8> {
    let mut file = cfb::CompoundFile::create_with_version(version, Cursor::new(Vec::new())).unwrap();
    if let Some(id) = clsid {
        file.set_storage_clsid("/", uuid::Uuid::parse_str(id).unwrap()).unwrap();
    }
    for i in 0..streams {
        let mut s = file.create_stream(format!("/S{i}")).unwrap();
        s.write_all(&vec![i as u8; 100 + 700 * i]).unwrap();
    }
    file.flush().unwrap();
    file.into_inner().into_inner()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let path = std::env::args().nth(1).expect("the output file");
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let r = &mut rng;
    let mut seeds: Vec<Vec<u8>> = Vec::new();
    let plain: &[&[u8]] = &[
        b"\0asm\x01\0\0\0", b"\x7fELF", b"MZ", b"\xca\xfe\xba\xbe\0\0\0\x34", b"\xca\xfe\xba\xbe\0\0\0\x02",
        b"\xca\xfe\xba\xbe\0\x2d\0\x1c", b"BC\xc0\xde", b"\xcf\xfa\xed\xfe", b"\xfe\xed\xfa\xce", b"dex\n035\0",
        b"dey\n036\0", b"\x30\x82\x01\x0a", b"\x4c\x01", b"\x64\x86", b"\x00\x02", b"-----BEGIN CERTIFICATE-----",
        b"\xff\xd8\xff\xe0", b"\0\0\0\x0cjP  \r\n\x87\n\0", b"\x89PNG\r\n\x1a\n", b"GIF89a", b"GIF87a",
        b"RIFF\0\0\0\0WEBPVP8 ", b"II*\0\x10\0\0\0CR\x02\0", b"MM\0*\0\0\0\x08CR\x02", b"II*\0\x08\0\0\0\0\0",
        b"MM\0*\0\0\0\x08\0\x10", b"BM", b"II\xbc\x01", b"8BPS", b"\0\0\x01\0\x01\0", b"\xff\x0a",
        b"\0\0\0\x0cJXL \r\n\x87\n", b"AT&TFORM\0\0\0\0DJVU", b"AT&TFORM\0\0\0\0DJVM", b"\x1a\x45\xdf\xa3\x93\x42\x82\x88matroska",
        b"\x1a\x45\xdf\xa3\x01\0\0\0", b"RIFF\0\0\0\0AVI LIST", b"\x30\x26\xb2\x75\x8e\x66\xcf\x11\xa6\xd9", b"\0\0\x01\xba",
        b"\0\0\x01\xb3", b"FLV\x01", b"\0\0\0\x14ftypqt  ", b"\0\0\0\x08moov", b"\0\0\0\x08mdat",
        b"\0\0\0\x08wide\0\0\0\x08mdat", b"MThd", b"ID3\x03", b"\xff\xfb\x90", b"\xff\xf1", b"\xff\xf9", b"M4A ",
        b"OggS\0\x02", b"fLaC\0\0\0\x22", b"RIFF\0\0\0\0WAVEfmt ", b"#!AMR\n\0\0\0\0\0\0", b"FORM\0\0\0\0AIFF",
        b"DSD \x1c\0", b"MAC \x96\x0f", b"wOFF\0\x01\0\0", b"wOF2\0\x01\0\0", b"\0\x01\0\0\0", b"OTTO\0",
        b"Rar!\x1a\x07\0", b"Rar!\x1a\x07\x01\0", b"\x1f\x8b\x08", b"BZh9", b"BZ3v1", b"7z\xbc\xaf\x27\x1c",
        b"\xfd7zXZ\0", b"%PDF-1.7", b"CWS\x0a", b"FWS\x0a", b"{\\rtf1", b"%!PS-Adobe-3.0", b"SQLite format 3\0",
        b"NES\x1a", b"Cr24", b"MSCF", b"ISc(", b"!<arch>\ndebian-binary", b"!<arch>\n", b"\x1f\x9d", b"\x1f\xa0",
        b"LZIP\x01", b"\xed\xab\xee\xdb", b"\x28\xb5\x2f\xfd", b"\x04\x22\x4d\x18", b"\xc7\x71", b"\x71\xc7",
        b"070701", b"PK\x05\x06", b"PK\x07\x08", b"PK00PK\x03\x04", b"PAR2\0PKT", b"<!DOCTYPE html>", b"<html>",
        b"  <BODY>", b"\n<p class", b"<!-- c -->", b"<B>", b"<?xml version", b"\xef\xbb\xbf<?xml ", b"\xfe\xff<?xml",
        b"#!/bin/sh\n", b"<a href", b"<script ", b"<table>", b"<br>", b"<title>", b"<style>", b"<font>", b"<iframe ",
        b"<h1>", b"<div>", b"<head>",
    ];
    for p in plain {
        seeds.push(padded(p, 16 + p.len(), r));
        seeds.push(padded(p, 300, r));
    }
    seeds.push(at(60, b"BOOKMOBI", 120, r));
    seeds.push(at(257, b"ustar\0", 512, r));
    seeds.push(at(128, b"DICM", 200, r));
    let mut eot = padded(b"", 120, r);
    eot[8..11].copy_from_slice(&[2, 0, 1]);
    eot[34..36].copy_from_slice(b"LP");
    seeds.push(eot);
    for brand in [&b"avc1"[..], b"isom", b"iso2", b"mp41", b"mp42", b"MSNV", b"NDAS", b"F4V ", b"M4V ", b"M4A ", b"heic",
        b"heix", b"avif", b"avis", b"qt  ", b"dash", b"3gp4"] {
        let mut f = (24u32).to_be_bytes().to_vec();
        f.extend_from_slice(b"ftyp");
        f.extend_from_slice(brand);
        f.extend_from_slice(b"\0\0\0\0isom");
        seeds.push(padded(&f, 64, r));
    }
    for (major, compat) in [(&b"mif1"[..], &b"heic"[..]), (b"msf1", b"heic"), (b"mif1", b"avif"), (b"mif1", b"miaf")] {
        let mut f = (24u32).to_be_bytes().to_vec();
        f.extend_from_slice(b"ftyp");
        f.extend_from_slice(major);
        f.extend_from_slice(b"\0\0\0\0mif1");
        f.extend_from_slice(compat);
        seeds.push(padded(&f, 48, r));
    }
    let mut opus = padded(b"OggS\0\x02", 28, r);
    opus.extend_from_slice(b"OpusHead\x01\x02");
    seeds.push(padded(&opus, 60, r));
    let mut skip = vec![0x50, 0x2a, 0x4d, 0x18, 4, 0, 0, 0, 1, 2, 3, 4];
    skip.extend_from_slice(b"\x28\xb5\x2f\xfd\0");
    seeds.push(skip.clone());
    skip[12..16].copy_from_slice(b"\x04\x22\x4d\x18");
    seeds.push(skip);
    // Archives with a first entry that names their type.
    seeds.push(zip(&[("mimetype", 20), ("x", 10)], r));
    for (mime, ext) in [("application/epub+zip", ""), ("image/openraster", ""),
        ("application/vnd.oasis.opendocument.text", ""), ("application/vnd.oasis.opendocument.spreadsheet", ""),
        ("application/vnd.oasis.opendocument.presentation", ""), ("application/vnd.oasis.opendocument.graphics", "")] {
        let mut out = Vec::new();
        zip_entry(&mut out, b"mimetype", mime.as_bytes());
        zip_entry(&mut out, ext.as_bytes(), b"content");
        seeds.push(out);
    }
    for first in ["word/document.xml", "ppt/slides/a.xml", "xl/workbook.xml", "other.txt"] {
        seeds.push(zip(&[(first, 30)], r));
    }
    for first in ["[Content_Types].xml", "_rels/.rels", "docProps/app.xml"] {
        for (second, third, fourth) in [("_rels/.rels", "word/document.xml", ""), ("_rels/.rels", "xl/workbook.xml", ""),
            ("docProps/core.xml", "ppt/presentation.xml", ""), ("_rels/.rels", "docProps/app.xml", "word/x.xml"),
            ("_rels/.rels", "docProps/app.xml", "xl/x.xml"), ("_rels/.rels", "docProps/app.xml", "ppt/x.xml"),
            ("_rels/.rels", "docProps/app.xml", "custom/x.xml"), ("_rels/.rels", "other.xml", "")] {
            for size in [40usize, 900, if first.starts_with('[') { 7000 } else { 300 }] {
                let mut entries = vec![(first, size), (second, size), (third, size)];
                if !fourth.is_empty() {
                    entries.push((fourth, size));
                }
                seeds.push(zip(&entries, r));
            }
        }
    }
    for clsid in [Some("00020810-0000-0000-c000-000000000046"), Some("00020820-0000-0000-c000-000000000046"),
        Some("00020906-0000-0000-c000-000000000046"), Some("64818d10-4f9b-11cf-86ea-00aa00b929e8"),
        Some("000c1084-0000-0000-c000-000000000046"), None] {
        for version in [cfb::Version::V3, cfb::Version::V4] {
            for streams in [0, 1, 3] {
                seeds.push(compound(clsid, version, streams));
            }
        }
    }

    let mut cases: Vec<Vec<u8>> = Vec::new();
    for seed in &seeds {
        cases.push(seed.clone());
        let rounds = if seed.len() > 2048 { 3 } else { 12 };
        for _ in 0..rounds {
            let mut v = seed.clone();
            match r.below(4) {
                0 => {
                    let n = r.below(v.len() + 1);
                    v.truncate(n);
                }
                1 => {
                    let i = r.below(v.len().min(64).max(1));
                    if i < v.len() {
                        v[i] = r.next() as u8;
                    }
                }
                2 => {
                    if !v.is_empty() {
                        let i = r.below(v.len());
                        v[i] ^= 1 << r.below(8);
                    }
                }
                _ => {
                    let n = r.below(v.len().min(40) + 1);
                    v.truncate(n);
                }
            }
            cases.push(v);
        }
    }
    for _ in 0..800 {
        let n = r.below(48);
        cases.push(padded(b"", n, r));
    }
    for len in 0..6 {
        cases.push(vec![0; len]);
    }
    let mut out = std::fs::File::create(&path).unwrap();
    for c in &cases {
        let line = match infer::get(c) {
            Some(t) => format!("{}\t{}\t{}\n", hex(c), t.mime_type(), t.extension()),
            None => format!("{}\t-\n", hex(c)),
        };
        out.write_all(line.as_bytes()).unwrap();
    }
    eprintln!("{} cases from {} samples", cases.len(), seeds.len());
}
