// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use wakeline_core::{AppConfig, ParserKind};
use wakeline_parse::RedactPattern;
use wakeline_service::{SettingsBundle, WakelineService};

fn has_canary(patterns: &[RedactPattern]) -> bool {
    patterns.iter().any(|p| p.name == "canary")
}

fn canary_pattern() -> RedactPattern {
    RedactPattern {
        name: "canary".to_string(),
        regex: "CANARY-[0-9]+".to_string(),
        replacement: "[CANARY]".to_string(),
        require_luhn: false,
    }
}

#[test]
fn custom_patterns_survive_restart() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("wakeline.sqlite");
    let bundle = SettingsBundle {
        config: AppConfig::default(),
        redaction_patterns: vec![canary_pattern()],
        retention_policies: Vec::new(),
        category_colors: Vec::new(),
    };
    {
        let service = WakelineService::open(&db_path).expect("open service");
        service
            .import_settings_bundle("test", bundle)
            .expect("import bundle");
        let exported = service.export_settings_bundle().expect("export bundle");
        assert!(
            has_canary(&exported.redaction_patterns),
            "custom pattern missing right after import"
        );
    }
    let service = WakelineService::open(&db_path).expect("reopen service");
    let exported = service.export_settings_bundle().expect("export bundle");
    assert!(
        has_canary(&exported.redaction_patterns),
        "custom pattern was lost on restart"
    );
}

#[test]
fn secrets_are_absent_from_the_database_and_exports() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("wakeline.sqlite");
    let log_path = dir.path().join("input.jsonl");
    let line = "{\"host\":\"srv01\",\"message\":\"login\",\
        \"auth\":{\"password\":\"hunter2\"},\"db_password\":\"hunter2\",\
        \"process\":\"password=hunter2\"}\n";
    std::fs::write(&log_path, line).expect("write log");
    let service = WakelineService::open(&db_path).expect("open service");
    service
        .ingest_file("test", &log_path, None, Some(ParserKind::JsonLines), false)
        .expect("ingest log");
    let found = service
        .search("*", None, None, None, 10, 0)
        .expect("search");
    let stored = format!("{:?}", found.events);
    assert!(
        !stored.contains("hunter2"),
        "secret reached the database: {stored}"
    );
    let csv = service
        .export_events_view(&found.events, true)
        .expect("export csv");
    assert!(
        !csv.contains("hunter2"),
        "secret reached the csv export: {csv}"
    );
    let other = service
        .export_events_view(&found.events, false)
        .expect("export events");
    assert!(
        !other.contains("hunter2"),
        "secret reached the other export: {other}"
    );
}
