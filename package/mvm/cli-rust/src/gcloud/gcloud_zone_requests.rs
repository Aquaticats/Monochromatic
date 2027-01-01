//! What:
//!     Reads one selected zone's pages and asks the zones side by side.
//! Why:
//!     The listing overlapped every zone's slow answer while each zone is requested once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-https-listings.ts and gcloud-https-resources.ts
//! ```

/// Import the JSON value type the zone records are read from.
use serde_json::Value;

/// Import the atomic counter and mutex that fan the zones across threads.
/// What:
///     `AtomicUsize` hands each zone index to one worker only;
/// `Mutex` holds the result slots.
///     Their sibling `Rc` is single-threaded and cannot cross the zone threads.
/// Why:
///     Each zone is asked once,
/// side by side,
/// while results keep zone order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise.allSettled over the zones.
/// ```
use std::sync::{
    Mutex,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};

/// Import the scoped thread spawner that asks zones side by side.
/// What:
///     `std::thread::scope` spawns threads that may borrow the zone list and results until it ends.
///     Its sibling `thread::spawn` requires owned `'static` data only.
/// Why:
///     Zone requests overlap without copying the listing's inputs into every thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise.allSettled.
/// ```
use std::thread;

/// Import the command answer type a stopped zone carries.
use crate::gcloud::gcloud_answer::GcloudAnswer;

/// Import the per-zone page count,
/// path encoder and page reader.
/// What:
///     `read_all_pages` reads every page of one zone,
///     `Pages` is its answer and `encode_component` encodes the path segments.
///     Their sibling is `MAX_RESULTS_PER_PAGE` inside the page reader.
/// Why:
///     Each worker reads one zone through the same page reader as the rest of the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAllPages } from './gcloud-https-listings.ts';
/// ```
use crate::gcloud::gcloud_https_pages::{
    Pages,
    read_all_pages,
};
/// Import more names from the shared module.
use crate::reading_words_and_printing::encoding_a_url_path_segment::encode_component;

/// Import the read context shared by every zone worker.
/// What:
///     `GcloudReadContext` holds the agent,
/// deadline and token state cloned for each worker.
///     Its sibling is today's per-request context.
/// Why:
///     Every zone shares the listing's connection pool and token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadContext } from './gcloud-https-request-context.ts';
/// ```
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the answer parser that names a stopped zone's failure.
/// What:
///     `value_of_answer` parses a command answer and words why it could not be read.
///     Its sibling is today's `parseGcloudJson`.
/// Why:
///     A stopped zone's answer is worded in today's failure words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGcloudJson } from './gcloud-answer-json.ts';
/// ```
use crate::gcloud::gcloud_answer_value::value_of_answer;

/// Most zones one listing asks at the same time.
/// Chosen as a bound below the roughly forty zones a project usually lists:
/// sixteen TLS connections overlap slow answers without opening one for every zone.
const MAX_ZONES_AT_ONCE: usize = 16;

/// Read one zone's pages and narrow its items.
/// What:
///     `fn read_one_zone` asks one zone's pages,
///     applies the optional name filter and field selection,
///     and answers the kept items or the command answer that ended the read.
///     Its sibling is today's per-zone `ask` inside `readZonedList`.
/// Why:
///     Every worker runs this same request for one zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readOneZone({ context, fields, filterNames, label, path, zones }) { ... }
/// ```
fn read_one_zone(
    context: &GcloudReadContext,
    project: &str,
    zone: &str,
    segment: &str,
    label: &str,
    filter_names: Option<&[String]>,
    fields: &[&str],
) -> Result<Vec<Value>, GcloudAnswer> {
    let path: String = format!(
        "/projects/{}/zones/{}/{}",
        encode_component(project),
        encode_component(zone),
        segment
    );
    let items: Vec<Value> = match read_all_pages(context, label, path.as_str()) {
        Pages::Stop {
            answer,
        } => return Err(answer),
        Pages::Items {
            items,
        } => items,
    };
    // What: this zone's items after the optional name filter and field selection.
    // Why:  today's reader narrows each zone's records before joining them.
    let mut kept: Vec<Value> = Vec::new();
    for item in items {
        if let Some(names) = filter_names {
            let matches: bool = item
                .as_object()
                .and_then(|object| {
                    return object.get("name");
                })
                .and_then(Value::as_str)
                .map(|name| {
                    return names.iter().any(|wanted| {
                        return wanted == name;
                    });
                })
                .unwrap_or(false);
            if !matches {
                continue;
            }
        }
        if fields.is_empty() {
            kept.push(item);
            continue;
        }
        let Some(object) = item.as_object() else {
            kept.push(item);
            continue;
        };
        let mut selected = serde_json::Map::new();
        for field in fields {
            if let Some(field_value) = object.get(*field) {
                selected.insert((*field).to_owned(), field_value.clone());
            }
        }
        kept.push(Value::Object(selected));
    }
    return Ok(kept);
}

