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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     Region and machine reads that fall back to `aws` start it for who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the `aws` command fallback readers.
use crate::aws::aws_requests::aws_fallback_reads::{
    read_instances_fallback,
    read_regions_fallback,
};
/// Import the direct-failure shape.
use crate::aws::aws_requests::aws_http_failures::AwsQueryFailure;
/// Import the request context.
use crate::aws::aws_requests::aws_http_requests::AwsHttpContext;
/// Import the answer readers and machine records.
use crate::aws::aws_requests::aws_list_reading::{
    AwsInstance,
    InstancesListing,
    Reservation,
    instances_of_listing,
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
pub(crate) fn form_encode(value: &str) -> String {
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
pub(crate) fn query_body(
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

/// Build the numbered query parameters of one read's filters and optional page token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filterParams = (filters) => filters.flatMap((filter, index) => [[`Filter.${index + 1}.Name`, filter.name], ...filter.values.map((value, i) => [`Filter.${index + 1}.Value.${i + 1}`, value])]);
/// ```
pub(crate) fn filter_params(
    filters: &[(String, Vec<String>)],
    token: Option<&str>,
) -> Vec<(String, String)> {
    let mut params: Vec<(String, String)> = Vec::new();
    for (index, (name, values)) in filters.iter().enumerate() {
        let number: usize = index + 1;
        params.push((format!("Filter.{number}.Name"), name.clone()));
        for (value_index, value) in values.iter().enumerate() {
            params.push((
                format!("Filter.{number}.Value.{}", value_index + 1),
                value.clone(),
            ));
        }
    }
    if let Some(next) = token {
        params.push((String::from("NextToken"), next.to_owned()));
    }
    return params;
}

/// The filters today's standing-machine read asks for one name or every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standingFilters = (name) => [{ name: 'tag:mvm', values: ['true'] }, { name: 'instance-state-name', values: STANDING_STATES }, ...(name === undefined ? [] : [{ name: 'tag:Name', values: [`mvm-${name}`] }])];
/// ```
pub(crate) fn standing_filters(name: Option<&str>) -> Vec<(String, Vec<String>)> {
    let mut filters: Vec<(String, Vec<String>)> = vec![
        (String::from("tag:mvm"), vec![String::from("true")]),
        (
            String::from("instance-state-name"),
            STANDING_STATES
                .iter()
                .map(|state| {
                    return (*state).to_owned();
                })
                .collect(),
        ),
    ];
    if let Some(asked) = name {
        filters.push((String::from("tag:Name"), vec![format!("mvm-{asked}")]));
    }
    return filters;
}

/// Read the enabled regions from Amazon,
/// sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readRegions(): Promise<string[]> { return regionNamesOf(await readAws({ args: ['ec2', 'describe-regions'], region: 'us-east-1' })); }
/// ```
pub(crate) fn read_regions(
    who: &WhoAsked,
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
                return read_regions_fallback(who, profile);
            }
            return Err(failure.message);
        }
    };
    return match region_names_of(text.as_str(), what.as_str()) {
        Ok(names) => Ok(names),
        Err(_) => read_regions_fallback(who, profile),
    };
}

/// Read every standing machine of one region,
/// following pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readInstancesInRegion(region): Promise<AwsInstance[]> { ... }
/// ```
pub(crate) fn read_instances_direct(
    context: &AwsHttpContext,
    region: &str,
    filters: &[(String, Vec<String>)],
) -> Result<InstancesListing, AwsQueryFailure> {
    let what: String = format!("ec2 describe-instances in {region}");
    let mut reservations: Vec<Reservation> = Vec::new();
    let mut saw_reservations: bool = false;
    let mut token: Option<String> = None;
    let mut previous: Option<String> = None;
    loop {
        let params: Vec<(String, String)> = filter_params(filters, token.as_deref());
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
            return Ok(InstancesListing {
                reservations: if saw_reservations {
                    Some(reservations)
                } else {
                    None
                },
            });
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
    who: &WhoAsked,
    context: &AwsHttpContext,
    profile: &str,
    region: &str,
    filters: &[(String, Vec<String>)],
) -> Result<Vec<AwsInstance>, String> {
    return match read_instances_direct(context, region, filters) {
        Ok(listing) => instances_of_listing(listing),
        Err(failure) => {
            if failure.fallback {
                let listing: InstancesListing =
                    read_instances_fallback(who, profile, region, filters)?;
                return instances_of_listing(listing);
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
    who: &WhoAsked,
    context: &AwsHttpContext,
    profile: &str,
    regions: &[String],
    name: Option<&str>,
) -> (Vec<AwsInstance>, Vec<(String, String)>) {
    let filters: Vec<(String, Vec<String>)> = standing_filters(name);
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
                    let outcome: Result<Vec<AwsInstance>, String> = read_instances_in_region(
                        who,
                        context,
                        profile,
                        region.as_str(),
                        filters.as_slice(),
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
