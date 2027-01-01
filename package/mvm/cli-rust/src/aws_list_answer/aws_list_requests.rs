//! What:
//!     Reads the enabled regions and every region's standing machines from Amazon,
//!     following pages and asking up to twenty-four requests at once.
//! Why:
//!     The listing asks every enabled region and keeps today's page and concurrency bounds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/{reads,machines-found,aws-direct-ec2-reads,aws-direct-read-helpers}.ts
//! ```

/// Import the atomic counter and mutex that fan the regions across threads.
/// What:
///     `AtomicUsize` hands each region index to one worker only and `Mutex` holds the result slots.
///     Their sibling `Rc` is single-threaded and cannot cross the region threads.
/// Why:
///     Every region is asked once while results keep region order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise.allSettled over the regions.
/// ```
use std::sync::{
    Mutex,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};

/// Import the scoped thread spawner.
/// What:
///     `std::thread::scope` spawns threads that may borrow the region list and context until it ends.
///     Its sibling `thread::spawn` requires owned `'static` data only.
/// Why:
///     Region requests overlap without copying the listing's inputs into every thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise.allSettled.
/// ```
use std::thread;

/// Import the `aws` command fallback readers.
use crate::aws_list_answer::aws_fallback_reads::{
    read_instances_in_region_fallback,
    read_regions_fallback,
};
/// Import the direct-failure shape.
use crate::aws_list_answer::aws_http_failures::AwsQueryFailure;
/// Import the request context.
use crate::aws_list_answer::aws_http_requests::AwsHttpContext;
/// Import the answer readers and machine records.
use crate::aws_list_answer::aws_list_reading::{
    AwsInstance,
    Reservation,
    instances_from_reservations,
    parse_instances_page,
    region_names_of,
};

/// Version of the EC2 Query API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EC2_API_VERSION = '2016-11-15';
/// ```
const EC2_API_VERSION: &str = "2016-11-15";

/// State words of a machine that still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STANDING_STATES = ['pending', 'running', 'shutting-down', 'stopping', 'stopped'];
/// ```
const STANDING_STATES: [&str; 5] = ["pending", "running", "shutting-down", "stopping", "stopped"];

/// Most requests one listing asks at once,
/// from today's direct line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_DIRECT_READS_AT_ONCE = 24;
/// ```
const MAX_AT_ONCE: usize = 24;

/// Region whose endpoint asks which regions are enabled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_ACCOUNT_REGION = 'us-east-1';
/// ```
const AWS_ACCOUNT_REGION: &str = "us-east-1";

/// Percent-encode one form value as JavaScript's `URLSearchParams.toString` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const formEncode = (value) => encodeURIComponent(value).replace(/%20/g, '+').replace(/[!'()~]/g, c => ...);
/// ```
fn form_encode(value: &str) -> String {
    let mut out: String = String::new();
    for byte in value.as_bytes() {
        let safe: bool = byte.is_ascii_alphanumeric() || matches!(*byte, b'*' | b'-' | b'.' | b'_');
        if safe {
            out.push(char::from(*byte));
        } else if *byte == b' ' {
            out.push('+');
        } else {
            out.push_str(format!("%{byte:02X}").as_str());
        }
    }
    return out;
}

/// Build one EC2 Query form body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queryBody({ action, params }): string { const body = new URLSearchParams([['Action', action], ['Version', EC2_API_VERSION]]); for (const [name, value] of params) body.append(name, value); return body.toString(); }
/// ```
fn query_body(
    action: &str,
    params: &[(String, String)],
) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(params.len() + 2);
    parts.push(format!("Action={}", form_encode(action)));
    parts.push(format!("Version={}", form_encode(EC2_API_VERSION)));
    for (name, value) in params {
        parts.push(format!("{}={}", form_encode(name), form_encode(value)));
    }
    return parts.join("&");
}

/// Build the filter parameters of one region's standing-machine read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filterParams = (filters) => filters.flatMap((filter, index) => [[`Filter.${index + 1}.Name`, filter.name], ...filter.values.map((value, i) => [`Filter.${index + 1}.Value.${i + 1}`, value])]);
/// ```
fn standing_filter_params(token: Option<&str>) -> Vec<(String, String)> {
    let mut params: Vec<(String, String)> = Vec::new();
    params.push((String::from("Filter.1.Name"), String::from("tag:mvm")));
    params.push((String::from("Filter.1.Value.1"), String::from("true")));
    params.push((
        String::from("Filter.2.Name"),
        String::from("instance-state-name"),
    ));
    for (index, state) in STANDING_STATES.iter().enumerate() {
        params.push((format!("Filter.2.Value.{}", index + 1), (*state).to_owned()));
    }
    if let Some(next) = token {
        params.push((String::from("NextToken"), next.to_owned()));
    }
    return params;
}

