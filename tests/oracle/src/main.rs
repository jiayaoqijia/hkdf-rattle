// Copyright 2026 The hkdf-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Emit records for the Rattle reader. Each byte string starts with its u16 little-endian length.
//! mode, salt, ikm or raw PRK, info, expected PRK, result code, expected output buffer.

use hkdf::Hkdf;
use sha2::Sha256;
use std::io::{self, Write};

fn field(w: &mut impl Write, data: &[u8]) {
    w.write_all(&u16::try_from(data.len()).unwrap().to_le_bytes()).unwrap();
    w.write_all(data).unwrap();
}

fn bytes(seed: usize, len: usize) -> Vec<u8> {
    let mut x = (seed as u32).wrapping_add(1);
    (0..len).map(|_| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x as u8
    }).collect()
}

fn case(w: &mut impl Write, i: usize, mode: u8, s: usize, k: usize, a: usize, n: usize) {
    let salt = bytes(3*i, s);
    let ikm = bytes(3*i+1, k);
    let info = bytes(3*i+2, a);
    w.write_all(&[mode]).unwrap();
    for b in [&salt, &ikm, &info] { field(w, b); }
    let mut out: Vec<u8> = (0..n).map(|j| (j % 251) as u8).collect();
    let result = if mode == 2 {
        field(w, &[]);
        Hkdf::<Sha256>::from_prk(&ikm).ok()
    } else {
        let opt = if mode == 0 { None } else { Some(salt.as_slice()) };
        let (prk, ctx) = Hkdf::<Sha256>::extract(opt, &ikm);
        field(w, &prk);
        Some(ctx)
    };
    let status = match result {
        None => 2,
        Some(ctx) => u8::from(ctx.expand(&info, &mut out).is_err()),
    };
    w.write_all(&[status]).unwrap();
    field(w, &out);
}

fn main() {
    let mut w = io::BufWriter::new(io::stdout().lock());
    appendix(&mut w);
    let edges = [0,1,2,15,22,31,32,33,55,56,63,64,65,79,80,119,120,127,128,129,255,256,257,1024];
    let pick = |i: usize| edges[i % edges.len()];
    for i in 0..1024 {
        case(&mut w, i, ((i/24)%3) as u8, pick(i/7), pick(i), pick(i/11), i%321);
    }
    for i in 0..=300 {
        case(&mut w, i+1024, 1, i, 300-i, i, pick(i));
        case(&mut w, i+1325, 2, 0, i, 300-i, 65);
    }
    for mode in 0..3 {
        for n in [0, 1, 31, 32, 33, 8127, 8128, 8129, 8159, 8160, 8161, 8192, 16384] {
            case(&mut w, 2000+n, mode, 65, 80, 129, n);
        }
    }
    w.flush().unwrap();
}
// Inputs and expected bytes from RFC 5869, Appendix A.1–A.3. Emit these as ordinary vectors too.
fn rfc(w: &mut impl Write, salt: &[u8], ikm: &[u8], info: &[u8], key: &str, answer: &str) {
    let (prk, ctx) = Hkdf::<Sha256>::extract(Some(salt), ikm);
    let mut out = vec![0; answer.len() / 2];
    ctx.expand(info, &mut out).unwrap();
    let hex = |b: &[u8]| b.iter().map(|v| format!("{v:02x}")).collect::<String>();
    assert_eq!(hex(&prk), key);
    assert_eq!(hex(&out), answer);
    w.write_all(&[1]).unwrap();
    for bytes in [salt, ikm, info, &prk] { field(w, bytes); }
    w.write_all(&[0]).unwrap();
    field(w, &out);
}

fn appendix(w: &mut impl Write) {
    let seq = |i: u8, j: u8| (i..=j).collect::<Vec<_>>();
    rfc(w, &seq(0, 12), &[11; 22], &seq(240, 249),
        "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5",
        "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865");
    rfc(w, &seq(96, 175), &seq(0, 79), &seq(176, 255),
        "06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244",
        concat!("b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c",
                "59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71",
                "cc30c58179ec3e87c14c01d5c1f3434f1d87"));
    rfc(w, &[], &[11; 22], &[],
        "19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04",
        "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8");
}
