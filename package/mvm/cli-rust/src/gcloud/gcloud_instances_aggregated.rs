//! What:
//!     Reads every page of one project-wide aggregated instances listing
//!     and keeps the records of the selected zones in zone order.
//! Why:
//!     Compute Engine answers the instances of every zone in one aggregated request,
//!     so a listing without named zones asks two calls instead of one call per zone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-https-listings.ts: readAggregatedInstances.
//! ```

/// Import the JSON value type the answers parse into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses unknown shapes.
/// Why:
///     The aggregated items map and its per-zone instances arrays are read through `Value`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse.
/// ```
use serde_json::Value;

/// Import the map that joins one zone's pages before the zone order is applied.
/// What:
///     `HashMap` looks a zone name up by hash without keeping keys in order.
///     Its sibling `BTreeMap` keeps keys sorted but costs a comparison per lookup.
/// Why:
///     The response arrives sorted by Google's map order and the selected zone list supplies the final order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, unknown[]>().
/// ```
use std::collections::HashMap;

/// Import the page count the request asks for.
/// What:
///     `MAX_RESULTS_PER_PAGE` is today's `500`,
/// shared with the per-zone page reader.
///     Its sibling is the page token that continues a long list.
/// Why:
///     The aggregated list pages the same way as a per-zone list and must ask for the same page size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_RESULTS_PER_PAGE } from './gcloud-https-requests.ts';
/// ```
use crate::gcloud::gcloud_https_pages::MAX_RESULTS_PER_PAGE;

/// Import the answer and request types of the HTTPS client.
/// What:
///     `GcloudAnswer` carries a stopped call's streams and status,
///     `HttpOutcome` is a parsed value,
/// refusal or stop,
///     and `request_url` sends one authenticated GET.
///     Their sibling is the per-zone page reader that follows each zone's `nextPageToken`.
/// Why:
///     Every page of the aggregated list uses the same sign-in,
/// deadline and refusal handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requestUrl } from './gcloud-https-request-url.ts';
/// ```
use crate::gcloud::gcloud_answer::GcloudAnswer;
/// Import more names from the shared module.
use crate::gcloud::gcloud_https_client::{
    HttpOutcome,
    request_url,
};

/// Import the read context whose token,
/// agent and deadline every page shares.
/// What:
///     `GcloudReadContext` holds the API root,
/// the ureq agent,
/// the token state and the remaining deadline.
///     Its sibling is the per-zone context cloned by each worker.
/// Why:
///     Every aggregated page runs on the listing's one connection pool and deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadContext } from './gcloud-https-request-context.ts';
/// ```
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the path-segment encoder.
/// What:
///     `encode_component` percent-encodes one path segment as JavaScript's `encodeURIComponent` does.
///     Its sibling is plain string concatenation,
/// which would let a slash change the path.
/// Why:
///     The project id is encoded in the aggregated path as in today's zone paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encodeComponent } from './gcloud-https-requests.ts';
/// ```
use crate::reading_words_and_printing::encoding_a_url_path_segment::encode_component;

/// The warning with which Google marks a scope that holds nothing.
/// What:
///     A scope without machines carries this code in place of a list.
/// Why:
///     Google names it in the reference of `instances.aggregatedList`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING_HERE_WARNING = 'NO_RESULTS_ON_PAGE';
/// ```
const NOTHING_HERE_WARNING: &str = "NO_RESULTS_ON_PAGE";

/// Why the aggregated reader did not answer with records.
/// What:
///     `Fallback` asks the caller to use today's per-zone reader,
///     and `Stop` carries the command answer that ended the read.
///     Its sibling is the successful `Vec<Value>` of records.
/// Why:
///     A refused,
/// partial or oddly shaped aggregated answer keeps today's per-zone failure words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AggregatedFailure = { kind: 'fallback' } | { kind: 'stop'; answer: GcloudAnswer };
/// ```
pub(crate) enum AggregatedFailure {
    /// The caller must ask each selected zone as today's reader does.
    Fallback,
    /// The read ended with this command answer.
    Stop {
        /// Command answer that ended the read.
        answer: GcloudAnswer,
    },
}

