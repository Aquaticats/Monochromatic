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
/// Import the path type for reading passage texts on demand.
/// What:
///     `Path` borrows the checkout root;
///     its sibling `PathBuf` owns one.
/// Why:
///     Each worker reads only the texts its current request asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;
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
        RecvTimeoutError,
        Sender,
    },
};
/// Import the thread spawn and join handle.
/// What:
///     `thread::spawn` starts the writer thread and `thread::scope` runs workers that borrow the index;
///     `JoinHandle::join` waits for a thread and collects its result.
/// Why:
///     Workers borrow the passage index and root without cloning the vectors,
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

/// Import the loaded passage texts reader and the passage index.
/// What:
///     `load_passage_texts` reads the current text of each requested passage,
///     and `PassageIndex` holds positions,
///     hashes and token estimates.
/// Why:
///     Workers need the texts only for their current request and the hashes for the score keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadPassageTexts, type PassageIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    PassageIndex,
    load_passage_texts,
};
/// Import the request task and the named commit batch wait.
/// What:
///     `RerankTask` names the model,
///     instruction and passage indexes of one request,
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
use crate::scoring_settings::SCORE_COMMIT_BATCH_WAIT;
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
use crate::voyage_api::VoyageFailure;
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
use crate::rerank_store::{
    RerankAnswerRecord,
    StoredScore,
};
use crate::vector_store::VectorStore;
/// Import the price lookup and dollar conversion.
/// What:
///     `price_for` returns the model's price row and `cost_us_dollars` turns tokens into dollars.
/// Why:
///     Each stored rerank request row uses the same cost rule as embeddings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { costUsDollars, priceFor } from './voyage_api.ts';
/// ```
use crate::voyage_api::{
    cost_us_dollars,
    price_for,
};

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
enum StoreMessageKind {
    /// One paid rerank request's answer.
    Answer(RerankAnswerRecord),
    /// Scores computed without a request,
    /// such as equal texts with score 1.
    FreeScores(Vec<StoredScore>),
    /// A barrier that asks the writer to commit everything before it and acknowledge.
    Barrier(Sender<()>),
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
struct StoreMessage {
    /// What the writer should store for this message.
    kind: StoreMessageKind,
    /// The monotonic time the answer arrived.
    completed_at: Instant,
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
                kind: StoreMessageKind::FreeScores(scores),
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
    /// runPhase(tasks: RerankTask[], index: PassageIndex): void
    /// ```
    pub(crate) fn run_phase(
        &self,
        tasks: Vec<RerankTask>,
        index: &PassageIndex,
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
        let root: &Path = index.repository_root.as_path();
        // `thread::scope` lets workers borrow the index and root without cloning them.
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
                        client,
                        key,
                        sender_ref,
                        queue_ref,
                        stop_ref,
                        index,
                        root,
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
                kind: StoreMessageKind::Barrier(acknowledge),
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
    pub(crate) fn finish(
        mut self,
    ) -> Result<RunTotals, String> {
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

/// What:
///     Pulls and processes tasks until the queue is empty or an error stops the workers.
/// Why:
///     One loop serves every worker and keeps too-large splitting inside the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workerLoop(client, key, sender, queue, stop, index, root): void
/// ```
#[allow(clippy::too_many_arguments)]
fn worker_loop(
    client: RerankClient,
    key: String,
    sender: &Sender<StoreMessage>,
    queue: &Mutex<VecDeque<RerankTask>>,
    stop: &AtomicBool,
    index: &PassageIndex,
    root: &Path,
) -> Result<(), String> {
    loop {
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let next_task: Option<RerankTask> = {
            let mut guard = queue.lock().expect("lock the score task queue");
            guard.pop_front()
        };
        let Some(task) = next_task else {
            return Ok(());
        };
        if let Err(message) = process_task(&client, &key, sender, queue, index, root, task) {
            stop.store(true, Ordering::SeqCst);
            return Err(message);
        }
    }
}

/// What:
///     Sends one rerank task and queues its scores,
///     splitting the request in halves when Voyage refuses it as too large.
/// Why:
///     Each paid answer reaches the writer as soon as it arrives,
///     and a staff-sized refusal is retried as smaller requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processTask(client, key, sender, queue, index, root, task): void
/// ```
#[allow(clippy::too_many_arguments)]
fn process_task(
    client: &RerankClient,
    key: &str,
    sender: &Sender<StoreMessage>,
    queue: &Mutex<VecDeque<RerankTask>>,
    index: &PassageIndex,
    root: &Path,
    task: RerankTask,
) -> Result<(), String> {
    // `Vec::with_capacity` asks for the query text and every document text in one read.
    let mut requested: Vec<usize> = Vec::with_capacity(task.document_passages.len() + 1);
    requested.push(task.query_passage);
    for passage in &task.document_passages {
        requested.push(*passage);
    }
    let texts: Vec<String> = load_passage_texts(root, index, requested.as_slice())?;
    let query_text: &str = texts[0].as_str();
    // `map(String::as_str)` borrows each document text for this one request.
    let document_texts: Vec<&str> = texts[1..].iter().map(String::as_str).collect();
    let instruction: Option<&'static str> = if task.instruction.is_empty() {
        None
    } else {
        Some(task.instruction)
    };
    // `Timestamp::now().to_string()` stamps the request in ISO 8601 before it is sent.
    let requested_at: String = jiff::Timestamp::now().to_string();
    match client.rerank(
        query_text,
        document_texts.as_slice(),
        task.model,
        instruction,
        key,
    ) {
        Ok(parsed) => {
            let price = price_for(task.model, "score")?;
            let us_dollars: f64 = cost_us_dollars(parsed.tokens, price);
            // `Vec::with_capacity` holds one hash and score per document in request order.
            let mut document_scores: Vec<([u8; 32], f64)> =
                Vec::with_capacity(task.document_passages.len());
            for (position, passage_index) in task.document_passages.iter().enumerate() {
                let Some(score) = parsed.scores.get(position) else {
                    return Err(
                        "Voyage returned fewer rerank scores than documents were asked; report this defect, then run duplicate-prose score again"
                            .to_string(),
                    );
                };
                document_scores.push((index.positions[*passage_index].text_sha256, *score));
            }
            let record: RerankAnswerRecord = RerankAnswerRecord {
                model: task.model,
                instruction: task.instruction,
                requested_at,
                query_sha256: index.positions[task.query_passage].text_sha256,
                document_scores,
                tokens: parsed.tokens,
                us_dollars,
            };
            sender
                .send(StoreMessage {
                    kind: StoreMessageKind::Answer(record),
                    completed_at: Instant::now(),
                })
                .map_err(|_| {
                    return "cannot store a rerank answer: the database writer stopped; check the database and run duplicate-prose score again".to_string();
                })?;
            return Ok(());
        }
        Err(VoyageFailure::TooLarge) => {
            if task.document_passages.len() <= 1 {
                return Err(
                    "Voyage API refused reranking one document against one query as too large even alone; shorten the passages or raise the model's request limit, then run duplicate-prose score again"
                        .to_string(),
                );
            }
            // `middle` splits the refused document list into two halves.
            let middle: usize = task.document_passages.len() / 2;
            let second_half: Vec<usize> = task.document_passages[middle..].to_vec();
            let first_half: Vec<usize> = task.document_passages[..middle].to_vec();
            let mut guard = queue.lock().expect("lock the score task queue");
            guard.push_front(RerankTask {
                model: task.model,
                instruction: task.instruction,
                query_passage: task.query_passage,
                document_passages: second_half,
            });
            guard.push_front(RerankTask {
                model: task.model,
                instruction: task.instruction,
                query_passage: task.query_passage,
                document_passages: first_half,
            });
            return Ok(());
        }
        Err(VoyageFailure::Stop(message)) => {
            return Err(message);
        }
    }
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
fn writer_loop(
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
            StoreMessageKind::Answer(record) => answers.push(record),
            StoreMessageKind::FreeScores(scores) => free_scores.extend(scores),
            StoreMessageKind::Barrier(acknowledge) => barriers.push(acknowledge),
        }
        if barriers.is_empty() {
            loop {
                let now: Instant = Instant::now();
                if now >= deadline {
                    break;
                }
                match receiver.recv_timeout(deadline - now) {
                    Ok(message) => match message.kind {
                        StoreMessageKind::Answer(record) => answers.push(record),
                        StoreMessageKind::FreeScores(scores) => free_scores.extend(scores),
                        StoreMessageKind::Barrier(acknowledge) => {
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
