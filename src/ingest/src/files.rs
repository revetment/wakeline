// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::*;
use std::fs::Metadata;

#[derive(Debug, Clone)]
pub struct TailReadResult {
    pub new_offset: u64,
    pub rotated: bool,
    pub file_identity: String,
    pub file_mtime: Option<DateTime<Utc>>,
    pub lines_read: usize,
}

pub fn file_identity(meta: &Metadata) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        format!("unix:{}:{}", meta.dev(), meta.ino())
    }
    #[cfg(windows)]
    {
        let stamp = meta
            .created()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| (d.as_secs(), d.subsec_nanos()));
        match stamp {
            Some((secs, nanos)) => format!("win:{secs}:{nanos}"),
            None => "win:unknown".to_string(),
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        format!("other:{}", meta.len())
    }
}

pub fn stream_file_from_offset<F>(
    path: &Path,
    saved_offset: u64,
    saved_identity: &str,
    on_line: &mut F,
) -> Result<TailReadResult>
where
    F: FnMut(&str) -> bool,
{
    let mut file = File::open(path).map_err(|e| WakelineError::io(path, &e))?;
    let meta = file.metadata().map_err(|e| WakelineError::io(path, &e))?;
    let file_len = meta.len();
    let file_mtime = meta.modified().ok().map(DateTime::<Utc>::from);
    let identity_now = file_identity(&meta);

    let identity_changed = !saved_identity.is_empty() && saved_identity != identity_now;
    let rotated = identity_changed || file_len < saved_offset;
    let start_offset = if rotated { 0 } else { saved_offset };

    file.seek(SeekFrom::Start(start_offset))
        .map_err(|e| WakelineError::io(path, &e))?;

    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut cursor = start_offset;
    let mut complete_offset = start_offset;
    let mut lines_read = 0usize;
    let mut buf = String::new();

    loop {
        buf.clear();
        let n = reader
            .read_line(&mut buf)
            .map_err(|e| WakelineError::io(path, &e))?;
        if n == 0 {
            break;
        }
        cursor += n as u64;
        if !buf.ends_with('\n') {
            break;
        }
        complete_offset = cursor;
        let clean = buf.trim_end_matches(['\r', '\n']);
        if clean.is_empty() {
            continue;
        }
        lines_read += 1;
        if !on_line(clean) {
            break;
        }
    }

    Ok(TailReadResult {
        new_offset: complete_offset,
        rotated,
        file_identity: identity_now,
        file_mtime,
        lines_read,
    })
}

pub fn sample_file_lines(path: &Path, max_lines: usize) -> Result<Vec<String>> {
    if max_lines == 0 {
        return Ok(Vec::new());
    }
    let mut lines = Vec::new();
    stream_file_from_offset(path, 0, "", &mut |line| {
        lines.push(line.to_string());
        lines.len() < max_lines
    })?;
    Ok(lines)
}

pub fn expand_directory_glob(dir: &Path, pattern: &str) -> Result<Vec<PathBuf>> {
    let full_pattern = dir.join(pattern);
    let pat_str = full_pattern.to_string_lossy();
    let entries = glob::glob(&pat_str).map_err(|e| {
        WakelineError::validation(
            "source.glob_pattern",
            format!("invalid glob '{pattern}': {e}"),
            "Use standard wildcards such as '*.log' or '**/*.json'.",
        )
    })?;
    let mut files = Vec::new();
    for entry in entries.flatten() {
        if entry.is_file() {
            files.push(entry);
        }
    }
    files.sort();
    Ok(files)
}