/// Read one per-zone list's items for every selected zone side by side.
/// What:
///     `fn read_zoned` starts up to sixteen workers,
///     each takes the next zone index and reads that zone once,
///     then the results are read in zone order and the first stopped zone ends the read.
///     Its sibling is today's `readZonedList` with `askEachZone`.
/// Why:
///     Every zone is asked once side by side,
/// a slow zone overlaps the others,
///     and the first failing zone in order ends the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readZoned({ context, fields, filterNames, label, pathOf, project, what, zones }) { ... }
/// ```
pub(crate) fn read_zoned(
    context: &GcloudReadContext,
    project: &str,
    zones: &[String],
    segment: &str,
    label: &str,
    what: &str,
    filter_names: Option<&[String]>,
    fields: &[&str],
) -> Result<Vec<Value>, crate::gcloud::gcloud_https_pages::GcloudReadError> {
    // What: the next zone index no worker has taken.
    // Why:  each zone is requested exactly once.
    let next: AtomicUsize = AtomicUsize::new(0);
    // What: one result slot per zone in zone order.
    // Why:  workers finish in any order while the listing reads them in zone order.
    let slots: Mutex<Vec<Option<Result<Vec<Value>, GcloudAnswer>>>> =
        Mutex::new(zones.iter().map(|_zone| return None).collect());
    // What: the worker count, at most the zone count and the bound.
    // Why:  no worker starts when there are no zones.
    let workers: usize = zones.len().min(MAX_ZONES_AT_ONCE).max(1);
    thread::scope(|scope| {
        for _worker in 0..workers {
            scope.spawn(|| {
                loop {
                    // What: this worker's zone index, or past the end.
                    // Why:  each fetch_add hands an index to one worker only.
                    let index: usize = next.fetch_add(1, Ordering::Relaxed);
                    let Some(zone) = zones.get(index) else {
                        break;
                    };
                    let context_for_zone: GcloudReadContext = context.clone();
                    let outcome = read_one_zone(
                        &context_for_zone,
                        project,
                        zone.as_str(),
                        segment,
                        label,
                        filter_names,
                        fields,
                    );
                    let mut held = slots
                        .lock()
                        .unwrap_or_else(|error| return error.into_inner());
                    held[index] = Some(outcome);
                }
                return;
            });
        }
    });
    // What: what each zone answered in zone order.
    // Why:  a failing zone ends the read after every zone was asked.
    let per_zone: Vec<Option<Result<Vec<Value>, GcloudAnswer>>> = slots
        .into_inner()
        .unwrap_or_else(|error| return error.into_inner());
    // What: all items of the answering zones joined in zone order.
    // Why:  the caller parses them as one JSON list.
    let mut items: Vec<Value> = Vec::new();
    for zone_outcome in per_zone {
        let Some(outcome) = zone_outcome else {
            continue;
        };
        match outcome {
            Ok(zone_items) => items.extend(zone_items),
            Err(answer) => {
                return match value_of_answer(&answer, project, what) {
                    Err(error) => Err(error),
                    Ok(_value) => Err(crate::gcloud::gcloud_https_pages::GcloudReadError {
                        message: format!(
                            "the gcloud command for {what} answered JSON that is not a list"
                        ),
                        not_whole: false,
                    }),
                };
            }
        }
    }
    return Ok(items);
}
