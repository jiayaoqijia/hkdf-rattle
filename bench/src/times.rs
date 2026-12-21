// Copyright 2026 The hkdf-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use crate::Hkdf;
use std::hint::black_box;
use std::time::Instant;

// The same loop for both compilers. Time the work, keeping allocation outside.
fn measure(label: &str, n: usize, rounds: usize, reuse: bool) {
    let salt = [0x37; 16];
    let ikm = [0x69; 32];
    let info = [0x25; 12];
    let mut out = vec![0u8; n];
    let ctx = Hkdf::new(Some(&salt), &ikm);
    let mut best = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            if reuse {
                black_box(&ctx).expand(black_box(&info), &mut out).unwrap();
            } else {
                let fresh = Hkdf::new(Some(black_box(&salt)), black_box(&ikm));
                fresh.expand(black_box(&info), &mut out).unwrap();
            }
            black_box(&out);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} {} bytes: {} ns", label, n, best / rounds as u64);
}

pub fn all() {
    measure("new + expand", 32, 10000, false);
    measure("expand", 32, 10000, true);
    measure("expand", 42, 5000, true);
    measure("expand", 1024, 500, true);
    measure("expand", 8160, 100, true);
}
