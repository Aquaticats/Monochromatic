//! What:
//!     The Voyage rerank endpoint contract:
//!     the two reranker models,
//!     the accepted instruction,
//!     the request limits,
//!     the request body,
//!     and answer validation.
//! Why:
//!     The score command asks both models and must check every answer before a score is stored;
//!     one module owns every reranker number and the rerank answer shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rerankApi.ts
//! export const RERANK_LITE_MODEL = 'rerank-3-lite';
//! export const RERANK_INSTRUCTED_MODEL = 'rerank-2.5';
//! export class RerankClient { rerank(query, documents, model, instruction, key): ParsedRerank }
//! ```

/// Import the JSON deserializer derive for the answer.
/// What:
///     `Deserialize` reads JSON object fields into a struct;
///     its sibling `Serialize` writes the other way.
/// Why:
///     Voyage's rerank answer lists scored documents whose index names the request position.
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
///     The rerank request body is one JSON object with the API's field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(request).
/// ```
use serde::Serialize;

/// Import the shared Voyage transport and token-usage shape.
/// What:
///     `VoyageClient` sends one request with retries;
///     `TokenUsage` reads `usage.total_tokens` from the answer;
///     `VoyageFailure` separates too-large from stop.
/// Why:
///     Reranking uses the same key handling,
///     retry waits and cost rows as embedding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TokenUsage, VoyageClient, VoyageFailure } from './voyage_api.ts';
/// ```
use crate::voyage_api::{
    TokenUsage,
    VoyageClient,
    VoyageFailure,
};

/// What:
///     The first reranker model every candidate pair is scored by.
/// Why:
///     The accepted plan scores each pair with `rerank-3-lite` first and keeps its average.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RERANK_LITE_MODEL = 'rerank-3-lite';
/// ```
pub const RERANK_LITE_MODEL: &str = "rerank-3-lite";

/// What:
///     The second reranker model asked for pairs whose first average is high enough.
/// Why:
///     The accepted plan scores pairs from the named threshold up again with `rerank-2.5` and the instruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RERANK_INSTRUCTED_MODEL = 'rerank-2.5';
/// ```
pub const RERANK_INSTRUCTED_MODEL: &str = "rerank-2.5";

/// What:
///     The default Voyage rerank address this tool posts to.
/// Why:
///     The score command's default endpoint is fixed here,
///     and tests override it only through its endpoint variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_RERANK_URL = 'https://api.voyageai.com/v1/rerank';
/// ```
pub const VOYAGE_RERANK_URL: &str = "https://api.voyageai.com/v1/rerank";

/// What:
///     The environment variable that overrides the rerank address for tests and a stand-in server.
/// Why:
///     Tests must reach a server on 127.0.0.1 without changing the shipped default rerank address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOYAGE_RERANK_ENDPOINT_ENV = 'DUPLICATE_PROSE_VOYAGE_RERANK_ENDPOINT';
/// ```
pub const VOYAGE_RERANK_ENDPOINT_ENV: &str = "DUPLICATE_PROSE_VOYAGE_RERANK_ENDPOINT";

/// What:
///     The `once` instruction that steps 3 and 4 of "The method for places" put in front of a place query.
/// Why:
///     The plan quotes this exact text,
///     a line break,
///     `Text: ` and the place,
///     so two places are compared by whether a person who looks after both would write the text only once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RERANK_INSTRUCTION_ONCE = 'Relevant means that the document says again what the text says, in any wording, so that a person who looks after both would write it only once.\nText: ';
/// ```
pub const RERANK_INSTRUCTION_ONCE: &str = "Relevant means that the document says again what the text says, in any wording, so that a person who looks after both would write it only once.\nText: ";

/// What:
///     The `says` instruction that step 5 of "The method for places" puts in front of a statement query.
/// Why:
///     The plan quotes this exact text,
///     a line break,
///     `Text: ` and the statement,
///     so a statement matches a place that says it even when the place says much more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RERANK_INSTRUCTION_SAYS = 'Relevant means that the document says what the text says, in any wording. The document may say much more. A document that only has the same subject, or says something else about it, is not relevant.\nText: ';
/// ```
pub const RERANK_INSTRUCTION_SAYS: &str = "Relevant means that the document says what the text says, in any wording. The document may say much more. A document that only has the same subject, or says something else about it, is not relevant.\nText: ";

