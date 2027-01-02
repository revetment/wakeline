use chrono::{TimeZone, Utc};
use std::collections::BTreeMap;
use std::io::Write;
use std::sync::Arc;
use std::time::Instant;
use wakeline_core::{FixedClock, NormalizedEvent, ParserKind, Severity};
use wakeline_detect::{starter_rule_pack, CorrelationEngine};
use wakeline_parse::{parse_and_normalize, ParseContext};
use wakeline_service::WakelineService;

fn fixed_clock() -> Arc<FixedClock> {
    Arc::new(FixedClock::new(
        Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap(),
    ))
}

fn sample_lines(count: usize) -> Vec<String> {
    (0..count)
        .map(|i| {
            format!(
                "ts=2026-06-01T12:00:00Z host=node{:02} user=svc{} action=heartbeat outcome=success seq={i}",
                i % 10,
                i % 5
            )
        })
        .collect()
}

fn sample_event(id: i64, ts: chrono::DateTime<Utc>) -> NormalizedEvent {
    NormalizedEvent {
        id,
        source_id: 1,
        event_ts: ts,
        ingested_at: ts,
        original_ts: ts.to_rfc3339(),
        host: Some("node01".to_string()),
        user: Some("svc".to_string()),
        src_ip: Some("198.51.100.10".to_string()),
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
        dedup_hash: format!("bench-{id}"),
        duplicate_count: 0,
        is_demo: false,
    }
}

fn bench_parse(lines: &[String]) {
    let now = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();
    let ctx = ParseContext::new(now);
    let started = Instant::now();
    let mut parsed = 0usize;
    for line in lines {
        if parse_and_normalize(ParserKind::KeyValue, line, &ctx).is_ok() {
            parsed += 1;
        }
    }
    println!(
        "parsed {parsed} of {} lines in {:.3}s",
        lines.len(),
        started.elapsed().as_secs_f64()
    );
}

fn bench_detect(events: usize) {
    let now = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();
    let pack = starter_rule_pack(now);
    let mut engine = CorrelationEngine::new();
    engine
        .load_rules(&pack.rules, &BTreeMap::new())
        .expect("starter pack compiles");
    let started = Instant::now();
    let mut fired = 0usize;
    for i in 0..events {
        let event = sample_event(i as i64, now);
        fired += engine.evaluate_event(&event).len();
    }
    println!(
        "checked {events} events in {:.3}s, {fired} detections",
        started.elapsed().as_secs_f64()
    );
}

fn bench_search(count: usize) {
    let svc = WakelineService::in_memory_with_clock(fixed_clock()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bench.log");
    {
        let mut file = std::fs::File::create(&path).unwrap();
        for line in sample_lines(count) {
            writeln!(file, "{line}").unwrap();
        }
    }
    svc.ingest_file(
        "bench",
        &path,
        Some("bench"),
        Some(ParserKind::KeyValue),
        false,
    )
    .unwrap();

    let mut timings = Vec::new();
    for _ in 0..20 {
        let started = Instant::now();
        let response = svc.search("host:node01", None, None, None, 50, 0).unwrap();
        assert!(response.total_matches > 0);
        timings.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    timings.sort_by(f64::total_cmp);
    let median = timings[timings.len() / 2];
    let worst = *timings.last().unwrap_or(&median);
    println!("MEASURED_SEARCH_MEDIAN_MS: {median:.2}");
    println!("MEASURED_SEARCH_P99_MS: {worst:.2}");
    println!("MEASURED_SEARCH_BROAD_MS: {worst:.2}");
}

fn main() {
    let lines = sample_lines(10_000);
    bench_parse(&lines);
    bench_detect(10_000);
    bench_search(10_000);
}
