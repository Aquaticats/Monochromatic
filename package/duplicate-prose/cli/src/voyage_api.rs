//! What:
//!     The Voyage embedding contract duplicate-prose uses:
//!     the model,
//!     its vector width,
//!     its price table,
//!     the request limits,
//!     the HTTP request with retry and size-splitting signals,
//!     and the validation of an embedding answer.
//! Why:
//!     One module owns every number and address that comes from Voyage,
//!     so a changed model,
//!     price or response shape is fixed in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // voyageApi.ts
//! export const VOYAGE_MODEL = 'voyage-4-large';
//! export class VoyageClient { embed(texts: string[], key: string): ParsedEmbedding }
//! ```

/// Import the deserializer derive for the response body.
/// What:
///     `Deserialize` is the trait behind the derive that reads JSON object fields into a struct;
///     its sibling `Serialize` writes the other way.
/// Why:
///     Voyage's answer is JSON and must be checked field by field before any vector is stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text) as VoyageResponse.
/// ```
use serde::Deserialize;
/// Import the serializer derive for the request body.
/// What:
///     `Serialize` is the trait behind the derive that writes a Rust struct as JSON;
///     its sibling `Deserialize` reads JSON back into a struct.
/// Why:
///     The request body is one JSON object whose field names are the API's names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(request).
/// ```
use serde::Serialize;
/// Import the JSON macro used to parse an error body only for its message.
/// What:
///     `serde_json::from_str` reads a JSON text into a generic `Value` when the fields are not known;
///     its sibling `serde_json::from_str::<Typed>` reads into a fixed type.
/// Why:
///     Error bodies vary by provider and status,
/// so one generic value reads a field when one exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(body).
/// ```
use serde_json::Value;
/// Import the thread sleep that performs a retry wait.
/// What:
///     `thread::sleep(duration)` stops the current thread for that span.
/// Why:
///     A 429 or 5xx answer must wait before the same request is tried again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await new Promise((resolve) => setTimeout(resolve, milliseconds))
/// ```
use std::thread::sleep;
/// Import `Duration` for the retry waits.
/// What:
///     `Duration` is a length of time;
///     its sibling `Instant` is a point on the monotonic clock and `SystemTime` is the wall clock.
/// Why:
///     A retry wait and the request timeout are both spans of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: number of milliseconds.
/// ```
use std::time::Duration;
/// Import the ureq agent type that sends the request.
/// What:
///     `ureq::Agent` keeps connection settings and a connection pool;
///     its siblings are `ureq::Request` (one request) and `ureq::Response` (one answer).
/// Why:
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fetch(url, { method: 'POST', headers, body }).
/// ```
use ureq::Agent;
/// Import the TLS root setting that makes `ureq` use the platform certificate verifier.
/// What:
///     `RootCerts::PlatformVerifier` tells `rustls` to check certificates through the operating system's verifier,
///     which reads `SSL_CERT_FILE` on Linux;
///     the sibling `RootCerts::WebPki` uses a fixed bundled root list instead.
/// Why:
///     `secret run` sets `SSL_CERT_FILE` to its own certificate,
///     and that certificate is trusted only through the platform verifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tls: { rejectUnauthorized: true, ca: process.env.SSL_CERT_FILE }
/// ```
use ureq::tls::RootCerts;
/// Import the TLS config builder that receives the platform verifier choice.
/// What:
///     `TlsConfig::builder()` builds the certificate and provider settings of an agent;
///     the sibling `ureq::tls::TlsProvider` chooses native TLS or rustls.
/// Why:
///     The agent must explicitly ask for the platform verifier,
/// because `ureq` defaults to `WebPki`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // // Node's fetch uses the platform store by default.
/// ```
use ureq::tls::TlsConfig;

/// What:
///     The single embedding model this version asks for.
/// Why:
///     The model is stored with every vector and in every request row,
///     and the plan names this one model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_MODEL = 'voyage-4-large';
/// ```
pub const VOYAGE_MODEL: &str = "voyage-4-large";

