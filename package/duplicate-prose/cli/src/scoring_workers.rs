//! What:
//!     Runs rerank requests on several worker threads at once
//!     and gathers their answers into one writer thread that commits batches of at most one second.
//! Why:
//!     Twelve requests at once finished 5024 requests in 38 seconds in the plan's measurements,
//!     while a busy disk makes one SQLite commit wait;
//!     one writer thread commits several answers per transaction so a power loss costs at most a second.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringWorkers.ts
//! export class RerankRunner { sendFreeScores(scores); runPhase(tasks); finish(): RunTotals }
//! ```

/// Import the deques that hold tasks waiting for a worker.
/// What:
///     `VecDeque` is a growable list that pushes and pops at both ends;
///     its sibling `Vec` only does that cheaply at one end.
/// Why:
///     A too-large rerank request pushes its two halves back to the front of the waiting tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: const queue: Task[] = []; queue.unshift(...).
/// ```
use std::collections::VecDeque;
/// Import the channel,
/// mutex,
/// condition and atomic types shared between threads.
/// What:
///     `mpsc` passes completed answers to the writer thread,
///     `Mutex` guards the task queue and first error,
///     and `AtomicBool` tells workers to stop.
///     Their siblings are single-threaded `Rc` and `RefCell`,
/// which cannot cross threads.
/// Why:
///     The workers and the writer thread share one queue,
///     one answer channel and one stop flag safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: SharedArrayBuffer plus worker message ports.
/// ```
use std::sync::{
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc::{
        self,
        Receiver,
        Sender,
    },
};
/// Import the thread spawn and join handle.
/// What:
///     `thread::spawn` starts the writer thread and `thread::scope` runs workers that borrow the index;
///     `JoinHandle::join` waits for a thread and collects its result.
/// Why:
///     Workers borrow the place index and root without cloning the vectors,
///     and the writer owns the database connection for its whole life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread::{
    self,
    JoinHandle,
};
/// Import the monotonic clock point.
/// What:
///     `Instant::now()` is a reading of the monotonic clock;
///     its sibling `Duration` is a span between readings.
/// Why:
///     The writer measures one second from when an answer completed,
/// bounding what a power loss can lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;

/// Import the rerank client and its failure type.
/// What:
///     `RerankClient` sends one query and its documents with retries;
///     `VoyageFailure` separates a too-large refusal from a stop.
/// Why:
///     Every worker sends requests to the same shared Voyage contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RerankClient } from './rerank_api.ts';
/// import { VoyageFailure } from './voyage_api.ts';
/// ```
use crate::rerank_api::RerankClient;
/// Import the stored answer and score row types and the SQLite store.
/// What:
///     `RerankAnswerRecord` carries one paid request's scores and cost,
///     `StoredScore` carries one directional score,
///     and `VectorStore` writes a batch in one transaction.
/// Why:
///     The writer thread owns the store and commits answers together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vector_store.ts';
/// import type { RerankAnswerRecord, StoredScore } from './rerank_store.ts';
/// ```
use crate::rerank_store::StoredScore;
/// What:
///     `PlaceIndex` holds every listed place with its text,
///     hash and token estimate.
/// Why:
///     Workers borrow the texts of their request from it and take the hashes as keys of the scores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::PlaceIndex;
/// Import the request task and the named commit batch wait.
/// What:
///     `RerankTask` names the model,
///     instruction and place indexes of one request,
///     and `SCORE_COMMIT_BATCH_WAIT` is one second.
/// Why:
///     Workers execute tasks and the writer flushes at most one wait after the first answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RerankTask } from './scoring_requests.ts';
/// import { SCORE_COMMIT_BATCH_WAIT } from './scoring_settings.ts';
/// ```
use crate::scoring_requests::RerankTask;
/// Import the worker loop that processes queued tasks.
/// What:
///     `worker_loop` pulls tasks,
///     loads texts and sends answers to the writer.
/// Why:
///     The runner starts one worker thread that calls this loop.
use crate::scoring_task::worker_loop;
/// Import the writer thread messages and totals.
/// What:
///     `RunTotals` holds spent tokens and dollars,
///     `StoreMessage` wraps a message with its completion time,
///     `StoreMessageKind` names answer,
///     free scores and barrier messages,
///     and `writer_loop` is the writer body;
///     their sibling `RerankTask` is a request task.
/// Why:
///     The runner sends answers to the writer and finishes with its totals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunTotals, StoreMessage, StoreMessageKind, writerLoop } from './scoring_writer.ts';
/// ```
use crate::scoring_writer::{
    RunTotals,
    StoreMessage,
    StoreMessageKind,
    writer_loop,
};
/// Import the shared statement index for statement query tasks.
/// What:
///     `StatementIndex` holds each distinct statement text once;
///     its sibling `PlaceIndex` holds whole place texts.
/// Why:
///     Workers borrow the statement index while sending step 5 requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StatementIndex } from './statementIndex.ts';
/// ```
use crate::statement_index::StatementIndex;
/// Import the open SQLite store.
/// What:
///     `VectorStore` owns the database connection and batch write;
///     its sibling `ScoreLookup` reads stored scores.
/// Why:
///     The writer thread owns the store passed to the runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vector_store.ts';
/// ```
use crate::vector_store::VectorStore;
/// What:
///     The worker and writer threads of one score run.
/// Why:
///     Phases run one after another while the writer stays alive to batch answers across the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RerankRunner { sender; writer; endpoint; key; requestsAtOnce }
/// ```
pub(crate) struct RerankRunner {
    /// Sends answers and free scores to the writer thread.
    sender: Sender<StoreMessage>,
    /// The writer thread handle,
    /// joined once at the end of the run.
    writer: Option<JoinHandle<Result<RunTotals, String>>>,
    /// The rerank endpoint workers post to.
    endpoint: String,
    /// The Voyage API key workers send unchanged.
    key: String,
    /// How many workers may send a request at once.
    requests_at_once: usize,
}

