// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use chrono::Utc;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use wakeline_core::ParserKind;
use wakeline_parse::{parse_and_normalize, ParseContext};

fn exercise_parser(kind: ParserKind, data: &[u8]) {
    let ctx = ParseContext::new(Utc::now());
    let s = String::from_utf8_lossy(data);
    let _ = parse_and_normalize(kind, &s, &ctx);
}

#[test]
fn fuzz_target_rfc3164() {
    run_seeded_fuzz(ParserKind::Rfc3164, 1001);
}

#[test]
fn fuzz_target_rfc5424() {
    run_seeded_fuzz(ParserKind::Rfc5424, 1002);
}

#[test]
fn fuzz_target_json_lines() {
    run_seeded_fuzz(ParserKind::JsonLines, 1003);
}

#[test]
fn fuzz_target_cef() {
    run_seeded_fuzz(ParserKind::Cef, 1004);
}

#[test]
fn fuzz_target_leef() {
    run_seeded_fuzz(ParserKind::Leef, 1005);
}

#[test]
fn fuzz_target_web_combined() {
    run_seeded_fuzz(ParserKind::WebCombined, 1006);
}

#[test]
fn fuzz_target_key_value() {
    run_seeded_fuzz(ParserKind::KeyValue, 1007);
}

fn run_seeded_fuzz(kind: ParserKind, seed: u64) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut buf = vec![0u8; 512];
    for len in [0, 1, 2, 7, 19, 64, 129, 512] {
        for _ in 0..150 {
            rng.fill(&mut buf[..len]);
            exercise_parser(kind, &buf[..len]);
        }
    }
}