/// What:
///     The number of numbers in one `voyage-4-large` embedding at its default width.
/// Why:
///     Every answer is checked against this width before it is quantized to bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_VECTOR_WIDTH = 1024;
/// ```
pub const VOYAGE_VECTOR_WIDTH: usize = 1024;

/// What:
///     The default Voyage embeddings address this tool posts to.
/// Why:
///     The command's default endpoint is fixed here,
///     and tests override it only through `DUPLICATE_PROSE_VOYAGE_ENDPOINT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_EMBEDDINGS_URL = 'https://api.voyageai.com/v1/embeddings';
/// ```
pub const VOYAGE_EMBEDDINGS_URL: &str = "https://api.voyageai.com/v1/embeddings";

/// What:
///     The environment variable that carries the Voyage key as a stand-in when started through `secret run`.
/// Why:
///     The key name and the start command are the owner's interface,
///     so the error that reports a missing key names this exact variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_API_KEY_ENV = 'DUPLICATE_PROSE_VOYAGE_API_KEY';
/// ```
pub const VOYAGE_API_KEY_ENV: &str = "DUPLICATE_PROSE_VOYAGE_API_KEY";

/// What:
///     The environment variable that overrides the embeddings address for tests and a stand-in server.
/// Why:
///     Tests must reach a server on 127.0.0.1 without changing the shipped default address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_ENDPOINT_ENV = 'DUPLICATE_PROSE_VOYAGE_ENDPOINT';
/// ```
pub const VOYAGE_ENDPOINT_ENV: &str = "DUPLICATE_PROSE_VOYAGE_ENDPOINT";

/// What:
///     The most texts one request may hold for `voyage-4-large`.
/// Why:
///     Voyage's embeddings guide lists a maximum list length of 1000 texts
///     (https://docs.voyageai.com/docs/embeddings,
///     read on 2026-12-26);
///     batching under it avoids a refusal before the request is sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_TEXTS_PER_REQUEST = 1000;
/// ```
pub const MAX_TEXTS_PER_REQUEST: usize = 1000;

/// What:
///     The most estimated tokens one request may hold for `voyage-4-large`.
/// Why:
///     The same guide lists at most 120000 tokens for `voyage-4-large`,
///     and a server refusal still splits a batch whose real count was higher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_TOKENS_PER_REQUEST = 120_000;
/// ```
pub const MAX_TOKENS_PER_REQUEST: usize = 120_000;

/// What:
///     The rough number of characters one Voyage token covers in this estimate.
/// Why:
///     Voyage publishes no local tokenizer for this tool,
///     so four characters per token is a simple estimate whose only job is planning and batching;
///     the actual token count comes from each answer's `usage.total_tokens`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ESTIMATED_CHARS_PER_TOKEN = 4;
/// ```
pub const ESTIMATED_CHARS_PER_TOKEN: usize = 4;

/// What:
///     How long the tool waits before its first retry after a 429 or 5xx answer.
/// Why:
///     Chosen by Claude for this build:
///     long enough to let a brief rate limit clear and to be measurable in the retry test,
///     short enough that one retry does not stall the command;
///     no Voyage measurement sets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_FIRST_RETRY_WAIT = 200; // milliseconds
/// ```
pub const VOYAGE_FIRST_RETRY_WAIT: Duration = Duration::from_millis(200);

/// What:
///     The most times one request is tried after 429 or 5xx answers,
///     counting the first try.
/// Why:
///     A bound stops a permanent outage from waiting forever;
///     chosen by Claude for this build with no provider measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_MAX_ATTEMPTS = 5;
/// ```
pub const VOYAGE_MAX_ATTEMPTS: usize = 5;

/// What:
///     How long one HTTP request may take before it counts as failed,
///     in seconds.
/// Why:
///     Chosen as a ceiling for one batch over an ordinary link;
///     no request time was measured for this build,
///     and the repository's no-wait-forever rule requires a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_REQUEST_TIMEOUT_SECONDS = 120;
/// ```
const VOYAGE_REQUEST_TIMEOUT_SECONDS: u64 = 120;

