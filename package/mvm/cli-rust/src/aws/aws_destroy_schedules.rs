//! What:
//!     Lists and deletes this machine's schedules,
//!     and extracts the machine name a schedule name was made for.
//! Why:
//!     Schedule cleanup carries one client token across retries and treats a gone schedule as removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/{machine-end,destroy}.ts
//! ```

/// Import the sleep call between two attempts.
use std::thread;
/// Import the clock span type for those pauses.
use std::time::Duration;

/// Import the JSON value type for accepted answers.
use serde_json::Value;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     Schedule fallbacks run `aws` and warn for who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the machine reads' warning call.
use crate::aws::aws_destroy_answer::aws_destroy_machine_reads::{
    MAX_ATTEMPTS,
    warn_fallback,
};
/// Import the `aws` command JSON runner.
use crate::aws::aws_requests::aws_fallback_reads::run_aws_json;
/// Import the direct read failure shape.
use crate::aws::aws_requests::aws_http_failures::AwsQueryFailure;
/// Import the request context.
use crate::aws::aws_requests::aws_http_requests::AwsHttpContext;
/// Import today's form encoding for query values.
use crate::aws::aws_requests::aws_list_requests::form_encode;
/// Import the shared operating system random bytes helper.
use crate::files_and_records_of_this_computer::os_random_bytes::sixteen_random_bytes;
/// Import today's `encodeURIComponent` for one path segment.
use crate::reading_words_and_printing::encoding_a_url_path_segment::encode_component;

/// Prefix every mvm schedule name carries.
const VM_PREFIX: &str = "mvm-";

/// Make one random client token in UUID form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// randomUUID();
/// ```
fn random_uuid() -> String {
    let mut bytes: [u8; 16] = sixteen_random_bytes();
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes
        .iter()
        .map(|byte| {
            return format!("{byte:02x}");
        })
        .collect();
    return format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    );
}

/// Remove one schedule by name as today's `deleteEndSchedule` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function deleteEndSchedule({ region, schedule }) { try { await tellWriteAws({ args: ['scheduler','delete-schedule','--name', schedule], region }); return true; } catch (error) { if (!isRefusedWith({ code: 'ResourceNotFoundException', error })) throw error; return false; } }
/// ```
fn delete_end_schedule(
    context: &AwsHttpContext,
    region: &str,
    schedule: &str,
) -> Result<bool, String> {
    // What: the encoded schedule path and one client token for every attempt.
    // Why:  today's delete repeats the same token on every attempt.
    let path_suffix: String = format!("/schedules/{}", encode_component(schedule));
    let query: String = format!("clientToken={}", random_uuid());
    let what: String = format!("scheduler delete-schedule in {region}");
    let mut attempt: u32 = 1;
    loop {
        match context.send_rest_json_delete(
            region,
            "DeleteSchedule",
            path_suffix.as_str(),
            query.as_str(),
            what.as_str(),
        ) {
            Ok(text) => {
                // What: whether the accepted body is empty or JSON today's parser accepts.
                // Why:  an unreadable body is retried with the same token.
                let accepted: bool =
                    text.trim().is_empty() || serde_json::from_str::<Value>(text.as_str()).is_ok();
                if accepted {
                    return Ok(true);
                }
                if attempt < MAX_ATTEMPTS {
                    thread::sleep(Duration::from_millis(context.pause_ms(attempt)));
                    attempt += 1;
                    continue;
                }
                return Err(format!(
                    "aws {what} accepted the request and answered something that is not JSON"
                ));
            }
            Err(failure) => {
                // What: whether Amazon refused because the schedule was already gone.
                // Why:  one that already ran removed itself, which is as asked.
                if failure.refused_code == "ResourceNotFoundException" && !failure.uncertain {
                    return Ok(false);
                }
                return Err(failure.message);
            }
        }
    }
}

/// The machine name a schedule's name was made for,
/// or empty text for a name of another shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineOfSchedule(schedule) { return schedule.startsWith('mvm-') ? schedule.slice(4, -(8 + 1)) : ''; }
/// ```
fn machine_of_schedule(schedule: &str) -> String {
    let Some(rest) = schedule.strip_prefix("mvm-") else {
        return String::new();
    };
    // What: the bytes before the hyphen and the eight id characters.
    // Why:  JavaScript's negative slice end yields empty text when the string is too short.
    if rest.len() <= 9 {
        return String::new();
    }
    return rest[..rest.len() - 9].to_owned();
}

