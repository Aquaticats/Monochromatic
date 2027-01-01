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
/// Import the filesystem-agnostic hasher that makes one client token.
use std::{
    collections::hash_map::RandomState,
    hash::{
        BuildHasher,
        Hasher,
    },
};

/// Import the JSON value type for accepted answers.
use serde_json::Value;

/// Import the machine reads' warning call.
use crate::aws_destroy_answer::aws_destroy_machine_reads::{
    MAX_ATTEMPTS,
    warn_fallback,
};
/// Import the `aws` command JSON runner.
use crate::aws_requests::aws_fallback_reads::run_aws_json;
/// Import the failure wording.
use crate::aws_requests::aws_http_failures::no_answer_error;
/// Import the request context.
use crate::aws_requests::aws_http_requests::AwsHttpContext;
/// Import today's `encodeURIComponent` for one path segment.
use crate::gcloud_https_pages::encode_component;
/// Import the system clock.
use crate::gcloud_sizes_folders::system_clock_ms;

/// The scheduler list read's failure before it falls back to the `aws` command.
const GET_WITH_BODY_FAILURE: &str = "Request with GET/HEAD method cannot have body.";

/// Make one random client token in UUID form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// randomUUID();
/// ```
fn random_uuid() -> String {
    let mut one = RandomState::new().build_hasher();
    one.write_u64(system_clock_ms() as u64);
    one.write_u32(std::process::id());
    let mut two = RandomState::new().build_hasher();
    two.write_u64(system_clock_ms() as u64);
    two.write_u32(std::process::id());
    let mut bytes: [u8; 16] = [0; 16];
    bytes[..8].copy_from_slice(one.finish().to_le_bytes().as_slice());
    bytes[8..].copy_from_slice(two.finish().to_le_bytes().as_slice());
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

/// List the schedules mvm made in one region through the `aws` command,
/// as today's fallback does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function awsSchedules(region) { return textsOfList({ field: 'Name', key: 'Schedules', value: await readAws({ args: ['scheduler','list-schedules','--name-prefix','mvm-'], region }), what: 'scheduler list-schedules' }); }
/// ```
fn list_schedules(
    profile: &str,
    region: &str,
) -> Result<Vec<String>, String> {
    let what: String = format!("scheduler list-schedules in {region}");
    // What: the failure today's direct GET ends with before it falls back.
    // Why:  the warning repeats that failure exactly as today's logger prints it.
    let direct_failure: String = no_answer_error(profile, GET_WITH_BODY_FAILURE, what.as_str());
    warn_fallback(what.as_str(), direct_failure.as_str());
    let args: Vec<String> = vec![
        String::from("scheduler"),
        String::from("list-schedules"),
        String::from("--name-prefix"),
        String::from("mvm-"),
    ];
    let value: Value = run_aws_json(args.as_slice(), profile, region, what.as_str())?;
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
            let listed: Vec<String> = list_schedules(profile, region)?;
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