/// What:
///     The most documents one rerank request may list.
/// Why:
///     Voyage's reranker guide states that the number of documents cannot exceed 1000
///     (<https://docs.voyageai.com/docs/reranker>,
///     read on 2026-12-26).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RERANK_DOCUMENTS_PER_REQUEST = 1000;
/// ```
pub const MAX_RERANK_DOCUMENTS_PER_REQUEST: usize = 1000;

/// What:
///     The most tokens one rerank request may hold.
/// Why:
///     Voyage counts a rerank request as query tokens times documents plus all document tokens and caps it at 600000
///     (<https://docs.voyageai.com/docs/reranker>,
///     read on 2026-12-26).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RERANK_TOKENS_PER_REQUEST = 600_000;
/// ```
pub const MAX_RERANK_TOKENS_PER_REQUEST: usize = 600_000;

/// What:
///     The most tokens Voyage's rerankers read of one query.
/// Why:
///     A longer query is refused with "has too many tokens and does not fit into the model's context window of 8000
///     tokens",
///     which the first run over this repository met on 2026-12-26 with two paragraphs of more than 37000 characters.
///     The number is in Voyage's documentation too
///     (<https://docs.voyageai.com/docs/reranker>,
///     read on 2026-12-26).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RERANK_QUERY_TOKENS = 8_000;
/// ```
pub const MAX_RERANK_QUERY_TOKENS: usize = 8_000;

/// What:
///     One request body sent to Voyage's rerank endpoint.
/// Why:
///     The JSON names `model`,
///     `query`,
///     `documents` and `truncation` exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankRequest = { model: string; query: string; documents: string[]; truncation: false };
/// ```
#[derive(Serialize)]
struct RerankRequest<'a> {
    /// The reranker model name.
    model: &'static str,
    /// The one place (with any instruction in front) every document is scored against.
    query: &'a str,
    /// The places compared with the query,
    /// in the order the answer's indexes refer to.
    documents: &'a [&'a str],
    /// False asks Voyage to refuse an over-long input rather than silently cut it.
    /// True is sent only for a query that is known to be longer than Voyage reads.
    truncation: bool,
}

/// What:
///     One scored document entry of Voyage's rerank answer.
/// Why:
///     Its `index` says which request document the score belongs to,
///     so a reordered answer cannot be paired with the wrong document hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankItem = { index: number; relevance_score: number };
/// ```
#[derive(Deserialize)]
struct RerankItem {
    /// Zero-based position of this score in the request's documents list.
    index: usize,
    /// The relevance score of that document against the query.
    relevance_score: f64,
}

/// What:
///     The fields of Voyage's rerank answer this tool reads.
/// Why:
///     Only the scored entries in `data` and `usage.total_tokens` are needed to validate,
///     store and cost the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankResponse = { data: RerankItem[]; usage: TokenUsage };
/// ```
#[derive(Deserialize)]
struct RerankResponse {
    /// One entry per requested document.
    data: Vec<RerankItem>,
    /// The token usage of this rerank request.
    usage: TokenUsage,
}

/// What:
///     The validated answer of one rerank request.
/// Why:
///     The caller receives one score per document in request order and the real token count,
///     or no value at all when the answer was malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedRerank = { scores: number[]; tokens: number };
/// ```
#[derive(Debug)]
pub(crate) struct ParsedRerank {
    /// Scores in the same order as the documents sent.
    pub scores: Vec<f64>,
    /// Total tokens reported by Voyage for this request.
    pub tokens: u64,
}

