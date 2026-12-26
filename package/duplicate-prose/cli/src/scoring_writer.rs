//! What:
//!     The writer thread and messages that batch rerank answers into one transaction.
//! Why:
//!     The score command sends answers from several workers and commits at most one second's worth together.

/// Import the channel types shared between workers and the writer.
/// What:
///     `Receiver` reads messages;
///     `Sender` writes them;
///     `RecvTimeoutError` reports a deadline;
///     their sibling `SyncSender` is the bounded channel variant.
/// Why:
///     Workers send answers and barriers to the writer and wait for its acknowledgements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: MessageChannel from node:worker_threads.
/// ```
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    Sender,
};
/// Import the monotonic clock point.
/// What:
///     `Instant` is a reading of the monotonic clock;
///     its sibling `Duration` is a span between readings.
/// Why:
///     The batch deadline starts from each answer's completion time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;

/// Import the stored answer and score row types.
/// What:
///     `RerankAnswerRecord` carries one paid request's scores and cost,
///     and `StoredScore` carries one directional score;
///     their sibling `ScoreLookup` reads stored scores.
/// Why:
///     The writer inserts both kinds of rows in one transaction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RerankAnswerRecord, StoredScore } from './rerank_store.ts';
/// ```
use crate::rerank_store::{
    RerankAnswerRecord,
    StoredScore,
};
/// Import the named commit batch wait.
/// What:
///     `SCORE_COMMIT_BATCH_WAIT` is one second from the brief.
/// Why:
///     The writer commits at most one second's worth of answers at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCORE_COMMIT_BATCH_WAIT } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::SCORE_COMMIT_BATCH_WAIT;
/// Import the open SQLite store.
/// What:
///     `VectorStore` owns the connection and transaction methods;
///     its sibling `ScoreLookup` reads scores.
/// Why:
///     The writer thread owns the store for the whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vector_store.ts';
/// ```
use crate::vector_store::VectorStore;

/// What:
///     One message the writer thread receives.
/// Why:
///     A paid answer carries its scores and cost row,
///     while free equal-text scores carry no request row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoreMessageKind = { kind: 'answer'; record: RerankAnswerRecord } | { kind: 'free'; scores: StoredScore[] };
/// ```
pub(crate) enum StoreMessageKind {
    /// One paid rerank request's answer.
    Answer {
        /// The paid request's scores and cost row.
        record: RerankAnswerRecord,
    },
    /// Scores computed without a request,
    /// such as equal texts with score 1.
    FreeScores {
        /// The directional scores to store without a cost row.
        scores: Vec<StoredScore>,
    },
    /// A barrier that asks the writer to commit everything before it and acknowledge.
    Barrier {
        /// Channel sender that receives one acknowledgement after the commit.
        acknowledge: Sender<()>,
    },
}

/// What:
///     One message with the time its answer completed.
/// Why:
///     The writer bounds each batch from the first answer's completion time,
///     not from when it was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoreMessage = { kind: StoreMessageKind; completedAt: Instant };
/// ```
pub(crate) struct StoreMessage {
    /// What the writer should store for this message.
    pub(crate) kind: StoreMessageKind,
    /// The monotonic time the answer arrived.
    pub(crate) completed_at: Instant,
}

/// What:
///     The tokens and dollars spent by all stored answers of one run.
/// Why:
///     The score command prints the same spent totals as embed after the writer finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunTotals = { tokens: number; usDollars: number };
/// ```
pub(crate) struct RunTotals {
    /// Total tokens all paid rerank requests reported.
    pub tokens: u64,
    /// Total US dollars all paid rerank requests cost.
    pub us_dollars: f64,
}

/// What:
///     The writer loop that batches answers and commits them in one transaction.
/// Why:
///     Batching from the first answer's completion time bounds a power loss to the named one second
///     while cutting the SQLite disk waits on a busy machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writerLoop(store: VectorStore, receiver: Receiver<StoreMessage>): RunTotals
/// ```
pub(crate) fn writer_loop(
    mut store: VectorStore,
    receiver: Receiver<StoreMessage>,
) -> Result<RunTotals, String> {
    // `RunTotals { tokens: 0, us_dollars: 0.0 }` starts the spent totals at zero.
    let mut totals: RunTotals = RunTotals {
        tokens: 0,
        us_dollars: 0.0,
    };
    loop {
        let first: StoreMessage = match receiver.recv() {
            Ok(message) => message,
            Err(_) => break,
        };
        // `Vec::new()` collects this batch's paid answers.
        let mut answers: Vec<RerankAnswerRecord> = Vec::new();
        // `Vec::new()` collects this batch's free scores.
        let mut free_scores: Vec<StoredScore> = Vec::new();
        // `Vec::new()` collects barriers to acknowledge after this batch commits.
        let mut barriers: Vec<Sender<()>> = Vec::new();
        let deadline: Instant = first.completed_at + SCORE_COMMIT_BATCH_WAIT;
        let mut disconnected: bool = false;
        match first.kind {
            StoreMessageKind::Answer {
                record,
            } => answers.push(record),
            StoreMessageKind::FreeScores {
                scores,
            } => free_scores.extend(scores),
            StoreMessageKind::Barrier {
                acknowledge,
            } => barriers.push(acknowledge),
        }
        if barriers.is_empty() {
            loop {
                let now: Instant = Instant::now();
                if now >= deadline {
                    break;
                }
                match receiver.recv_timeout(deadline - now) {
                    Ok(message) => match message.kind {
                        StoreMessageKind::Answer {
                            record,
                        } => answers.push(record),
                        StoreMessageKind::FreeScores {
                            scores,
                        } => free_scores.extend(scores),
                        StoreMessageKind::Barrier {
                            acknowledge,
                        } => {
                            barriers.push(acknowledge);
                            break;
                        }
                    },
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        for answer in answers.iter() {
            totals.tokens = totals.tokens.saturating_add(answer.tokens);
            totals.us_dollars += answer.us_dollars;
        }
        store.record_rerank_batch(answers.as_slice(), free_scores.as_slice())?;
        for barrier in barriers {
            let _ = barrier.send(());
        }
        if disconnected {
            break;
        }
    }
    return Ok(totals);
}
