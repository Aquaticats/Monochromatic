//! Integration tests for the encrypted desktop peak-cache actor.

use super::*;
use truepeak_core::DecisionKind;

fn sample_decision(gain: f32) -> Decision {
    return Decision {
        gain,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.9,
        duration_secs: 200.0,
    };
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock is after the epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!("mp_peakcache_{label}_{nanos}"));
    std::fs::create_dir_all(&dir).expect("scratch dir created");
    return dir;
}

#[test]
fn actor_stores_and_reads_decisions_by_path_without_decisions_db() {
    let dir = temp_dir("actor");
    let cache_dir = dir.join("peak-cache");
    let mut tracks: Vec<PathBuf> = Vec::new();
    for idx in 0..10_u32 {
        let track = dir.join(format!("track_{idx:02}.flac"));
        std::fs::write(&track, format!("audio-{idx}-payload")).expect("track written");
        tracks.push(track);
    }
    let (read_tx, write_tx, _gains) =
        spawn(Some(cache_dir.clone()), false, Some([0x5A_u8; 32]), None);
    for (idx, track) in tracks.iter().enumerate() {
        assert!(write_tx.send(Write::PutPath(Upsert {
            path: track.clone(),
            decision: sample_decision(0.5 + (idx as f32) * 0.01),
        })));
    }
    let (flush_tx, flush_rx) = std::sync::mpsc::sync_channel(1);
    assert!(read_tx.send(Read::Flush {
        reply: flush_tx,
    }));
    flush_rx.recv().expect("flush answered");

    let (known_tx, known_rx) = std::sync::mpsc::sync_channel(1);
    assert!(read_tx.send(Read::KnownPaths {
        paths: tracks.clone(),
        reply: known_tx,
    }));
    let known = known_rx.recv().expect("known paths answered");
    assert_eq!(known.len(), tracks.len());

    let (get_tx, get_rx) = std::sync::mpsc::sync_channel(1);
    assert!(read_tx.send(Read::GetPath {
        path: tracks[0].clone(),
        reply: get_tx,
        wake: None,
    }));
    let found = get_rx.recv().expect("get answered");
    assert_eq!(found, Some(sample_decision(0.5)));
    assert!(!dir.join("decisions.db").exists());
    assert!(cache_dir.join("gen-0000000000000001").exists());
    drop(read_tx);
    drop(write_tx);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cleanup_legacy_plain_caches_removes_decisions_and_peaks_files() {
    let dir = temp_dir("cleanup");
    let legacy = [
        "decisions.db",
        "decisions.db-wal",
        "decisions.db-shm",
        "peaks.db",
        "peaks.db-wal",
        "peaks.db-shm",
    ];
    for name in legacy {
        std::fs::write(dir.join(name), b"legacy").expect("legacy file written");
    }
    super::super::cleanup_legacy_plain_caches(&dir);
    for name in legacy {
        assert!(!dir.join(name).exists(), "{name} should be removed");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