/// What:
///     The largest response body the tool will read,
///     in bytes.
/// Why:
///     A full request has at most 1000 embeddings of 1024 numbers,
///     roughly 20 MB of JSON at ten characters a number plus punctuation;
///     64 MiB is a ceiling above that estimate,
///     not a measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RESPONSE_BODY_BYTES = 64 * 1024 * 1024;
/// ```
const MAX_RESPONSE_BODY_BYTES: u64 = 64 * 1024 * 1024;

/// What:
///     The most characters of a provider error message kept beside a non-auth refusal.
/// Why:
///     An error body is not a place to dump unbounded text into a terminal;
///     this keeps one sentence or less,
///     not a measured limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ERROR_MESSAGE_CHARS = 500;
/// ```
const MAX_ERROR_MESSAGE_CHARS: usize = 500;

/// What:
///     The number of tokens in a million tokens,
///     used to turn a per-million price into one request's dollars.
/// Why:
///     The price table states dollars per million tokens,
///     and the conversion must not repeat the literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOKENS_IN_A_MILLION = 1_000_000;
/// ```
const TOKENS_IN_A_MILLION: f64 = 1_000_000.0;

/// What:
///     One model's price with the address and date it was read from.
/// Why:
///     One table entry keeps the model name,
///     the dollar price and the source of that price together,
///     and the date says when the source was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModelPrice = {
///   model: string;
///   usDollarsPerMillionTokens: number;
///   sourceUrl: string;
///   readOn: string;
/// };
/// ```
#[derive(Debug)]
pub struct ModelPrice {
    /// The Voyage model name this row prices.
    pub model: &'static str,
    /// The list price in US dollars for one million tokens.
    pub us_dollars_per_million_tokens: f64,
    /// The pricing page the price was read from.
    pub source_url: &'static str,
    /// The ISO date the pricing page was read.
    pub read_on: &'static str,
}

/// What:
///     Every model price this build knows.
/// Why:
///     One named table is the only place a price can be looked up,
///     so a model with no row is refused instead of costing zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MODEL_PRICES: ModelPrice[] = [{
///   model: 'voyage-4-large',
///   usDollarsPerMillionTokens: 0.12,
///   sourceUrl: 'https://docs.voyageai.com/docs/pricing',
///   readOn: '2026-12-26',
/// }];
/// ```
pub const MODEL_PRICES: &[ModelPrice] = &[ModelPrice {
    model: "voyage-4-large",
    us_dollars_per_million_tokens: 0.12,
    source_url: "https://docs.voyageai.com/docs/pricing",
    read_on: "2026-12-26",
}];

/// What:
///     Finds the price row for one model name.
/// Why:
///     Cost estimates and each stored request row need the model's price,
///     and a model missing from the table must stop the run instead of being treated as free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function priceFor(model: string): ModelPrice {
///   const found = MODEL_PRICES.find((row) => row.model === model);
///   if (!found) throw new Error(`no price is recorded for ${model}`);
///   return found;
/// }
/// ```
pub fn price_for(model: &str) -> Result<&'static ModelPrice, String> {
    // `iter().find` visits the table and stops at the first row whose model matches.
    if let Some(row) = MODEL_PRICES.iter().find(|row| return row.model == model) {
        // `Ok(row)` wraps the found borrowed row as the success case.
        return Ok(row);
    }
    // `format!` builds the refusal naming the model and what to do.
    return Err(format!(
        "{model}: no price is recorded for this model; add its price from https://docs.voyageai.com/docs/pricing to MODEL_PRICES, then run duplicate-prose embed again"
    ));
}