/// What:
///     Reads and validates one Voyage rerank answer body.
/// Why:
///     A missing,
///     duplicated or out-of-range index must stop the run before any score is stored,
///     and each error names the bad index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRerankResponse(body: string, expectedCount: number, command: string): ParsedRerank
/// ```
pub(crate) fn parse_rerank_response(
    body: &str,
    expected_count: usize,
    command: &'static str,
) -> Result<ParsedRerank, String> {
    // `serde_json::from_str` reads the response JSON into the typed struct.
    let response: RerankResponse = serde_json::from_str(body).map_err(|error| {
        return format!(
            "Voyage API returned a rerank answer that is not valid JSON: {error}; report this defect, then run duplicate-prose {command} again"
        );
    })?;
    if response.data.len() != expected_count {
        return Err(format!(
            "Voyage API returned {} rerank scores for {expected_count} documents; check the endpoint and report this defect, then run duplicate-prose {command} again",
            response.data.len()
        ));
    }
    // `vec![None; expected_count]` makes one empty slot per requested document, filled by each item's index.
    let mut ordered: Vec<Option<f64>> = vec![None; expected_count];
    for item in response.data {
        if item.index >= expected_count {
            return Err(format!(
                "Voyage API returned rerank index {} for {expected_count} documents; check the endpoint and report this defect, then run duplicate-prose {command} again",
                item.index
            ));
        }
        if ordered[item.index].is_some() {
            return Err(format!(
                "Voyage API returned rerank index {} more than once; check the endpoint and report this defect, then run duplicate-prose {command} again",
                item.index
            ));
        }
        // `Some(item.relevance_score)` stores the score at its own index as the present case of `Option`.
        ordered[item.index] = Some(item.relevance_score);
    }
    // `Vec::with_capacity` reserves room for the validated scores in request order.
    let mut scores: Vec<f64> = Vec::with_capacity(expected_count);
    for (position, slot) in ordered.into_iter().enumerate() {
        // `let Some(score) = slot else` refuses a missing index instead of skipping it.
        let Some(score) = slot else {
            return Err(format!(
                "Voyage API returned no rerank score for index {position}; check the endpoint and report this defect, then run duplicate-prose {command} again"
            ));
        };
        scores.push(score);
    }
    // `Ok(ParsedRerank { ... })` wraps the checked scores and token count as the success result.
    return Ok(ParsedRerank {
        scores,
        tokens: response.usage.total_tokens,
    });
}

/// What:
///     The Voyage rerank client for the score command.
/// Why:
///     The score command keeps one client for its run and passes query batches to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RerankClient { endpoint: string; command: string; rerank(query, documents, model, instruction, key): ParsedRerank }
/// ```
pub(crate) struct RerankClient {
    /// The shared transport with retry and refusal classification.
    transport: VoyageClient,
}

/// What:
///     Builds and calls the rerank endpoint.
/// Why:
///     Rerank request and answer shape stay here,
///     while the retries and messages stay shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RerankClient { /* methods below */ }
/// ```
impl RerankClient {
    /// What:
    ///     Creates the client for one endpoint and one command diagnostic name.
    /// Why:
    ///     Tests override the endpoint while production uses the public Voyage address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(endpoint: string, command: string): RerankClient
    /// ```
    pub(crate) fn new(
        endpoint: String,
        command: &'static str,
    ) -> RerankClient {
        return RerankClient {
            transport: VoyageClient::new(endpoint, command),
        };
    }

    /// What:
    ///     Sends one query and its documents to one reranker model,
    ///     with an optional instruction in front of the query.
    /// Why:
    ///     One rerank request scores every document against one query;
    ///     the command sends several requests at once through this client.
    ///     `shorten` lets Voyage read only the first part of an over-long query instead of refusing it.
    ///
    /// # Errors
    ///
    /// Returns `VoyageFailure::TooLarge` when the provider refuses the batch as too large.
    /// Returns `VoyageFailure::Stop` with a message for any other failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rerank(query: string, documents: string[], model: string, instruction: string | undefined, shorten: boolean, key: string): ParsedRerank
    /// ```
    pub(crate) fn rerank(
        &self,
        query: &str,
        documents: &[&str],
        model: &'static str,
        instruction: Option<&'static str>,
        shorten: bool,
        key: &str,
    ) -> Result<ParsedRerank, VoyageFailure> {
        // `map_or_else` builds the instructed query when the plan names an instruction and borrows the plain query otherwise.
        let query_text: String = match instruction {
            Some(prefix) => format!("{prefix}{query}"),
            None => query.to_string(),
        };
        let request: RerankRequest<'_> = RerankRequest {
            model,
            query: query_text.as_str(),
            documents,
            truncation: shorten,
        };
        // `serde_json::to_string` builds the JSON body once for this attempt.
        let body: String = match serde_json::to_string(&request) {
            Ok(encoded) => encoded,
            Err(error) => {
                return Err(VoyageFailure::Stop {
                    message: format!(
                        "cannot encode the Voyage rerank request: {error}; report this defect, then run duplicate-prose {} again",
                        self.transport.command
                    ),
                });
            }
        };
        let expected_count: usize = documents.len();
        // The shared retry loop sends the body and parses each successful answer with this parser.
        return self.transport.send_with_retries(
            body.as_str(),
            key,
            "rerank",
            |answer_body: &str| {
                return parse_rerank_response(answer_body, expected_count, self.transport.command);
            },
        );
    }
}

/// What:
///     The unit controls of the rerank contract.
/// Why:
///     They check the price rows,
///     the instruction text and answer validation without a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rerank_api.test.ts
/// ```
#[cfg(test)]
#[path = "rerank_api_tests.rs"]
mod tests;
