//! What:
//!     The Voyage embeddings endpoint contract:
//!     the `voyage-4-large` model name,
//!     request body,
//!     answer validation,
//!     and the call that sends one batch with shared retries.
//! Why:
//!     The embed command owns this one answer shape,
//!     while the shared HTTP code and price table live in `voyage_api`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // embeddingsApi.ts
//! export class EmbeddingsClient { embed(texts: string[], key: string): ParsedEmbedding }
//! ```

/// Import the JSON deserializer derive for the answer.
/// What:
///     `Deserialize` reads JSON object fields into a struct;
///     its sibling `Serialize` writes the other way.
/// Why:
///     Voyage's answer is JSON and must be checked field by field before any vector is stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text) as VoyageResponse.
/// ```
use serde::Deserialize;
/// Import the JSON serializer derive for the request body.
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

/// Import the shared Voyage constants and transport client.
/// What:
///     `VoyageClient` sends a request body with retries;
///     `VOYAGE_EMBEDDINGS_URL`,
/// `VOYAGE_MODEL` and `VOYAGE_VECTOR_WIDTH` name the endpoint and shape;
///     `TokenUsage` reads the token field.
/// Why:
///     The embedding step reuses the shared retry and cost code instead of copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TokenUsage, VoyageClient, VOYAGE_EMBEDDINGS_URL, VOYAGE_MODEL, VOYAGE_VECTOR_WIDTH } from './voyage_api.ts';
/// ```
use crate::voyage_api::{
    TokenUsage,
    VOYAGE_MODEL,
    VOYAGE_VECTOR_WIDTH,
    VoyageClient,
    VoyageFailure,
};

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
/// function parseEmbeddingResponse(body: string, expectedCount: number, command: string): ParsedEmbedding
/// ```
pub(crate) fn parse_embedding_response(
    body: &str,
    expected_count: usize,
    command: &'static str,
) -> Result<ParsedEmbedding, String> {
    // `serde_json::from_str` reads the response JSON into the typed struct.
    let response: EmbeddingResponse = serde_json::from_str(body).map_err(|error| {
        return format!(
            "Voyage API returned an embedding answer that is not valid JSON: {error}; report this defect, then run duplicate-prose {command} again"
        );
    })?;
    if response.data.len() != expected_count {
        return Err(format!(
            "Voyage API returned {} embeddings for {expected_count} texts; check the endpoint and report this defect, then run duplicate-prose {command} again",
            response.data.len()
        ));
    }
    // `vec![None; expected_count]` makes one empty slot per requested text, filled by each item's index.
    let mut ordered: Vec<Option<Vec<f32>>> = vec![None; expected_count];
    for item in response.data {
        if item.index >= expected_count {
            return Err(format!(
                "Voyage API returned embedding index {} for {expected_count} texts; check the endpoint and report this defect, then run duplicate-prose {command} again",
                item.index
            ));
        }
        if item.embedding.len() != VOYAGE_VECTOR_WIDTH {
            return Err(format!(
                "Voyage API returned {} numbers for embedding index {} where {VOYAGE_VECTOR_WIDTH} are expected; check the model and report this defect, then run duplicate-prose {command} again",
                item.embedding.len(),
                item.index
            ));
        }
        if ordered[item.index].is_some() {
            return Err(format!(
                "Voyage API returned embedding index {} more than once; check the endpoint and report this defect, then run duplicate-prose {command} again",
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
                "Voyage API returned no embedding for index {position}; check the endpoint and report this defect, then run duplicate-prose {command} again"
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
///     The Voyage embeddings client for the embed command.
/// Why:
///     The embed command keeps one client for its run and passes batches to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EmbeddingsClient { endpoint: string; command: string; send(body: string, key: string): ParsedEmbedding }
/// ```
pub(crate) struct EmbeddingsClient {
    /// The shared transport with retry and refusal classification.
    transport: VoyageClient,
}

/// What:
///     Builds and calls the embeddings endpoint.
/// Why:
///     Embedding request and answer shape stay with the embed command,
///     while the retries and messages stay shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EmbeddingsClient { /* methods below */ }
/// ```
impl EmbeddingsClient {
    /// What:
    ///     Creates the client for one endpoint and one command diagnostic name.
    /// Why:
    ///     Tests override the endpoint while production uses the public Voyage address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(endpoint: string, command: string): EmbeddingsClient
    /// ```
    pub(crate) fn new(
        endpoint: String,
        command: &'static str,
    ) -> EmbeddingsClient {
        return EmbeddingsClient {
            transport: VoyageClient::new(endpoint, command),
        };
    }

    /// What:
    ///     Sends one batch of texts and validates the returned vectors.
    /// Why:
    ///     The embed command gives the client one batch and gets validated vectors,
    ///     a signal to split in halves,
    ///     or a final message.
    ///
    /// # Errors
    ///
    /// Returns `VoyageFailure::TooLarge` when the provider refuses the batch as too large.
    /// Returns `VoyageFailure::Stop` with a message for any other failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// embed(texts: string[], key: string): ParsedEmbedding
    /// ```
    pub(crate) fn embed(
        &self,
        texts: &[&str],
        key: &str,
    ) -> Result<ParsedEmbedding, VoyageFailure> {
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
                return Err(VoyageFailure::Stop {
                    message: format!(
                        "cannot encode the Voyage embedding request: {error}; report this defect, then run duplicate-prose {} again",
                        self.transport.command
                    ),
                });
            }
        };
        let expected_count: usize = texts.len();
        // The shared retry loop sends the body and parses each successful answer with this parser.
        return self.transport.send_with_retries(
            body.as_str(),
            key,
            "embedding",
            |answer_body: &str| {
                return parse_embedding_response(
                    answer_body,
                    expected_count,
                    self.transport.command,
                );
            },
        );
    }
}

/// What:
///     The unit controls of the embedding answer validation.
/// Why:
///     They check counts,
///     widths and indexes without a server or database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // embedding_api.test.ts
/// ```
#[cfg(test)]
#[path = "embedding_api_tests.rs"]
mod tests;