/// What:
///     Builds and drives the worker and writer threads.
/// Why:
///     One runner keeps the writer alive across both model phases and reports spent totals once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RerankRunner { /* methods below */ }
/// ```
impl RerankRunner {
    /// What:
    ///     Starts the writer thread that owns the open database store.
    /// Why:
    ///     The writer commits batches on its own thread while workers wait on the network.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(store: VectorStore, endpoint: string, key: string, requestsAtOnce: number): RerankRunner
    /// ```
    pub(crate) fn new(
        store: VectorStore,
        endpoint: String,
        key: String,
        requests_at_once: usize,
    ) -> Result<RerankRunner, String> {
        if requests_at_once == 0 {
            return Err(
                "--requests-at-once must be at least 1; pass a positive number, then run duplicate-prose score again"
                    .to_string(),
            );
        }
        // `mpsc::channel` makes the unbounded answer channel shared by workers and the writer.
        let (sender, receiver): (Sender<StoreMessage>, Receiver<StoreMessage>) = mpsc::channel();
        let writer: JoinHandle<Result<RunTotals, String>> = thread::Builder::new()
            .name("duplicate-prose-score-writer".to_string())
            .spawn(move || return writer_loop(store, receiver))
            .map_err(|error| {
                return format!(
                    "cannot start the database writer thread: {error}; report this defect, then run duplicate-prose score again"
                );
            })?;
        return Ok(RerankRunner {
            sender,
            writer: Some(writer),
            endpoint,
            key,
            requests_at_once,
        });
    }

    /// What:
    ///     Queues free scores that cost no request,
    ///     such as equal-text score 1 rows.
    /// Why:
    ///     Equal-text pairs leave a score in the file without asking Voyage.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sendFreeScores(scores: StoredScore[]): void
    /// ```
    pub(crate) fn send_free_scores(
        &self,
        scores: Vec<StoredScore>,
    ) -> Result<(), String> {
        // `Instant::now()` stamps the message so the writer's batch deadline starts now.
        return self
            .sender
            .send(StoreMessage {
                kind: StoreMessageKind::FreeScores {
                    scores,
                },
                completed_at: Instant::now(),
            })
            .map_err(|_| {
                return "cannot store the equal-text scores: the database writer stopped; check the database and run duplicate-prose score again".to_string();
            });
    }

