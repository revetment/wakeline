// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use wakeline_core::{ParsedEventDraft, Result, WakelineError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactPattern {
    pub name: String,
    pub regex: String,
    pub replacement: String,
    pub require_luhn: bool,
}

#[derive(Debug, Clone)]
struct CompiledRule {
    spec: RedactPattern,
    re: Regex,
}

#[derive(Debug, Clone)]
pub struct Redactor {
    rules: Vec<CompiledRule>,
}

pub const MAX_PATTERN_BYTES: usize = 4 * 1024;
pub const MAX_PATTERNS: usize = 64;
pub const REGEX_SIZE_LIMIT: usize = 4 * 1024 * 1024;

impl Default for Redactor {
    fn default() -> Self {
        let patterns = Self::default_patterns();
        Self::with_patterns(&patterns).unwrap_or_else(|_| Self {
            rules: compile_builtin_rules(),
        })
    }
}

fn compile_builtin_rules() -> Vec<CompiledRule> {
    Redactor::default_patterns()
        .into_iter()
        .filter_map(|spec| {
            Regex::new(&spec.regex)
                .ok()
                .map(|re| CompiledRule { spec, re })
        })
        .collect()
}

impl Redactor {
    pub fn default_patterns() -> Vec<RedactPattern> {
        vec![
            RedactPattern {
                name: "password_kv".to_string(),
                regex: r#"(?i)([A-Za-z0-9_-]*(?:password|passwd|pwd|secret|token|api[_-]?key)[A-Za-z0-9_-]*)(["']?)\s*([=:])\s*(["']?)([^\s,;"']+)"#
                    .to_string(),
                replacement: "$1$2$3$4[REDACTED:SECRET]".to_string(),
                require_luhn: false,
            },
            RedactPattern {
                name: "bearer_token".to_string(),
                regex: r"(?i)\bBearer\s+[A-Za-z0-9._~+/=-]{12,}".to_string(),
                replacement: "Bearer [REDACTED:TOKEN]".to_string(),
                require_luhn: false,
            },
            RedactPattern {
                name: "private_key".to_string(),
                regex: r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z0-9 ]*PRIVATE KEY-----"
                    .to_string(),
                replacement: "[REDACTED:PRIVATE_KEY]".to_string(),
                require_luhn: false,
            },
            RedactPattern {
                name: "payment_card".to_string(),
                regex: r"\b(?:\d[ -]*?){13,19}\b".to_string(),
                replacement: "[REDACTED:CARD]".to_string(),
                require_luhn: true,
            },
        ]
    }

    pub fn with_patterns(patterns: &[RedactPattern]) -> Result<Self> {
        if patterns.len() > MAX_PATTERNS {
            return Err(WakelineError::validation(
                "redaction",
                format!(
                    "{} patterns, more than the {MAX_PATTERNS} allowed",
                    patterns.len()
                ),
                "Remove the patterns you do not need.",
            ));
        }
        let mut rules = Vec::with_capacity(patterns.len());
        for p in patterns {
            if p.regex.len() > MAX_PATTERN_BYTES {
                return Err(WakelineError::validation(
                    format!("redaction.{}", p.name),
                    format!(
                        "pattern is {} bytes, over the {MAX_PATTERN_BYTES} limit",
                        p.regex.len()
                    ),
                    "Shorten the pattern.",
                ));
            }
            let re = regex::RegexBuilder::new(&p.regex)
                .size_limit(REGEX_SIZE_LIMIT)
                .build()
                .map_err(|e| {
                    WakelineError::validation(
                        format!("redaction.{}", p.name),
                        format!("invalid regex: {e}"),
                        "Provide a valid Rust regular expression.",
                    )
                })?;
            rules.push(CompiledRule {
                spec: p.clone(),
                re,
            });
        }
        Ok(Self { rules })
    }

    pub fn scrub_text(&self, input: &str) -> (String, bool) {
        let mut current = input.to_string();
        let mut changed = false;

        for rule in &self.rules {
            if rule.spec.require_luhn {
                let mut local_changed = false;
                let replaced = rule.re.replace_all(&current, |caps: &regex::Captures<'_>| {
                    let matched = caps.get(0).map(|m| m.as_str()).unwrap_or("");
                    if passes_luhn(matched) {
                        local_changed = true;
                        rule.spec.replacement.clone()
                    } else {
                        matched.to_string()
                    }
                });
                if local_changed {
                    current = replaced.into_owned();
                    changed = true;
                }
            } else if rule.re.is_match(&current) {
                current = rule
                    .re
                    .replace_all(&current, rule.spec.replacement.as_str())
                    .into_owned();
                changed = true;
            }
        }
        (current, changed)
    }

    pub fn apply_to_draft(&self, draft: &mut ParsedEventDraft) {
        let mut touched = Vec::new();

        let (raw, raw_hit) = self.scrub_text(&draft.raw_line);
        if raw_hit {
            draft.raw_line = raw;
            touched.push("raw_line".to_string());
        }

        let (msg, msg_hit) = self.scrub_text(&draft.message);
        if msg_hit {
            draft.message = msg;
            touched.push("message".to_string());
        }

        scrub_slot(self, &mut draft.host, "host", &mut touched);
        scrub_slot(self, &mut draft.process, "process", &mut touched);
        scrub_slot(self, &mut draft.user, "user", &mut touched);
        scrub_slot(self, &mut draft.src_ip, "src_ip", &mut touched);
        scrub_slot(self, &mut draft.dst_ip, "dst_ip", &mut touched);
        scrub_slot(self, &mut draft.action, "action", &mut touched);
        scrub_slot(self, &mut draft.outcome, "outcome", &mut touched);

        let keys: Vec<String> = draft.fields.keys().cloned().collect();
        for key in keys {
            let Some(mut value) = draft.fields.remove(&key) else {
                continue;
            };
            if is_secret_key(&key) {
                value = Value::String("[REDACTED:SECRET]".to_string());
                touched.push(format!("fields.{key}"));
            } else if scrub_value(self, &mut value) {
                touched.push(format!("fields.{key}"));
            }
            draft.fields.insert(key, value);
        }

        if !touched.is_empty() {
            touched.sort();
            touched.dedup();
            draft.redacted = true;
            draft.redacted_fields = touched;
        }
    }
}

