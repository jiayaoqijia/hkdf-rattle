// Copyright 2026 The hkdf-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

type Hkdf = hkdf::Hkdf<sha2::Sha256>;
#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}
