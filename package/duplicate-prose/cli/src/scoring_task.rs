//! What:
//!     The worker loop and one rerank task's processing.
//! Why:
//!     The runner starts workers in another file while this file owns request loading,
//!     splitting and answer handoff.

/// Import the deque that holds tasks waiting for a worker.
/// What:
///     `VecDeque` pushes and pops at both ends;
///     its sibling `Vec` only does that cheaply at one end.
/// Why:
///     A too-large rerank request pushes its two halves back to the front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: const queue: Task[] = []; queue.unshift(...).
/// ```
use std::collections::VecDeque;
/// Import the borrowed path type for the checkout root.
/// What:
///     `Path` borrows a file-system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     Each task reads its texts under the root without cloning the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;
/// Import the mutex guarding the shared task queue.
/// What:
///     `Mutex` gives one worker exclusive access at a time;
///     its sibling `RwLock` allows many readers.
/// Why:
///     Several workers pop tasks and push split halves into the same queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a lock around an array in SharedArrayBuffer.
/// ```
use std::sync::Mutex;
/// Import the atomic stop flag types.
/// What:
///     `AtomicBool` is a bool changed safely by any thread,
///     and `Ordering` chooses the memory ordering;
///     their sibling `AtomicUsize` counts values.
/// Why:
///     One worker error asks every other worker to stop taking tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Atomics on SharedArrayBuffer.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the channel sender to the writer.
/// What:
///     `Sender` sends messages to the writer thread;
///     its sibling `SyncSender` is bounded.
/// Why:
///     Each finished request sends its answer record to the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: MessagePort.postMessage.
/// ```
use std::sync::mpsc::Sender;
/// Import the monotonic clock point.
/// What:
///     `Instant::now()` stamps when an answer arrived;
///     its sibling `Duration` is a span.
/// Why:
///     The writer starts its one-second batch deadline from this stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;

/// Import the rerank client.
/// What:
///     `RerankClient` sends one query and its documents with shared retries;
///     its sibling `VoyageClient` is the shared transport.
/// Why:
///     The worker sends each task through this client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RerankClient } from './rerank_api.ts';
/// ```
use crate::rerank_api::RerankClient;
/// Import one paid request's answer record.
/// What:
///     `RerankAnswerRecord` carries the model,
///     instruction,
///     hashes,
///     scores,
///     tokens and cost;
///     its sibling `StoredScore` is one directional row.
/// Why:
///     The worker builds this record for the writer to commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RerankAnswerRecord } from './rerank_store.ts';
/// ```
use crate::rerank_store::RerankAnswerRecord;
/// Import the passage index.
/// What:
///     `PassageIndex` holds passage positions,
///     hashes and token estimates;
///     its sibling `PassagePosition` holds one passage's facts.
/// Why:
///     The worker reads hashes and positions while building an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PassageIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::PassageIndex;
/// Import one rerank request task.
/// What:
///     `RerankTask` names the model,
///     instruction,
///     query passage and document passages;
///     its sibling `LitePlan` groups missing directions.
/// Why:
///     Workers pop these tasks from the shared queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RerankTask } from './scoring_requests.ts';
/// ```
use crate::scoring_requests::RerankTask;
/// Import the on-demand passage text reader.
/// What:
///     `load_passage_texts` reads the current text of each requested passage.
/// Why:
///     A worker holds texts only for the request it is sending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadPassageTexts } from './scoring_texts.ts';
/// ```
use crate::scoring_texts::load_passage_texts;
/// Import the messages sent to the writer thread.
/// What:
///     `StoreMessage` wraps `StoreMessageKind` with its completion time;
///     its sibling `RunTotals` holds spent totals.
/// Why:
///     The worker sends one answer record per paid request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoreMessage, StoreMessageKind } from './scoring_writer.ts';
/// ```
use crate::scoring_writer::{
    StoreMessage,
    StoreMessageKind,
};
/// Import the Voyage failure type and cost helpers.
/// What:
///     `VoyageFailure` separates too-large from stop,
///     `cost_us_dollars` converts tokens to dollars,
///     and `price_for` finds the model's price;
///     their sibling `VoyageClient` sends requests.
/// Why:
///     The worker costs each answer from the returned token count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { costUsDollars, priceFor, VoyageFailure } from './voyage_api.ts';
/// ```
use crate::voyage_api::{
    VoyageFailure,
    cost_us_dollars,
    price_for,
};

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
pub(crate) fn worker_loop(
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
                    kind: StoreMessageKind::Answer {
                        record,
                    },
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
        Err(VoyageFailure::Stop {
            message,
        }) => {
            return Err(message);
        }
    }
}