/// What:
///     Estimates the Voyage tokens of one passage text.
/// Why:
///     The estimate prints before the first paid request and sizes each batch under the token limit;
///     the answer's `usage.total_tokens` still supplies the real count for the cost row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function estimatedTokensForText(text: string): number {
///   return Math.max(1, Math.ceil([...text].length / ESTIMATED_CHARS_PER_TOKEN));
/// }
/// ```
pub(crate) fn estimated_tokens_for_text(text: &str) -> usize {
    // `chars().count()` counts Unicode characters rather than bytes, so a multi-byte letter counts once.
    let characters: usize = text.chars().count();
    // `div_ceil` rounds a positive division up without a hand-written formula.
    let tokens: usize = characters.div_ceil(ESTIMATED_CHARS_PER_TOKEN);
    // `max(1)` gives even a tiny text one estimated token.
    return tokens.max(1);
}

/// What:
///     Turns a token count into US dollars using one model price row.
/// Why:
///     Each request's cost row and both printed totals must use the same conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function costUsDollars(tokens: number, price: ModelPrice): number {
///   return (tokens * price.usDollarsPerMillionTokens) / TOKENS_IN_A_MILLION;
/// }
/// ```
pub(crate) fn cost_us_dollars(
    tokens: u64,
    price: &ModelPrice,
) -> f64 {
    // `as f64` widens the token count for fractional dollar arithmetic.
    return (tokens as f64) * price.us_dollars_per_million_tokens / TOKENS_IN_A_MILLION;
}

/// What:
///     One request body sent to Voyage's embeddings endpoint.
/// Why:
///     The JSON names `model`,
///     `input` and `truncation` exactly,
///     and deliberately has no `input_type` because this tool embeds passages themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EmbeddingRequest = { model: string; input: string[]; truncation: false };
/// ```
#[derive(Serialize)]
struct EmbeddingRequest<'a> {
    /// The model name every vector in the answer belongs to.
    model: &'static str,
    /// The passage texts in the order the answer's indexes refer to.
    input: &'a [&'a str],
    /// False asks Voyage to refuse an over-long text rather than silently cut it.
    truncation: bool,
}

/// What:
///     One embedding entry of Voyage's answer.
/// Why:
///     Its `index` says which request text the vector belongs to,
///     so a reordered answer cannot be paired with the wrong hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EmbeddingItem = { index: number; embedding: number[] };
/// ```
#[derive(Deserialize)]
struct EmbeddingItem {
    /// Zero-based position of this vector in the request's input list.
    index: usize,
    /// The float numbers of this vector,
    /// expected to have `VOYAGE_VECTOR_WIDTH` entries.
    embedding: Vec<f32>,
}

/// What:
///     The token usage section of Voyage's answer.
/// Why:
///     The answer is the only authority for the real token count that the cost row stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TokenUsage = { total_tokens: number };
/// ```
#[derive(Deserialize)]
struct TokenUsage {
    /// Total tokens Voyage counted across every input text of one request.
    total_tokens: u64,
}

/// What:
///     The fields of Voyage's embeddings answer this tool reads.
/// Why:
///     Only `data` and `usage.total_tokens` are needed to validate,
///     store and cost the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EmbeddingResponse = { data: EmbeddingItem[]; usage: TokenUsage };
/// ```
#[derive(Deserialize)]
struct EmbeddingResponse {
    /// One item per requested text.
    data: Vec<EmbeddingItem>,
    /// The token usage of this request.
    usage: TokenUsage,
}

/// What:
///     The validated answer of one embedding request.
/// Why:
///     The caller receives vectors in request order and the real token count,
///     or no value at all when the answer had a wrong count or width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedEmbedding = { vectors: number[][]; tokens: number };
/// ```
#[derive(Debug)]
pub(crate) struct ParsedEmbedding {
    /// Vectors in the same order as the texts sent,
    /// each of width `VOYAGE_VECTOR_WIDTH`.
    pub vectors: Vec<Vec<f32>>,
    /// Total tokens reported by Voyage for this request.
    pub tokens: u64,
}