pub fn passes_luhn(candidate: &str) -> bool {
    let digits: Vec<u32> = candidate.chars().filter_map(|c| c.to_digit(10)).collect();
    if !(13..=19).contains(&digits.len()) {
        return false;
    }
    if digits.iter().all(|&d| d == digits[0]) {
        return false;
    }
    let mut sum = 0;
    let mut double = false;
    for &d in digits.iter().rev() {
        let mut n = d;
        if double {
            n *= 2;
            if n > 9 {
                n -= 9;
            }
        }
        sum += n;
        double = !double;
    }
    sum % 10 == 0
}

fn scrub_slot(
    redactor: &Redactor,
    slot: &mut Option<String>,
    label: &str,
    touched: &mut Vec<String>,
) {
    if let Some(value) = slot.as_ref() {
        let (clean, hit) = redactor.scrub_text(value);
        if hit {
            *slot = Some(clean);
            touched.push(label.to_string());
        }
    }
}

fn key_segments(key: &str) -> Vec<String> {
    let mut spaced = String::with_capacity(key.len() + 4);
    let mut prev_lower = false;
    for c in key.chars() {
        if c.is_uppercase() && prev_lower {
            spaced.push('_');
        }
        spaced.push(c);
        prev_lower = c.is_lowercase();
    }
    spaced
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|segment| !segment.is_empty())
        .map(str::to_string)
        .collect()
}

fn is_secret_key(key: &str) -> bool {
    let segments = key_segments(key);
    if segments.is_empty() {
        return false;
    }
    const STRONG: [&str; 8] = [
        "secret",
        "password",
        "passwd",
        "pwd",
        "passphrase",
        "credential",
        "credentials",
        "apikey",
    ];
    if segments.iter().any(|s| STRONG.contains(&s.as_str())) {
        return true;
    }
    let last = segments.last().map(String::as_str).unwrap_or("");
    if matches!(last, "token" | "auth" | "authorization") {
        return true;
    }
    if last == "key" && segments.len() >= 2 {
        return true;
    }
    let joined: String = segments.concat();
    joined.contains("password")
        || joined.contains("passwd")
        || joined.contains("secret")
        || joined.contains("passphrase")
        || joined.contains("credential")
        || joined.contains("apikey")
        || joined.ends_with("token")
}