/// Read one region's schedule names over HTTPS,
/// following pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listAwsSchedules({ namePrefix: 'mvm-', region }) { return await followPages({ ask: async ({ token }) => askJson({ method: 'GET', operation: 'ListSchedules', path: '/schedules', protocol: 'rest-json', query: ..., region, service: 'scheduler', what }), firstPageKeys: [], resultKeys: ['Schedules'], what }); }
/// ```
fn list_schedules_direct(
    context: &AwsHttpContext,
    region: &str,
    prefix: &str,
    what: &str,
) -> Result<Vec<String>, AwsQueryFailure> {
    let mut names: Vec<String> = Vec::new();
    let mut saw_schedules: bool = false;
    let mut token: Option<String> = None;
    let mut previous: Option<String> = None;
    loop {
        // What: the query of this page.
        // Why:  every page asks only this prefix and carries its own token.
        let mut query: String = format!("NamePrefix={}", form_encode(prefix));
        if let Some(next) = token.as_deref() {
            query.push_str(format!("&NextToken={}", form_encode(next)).as_str());
        }
        // What: the direct answer text,
        // or the failure carrying whether today's program falls back.
        // Why:  this read falls back to the `aws` program only on failures it does.
        let text: String = match context.send_rest_json_get(
            region,
            "ListSchedules",
            "/schedules",
            query.as_str(),
            what,
        ) {
            Ok(found) => found,
            Err(failure) => {
                return Err(AwsQueryFailure {
                    message: failure.message,
                    fallback: failure.fallback,
                });
            }
        };
        // What: the parsed JSON page.
        // Why:  an answer that is not JSON is a failure today's reader falls back on.
        let page: Value = match serde_json::from_str::<Value>(text.as_str()) {
            Ok(found) => found,
            Err(_) => {
                return Err(AwsQueryFailure {
                    message: format!("aws {what} printed something that is not JSON"),
                    fallback: true,
                });
            }
        };
        if let Some(entries) = page.get("Schedules").and_then(Value::as_array) {
            saw_schedules = true;
            for entry in entries {
                if let Some(name) = entry.get("Name").and_then(Value::as_str)
                    && !name.is_empty()
                {
                    names.push(name.to_owned());
                }
            }
        }
        // What: the non-empty next page token when the page carries one.
        // Why:  paging ends when it is absent or empty.
        let next_token: Option<String> = page
            .get("NextToken")
            .and_then(Value::as_str)
            .filter(|next| return !next.is_empty())
            .map(str::to_owned);
        let Some(next) = next_token else {
            if !saw_schedules {
                return Err(AwsQueryFailure {
                    message: String::from(
                        "aws scheduler list-schedules answered no list named Schedules",
                    ),
                    fallback: false,
                });
            }
            return Ok(names);
        };
        if previous.as_deref() == Some(next.as_str()) {
            return Err(AwsQueryFailure {
                message: format!("aws {what} answered the same next page token twice"),
                fallback: true,
            });
        }
        previous = Some(next.clone());
        token = Some(next);
    }
}

/// List the schedules mvm made in one region directly or through the `aws` command when today's program falls back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function awsSchedules(region) { return textsOfList({ field: 'Name', key: 'Schedules', value: await readAws({ args: ['scheduler','list-schedules','--name-prefix','mvm-'], region }), what: 'scheduler list-schedules' }); }
/// ```
fn list_schedules(
    who: &WhoAsked,
    context: &AwsHttpContext,
    profile: &str,
    region: &str,
) -> Result<Vec<String>, String> {
    let what: String = format!("scheduler list-schedules in {region}");
    let names: Vec<String> = match list_schedules_direct(context, region, VM_PREFIX, what.as_str())
    {
        Ok(found) => found,
        Err(failure) => {
            if !failure.fallback {
                return Err(failure.message);
            }
            warn_fallback(who, what.as_str(), failure.message.as_str());
            return list_schedules_fallback(who, profile, region, what.as_str());
        }
    };
    return Ok(names);
}

/// List the schedules mvm made in one region through the `aws` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function awsSchedulesFallback(region) { return textsOfList({ field: 'Name', key: 'Schedules', value: await runAws({ args: ['scheduler','list-schedules','--name-prefix','mvm-'], region }), what: 'scheduler list-schedules' }); }
/// ```
fn list_schedules_fallback(
    who: &WhoAsked,
    profile: &str,
    region: &str,
    what: &str,
) -> Result<Vec<String>, String> {
    let args: Vec<String> = vec![
        String::from("scheduler"),
        String::from("list-schedules"),
        String::from("--name-prefix"),
        String::from(VM_PREFIX),
    ];
    let value: Value = run_aws_json(who, args.as_slice(), profile, region, what)?;
    let Some(schedules) = value.get("Schedules").and_then(Value::as_array) else {
        return Err(String::from(
            "aws scheduler list-schedules answered no list named Schedules",
        ));
    };
    let mut names: Vec<String> = Vec::new();
    for entry in schedules {
        let Some(name) = entry.get("Name").and_then(Value::as_str) else {
            continue;
        };
        if !name.is_empty() {
            names.push(name.to_owned());
        }
    }
    return Ok(names);
}

/// Remove every schedule of one machine name in one region.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeSchedules({ name, region, schedule }) { const schedules = schedule === undefined ? (await awsSchedules(region)).filter((c) => machineOfSchedule(c) === name) : [schedule]; const stood = await Promise.all(schedules.map((c) => deleteEndSchedule({ region, schedule: c }))); return stood.filter(Boolean).length; }
/// ```
pub(crate) fn remove_schedules(
    who: &WhoAsked,
    context: &AwsHttpContext,
    profile: &str,
    name: &str,
    region: &str,
    known: Option<&str>,
) -> Result<usize, String> {
    let schedules: Vec<String> = match known {
        Some(schedule) => vec![schedule.to_owned()],
        None => {
            // What: every schedule the region listed,
            // narrowed to the ones this machine name made.
            // Why:  another machine's schedule stays.
            let listed: Vec<String> = list_schedules(who, context, profile, region)?;
            let mut matching: Vec<String> = Vec::new();
            for candidate in listed {
                if machine_of_schedule(candidate.as_str()) == name {
                    matching.push(candidate);
                }
            }
            matching
        }
    };
    let mut stood: usize = 0;
    for schedule in schedules {
        if delete_end_schedule(context, region, schedule.as_str())? {
            stood += 1;
        }
    }
    return Ok(stood);
}