/// What:
///     Reads and validates one Voyage embeddings answer body.
/// Why:
///     A wrong count or width must stop the run before any vector is stored,
///     and the error names both the expected and the received number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseEmbeddingResponse(body: string, expectedCount: number): ParsedEmbedding
/// ```
pub(crate) fn parse_embedding_response(
    body: &str,
    expected_count: usize,
) -> Result<ParsedEmbedding, String> {
    // `serde_json::from_str` reads the response JSON into the typed struct.
    let response: EmbeddingResponse = serde_json::from_str(body).map_err(|error| {
        return format!(
            "Voyage API returned an embedding answer that is not valid JSON: {error}; report this defect, then run duplicate-prose embed again"
        );
    })?;
    if response.data.len() != expected_count {
        return Err(format!(
            "Voyage API returned {} embeddings for {expected_count} texts; check the endpoint and report this defect, then run duplicate-prose embed again",
            response.data.len()
        ));
    }
    // `vec![None; expected_count]` makes one empty slot per requested text, filled by each item's index.
    let mut ordered: Vec<Option<Vec<f32>>> = vec![None; expected_count];
    for item in response.data {
        if item.index >= expected_count {
            return Err(format!(
                "Voyage API returned embedding index {} for {expected_count} texts; check the endpoint and report this defect, then run duplicate-prose embed again",
                item.index
            ));
        }
        if item.embedding.len() != VOYAGE_VECTOR_WIDTH {
            return Err(format!(
                "Voyage API returned {} numbers for embedding index {} where {VOYAGE_VECTOR_WIDTH} are expected; check the model and report this defect, then run duplicate-prose embed again",
                item.embedding.len(),
                item.index
            ));
        }
        if ordered[item.index].is_some() {
            return Err(format!(
                "Voyage API returned embedding index {} more than once; check the endpoint and report this defect, then run duplicate-prose embed again",
                item.index
            ));
        }
        // `Some(item.embedding)` stores the vector at its own index as the present case of `Option`.
        ordered[item.index] = Some(item.embedding);
    }
    // `Vec::with_capacity` reserves room for the validated vectors in request order.
    let mut vectors: Vec<Vec<f32>> = Vec::with_capacity(expected_count);
    for (position, slot) in ordered.into_iter().enumerate() {
        // `let Some(vector) = slot else` refuses a missing index instead of skipping it.
        let Some(vector) = slot else {
            return Err(format!(
                "Voyage API returned no embedding for index {position}; check the endpoint and report this defect, then run duplicate-prose embed again"
            ));
        };
        vectors.push(vector);
    }
    // `Ok(ParsedEmbedding { ... })` wraps the checked vectors and token count as the success result.
    return Ok(ParsedEmbedding {
        vectors,
        tokens: response.usage.total_tokens,
    });
}

/// What:
///     Extracts a short message from a provider error body when one can be read.
/// Why:
///     A non-auth refusal such as HTTP 400 should tell the reader what Voyage objected to,
///     while 401 and 403 never reach this function because their bodies may repeat the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerMessage(body: string): string {
///   try {
///     const value = JSON.parse(body);
///     const text = value.detail ?? value.message ?? value.error;
///     if (typeof text === 'string') return text.slice(0, MAX_ERROR_MESSAGE_CHARS);
///   } catch {}
///   return body.trim().slice(0, MAX_ERROR_MESSAGE_CHARS);
/// }
/// ```
fn provider_message(body: &str) -> String {
    // `serde_json::from_str` tries to read the body as JSON, ignoring a plain-text error body.
    if let Ok(value) = serde_json::from_str::<Value>(body)
        && let Some(object) = value.as_object()
    {
        for field in ["detail", "message", "error"] {
            if let Some(text) = object.get(field).and_then(Value::as_str) {
                return text
                    .chars()
                    .take(MAX_ERROR_MESSAGE_CHARS)
                    .collect::<String>();
            }
        }
        if let Some(nested) = object.get("error").and_then(Value::as_object)
            && let Some(text) = nested.get("message").and_then(Value::as_str)
        {
            return text
                .chars()
                .take(MAX_ERROR_MESSAGE_CHARS)
                .collect::<String>();
        }
    }
    // `split_whitespace().collect::<Vec<&str>>().join(" ")` turns newlines into single spaces.
    let flattened: String = body.split_whitespace().collect::<Vec<&str>>().join(" ");
    return flattened.chars().take(MAX_ERROR_MESSAGE_CHARS).collect();
}

