// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use chrono::{DateTime, TimeZone, Utc};
use std::sync::Arc;
use wakeline_core::{DetectionRule, FixedClock, RuleKind, Severity};
use wakeline_service::WakelineService;
use wakeline_store::SqliteStore;

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap()
}

fn rule(name: &str, query: &str, enabled: bool) -> DetectionRule {
    DetectionRule {
        id: 0,
        name: name.to_string(),
        description: String::new(),
        severity: Severity::High,
        logic: RuleKind::Threshold {
            query: query.to_string(),
            group_key: None,
            threshold: 3,
            window_seconds: 120,
        },
        suppression_seconds: 120,
        enabled,
        tags: Vec::new(),
        attack_techniques: Vec::new(),
        author: "test".to_string(),
        version: 1,
        is_demo: false,
        updated_at: t0(),
    }
}

fn names(service: &WakelineService) -> Vec<String> {
    service
        .list_rules()
        .expect("list rules")
        .iter()
        .map(|r| r.name.clone())
        .collect()
}

#[test]
fn a_rule_that_does_not_compile_is_not_saved() {
    let service = WakelineService::in_memory_with_clock(Arc::new(FixedClock::new(t0())))
        .expect("open in-memory service");
    let bad = rule("Broken Query Rule", "host:web AND", true);
    let result = service.upsert_rule("test", &bad);
    assert!(
        result.is_err(),
        "saving a rule whose query does not parse should fail"
    );
    assert!(
        names(&service).iter().all(|n| n != "Broken Query Rule"),
        "the broken rule was stored anyway"
    );
    let good = rule("Working Rule", "host:web", true);
    let saved = service
        .upsert_rule("test", &good)
        .expect("a good rule should save after the refused one");
    assert_eq!(saved.name, "Working Rule");
}

#[test]
fn a_bad_stored_rule_does_not_stop_startup() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("wakeline.sqlite");
    {
        let store = SqliteStore::open(&path).expect("open store");
        store
            .upsert_rule(&rule("Stored Broken Rule", "host:web AND", true), t0())
            .expect("store the broken rule directly");
    }
    let service = WakelineService::open(&path).expect("service should open past the bad rule");
    assert!(
        names(&service).iter().any(|n| n == "Stored Broken Rule"),
        "the stored rule should still be listed"
    );
    let report = service.doctor().expect("doctor report");
    let failures = &report.rule_load_errors;
    assert!(
        failures.iter().any(|e| e.contains("Stored Broken Rule")),
        "doctor should report the skipped rule: {failures:?}"
    );
}

#[test]
fn enabling_a_bad_stored_rule_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("wakeline.sqlite");
    let bad = rule("Dormant Broken Rule", "host:web AND", false);
    let rule_id;
    {
        let store = SqliteStore::open(&path).expect("open store");
        let saved = store
            .upsert_rule(&bad, t0())
            .expect("store the broken rule directly");
        rule_id = saved.id;
    }
    let service = WakelineService::open(&path).expect("service should open");
    let result = service.set_rule_enabled("test", rule_id, true);
    assert!(
        result.is_err(),
        "enabling a rule whose query does not parse should fail"
    );
    let stored = service.get_rule(rule_id).expect("load rule");
    assert!(!stored.enabled, "the broken rule was enabled anyway");
}
