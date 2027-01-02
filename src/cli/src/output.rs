// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::OutputFormat;
use csv::WriterBuilder;
use serde::Serialize;
use std::io::Write;
use wakeline_core::*;

pub(crate) fn print_item<T: Serialize>(
    out: &mut impl Write,
    fmt: OutputFormat,
    value: &T,
    table_summary: &str,
) -> Result<()> {
    match fmt {
        OutputFormat::Json => write_json(out, value),
        OutputFormat::Csv => write_single_row_csv(out, &["summary"], &[table_summary.to_string()]),
        OutputFormat::Table => {
            writeln!(out, "{table_summary}").map_err(|e| WakelineError::io("stdout", &e))
        }
    }
}

pub(crate) fn write_json<T: Serialize>(out: &mut impl Write, value: &T) -> Result<()> {
    let s = serde_json::to_string_pretty(value).map_err(|e| WakelineError::Serialization {
        context: e.to_string(),
    })?;
    writeln!(out, "{s}").map_err(|e| WakelineError::io("stdout", &e))
}

pub(crate) fn write_single_row_csv(
    out: &mut impl Write,
    headers: &[&str],
    values: &[String],
) -> Result<()> {
    let mut wtr = WriterBuilder::new().from_writer(Vec::new());
    wtr.write_record(headers)
        .map_err(|e| WakelineError::Serialization {
            context: e.to_string(),
        })?;
    wtr.write_record(values)
        .map_err(|e| WakelineError::Serialization {
            context: e.to_string(),
        })?;
    let bytes = wtr.into_inner().map_err(|e| WakelineError::Serialization {
        context: e.to_string(),
    })?;
    out.write_all(&bytes)
        .map_err(|e| WakelineError::io("stdout", &e))
}

pub(crate) fn write_csv_matrix<const N: usize>(
    out: &mut impl Write,
    headers: &[&str; N],
    rows: &[[String; N]],
) -> Result<()> {
    let mut wtr = WriterBuilder::new().from_writer(Vec::new());
    wtr.write_record(headers)
        .map_err(|e| WakelineError::Serialization {
            context: e.to_string(),
        })?;
    for r in rows {
        wtr.write_record(r)
            .map_err(|e| WakelineError::Serialization {
                context: e.to_string(),
            })?;
    }
    let bytes = wtr.into_inner().map_err(|e| WakelineError::Serialization {
        context: e.to_string(),
    })?;
    out.write_all(&bytes)
        .map_err(|e| WakelineError::io("stdout", &e))
}
