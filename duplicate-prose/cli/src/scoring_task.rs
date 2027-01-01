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
/// Import the place index.
/// What:
///     `PlaceIndex` holds place positions,
///     hashes and token estimates;
///     its sibling `PlacePosition` holds one place's facts.
/// Why:
///     The worker reads hashes and positions while building an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::PlaceIndex;
/// Import one rerank request task.
/// What:
///     `RerankTask` names the model,
///     instruction,
///     query place and document places;
///     its sibling `LitePlan` groups missing directions.
/// Why:
///     Workers pop these tasks from the shared queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RerankTask } from './scoring_requests.ts';
/// ```
use crate::scoring_requests::{
    RerankQuery,
    RerankTask,
};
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
/// Import the shared statement index for statement query tasks.
/// What:
///     `StatementIndex` holds each distinct statement text once and its text hash;
///     its sibling `PlaceIndex` holds whole place texts.
/// Why:
///     Step 5 sends a statement as the query,
///     and the worker reads that statement's text and hash from the shared index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StatementIndex } from './statementIndex.ts';
/// ```
use crate::statement_index::StatementIndex;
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
/// function workerLoop(client, key, sender, queue, stop, index): void
/// ```
#[allow(clippy::too_many_arguments)]
pub(crate) fn worker_loop(
    client: RerankClient,
    key: String,
    sender: &Sender<StoreMessage>,
    queue: &Mutex<VecDeque<RerankTask>>,
    stop: &AtomicBool,
    index: &PlaceIndex,
    statements: Option<&StatementIndex>,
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
        if let Err(message) = process_task(&client, &key, sender, queue, index, statements, task) {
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
/// function processTask(client, key, sender, queue, index, task): void
/// ```
#[allow(clippy::too_many_arguments)]
fn process_task(
    client: &RerankClient,
    key: &str,
    sender: &Sender<StoreMessage>,
    queue: &Mutex<VecDeque<RerankTask>>,
    index: &PlaceIndex,
    statements: Option<&StatementIndex>,
    task: RerankTask,
) -> Result<(), String> {
    // The query text and hash come from the place index or the shared statement index.
    let (query_text, query_hash): (&str, [u8; 32]) = match task.query {
        RerankQuery::Place(place) => {
            let position = &index.positions[place];
            (position.text.as_str(), position.text_sha256)
        }
        RerankQuery::Statement(statement_id) => {
            let Some(table) = statements else {
                return Err(
                    "a statement rerank task was planned without the statement index; report this defect, then run duplicate-prose score again"
                        .to_string(),
                );
            };
            let entry = &table.statements[statement_id];
            (entry.text.as_str(), entry.text_sha256)
        }
    };
    // `Vec::with_capacity` reserves one borrowed text for each place the query is compared with.
    let mut document_texts: Vec<&str> = Vec::with_capacity(task.document_places.len());
    for place in &task.document_places {
        document_texts.push(index.positions[*place].text.as_str());
    }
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
        task.shorten,
        key,
    ) {
        Ok(parsed) => {
            let price = price_for(task.model, "score")?;
            let us_dollars: f64 = cost_us_dollars(parsed.tokens, price);
            // `Vec::with_capacity` holds one hash and score per document in request order.
            let mut document_scores: Vec<([u8; 32], f64)> =
                Vec::with_capacity(task.document_places.len());
            for (position, place_index) in task.document_places.iter().enumerate() {
                let Some(score) = parsed.scores.get(position) else {
                    return Err(
                        "Voyage returned fewer rerank scores than documents were asked; report this defect, then run duplicate-prose score again"
                            .to_string(),
                    );
                };
                document_scores.push((index.positions[*place_index].text_sha256, *score));
            }
            let record: RerankAnswerRecord = RerankAnswerRecord {
                model: task.model,
                instruction: task.instruction,
                requested_at,
                query_sha256: query_hash,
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
            if task.document_places.len() <= 1 {
                if task.shorten {
                    let position: Option<(usize, usize)> = match task.query {
                        RerankQuery::Place(place) => {
                            let place_position = &index.positions[place];
                            Some((place_position.path_id, place_position.start_line))
                        }
                        RerankQuery::Statement(_) => None,
                    };
                    let Some((path_id, start_line)) = position else {
                        return Err(
                            "Voyage API refused a statement as too large even when it may shorten it; report this defect, then run duplicate-prose score again"
                                .to_string(),
                        );
                    };
                    return Err(format!(
                        "{}: Voyage API refused the place at line {} as too large even when it may shorten it; split that place, then run duplicate-prose score again",
                        index.paths[path_id], start_line
                    ));
                }
                // The estimate of the tokens was too low for this query, so it is asked once more in the short form.
                // One long place must not end a run over all the others.
                let mut guard = queue.lock().expect("lock the score task queue");
                guard.push_front(RerankTask {
                    shorten: true,
                    ..task
                });
                return Ok(());
            }
            // `middle` splits the refused document list into two halves.
            let middle: usize = task.document_places.len() / 2;
            let second_half: Vec<usize> = task.document_places[middle..].to_vec();
            let first_half: Vec<usize> = task.document_places[..middle].to_vec();
            let mut guard = queue.lock().expect("lock the score task queue");
            guard.push_front(RerankTask {
                model: task.model,
                instruction: task.instruction,
                query: task.query,
                query_tokens: task.query_tokens,
                document_places: second_half,
                shorten: task.shorten,
            });
            guard.push_front(RerankTask {
                model: task.model,
                instruction: task.instruction,
                query: task.query,
                query_tokens: task.query_tokens,
                document_places: first_half,
                shorten: task.shorten,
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
