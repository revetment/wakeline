// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::io::Write;
use wakeline_core::ParserKind;
use wakeline_service::WakelineService;

fn append(path: &std::path::Path, text: &str) {
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(path)
        .expect("open for append");
    write!(file, "{text}").expect("append text");
    file.flush().expect("flush");
}

fn event_messages(service: &WakelineService) -> Vec<String> {
    let found = service
        .search("*", None, None, None, 100, 0)
        .expect("search");
    let mut names: Vec<String> = found.events.iter().map(|ev| ev.message.clone()).collect();
    names.sort();
    names
}

#[test]
fn a_partial_line_is_ingested_once_it_is_completed() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("wakeline.sqlite");
    let log_path = dir.path().join("input.jsonl");
    std::fs::write(
        &log_path,
        "{\"host\":\"srv01\",\"message\":\"m-first\"}\n{\"host\":\"srv01\",\"message\":\"m-sec",
    )
    .expect("write log");

    let service = WakelineService::open(&db_path).expect("open service");
    let summary = service
        .ingest_file("test", &log_path, None, Some(ParserKind::JsonLines), true)
        .expect("first ingest");
    assert_eq!(summary.inserted_events, 1);
    assert_eq!(summary.malformed_events, 0);

    append(&log_path, "ond\"}\n");
    let summary = service
        .ingest_file("test", &log_path, None, Some(ParserKind::JsonLines), true)
        .expect("second ingest");
    assert_eq!(summary.inserted_events, 1);
    assert_eq!(event_messages(&service), ["m-first", "m-second"]);
    drop(service);

    let service = WakelineService::open(&db_path).expect("reopen service");
    append(&log_path, "{\"host\":\"srv01\",\"message\":\"m-third\"}\n");
    let summary = service
        .ingest_file("test", &log_path, None, Some(ParserKind::JsonLines), true)
        .expect("third ingest");
    assert_eq!(summary.inserted_events, 1);
    assert_eq!(event_messages(&service), ["m-first", "m-second", "m-third"]);
}
