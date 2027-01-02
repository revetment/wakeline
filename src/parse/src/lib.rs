// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

pub mod detect_format;
pub mod enrich;
pub mod parsers;
pub mod redact;
pub mod timestamp;

pub use detect_format::{detect_format, FormatGuess};
pub use enrich::LocalEnricher;
pub use parsers::{compute_dedup_hash, parse_and_normalize, ParseContext};
pub use redact::{RedactPattern, Redactor};
pub use timestamp::normalize_timestamp;