/// What:
///     Says whether an HTTP refusal means the batch was too large.
/// Why:
///     Only a too-large refusal is retried as two smaller halves;
///     every other refusal stops with its status and the action to take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTooLargeRefusal(status: number, body: string): boolean {
///   if (status === 413) return true;
///   if (status !== 400) return false;
///   const lower = body.toLowerCase();
///   const namesSize = ['too large', 'too many', 'exceed', 'maximum', 'limit', 'context length'].some((w) => lower.includes(w));
///   const namesBatch = ['batch', 'token', 'text', 'input', 'size', 'context'].some((w) => lower.includes(w));
///   return namesSize && namesBatch;
/// }
/// ```
pub(crate) fn is_too_large_refusal(
    status: u16,
    body: &str,
) -> bool {
    // Status 413 is the HTTP "Content Too Large" answer.
    if status == 413 {
        return true;
    }
    // Only HTTP 400 carries Voyage's batch-size and token-limit explanations.
    if status != 400 {
        return false;
    }
    // `to_lowercase` makes the word checks independent of the provider's capitalization.
    let lower: String = body.to_lowercase();
    let names_size: bool = [
        "too large",
        "too many",
        "exceed",
        "maximum",
        "limit",
        "context length",
    ]
    .iter()
    .any(|word| return lower.contains(word));
    let names_batch: bool = ["batch", "token", "text", "input", "size", "context"]
        .iter()
        .any(|word| return lower.contains(word));
    return names_size && names_batch;
}

/// What:
///     The wait before retry number `retries_done` after a 429 or 5xx answer.
/// Why:
///     The waits double on each retry so a busy provider gets more room,
///     and one named function keeps the growth rule in one place for the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retryWaitAfter(retriesDone: number): Duration {
///   return VOYAGE_FIRST_RETRY_WAIT * (2 ** retriesDone);
/// }
/// ```
pub(crate) fn retry_wait_after(retries_done: usize) -> Duration {
    // `1u32 << retries_done` doubles on each retry; the attempt bound keeps the shift small.
    let factor: u32 = 1u32 << u32::try_from(retries_done).unwrap_or(u32::MAX);
    return VOYAGE_FIRST_RETRY_WAIT * factor;
}

/// What:
///     One attempt's outcome from the HTTP layer.
/// Why:
///     The retry loop needs to tell a successful answer,
///     a too-large refusal,
///     a retryable status and a final stop apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PostOutcome = { kind: 'answer'; body: string } | { kind: 'too-large' } | { kind: 'retryable'; status: number } | { kind: 'stop'; message: string };
/// ```
enum PostOutcome {
    /// A 2xx answer whose body still needs JSON validation.
    Answer(String),
    /// A refusal that says the batch was too large,
    /// to be split in halves.
    TooLarge,
    /// A 429 or 5xx status that may be tried again after a wait.
    Retryable(u16),
    /// A refusal or transport failure that stops the run.
    Stop(String),
}

/// What:
///     One call to the embedding API with retry for 429 and 5xx answers.
/// Why:
///     The embedding command gives the client one batch and gets back validated vectors,
///     a signal to split the batch in halves,
///     or a final message naming the status and fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class VoyageClient {
///   endpoint: string;
///   agent: Agent;
///   embed(texts: string[], key: string): ParsedEmbedding // throws TooLarge or Stop
/// }
/// ```
pub(crate) struct VoyageClient {
    /// The URL every request is posted to.
    endpoint: String,
    /// The HTTP agent that holds TLS settings,
    /// proxy settings and the request timeout.
    agent: Agent,
}

