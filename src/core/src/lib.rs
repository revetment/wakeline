// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

pub mod clock;
pub mod config;
pub mod domain;
pub mod error;

pub use clock::{Clock, FixedClock, SystemClock};
pub use config::{
    normalize_hex_color, validate_loopback_bind, AppConfig, DropPolicy, IconColorMode, IconColors,
    ThemeChoice, KNOWN_ICON_CATEGORIES,
};
pub use domain::*;
pub use error::{Result, WakelineError};
