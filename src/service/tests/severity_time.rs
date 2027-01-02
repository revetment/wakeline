// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use chrono::{DateTime, Duration, TimeZone, Utc};
use std::sync::Arc;
use wakeline_core::{DetectionRule, FixedClock, ParserKind, RuleKind, Severity};
use wakeline_service::WakelineService;

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).expect("fixed instant")
}

fn service() -> WakelineService {
    WakelineService::in_memory_with_clock(Arc::new(FixedClock::new(t0())))
        .expect("open in-memory service")
}

fn ingest(service: &WakelineService, lines: &str, dir: &tempfile::TempDir) -> usize {
    let path = dir.path().join("input.jsonl");
    std::fs::write(&path, lines).expect("write log");
    let summary = service
        .ingest_file("test", &path, None, Some(ParserKind::JsonLines), false)
        .expect("ingest log");
    summary.inserted_events as usize
}

fn messages(service: &WakelineService, query: &str) -> Vec<String> {
    let found = service
        .search(query, None, None, None, 100, 0)
        .expect("search");
    let mut names: Vec<String> = found
        .events
        .iter()
        .map(|ev| ev.message.clone())
        .collect();
    names.sort();
    names
}

#[test]
fn severity_search_includes_critical() {
    let dir = tempfile::tempdir().expect("tempdir");
    let service = service();
    let mut lines = String::new();
    for severity in ["informational", "low", "medium", "high", "critical"] {
        lines.push_str(&format!(
            "{{\"ts\":\"{}\",\"host\":\"srv01\",\"message\":\"sev-{severity}\",\
             \"severity\":\"{severity}\"}}\n",
            t0().to_rfc3339()
        ));
    }
    assert_eq!(ingest(&service, &lines, &dir), 5);
    assert_eq!(
        messages(&service, "severity>=high"),
        ["sev-critical", "sev-high"]
    );
    assert_eq!(messages(&service, "severity<low"), ["sev-informational"]);
}

#[test]
fn custom_field_range_search_reads_the_field() {
    let dir = tempfile::tempdir().expect("tempdir");
    let service = service();
    let lines = format!(
        "{{\"ts\":\"{ts}\",\"host\":\"srv01\",\"message\":\"bytes-50 size 150 logged\",\
         \"bytes\":50}}\n\
         {{\"ts\":\"{ts}\",\"host\":\"srv01\",\"message\":\"bytes-150 size 50 logged\",\
         \"bytes\":150}}\n\
         {{\"ts\":\"{ts}\",\"host\":\"srv01\",\"message\":\"bytes-250 size 150 logged\",\
         \"bytes\":250}}\n",
        ts = t0().to_rfc3339()
    );
    assert_eq!(ingest(&service, &lines, &dir), 3);
    assert_eq!(
        messages(&service, "fields.bytes:[100 TO 200]"),
        ["bytes-150 size 50 logged"]
    );
}

#[test]
fn a_rule_with_a_relative_time_only_fires_for_recent_events() {
    let dir = tempfile::tempdir().expect("tempdir");
    let service = service();
    let rule = DetectionRule {
        id: 0,
        name: "Recent Login".to_string(),
        description: String::new(),
        severity: Severity::High,
        logic: RuleKind::Threshold {
            query: "action:login AND ts>=-1h".to_string(),
            group_key: None,
            threshold: 1,
            window_seconds: 120,
        },
        suppression_seconds: 120,
        enabled: true,
        tags: Vec::new(),
        attack_techniques: Vec::new(),
        author: "test".to_string(),
        version: 1,
        is_demo: false,
        updated_at: t0(),
    };
    service.upsert_rule("test", &rule).expect("save rule");
    let lines = format!(
        "{{\"ts\":\"{old}\",\"host\":\"srv01\",\"message\":\"old login\",\
         \"action\":\"login\"}}\n\
         {{\"ts\":\"{fresh}\",\"host\":\"srv01\",\"message\":\"fresh login\",\
         \"action\":\"login\"}}\n",
        old = (t0() - Duration::hours(2)).to_rfc3339(),
        fresh = (t0() - Duration::minutes(5)).to_rfc3339()
    );
    assert_eq!(ingest(&service, &lines, &dir), 2);
    let alerts = service.list_alerts(None).expect("list alerts");
    let mine: Vec<&str> = alerts
        .iter()
        .filter(|a| a.rule_name == "Recent Login")
        .map(|a| a.rule_name.as_str())
        .collect();
    assert_eq!(mine.len(), 1, "only the recent event should fire the rule");
}