fn scrub_value(redactor: &Redactor, value: &mut Value) -> bool {
    match value {
        Value::String(text) => {
            let (clean, hit) = redactor.scrub_text(text);
            if hit {
                *text = clean;
            }
            hit
        }
        Value::Array(items) => {
            let mut hit_any = false;
            for item in items {
                if scrub_value(redactor, item) {
                    hit_any = true;
                }
            }
            hit_any
        }
        Value::Object(map) => {
            let mut hit_any = false;
            let keys: Vec<String> = map.keys().cloned().collect();
            for key in keys {
                if is_secret_key(&key) {
                    map.insert(key, Value::String("[REDACTED:SECRET]".to_string()));
                    hit_any = true;
                    continue;
                }
                if let Some(inner) = map.get_mut(&key) {
                    if scrub_value(redactor, inner) {
                        hit_any = true;
                    }
                }
            }
            hit_any
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(name: &str, regex: &str) -> RedactPattern {
        RedactPattern {
            name: name.to_string(),
            regex: regex.to_string(),
            replacement: "[X]".to_string(),
            require_luhn: false,
        }
    }

    #[test]
    fn the_default_redactor_never_panics_and_keeps_its_builtin_rules() {
        let redactor = Redactor::default();
        let (scrubbed, changed) = redactor.scrub_text("password=hunter2 rest");
        assert!(changed);
        assert!(!scrubbed.contains("hunter2"));
    }

    #[test]
    fn too_many_patterns_are_rejected() {
        let patterns: Vec<RedactPattern> = (0..=MAX_PATTERNS)
            .map(|index| pattern(&format!("p{index}"), "a+"))
            .collect();
        let error = Redactor::with_patterns(&patterns).unwrap_err();
        assert!(error.to_string().contains("patterns"));
    }

    #[test]
    fn an_oversized_pattern_is_rejected_before_it_is_compiled() {
        let huge = "a".repeat(MAX_PATTERN_BYTES + 1);
        let error = Redactor::with_patterns(&[pattern("huge", &huge)]).unwrap_err();
        assert!(error.to_string().contains("bytes"));
    }

    #[test]
    fn an_invalid_pattern_reports_which_one_failed() {
        let error = Redactor::with_patterns(&[pattern("broken", "([")]).unwrap_err();
        assert!(error.to_string().contains("broken"));
    }

    #[test]
    fn a_card_number_needs_a_valid_luhn_check() {
        let redactor = Redactor::default();
        let (not_a_card, changed) = redactor.scrub_text("order 1234 5678 9012 3456 shipped");
        assert!(!changed, "an invalid number was redacted: {not_a_card}");
        let (card, changed) = redactor.scrub_text("card 4111 1111 1111 1111 used");
        assert!(changed);
        assert!(card.contains("[REDACTED:CARD]"));
    }

    #[test]
    fn secrets_nested_in_objects_and_arrays_are_redacted() {
        let redactor = Redactor::default();
        let mut value = serde_json::json!({
            "auth": { "password": "hunter2", "note": "password=hunter2" },
            "attempts": ["password=hunter2", "ok"],
            "token_count": 3,
            "auth_token": "tok-abc-123"
        });
        assert!(scrub_value(&redactor, &mut value));
        let rendered = value.to_string();
        assert!(!rendered.contains("hunter2"), "nested: {rendered}");
        assert!(!rendered.contains("tok-abc-123"), "lookalike: {rendered}");
        assert!(
            rendered.contains("3"),
            "plain numbers were harmed: {rendered}"
        );
    }

    #[test]
    fn harmless_keys_are_left_alone() {
        let redactor = Redactor::default();
        let mut value = serde_json::json!({
            "author": "bob",
            "token_count": 3,
            "keyboard_layout": "us"
        });
        assert!(!scrub_value(&redactor, &mut value));
        assert_eq!(value["author"], "bob");
        assert_eq!(value["keyboard_layout"], "us");
    }
}