/// Whether Google left one scope of the aggregated list unread.
/// What:
///     `fn is_left_unread(scoped: &Value) -> bool` reads the scope's `warning`.
///     `NO_RESULTS_ON_PAGE` is how Google says that the scope holds nothing;
///     every other warning,
///     one without a code included,
///     says that something is missing.
/// Why:
///     A machine in an unread zone goes on standing and costing money,
///     so that zone must not be listed as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLeftUnread = (scoped) => scoped.warning !== undefined && scoped.warning.code !== 'NO_RESULTS_ON_PAGE';
/// ```
fn is_left_unread(scoped: &Value) -> bool {
    let Some(warning) = scoped.get("warning") else {
        return false;
    };
    return warning.get("code").and_then(Value::as_str) != Some(NOTHING_HERE_WARNING);
}

/// Read one aggregated list of one resource and return the selected zones' records in zone order.
/// What:
///     `fn read_aggregated_list(context, project, zones, resource, label)` asks
///     `/projects/{project}/aggregated/{resource}` with `maxResults=500` and partial success,
///     follows `nextPageToken` once per token,
///     drops scopes outside the selected zones and answers their items in `zones` order.
///     Its sibling is today's per-zone `read_zoned` path.
/// Why:
///     One request answers every selected zone and falls back to today's reader when Google refuses or reports an unreachable zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAggregatedList({ context, label, project, resource, zones }) { ... }
/// ```
fn read_aggregated_list(
    context: &GcloudReadContext,
    project: &str,
    zones: &[String],
    resource: &str,
    label: &str,
) -> Result<Vec<Value>, AggregatedFailure> {
    // What: the aggregated path below the API root.
    // Why:  every page of this listing asks the same path with another page token.
    let path: String = format!(
        "/projects/{}/aggregated/{resource}",
        encode_component(project)
    );
    // What: each zone's records collected over every page so far.
    // Why:  the response groups records by Google's scope keys while the output follows the selected zone order.
    let mut by_zone: HashMap<String, Vec<Value>> = HashMap::new();
    // What: the next page's token, empty for the first page.
    // Why:  an empty token names the first page.
    let mut page_token: String = String::new();
    // What: page tokens already followed.
    // Why:  a server repeating a token gives no whole list, so each zone is asked instead of looping forever.
    let mut seen_tokens: Vec<String> = Vec::new();
    loop {
        // What: the query of this page.
        // Why:  the page size matches today's requests and partial success reports unreachable zones for the fallback.
        let mut query: Vec<(&str, &str)> = vec![
            ("maxResults", MAX_RESULTS_PER_PAGE),
            ("returnPartialSuccess", "true"),
        ];
        if !page_token.is_empty() {
            query.push(("pageToken", page_token.as_str()));
        }
        // What: this page's answer from the shared HTTPS client.
        // Why:  each outcome either continues the read, ends it or falls back to per-zone requests.
        let outcome: HttpOutcome = request_url(context, label, path.as_str(), query.as_slice());
        // What: this page's parsed JSON value.
        // Why:  the scopes and next page token are read from it.
        let value: Value = match outcome {
            HttpOutcome::Stop {
                answer,
            } => {
                return Err(AggregatedFailure::Stop {
                    answer,
                });
            }
            HttpOutcome::Refusal {
                stderr: _stderr,
                status: _status,
            } => {
                return Err(AggregatedFailure::Fallback);
            }
            HttpOutcome::Json {
                value,
            } => value,
        };
        // What: this page's root JSON object.
        // Why:  only an object can carry the aggregated items map and next page token.
        let Some(object) = value.as_object() else {
            return Err(AggregatedFailure::Fallback);
        };
        // What: the unreachable zones Google reported under partial success.
        // Why:  any unreachable zone needs today's per-zone warnings and answers.
        if object
            .get("unreachables")
            .and_then(Value::as_array)
            .is_some_and(|list| return !list.is_empty())
        {
            return Err(AggregatedFailure::Fallback);
        }
        // What: the scopes of this page, when present.
        // Why:  an empty page may omit `items`.
        if let Some(items) = object.get("items") {
            // What: the scopes keyed by `<scope>/<name>`.
            // Why:  a non-object `items` keeps today's per-zone reader.
            let Some(items_object) = items.as_object() else {
                return Err(AggregatedFailure::Fallback);
            };
            for (scope, scoped) in items_object {
                // What: a scope Google answered with a warning other than "nothing here" ends this reader.
                // Why:  a zone that was not read must never look like a zone without machines.
                if is_left_unread(scoped) {
                    return Err(AggregatedFailure::Fallback);
                }
                // What: the zone name of this scope, or nothing for a scope that is not a zone.
                // Why:  only `zones/<name>` scopes belong to an instances listing.
                let Some(zone) = scope.strip_prefix("zones/") else {
                    continue;
                };
                // What: this scope's records of the resource, or nothing when it carries none.
                // Why:  a scope without the resource's array contributes no records.
                let Some(list) = scoped.get(resource).and_then(Value::as_array) else {
                    continue;
                };
                // What: this zone's collected records across pages.
                // Why:  later pages append to the same zone before the final zone order is applied.
                let entry: &mut Vec<Value> = by_zone.entry(zone.to_owned()).or_default();
                for item in list {
                    entry.push(item.clone());
                }
            }
        }
        // What: the next page's token, empty when this was the last page.
        // Why:  a string token continues the read.
        let next: String = object
            .get("nextPageToken")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if next.is_empty() {
            break;
        }
        if seen_tokens.contains(&next) {
            return Err(AggregatedFailure::Fallback);
        }
        seen_tokens.push(next.clone());
        page_token = next;
    }
    // What: the selected zones' records joined in the requested zone order.
    // Why:  today's per-zone listing answers each selected zone in that order.
    let mut items: Vec<Value> = Vec::new();
    for zone in zones {
        if let Some(zone_items) = by_zone.remove(zone) {
            for item in zone_items {
                items.push(item);
            }
        }
    }
    return Ok(items);
}

