// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::io::Write;
use std::path::Path;
use wakeline_ingest::{sample_file_lines, stream_file_from_offset, TailReadResult};

fn collect(path: &Path, offset: u64, identity: &str) -> (Vec<String>, TailReadResult) {
    let mut lines = Vec::new();
    let result = stream_file_from_offset(path, offset, identity, &mut |line| {
        lines.push(line.to_string());
        true
    })
    .expect("stream file");
    (lines, result)
}

#[test]
fn partial_final_line_waits_for_its_newline() {
    let mut tmp = tempfile::NamedTempFile::new().expect("tempfile");
    write!(tmp, "first\nsecond-part").expect("write");
    tmp.flush().expect("flush");

    let (lines, result) = collect(tmp.path(), 0, "");
    assert_eq!(lines, ["first"]);
    assert_eq!(
        result.new_offset, 6,
        "offset must stop before the partial line"
    );

    write!(tmp, "ial rest\nthird\n").expect("write rest");
    tmp.flush().expect("flush");
    let (lines, result) = collect(tmp.path(), result.new_offset, &result.file_identity);
    assert_eq!(lines, ["second-partial rest", "third"]);
    assert!(!result.rotated);
}

#[test]
fn rename_and_recreate_is_rotation_even_when_the_new_file_is_bigger() {
    let mut tmp = tempfile::NamedTempFile::new().expect("tempfile");
    write!(tmp, "alpha\nbeta\n").expect("write");
    tmp.flush().expect("flush");
    let (_, first) = collect(tmp.path(), 0, "");
    assert!(!first.file_identity.is_empty());

    let rotated_path = tmp.path().with_extension("rotated");
    std::fs::rename(tmp.path(), &rotated_path).expect("rename away");
    std::thread::sleep(std::time::Duration::from_millis(70));
    std::fs::write(tmp.path(), "gamma\ndelta\nepsilon\nzeta\neta\ntheta\n")
        .expect("write replacement");

    let (lines, result) = collect(tmp.path(), first.new_offset, &first.file_identity);
    assert!(result.rotated, "a recreated file must count as rotation");
    assert_eq!(lines, ["gamma", "delta", "epsilon", "zeta", "eta", "theta"]);
}

#[test]
fn truncation_to_a_smaller_file_is_rotation() {
    let mut tmp = tempfile::NamedTempFile::new().expect("tempfile");
    write!(tmp, "alpha\nbeta\ngamma\n").expect("write");
    tmp.flush().expect("flush");
    let (_, first) = collect(tmp.path(), 0, "");

    let truncated = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(tmp.path())
        .expect("truncate");
    drop(truncated);
    std::fs::write(tmp.path(), "only\n").expect("write shorter");

    let (lines, result) = collect(tmp.path(), first.new_offset, &first.file_identity);
    assert!(result.rotated);
    assert_eq!(lines, ["only"]);
}

#[test]
fn sampling_stops_after_the_requested_number_of_lines() {
    let mut tmp = tempfile::NamedTempFile::new().expect("tempfile");
    for index in 0..100 {
        writeln!(tmp, "line-{index}").expect("write line");
    }
    tmp.flush().expect("flush");
    let sampled = sample_file_lines(tmp.path(), 3).expect("sample");
    assert_eq!(sampled, ["line-0", "line-1", "line-2"]);
}
