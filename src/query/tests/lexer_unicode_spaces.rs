// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::process::Command;
use std::time::{Duration, Instant};
use wakeline_query::{parse_query, tokenize};

const CHILD_ENV: &str = "WAKELINE_LEXER_UNICODE_CHILD";

fn lex_samples() {
    for input in [
        "level:error\u{00a0}host:web",
        "host:web\u{2003}severity:high",
        "\u{00a0}host:web",
        "host:web\u{2003}",
        "\u{202f}host:web",
        "host:\u{3000}web",
    ] {
        let tokens = tokenize(input).expect("tokenize should finish");
        let debug = format!("{tokens:?}");
        assert!(
            !debug.contains("Word(\"\")"),
            "empty word produced for {input:?}"
        );
    }
    for (unicode, ascii) in [
        ("level:error\u{00a0}host:web", "level:error  host:web"),
        ("host:web\u{2003}severity:high", "host:web   severity:high"),
        ("\u{00a0}host:web", "  host:web"),
        ("host:web\u{2003}", "host:web   "),
    ] {
        let got = tokenize(unicode).expect("tokenize should finish");
        let expected = tokenize(ascii).expect("tokenize should finish");
        assert_eq!(
            format!("{got:?}"),
            format!("{expected:?}"),
            "unicode spacing differs from ascii for {unicode:?}"
        );
    }
    let parsed = parse_query("host:web\u{2003}AND severity:high");
    assert!(
        parsed.is_ok(),
        "unicode spaced query should parse: {parsed:?}"
    );
}

#[test]
fn tokenize_returns_on_unicode_spaces() {
    if std::env::var_os(CHILD_ENV).is_some() {
        lex_samples();
        return;
    }
    let exe = std::env::current_exe().expect("current exe");
    let mut child = Command::new(exe)
        .args(["tokenize_returns_on_unicode_spaces", "--exact"])
        .env(CHILD_ENV, "1")
        .spawn()
        .expect("spawn child");
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        match child.try_wait().expect("poll child") {
            Some(status) => break Some(status),
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                break None;
            }
            None => std::thread::sleep(Duration::from_millis(25)),
        }
    };
    match status {
        Some(status) => assert!(status.success(), "child tokenize run failed: {status}"),
        None => panic!("tokenize did not finish within 5 seconds on unicode spaces"),
    }
}
