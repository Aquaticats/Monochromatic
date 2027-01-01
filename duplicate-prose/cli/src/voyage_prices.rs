//! What:
//!     What Voyage charges for a million tokens of each model this tool uses,
//!     and the sum for the tokens of one answer.
//! Why:
//!     Every request's cost is written down,
//!     and one table with its source and date is the only place a price can come from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // voyagePrices.ts
//! // priceFor(model: string, command: string): ModelPrice; costUsDollars(tokens: number, price: ModelPrice): number
//! ```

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
pub const MODEL_PRICES: &[ModelPrice] = &[
    ModelPrice {
        model: "voyage-4-large",
        us_dollars_per_million_tokens: 0.12,
        source_url: "https://docs.voyageai.com/docs/pricing",
        read_on: "2026-12-26",
    },
    ModelPrice {
        model: "rerank-3-lite",
        us_dollars_per_million_tokens: 0.02,
        source_url: "https://docs.voyageai.com/docs/pricing",
        read_on: "2026-12-26",
    },
    ModelPrice {
        model: "rerank-2.5",
        us_dollars_per_million_tokens: 0.05,
        source_url: "https://docs.voyageai.com/docs/pricing",
        read_on: "2026-12-26",
    },
];

/// What:
///     Finds the price row for one model name.
/// Why:
///     Cost estimates and each stored request row need the model's price,
///     and a model missing from the table must stop the run instead of being treated as free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function priceFor(model: string, command: string): ModelPrice {
///   const found = MODEL_PRICES.find((row) => row.model === model);
///   if (!found) throw new Error(`no price is recorded for ${model}`);
///   return found;
/// }
/// ```
pub fn price_for(
    model: &str,
    command: &'static str,
) -> Result<&'static ModelPrice, String> {
    // `iter().find` visits the table and stops at the first row whose model matches.
    if let Some(row) = MODEL_PRICES.iter().find(|row| return row.model == model) {
        // `Ok(row)` wraps the found borrowed row as the success case.
        return Ok(row);
    }
    // `format!` builds the refusal naming the model and what to do.
    return Err(format!(
        "{model}: no price is recorded for this model; add its price from https://docs.voyageai.com/docs/pricing to MODEL_PRICES, then run duplicate-prose {command} again"
    ));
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
