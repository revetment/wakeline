// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::time::Instant;

pub const TIMING_ENV: &str = "WAKELINE_TIMING";

pub fn start() -> Option<Instant> {
    if std::env::var(TIMING_ENV).is_ok() {
        Some(Instant::now())
    } else {
        None
    }
}

pub fn report(start: Option<Instant>, label: &str) {
    if let Some(start) = start {
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        eprintln!("MEASURED_{label}: {elapsed:.2}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_is_off_without_the_variable() {
        std::env::remove_var(TIMING_ENV);
        assert!(start().is_none());
    }

    #[test]
    fn reporting_without_a_start_prints_nothing() {
        report(None, "CLI_FIRST_OUTPUT_MS");
    }
}
