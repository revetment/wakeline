// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use chrono::{DateTime, Duration, TimeZone, Utc};
use std::collections::BTreeMap;
use wakeline_core::{DetectionRule, NormalizedEvent, RuleKind, Severity};
use wakeline_detect::CorrelationEngine;

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0)
        .expect("fixed instant")
}

fn event(id: i64, ts: DateTime<Utc>) -> NormalizedEvent {
    NormalizedEvent {
        id,
        source_id: 1,
        event_ts: ts,
        ingested_at: ts,
        original_ts: ts.to_rfc3339(),
        host: Some("srv01".to_string()),
        user: None,
        src_ip: None,
        dst_ip: None,
        src_port: None,
        dst_port: None,
        action: Some("ssh_login".to_string()),
        outcome: Some("failure".to_string()),
        process: Some("sshd".to_string()),
        severity: Severity::Medium,
        message: "ssh_login failure".to_string(),
        fields: BTreeMap::new(),
        raw_line: String::new(),
        redacted: false,
        redacted_fields: Vec::new(),
        dedup_hash: format!("h-{id}"),
        duplicate_count: 0,
        is_demo: false,
    }
}

fn recent_rule() -> DetectionRule {
    DetectionRule {
        id: 1,
        name: "Recent SSH".to_string(),
        description: String::new(),
        severity: Severity::High,
        logic: RuleKind::Threshold {
            query: "action:ssh_login AND ts>=-1h".to_string(),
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
    }
}

#[test]
fn a_relative_time_rule_uses_the_evaluation_time() {
    let now = t0();
    let mut engine = CorrelationEngine::new();
    engine.load_rules(&[recent_rule()], &BTreeMap::new());
    let old = event(1, now - Duration::hours(2));
    let hits = engine.evaluate_event(&old, now);
    assert!(
        hits.is_empty(),
        "a two-hour-old event must not satisfy ts>=-1h at evaluation time"
    );
    let fresh = event(2, now - Duration::minutes(5));
    let hits = engine.evaluate_event(&fresh, now);
    assert_eq!(hits.len(), 1, "a five-minute-old event should fire");
}
