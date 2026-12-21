// Copyright 2026 The hkdf-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use hkdf::{Hkdf, HkdfExtract};

fn field<'a>(input: &'a [u8], at: &mut usize) -> &'a [u8] {
    let p = *at;
    let n = input[p] as usize + 256 * input[p + 1] as usize;
    *at = p + 2 + n;
    &input[p + 2..*at]
}

fn buffer(n: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for i in 0..n {
        out.push((i % 251) as u8);
    }
    out
}

fn expansions(ctx: &Hkdf, info: &[u8], status: u8, expected: &[u8]) -> bool {
    let mut out = buffer(expected.len());
    if ctx.expand(info, &mut out).is_err() != (status == 1) || out.as_slice() != expected {
        return false;
    }
    let a = info.len() / 3;
    let b = 2 * a;
    let parts: [&[u8]; 5] = [&[], &info[..a], &info[a..b], &[], &info[b..]];
    let mut second = buffer(expected.len());
    let result = if info.is_empty() {
        ctx.expand_multi_info(&[], &mut second)
    } else {
        ctx.expand_multi_info(&parts, &mut second)
    };
    result.is_err() == (status == 1) && second.as_slice() == expected
}

fn check(mode: u8, salt: &[u8], ikm: &[u8], info: &[u8], prk: &[u8], status: u8, expected: &[u8]) -> bool {
    if mode == 2 {
        return match Hkdf::from_prk(ikm) {
            Err(_) => status == 2,
            Ok(ctx) => status != 2 && expansions(&ctx, info, status, expected),
        };
    }
    let opt = if mode == 0 { None } else { Some(salt) };
    let (key, ctx) = Hkdf::extract(opt, ikm);
    let mut pieces = HkdfExtract::new(opt);
    let split = ikm.len() / 2;
    pieces.input_ikm(&ikm[..split]);
    pieces.input_ikm(&[]);
    pieces.input_ikm(&ikm[split..]);
    let (streamed, again) = pieces.finalize();
    &key[..] == prk && key == streamed
        && expansions(&ctx, info, status, expected)
        && expansions(&again, info, status, expected)
        && expansions(&Hkdf::new(opt, ikm), info, status, expected)
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let data = std::fs::read(&path).unwrap();
    let mut at = 0;
    let mut passed = 0usize;
    let mut failed = 0usize;
    while at < data.len() {
        let mode = data[at];
        at += 1;
        let salt = field(&data, &mut at);
        let ikm = field(&data, &mut at);
        let info = field(&data, &mut at);
        let prk = field(&data, &mut at);
        let status = data[at];
        at += 1;
        let expected = field(&data, &mut at);
        if check(mode, salt, ikm, info, prk, status, expected) {
            passed += 1;
        } else {
            failed += 1;
            println!("failed at record {}", passed + failed);
        }
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed != 1668 {
        std::process::exit(1);
    }
}