/// Read one aggregated instances list and return the selected zones' records in zone order.
/// What:
///     `pub(crate) fn read_aggregated_instances(context, project, zones)` asks the aggregated instances path.
///     Its sibling is `read_aggregated_disks` for disks.
/// Why:
///     One request answers every selected machine zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAggregatedInstances({ context, project, zones }) { return readAggregatedList({ context, label: 'compute.instances.list', project, resource: 'instances', zones }); }
/// ```
pub(crate) fn read_aggregated_instances(
    context: &GcloudReadContext,
    project: &str,
    zones: &[String],
) -> Result<Vec<Value>, AggregatedFailure> {
    return read_aggregated_list(
        context,
        project,
        zones,
        "instances",
        "compute.instances.list",
    );
}

/// Read one aggregated disks list and return the selected zones' records in zone order.
/// What:
///     `pub(crate) fn read_aggregated_disks(context, project, zones)` asks the aggregated disks path.
///     Its sibling is `read_aggregated_instances` for machines.
/// Why:
///     One request answers every selected disk zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAggregatedDisks({ context, project, zones }) { return readAggregatedList({ context, label: 'compute.disks.list', project, resource: 'disks', zones }); }
/// ```
pub(crate) fn read_aggregated_disks(
    context: &GcloudReadContext,
    project: &str,
    zones: &[String],
) -> Result<Vec<Value>, AggregatedFailure> {
    return read_aggregated_list(context, project, zones, "disks", "compute.disks.list");
}

/// The controls of this reader.
#[cfg(test)]
#[path = "gcloud_instances_aggregated_tests.rs"]
mod tests;
