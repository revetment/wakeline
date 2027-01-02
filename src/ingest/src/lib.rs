// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use chrono::{DateTime, Utc};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpListener, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use wakeline_core::{validate_loopback_bind, DropPolicy, Result, WakelineError};

mod files;
mod listeners;
mod queue;

pub use files::{
    expand_directory_glob, file_identity, sample_file_lines, stream_file_from_offset,
    TailReadResult,
};
pub use listeners::{
    start_http_jsonl_loopback_listener, start_tcp_loopback_listener, start_udp_loopback_listener,
    LoopbackListenerHandle,
};
pub use queue::{bounded_intake_queue, IntakeReceiver, IntakeSender, RawIntakeItem};

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn drop_newest_policy_counts_exact_dropped_lines() {
        let (tx, rx) = bounded_intake_queue(4, DropPolicy::DropNewest);
        for i in 0..10 {
            let queued = tx
                .submit(RawIntakeItem {
                    source_id: 7,
                    line: format!("line-{i}"),
                    file_mtime: None,
                })
                .unwrap();
            assert_eq!(queued, i < 4);
        }
        assert_eq!(tx.dropped_count(7), 6);
        assert_eq!(tx.queue_depth(), 4);
        let first = rx.try_recv().unwrap();
        assert_eq!(first.line, "line-0");
    }

    #[test]
    fn block_reader_policy_preserves_every_line_across_threads() {
        let (tx, rx) = bounded_intake_queue(3, DropPolicy::BlockReader);
        let producer = thread::spawn(move || {
            for i in 0..25 {
                tx.submit(RawIntakeItem {
                    source_id: 1,
                    line: format!("msg-{i}"),
                    file_mtime: None,
                })
                .unwrap();
            }
            tx.dropped_count(1)
        });

        let mut received = Vec::new();
        while received.len() < 25 {
            if let Some(item) = rx.recv_timeout(Duration::from_secs(2)) {
                received.push(item.line);
            }
        }
        assert_eq!(producer.join().unwrap(), 0);
        assert_eq!(received.len(), 25);
    }

    #[test]
    fn non_loopback_listener_address_is_rejected() {
        let (tx, _rx) = bounded_intake_queue(8, DropPolicy::DropNewest);
        let err = match start_udp_loopback_listener(1, "0.0.0.0:5514", tx) {
            Ok(_) => panic!("expected non-loopback rejection"),
            Err(e) => e,
        };
        assert!(matches!(err, WakelineError::LoopbackOnly { .. }));
    }

    fn collect(path: &Path, offset: u64, identity: &str) -> (Vec<String>, TailReadResult) {
        let mut lines = Vec::new();
        let result = stream_file_from_offset(path, offset, identity, &mut |line| {
            lines.push(line.to_string());
            true
        })
        .unwrap();
        (lines, result)
    }

    #[test]
    fn file_tail_resumes_from_offset_and_detects_rotation() {
        let mut tmp = tempfile::NamedTempFile::new().unwrap();
        writeln!(tmp, "first").unwrap();
        writeln!(tmp, "second").unwrap();
        tmp.flush().unwrap();

        let (lines, r1) = collect(tmp.path(), 0, "");
        assert_eq!(lines, vec!["first", "second"]);
        assert!(!r1.rotated);

        writeln!(tmp, "third").unwrap();
        tmp.flush().unwrap();
        let (lines, r2) = collect(tmp.path(), r1.new_offset, &r1.file_identity);
        assert_eq!(lines, vec!["third"]);

        let f = std::fs::File::create(tmp.path()).unwrap();
        drop(f);
        let mut f2 = std::fs::OpenOptions::new()
            .append(true)
            .open(tmp.path())
            .unwrap();
        writeln!(f2, "fresh").unwrap();
        f2.flush().unwrap();

        let (lines, r3) = collect(tmp.path(), r2.new_offset, &r2.file_identity);
        assert!(r3.rotated);
        assert_eq!(lines, vec!["fresh"]);
    }
}
