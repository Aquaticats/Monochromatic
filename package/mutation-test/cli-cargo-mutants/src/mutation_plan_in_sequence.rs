//! What:
//!  Applies an async operation to each item one after another,
//!  in order,
//!  and collects the results.
//! Why:
//!  Running several host commands at once would oversubscribe the host,
//!  so the next item starts only after the previous one finished.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { mapInSequence } from './in-sequence.ts';
//! ```

/// What:
///  `Future` is Rust's asynchronous value that yields one output when polled to completion.
///       Its siblings are a synchronous value and a `Result`;
///  a future may await I/O before yielding.
/// Why:
///  Each mapped item returns a future the scheduler awaits before starting the next item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Future<T> = Promise<T>;
/// ```
use std::future::Future;

/// What:
///  `map_in_sequence` awaits `run` for every item in the order the items are given.
///       `items: Vec<Item>` owns the input list so each item can move into the operation (sibling `&[Item]`
///  would need a higher-ranked borrow across the await),
///  and `Result<Vec<Outcome>, Error>` returns every result in order or the first failure.
/// Why:
///  Callers that must not run work concurrently keep both ordering and failure behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mapInSequence({ items, run });
/// ```
pub async fn map_in_sequence<Item, Outcome, Error, Run, FutureOfRun>(
    items: Vec<Item>,
    mut run: Run,
) -> Result<Vec<Outcome>, Error>
where
    Run: FnMut(Item) -> FutureOfRun,
    FutureOfRun: Future<Output = Result<Outcome, Error>>,
{
    // What: Create the result list that keeps item order.
    // Why:  Results are pushed after each await completes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const results = [];
    // ```
    let mut outcomes: Vec<Outcome> = Vec::new();
    // What: Visit every item from first to last.
    // Why:  The loop's await suspends before the next item starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of items) { results.push(await run(item)); }
    // ```
    for item in items {
        // What: Await this item's operation and stop on its error.
        // Why:  A failed item ends the sequence before any later item starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = await run(item);
        // ```
        let outcome: Outcome = run(item).await?;
        // What: Append the completed item's result.
        // Why:  The caller receives results in the same order as the items.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // results.push(result);
        // ```
        outcomes.push(outcome);
    }
    // What: Return the ordered results after every item completed.
    // Why:  Reaching here means no item failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return results;
    // ```
    return Ok(outcomes);
}
