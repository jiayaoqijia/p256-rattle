// Copyright 2026 The p256-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use p256::ecdsa::{Signature, VerifyingKey};

pub mod names {}

mod times;

fn main() {
    times::all();
}