    /// What:
    ///     Runs one phase's tasks with at most `requests_at_once` workers
    ///     and waits until every worker stops.
    /// Why:
    ///     A failed request stops new tasks while in-flight paid answers are still sent to the writer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runPhase(tasks: RerankTask[], index: PlaceIndex, statements?: StatementIndex): void
    /// ```
    pub(crate) fn run_phase(
        &self,
        tasks: Vec<RerankTask>,
        index: &PlaceIndex,
        statements: Option<&StatementIndex>,
    ) -> Result<(), String> {
        if tasks.is_empty() {
            return Ok(());
        }
        let task_count: usize = tasks.len();
        // `VecDeque::from` makes the shared waiting queue in deterministic order.
        let queue: Mutex<VecDeque<RerankTask>> = Mutex::new(VecDeque::from(tasks));
        // `AtomicBool::new(false)` lets any worker ask the others to stop after an error.
        let stop: AtomicBool = AtomicBool::new(false);
        // `Mutex::new(None)` holds the first worker error for reporting after joins.
        let first_error: Mutex<Option<String>> = Mutex::new(None);
        let worker_count: usize = usize::min(self.requests_at_once, task_count);
        // `thread::scope` lets workers borrow the index without cloning it.
        thread::scope(|scope| {
            // `Vec::new()` collects one join handle per worker.
            let mut handles = Vec::new();
            for _ in 0..worker_count {
                let queue_ref = &queue;
                let stop_ref = &stop;
                let sender_ref = &self.sender;
                let endpoint = self.endpoint.clone();
                let key = self.key.clone();
                handles.push(scope.spawn(move || -> Result<(), String> {
                    let client: RerankClient = RerankClient::new(endpoint, "score");
                    return worker_loop(
                        client, key, sender_ref, queue_ref, stop_ref, index, statements,
                    );
                }));
            }
            for handle in handles {
                match handle.join() {
                    Ok(Ok(())) => {}
                    Ok(Err(message)) => {
                        let mut slot = first_error_ref_lock(&first_error, &stop);
                        if slot.is_none() {
                            *slot = Some(message);
                        }
                    }
                    Err(_) => {
                        let mut slot = first_error_ref_lock(&first_error, &stop);
                        if slot.is_none() {
                            *slot = Some(
                                "a score worker thread panicked; report this defect, then run duplicate-prose score again"
                                    .to_string(),
                            );
                        }
                    }
                }
            }
        });
        // `into_inner` takes the first error out after every worker has stopped.
        let error = first_error
            .into_inner()
            .map_err(|_| return "the score error lock was poisoned; report this defect, then run duplicate-prose score again".to_string())?;
        if let Some(message) = error {
            return Err(message);
        }
        return Ok(());
    }

    /// What:
    ///     Waits until every answer sent before this call has been committed.
    /// Why:
    ///     The second model phase reads the first model's stored averages from the database,
    ///     so those last answers must be in the file before planning it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void
    /// ```
    pub(crate) fn flush(&self) -> Result<(), String> {
        // `mpsc::channel` carries the writer's one acknowledgement back to the caller.
        let (acknowledge, acknowledgement): (Sender<()>, Receiver<()>) = mpsc::channel();
        self.sender
            .send(StoreMessage {
                kind: StoreMessageKind::Barrier {
                    acknowledge,
                },
                completed_at: Instant::now(),
            })
            .map_err(|_| {
                return "cannot flush stored rerank answers: the database writer stopped; check the database and run duplicate-prose score again".to_string();
            })?;
        return acknowledgement.recv().map_err(|_| {
            return "the database writer stopped before acknowledging the stored rerank answers; check the database and run duplicate-prose score again".to_string();
        });
    }

    /// What:
    ///     Closes the answer channel and waits for the writer to commit its last batch.
    /// Why:
    ///     Every paid answer already sent must be stored before the command ends or reports a failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): RunTotals
    /// ```
    pub(crate) fn finish(mut self) -> Result<RunTotals, String> {
        // Dropping the last sender closes the channel so the writer commits and leaves.
        drop(self.sender);
        let Some(handle) = self.writer.take() else {
            return Err(
                "the database writer thread was already stopped; report this defect, then run duplicate-prose score again"
                    .to_string(),
            );
        };
        return match handle.join() {
            Ok(result) => result,
            Err(_) => Err(
                "the database writer thread panicked; report this defect, then run duplicate-prose score again"
                    .to_string(),
            ),
        };
    }
}

/// What:
///     Locks the first-error slot and raises the stop flag.
/// Why:
///     Collecting a worker error and telling the other workers to stop are one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstErrorRefLock(slot: Mutex<string | undefined>, stop: AtomicBool): string | undefined
/// ```
fn first_error_ref_lock<'slot>(
    slot: &'slot Mutex<Option<String>>,
    stop: &AtomicBool,
) -> std::sync::MutexGuard<'slot, Option<String>> {
    stop.store(true, Ordering::SeqCst);
    return slot.lock().expect("lock the first score error");
}
