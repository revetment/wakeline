// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use chrono::{TimeZone, Utc};
use wakeline_core::{ParsedEventDraft, ParserKind};
use wakeline_parse::{parse_and_normalize, ParseContext};

fn ctx() -> ParseContext {
    ParseContext::new(
        Utc.timestamp_opt(1_700_000_000, 0)
            .single()
            .expect("fixed instant"),
    )
}

fn rendered(draft: &ParsedEventDraft) -> String {
    let parts = vec![
        draft.raw_line.clone(),
        draft.message.clone(),
        draft.host.clone().unwrap_or_default(),
        draft.process.clone().unwrap_or_default(),
        draft.user.clone().unwrap_or_default(),
        format!("{:?}", draft.fields),
    ];
    parts.join(" ")
}

fn parse_json(line: &str) -> ParsedEventDraft {
    let context = ctx();
    parse_and_normalize(ParserKind::JsonLines, line, &context).expect("parsed")
}

#[test]
fn a_secret_nested_in_json_is_removed() {
    let line = "{\"host\":\"srv01\",\"message\":\"login\",\"auth\":{\"password\":\"hunter2\"}}";
    let draft = parse_json(line);
    let text = rendered(&draft);
    assert!(
        !text.contains("hunter2"),
        "nested secret survived redaction: {text}"
    );
}

#[test]
fn secrets_under_lookalike_keys_are_removed() {
    let line = "{\"host\":\"srv01\",\"message\":\"login\",\
        \"db_password\":\"hunter2\",\"access_token\":\"tok-abc-123\"}";
    let draft = parse_json(line);
    let text = rendered(&draft);
    assert!(
        !text.contains("hunter2") && !text.contains("tok-abc-123"),
        "lookalike-key secrets survived redaction: {text}"
    );
}

#[test]
fn a_secret_in_a_normalized_field_is_removed() {
    let line = "{\"host\":\"password=hunter2\",\"process\":\"password=hunter2\",\
        \"message\":\"login\"}";
    let draft = parse_json(line);
    let text = rendered(&draft);
    assert!(
        !text.contains("hunter2"),
        "normalized-field secret survived redaction: {text}"
    );
}
