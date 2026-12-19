// What:     Unit tests for `peakcache_service.rs`, pulled in by
//           `#[cfg(test)] #[path = "peakcache_service_tests.rs"] mod tests;` at the bottom of that file.
//           `use super::*` reaches the actor's private items because this module is its child.
// Why:      The write drain decides how many rows share one commit; it is tested here without a database.

use super::*;
use truepeak_core::DecisionKind;

fn put(fingerprint: u64) -> Write {
    let decision = Decision {
        gain: 0.5,
        kind: DecisionKind::FullScanExact,
        measured_peak: 1.2,
        duration_secs: 200.0,
    };
    return Write::Put(Upsert {
        fingerprint,
        decision,
    });
}

fn keys(batch: &[Upsert]) -> Vec<u64> {
    return batch
        .iter()
        .map(|upsert| return upsert.fingerprint)
        .collect();
}

// A lone write with nothing queued behind it is a batch of one: the drain never waits for more.
#[test]
fn a_lone_write_is_a_batch_of_one() {
    let mut queue = VecDeque::new();
    let batch = drain_writes(put(7), &mut queue);
    assert_eq!(keys(&batch), vec![7]);
}

// Writes already queued join the batch in arrival order, after the one just received.
#[test]
fn queued_writes_join_the_batch_in_order() {
    let mut queue = VecDeque::new();
    for key in 2..=5 {
        queue.push_back(put(key));
    }
    let batch = drain_writes(put(1), &mut queue);
    assert_eq!(keys(&batch), vec![1, 2, 3, 4, 5]);
    assert!(queue.is_empty(), "the drain should leave the queue empty");
}

// A backlog larger than the limit is split: the first batch stops at the limit and the rest stays queued.
#[test]
fn a_backlog_is_cut_at_the_batch_limit() {
    let mut queue = VecDeque::new();
    let backlog = u64::try_from(WRITE_BATCH_LIMIT).expect("limit fits u64") + 10;
    for key in 1..=backlog {
        queue.push_back(put(key));
    }
    let first = queue
        .pop_front()
        .expect("positive control: the backlog is queued");
    let batch = drain_writes(first, &mut queue);
    assert_eq!(batch.len(), WRITE_BATCH_LIMIT);
    assert_eq!(
        batch.first().map(|upsert| return upsert.fingerprint),
        Some(1)
    );
    let next = queue
        .pop_front()
        .expect("the rows past the limit should stay queued");
    let rest = drain_writes(next, &mut queue);
    assert_eq!(rest.len(), 10);
    assert_eq!(
        rest.last().map(|upsert| return upsert.fingerprint),
        Some(backlog)
    );
}

// A real actor over a real database file: more writes than one batch holds all become visible,
// and the exact-decision snapshot a read returns matches what was sent.
#[test]
fn the_actor_stores_a_backlog_larger_than_one_batch() {
    let rows = u64::try_from(WRITE_BATCH_LIMIT).expect("limit fits u64") * 2 + 37;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock is after the epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!("mp_peakcache_batch_{nanos}"));
    std::fs::create_dir_all(&dir).expect("scratch dir should be created");
    let (read_tx, write_tx) = spawn(Some(dir.join("decisions.db")));
    for fingerprint in 1..=rows {
        assert!(
            write_tx.send(put(fingerprint)),
            "the actor should accept a write"
        );
    }
    let mut seen = HashSet::new();
    for _ in 0..20_000 {
        let (reply, answer) = std::sync::mpsc::sync_channel(1);
        assert!(
            read_tx.send(Read::Known {
                reply
            }),
            "the actor should accept a read"
        );
        seen = answer
            .recv()
            .expect("the actor should answer a snapshot read");
        if u64::try_from(seen.len()).expect("length fits u64") == rows {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let expected: HashSet<u64> = (1..=rows).collect();
    assert_eq!(seen, expected);
    drop(read_tx);
    drop(write_tx);
    let _ = std::fs::remove_dir_all(&dir);
}