/// Read the enabled regions from Amazon,
/// sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readRegions(): Promise<string[]> { return regionNamesOf(await readAws({ args: ['ec2', 'describe-regions'], region: 'us-east-1' })); }
/// ```
pub(crate) fn read_regions(
    context: &AwsHttpContext,
    profile: &str,
) -> Result<Vec<String>, String> {
    let what: String = format!("ec2 describe-regions in {AWS_ACCOUNT_REGION}");
    let body: String = query_body("DescribeRegions", &[]);
    let text: String = match context.send_query(
        AWS_ACCOUNT_REGION,
        "DescribeRegions",
        body.as_str(),
        what.as_str(),
    ) {
        Ok(found) => found,
        Err(failure) => {
            if failure.fallback {
                return read_regions_fallback(profile);
            }
            return Err(failure.message);
        }
    };
    return match region_names_of(text.as_str(), what.as_str()) {
        Ok(names) => Ok(names),
        Err(_) => read_regions_fallback(profile),
    };
}

/// Read every standing machine of one region,
/// following pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readInstancesInRegion(region): Promise<AwsInstance[]> { ... }
/// ```
fn read_instances_direct(
    context: &AwsHttpContext,
    region: &str,
) -> Result<Vec<AwsInstance>, AwsQueryFailure> {
    let what: String = format!("ec2 describe-instances in {region}");
    let mut reservations: Vec<Reservation> = Vec::new();
    let mut saw_reservations: bool = false;
    let mut token: Option<String> = None;
    let mut previous: Option<String> = None;
    loop {
        let params: Vec<(String, String)> = standing_filter_params(token.as_deref());
        let body: String = query_body("DescribeInstances", params.as_slice());
        let text: String =
            context.send_query(region, "DescribeInstances", body.as_str(), what.as_str())?;
        let page = match parse_instances_page(text.as_str(), what.as_str(), region) {
            Ok(found) => found,
            Err(message) => {
                return Err(AwsQueryFailure {
                    message,
                    fallback: true,
                });
            }
        };
        if let Some(page_reservations) = page.reservations {
            saw_reservations = true;
            reservations.extend(page_reservations);
        }
        let Some(next_token) = page.next_token else {
            if !saw_reservations {
                return Err(AwsQueryFailure {
                    message: String::from(
                        "aws ec2 describe-instances answered no list named Reservations",
                    ),
                    fallback: true,
                });
            }
            return match instances_from_reservations(reservations) {
                Ok(machines) => Ok(machines),
                Err(message) => Err(AwsQueryFailure {
                    message,
                    fallback: true,
                }),
            };
        };
        if previous.as_deref() == Some(next_token.as_str()) {
            return Err(AwsQueryFailure {
                message: format!("aws {what} answered the same next page token twice"),
                fallback: true,
            });
        }
        previous = Some(next_token.clone());
        token = Some(next_token);
    }
}

/// Read one region's machines directly or through the `aws` command when today's program falls back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readInstancesInRegion(profile, region): Promise<AwsInstance[]> { ... }
/// ```
fn read_instances_in_region(
    context: &AwsHttpContext,
    profile: &str,
    region: &str,
) -> Result<Vec<AwsInstance>, String> {
    return match read_instances_direct(context, region) {
        Ok(machines) => Ok(machines),
        Err(failure) => {
            if failure.fallback {
                return read_instances_in_region_fallback(profile, region);
            }
            return Err(failure.message);
        }
    };
}

/// Read every region's standing machines side by side and answer rows and unread regions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function searchAwsRegions({ regions }): Promise<{ found; unread }> { ... }
/// ```
pub(crate) fn search_regions(
    context: &AwsHttpContext,
    profile: &str,
    regions: &[String],
) -> (Vec<AwsInstance>, Vec<(String, String)>) {
    let next_index: AtomicUsize = AtomicUsize::new(0);
    let slots: Mutex<Vec<Option<Result<Vec<AwsInstance>, String>>>> =
        Mutex::new(regions.iter().map(|_region| return None).collect());
    let workers: usize = regions.len().min(MAX_AT_ONCE).max(1);
    thread::scope(|scope| {
        for _worker in 0..workers {
            scope.spawn(|| {
                loop {
                    let index: usize = next_index.fetch_add(1, Ordering::Relaxed);
                    let Some(region) = regions.get(index) else {
                        break;
                    };
                    let outcome: Result<Vec<AwsInstance>, String> =
                        read_instances_in_region(context, profile, region.as_str());
                    let mut held = slots
                        .lock()
                        .unwrap_or_else(|error| return error.into_inner());
                    held[index] = Some(outcome);
                }
                return;
            });
        }
    });
    let per_region: Vec<Option<Result<Vec<AwsInstance>, String>>> = slots
        .into_inner()
        .unwrap_or_else(|error| return error.into_inner());
    let mut found: Vec<AwsInstance> = Vec::new();
    let mut unread: Vec<(String, String)> = Vec::new();
    for (index, slot) in per_region.into_iter().enumerate() {
        let Some(outcome) = slot else {
            continue;
        };
        match outcome {
            Ok(machines) => found.extend(machines),
            Err(reason) => {
                let region_name: String = match regions.get(index) {
                    Some(region) => region.clone(),
                    None => String::from("a region"),
                };
                unread.push((region_name, reason));
            }
        }
    }
    return (found, unread);
}
