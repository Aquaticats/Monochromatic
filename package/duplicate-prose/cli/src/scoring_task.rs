//! What:
//!     The worker loop and one rerank task's processing.
//! Why:
//!     The runner starts workers in another file while this file owns request loading,
//!     splitting and answer handoff.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::sync::mpsc::Sender;
use std::time::Instant;

use crate::rerank_api::RerankClient;
use crate::rerank_store::RerankAnswerRecord;
use crate::scoring_index::PassageIndex;
use crate::scoring_requests::RerankTask;
use crate::scoring_texts::load_passage_texts;
use crate::scoring_writer::{
    StoreMessage,
    StoreMessageKind,
};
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
