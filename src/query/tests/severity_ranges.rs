// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use chrono::{DateTime, TimeZone, Utc};
use std::collections::BTreeMap;
use wakeline_core::{NormalizedEvent, Severity};
use wakeline_query::{compile_query, matches_event, parse_query, SqlParam};

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0)
        .expect("fixed instant")
}

fn event(severity: Severity, fields: BTreeMap<String, serde_json::Value>) -> NormalizedEvent {
    NormalizedEvent {
        id: 1,
        source_id: 1,
        event_ts: t0(),
        ingested_at: t0(),
        original_ts: t0().to_rfc3339(),
        host: Some("srv01".to_string()),
        user: None,
        src_ip: None,
        dst_ip: None,
        src_port: None,
        dst_port: None,
        action: None,
        outcome: None,
        process: None,
        severity,
        message: "size 150 logged".to_string(),
        fields,
        raw_line: String::new(),
        redacted: false,
        redacted_fields: Vec::new(),
        dedup_hash: "h-1".to_string(),
        duplicate_count: 0,
        is_demo: false,
    }
}

fn matches(query: &str, event: &NormalizedEvent) -> bool {
    let expr = parse_query(query).expect("query parses");
    matches_event(&expr, event, t0())
}

#[test]
fn severity_at_least_high_includes_critical() {
    for severity in [Severity::High, Severity::Critical] {
        let ev = event(severity, BTreeMap::new());
        assert!(
            matches("severity>=high", &ev),
            "{severity:?} should match severity>=high"
        );
    }
    for severity in [Severity::Informational, Severity::Low, Severity::Medium] {
        let ev = event(severity, BTreeMap::new());
        assert!(
            !matches("severity>=high", &ev),
            "{severity:?} should not match severity>=high"
        );
    }
}

#[test]
fn severity_below_low_matches_only_informational() {
    let ev = event(Severity::Informational, BTreeMap::new());
    assert!(matches("severity<low", &ev));
    for severity in [
        Severity::Low,
        Severity::Medium,
        Severity::High,
        Severity::Critical,
    ] {
        let ev = event(severity, BTreeMap::new());
        assert!(
            !matches("severity<low", &ev),
            "{severity:?} should not match severity<low"
        );
    }
}

#[test]
fn severity_range_uses_rank() {
    for severity in [Severity::Low, Severity::Medium, Severity::High] {
        let ev = event(severity, BTreeMap::new());
        assert!(
            matches("severity:[low TO high]", &ev),
            "{severity:?} should be inside [low TO high]"
        );
    }
    for severity in [Severity::Informational, Severity::Critical] {
        let ev = event(severity, BTreeMap::new());
        assert!(
            !matches("severity:[low TO high]", &ev),
            "{severity:?} should be outside [low TO high]"
        );
    }
}

#[test]
fn custom_field_comparisons_read_the_field_numerically() {
    let mut fields = BTreeMap::new();
    fields.insert("bytes".to_string(), serde_json::json!(50));
    let ev = event(Severity::Low, fields);
    assert!(matches("fields.bytes<100", &ev));
    assert!(!matches("fields.bytes>=100", &ev));
    assert!(matches("fields.bytes:[10 TO 100]", &ev));
    assert!(!matches("fields.bytes:[100 TO 200]", &ev));
}

#[test]
fn compiled_severity_comparison_uses_rank() {
    let compiled = compile_query("severity>=high", t0(), chrono_tz::UTC).expect("compiles");
    assert!(
        compiled.where_sql.contains("CASE"),
        "severity should compile to a rank CASE, got: {}",
        compiled.where_sql
    );
    assert_eq!(compiled.params, vec![SqlParam::Int(3)]);
}

#[test]
fn compiled_custom_field_range_reads_the_field() {
    let compiled =
        compile_query("fields.bytes:[100 TO 200]", t0(), chrono_tz::UTC).expect("compiles");
    assert!(
        compiled.where_sql.contains("json_extract(e.fields_json"),
        "range should read the custom field, got: {}",
        compiled.where_sql
    );
    assert!(
        !compiled.where_sql.contains("e.message"),
        "range must not read the message column, got: {}",
        compiled.where_sql
    );
    assert_eq!(
        compiled.params,
        vec![
            SqlParam::Text("$.bytes".to_string()),
            SqlParam::Int(100),
            SqlParam::Text("$.bytes".to_string()),
            SqlParam::Int(200),
        ]
    );
}