/// What:
///     The two failures the caller distinguishes after one batch.
/// Why:
///     Too large means split the texts and send again;
///     stop means report the message and end the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VoyageFailure = { kind: 'too-large' } | { kind: 'stop'; message: string };
/// ```
pub(crate) enum VoyageFailure {
    /// The provider refused this batch as too large.
    TooLarge,
    /// The run stops with this message naming the status and action.
    Stop(String),
}

/// What:
///     Builds and uses the one HTTP client for Voyage embedding requests.
/// Why:
///     One agent keeps the TLS choice,
///     the platform certificate verifier and the proxy from the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class VoyageClient { /* methods below */ }
/// ```
impl VoyageClient {
    /// What:
    ///     Creates the client for one endpoint.
    /// Why:
    ///     The default endpoint is the real Voyage address and tests pass a loopback stand-in address;
    ///     both still use the platform verifier and the environment's `HTTPS_PROXY`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(endpoint: string): VoyageClient
    /// ```
    pub(crate) fn new(endpoint: String) -> VoyageClient {
        // `.root_certs(RootCerts::PlatformVerifier)` makes rustls trust the platform store and `SSL_CERT_FILE`.
        let tls_config = TlsConfig::builder()
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        // `Agent::config_builder()` starts from ureq's defaults, including `Proxy::try_from_env()` for `HTTPS_PROXY`.
        let agent: Agent = Agent::config_builder()
            .tls_config(tls_config)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(VOYAGE_REQUEST_TIMEOUT_SECONDS)))
            .build()
            .into();
        return VoyageClient {
            endpoint,
            agent,
        };
    }

    /// What:
    ///     Sends one batch of texts,
    ///     retrying 429 and 5xx answers with growing waits up to the attempt bound.
    /// Why:
    ///     A transient refusal or server error should not stop a paid run,
    ///     while a permanent refusal must end with the status and what to do.
    ///
    /// # Errors
    ///
    /// Returns `VoyageFailure::TooLarge` when the provider refuses the batch as too large.
    /// Returns `VoyageFailure::Stop` with a message for any other failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// embed(texts: string[], key: string): ParsedEmbedding // throws { kind: 'too-large' } or { kind: 'stop', message }
    /// ```
    pub(crate) fn embed(
        &self,
        texts: &[&str],
        key: &str,
    ) -> Result<ParsedEmbedding, VoyageFailure> {
        // `retries_done` counts how many retry waits have already happened.
        let mut retries_done: usize = 0;
        loop {
            // `post_once` sends one HTTP request and returns its classified outcome.
            let outcome: PostOutcome = self.post_once(texts, key);
            match outcome {
                PostOutcome::Answer(body) => {
                    // `parse_embedding_response` checks count, width and indexes before returning vectors.
                    return parse_embedding_response(body.as_str(), texts.len())
                        .map_err(VoyageFailure::Stop);
                }
                PostOutcome::TooLarge => {
                    return Err(VoyageFailure::TooLarge);
                }
                PostOutcome::Stop(message) => {
                    return Err(VoyageFailure::Stop(message));
                }
                PostOutcome::Retryable(status) => {
                    // The first attempt counts as one try, so `retries_done + 1` attempts have been made.
                    if retries_done + 1 >= VOYAGE_MAX_ATTEMPTS {
                        return Err(VoyageFailure::Stop(format!(
                            "Voyage API answered HTTP {status} after {VOYAGE_MAX_ATTEMPTS} attempts; wait for the rate limit or outage to clear, then run duplicate-prose embed again"
                        )));
                    }
                    // `retry_wait_after` gives the doubling wait for this retry.
                    let wait: Duration = retry_wait_after(retries_done);
                    sleep(wait);
                    retries_done += 1;
                }
            }
        }
    }

    /// What:
    ///     Sends one request body and classifies the response without waiting.
    /// Why:
    ///     Separating the single attempt from the retry loop keeps the status rules and body validation readable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// postOnce(texts: string[], key: string): PostOutcome
    /// ```
    fn post_once(
        &self,
        texts: &[&str],
        key: &str,
    ) -> PostOutcome {
        // The request struct keeps `input_type` absent and `truncation` false.
        let request: EmbeddingRequest<'_> = EmbeddingRequest {
            model: VOYAGE_MODEL,
            input: texts,
            truncation: false,
        };
        // `serde_json::to_string` builds the JSON body once for this attempt.
        let body: String = match serde_json::to_string(&request) {
            Ok(encoded) => encoded,
            Err(error) => {
                return PostOutcome::Stop(format!(
                    "cannot encode the Voyage embedding request: {error}; report this defect, then run duplicate-prose embed again"
                ));
            }
        };
        // `.header("authorization", ...)` sends the key unchanged as `Bearer <value>`.
        let response_result = self
            .agent
            .post(self.endpoint.as_str())
            .header("authorization", format!("Bearer {key}"))
            .header("content-type", "application/json")
            .send(body.as_str());
        let mut response = match response_result {
            Ok(answer) => answer,
            Err(error) => {
                return PostOutcome::Stop(format!(
                    "{}: cannot send the Voyage embedding request: {error}; check the network connection and HTTPS_PROXY, then run duplicate-prose embed again",
                    self.endpoint
                ));
            }
        };
        let status: u16 = response.status().as_u16();
        if (200..300).contains(&status) {
            // Read the successful body with a size ceiling before parsing it.
            let text: String = match response
                .body_mut()
                .with_config()
                .limit(MAX_RESPONSE_BODY_BYTES)
                .read_to_string()
            {
                Ok(text) => text,
                Err(error) => {
                    return PostOutcome::Stop(format!(
                        "{}: cannot read the Voyage embedding answer: {error}; check the network connection and run duplicate-prose embed again",
                        self.endpoint
                    ));
                }
            };
            return PostOutcome::Answer(text);
        }
        if status == 401 {
            // The body is deliberately left out because Voyage's refusal may repeat the key.
            return PostOutcome::Stop(format!(
                "Voyage API answered HTTP 401; either {VOYAGE_API_KEY_ENV} is not a valid Voyage key, or the stand-in stopped working because the terminal this tool was started from was closed; start the tool again from an open terminal with `duplicate-prose embed` or `secret run -- duplicate-prose embed`, then run it again. Everything already stored stays, so nothing is paid for twice"
            ));
        }
        if status == 403 {
            // The body is deliberately left out because Voyage's refusal may repeat the key.
            return PostOutcome::Stop(format!(
                "Voyage API answered HTTP 403; check that {VOYAGE_API_KEY_ENV} may call Voyage from this address, then run duplicate-prose embed again"
            ));
        }
        if status == 429 || (500..=599).contains(&status) {
            return PostOutcome::Retryable(status);
        }
        // For every other refusal, read a bounded body to detect and explain the refusal.
        let error_body: String = match response
            .body_mut()
            .with_config()
            .limit(MAX_RESPONSE_BODY_BYTES)
            .read_to_string()
        {
            Ok(text) => text,
            Err(error) => {
                return PostOutcome::Stop(format!(
                    "Voyage API answered HTTP {status} and its answer could not be read: {error}; check the request and run duplicate-prose embed again"
                ));
            }
        };
        if is_too_large_refusal(status, error_body.as_str()) {
            return PostOutcome::TooLarge;
        }
        let message: String = provider_message(error_body.as_str());
        if message.is_empty() {
            return PostOutcome::Stop(format!(
                "Voyage API answered HTTP {status}; check the request and run duplicate-prose embed again"
            ));
        }
        return PostOutcome::Stop(format!(
            "Voyage API answered HTTP {status}: {message}; check the request and run duplicate-prose embed again"
        ));
    }
}

/// What:
///     The unit controls of response validation,
///     price lookup and retry waits.
/// Why:
///     They check the pure rules without a server or a database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // voyage_api.test.ts
/// ```
#[cfg(test)]
#[path = "voyage_api_tests.rs"]
mod tests;
