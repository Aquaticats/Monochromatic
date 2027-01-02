//! What:
//!     Runs the `aws` command for one Amazon read when today's direct HTTPS path
//!     falls back to the command after an unreadable or unanswered answer.
//! Why:
//!     Today's `readAws` hands a failure the direct path cannot serve to the `aws` command,
//!     and the listing must print the same rows or failure words as that path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/read-aws.ts, runner.ts and machine-answers.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     Every `aws` call receives who asked's environment and attempts setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the JSON value type the CLI answer parses into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling a struct deriving `Deserialize` refuses an unknown shape with its own error.
/// Why:
///     The `aws` command prints the CLI's JSON shape,
/// whose fields are read by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the shared runner and missing-program sentence.
/// What:
///     `run_program_for` starts `aws` with who asked's environment,
/// working folder and today's deadline,
/// and `missing_program_sentence` words a missing program.
///     Their sibling is today's `runProviderCommand`.
/// Why:
///     A fallback read has the same deadline and failure fields as every other program call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runProviderCommand } from './run-provider-command.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    missing_program_sentence,
    run_program_for,
};

/// Import the failure wording and deadline reader.
use crate::aws::aws_requests::aws_http_failures::{
    aws_failure_of,
    configured_deadline_ms,
};
/// Import the Amazon machine shape,
/// reservation shape,
/// merged listing and region-name check.
use crate::aws::aws_requests::aws_list_reading::{
    AwsInstance,
    InstancesListing,
    Reservation,
    is_region_name,
};

/// Advice shown when the `aws` command cannot be found or started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_REMEDY = 'The aws backend needs the AWS CLI version 2 (`aws`) on PATH, or MVM_AWS_COMMAND set to a JSON array naming it (for example ["aws"]).';
/// ```
const AWS_REMEDY: &str = "The aws backend needs the AWS CLI version 2 (`aws`) on PATH, or MVM_AWS_COMMAND set to a JSON array naming it (for example [\"aws\"]).";

/// Environment variable naming how many times the CLI sends a throttled request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLI_ATTEMPTS_ENV = 'AWS_MAX_ATTEMPTS';
/// ```
const CLI_ATTEMPTS_ENV: &str = "AWS_MAX_ATTEMPTS";

/// Attempts mvm lets the AWS CLI make when the environment names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_CALL_ATTEMPTS = 10;
/// ```
const AWS_CALL_ATTEMPTS: &str = "10";

/// Region whose endpoint asks which regions are enabled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_ACCOUNT_REGION = 'us-east-1';
/// ```
const AWS_ACCOUNT_REGION: &str = "us-east-1";

/// Tag values of one JSON machine record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tagOf = (record, key) => (record.Tags ?? []).find(t => t.Key === key)?.Value ?? '';
/// ```
fn tag_of_json(
    value: &Value,
    key: &str,
) -> String {
    let Some(tags) = value.get("Tags").and_then(Value::as_array) else {
        return String::new();
    };
    for tag in tags {
        let Some(object) = tag.as_object() else {
            continue;
        };
        let same_key: bool = object
            .get("Key")
            .and_then(Value::as_str)
            .map(|text| {
                return text == key;
            })
            .unwrap_or(false);
        if same_key {
            return object
                .get("Value")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
        }
    }
    return String::new();
}

/// Run one `aws` read and answer the parsed JSON it printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runAwsJson({ args, profile, region, what }): Promise<unknown> { ... }
/// ```
pub(crate) fn run_aws_json(
    who: &WhoAsked,
    args: &[String],
    profile: &str,
    region: &str,
    what: &str,
) -> Result<Value, String> {
    let deadline_ms: u64 = configured_deadline_ms(who);
    let mut full: Vec<String> = Vec::with_capacity(args.len() + 8);
    full.extend(args.iter().cloned());
    full.push(String::from("--profile"));
    full.push(profile.to_owned());
    full.push(String::from("--region"));
    full.push(region.to_owned());
    full.push(String::from("--output"));
    full.push(String::from("json"));
    full.push(String::from("--no-cli-pager"));
    let words: Vec<&str> = full.iter().map(String::as_str).collect();
    let configured_attempts: &str = who.environment_text(CLI_ATTEMPTS_ENV).unwrap_or_default();
    let mut env_entries: Vec<(&str, &str)> = Vec::new();
    if configured_attempts.is_empty() {
        env_entries.push((CLI_ATTEMPTS_ENV, AWS_CALL_ATTEMPTS));
    }
    let answer = match run_program_for(
        who,
        "aws",
        &[],
        words.as_slice(),
        env_entries.as_slice(),
        Option::None,
        Some(deadline_ms),
    ) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err(missing_program_sentence("aws", AWS_REMEDY));
            }
            return Err(error.to_string());
        }
    };
    if answer.timed_out {
        return Err(format!(
            "aws {what} did not finish before its {deadline_ms}ms deadline; set MVM_AWS_CALL_DEADLINE_MS to give it longer"
        ));
    }
    if answer.status != Some(0) {
        let (message, _answer_itself) =
            aws_failure_of(profile, answer.stderr.as_str(), answer.status, what, false);
        return Err(message);
    }
    return match serde_json::from_str::<Value>(answer.stdout.as_str()) {
        Ok(parsed) => Ok(parsed),
        Err(_) => Err(format!("aws {what} printed something that is not JSON")),
    };
}

/// Read the enabled regions through the `aws` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readRegionsThroughAws(profile): Promise<string[]> { ... }
/// ```
pub(crate) fn read_regions_fallback(
    who: &WhoAsked,
    profile: &str,
) -> Result<Vec<String>, String> {
    let what: String = format!("ec2 describe-regions in {AWS_ACCOUNT_REGION}");
    let args: Vec<String> = vec![String::from("ec2"), String::from("describe-regions")];
    let value: Value = run_aws_json(
        who,
        args.as_slice(),
        profile,
        AWS_ACCOUNT_REGION,
        what.as_str(),
    )?;
    let Some(regions) = value.get("Regions").and_then(Value::as_array) else {
        return Err(String::from(
            "aws ec2 describe-regions answered no list named Regions",
        ));
    };
    let mut names: Vec<String> = Vec::new();
    for record in regions {
        let Some(name) = record.get("RegionName").and_then(Value::as_str) else {
            continue;
        };
        if is_region_name(name) {
            names.push(name.to_owned());
        }
    }
    if names.is_empty() {
        return Err(String::from("aws ec2 describe-regions named no region"));
    }
    names.sort();
    return Ok(names);
}

/// Read one region's standing machines through the `aws` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readInstancesThroughAws(profile, region): Promise<AwsInstance[]> { ... }
/// ```
pub(crate) fn read_instances_fallback(
    who: &WhoAsked,
    profile: &str,
    region: &str,
    filters: &[(String, Vec<String>)],
) -> Result<InstancesListing, String> {
    let what: String = format!("ec2 describe-instances in {region}");
    let mut args: Vec<String> = vec![
        String::from("ec2"),
        String::from("describe-instances"),
        String::from("--filters"),
    ];
    for (name, values) in filters {
        args.push(format!("Name={name},Values={}", values.join(",")));
    }
    let value: Value = run_aws_json(who, args.as_slice(), profile, region, what.as_str())?;
    let Some(reservations) = value.get("Reservations").and_then(Value::as_array) else {
        return Err(String::from(
            "aws ec2 describe-instances answered no list named Reservations",
        ));
    };
    let mut parsed_reservations: Vec<Reservation> = Vec::with_capacity(reservations.len());
    for reservation in reservations {
        let Some(instances) = reservation.get("Instances").and_then(Value::as_array) else {
            return Err(String::from(
                "aws ec2 describe-instances answered no list named Instances",
            ));
        };
        let mut machines: Vec<AwsInstance> = Vec::new();
        for record in instances {
            let Some(object) = record.as_object() else {
                continue;
            };
            let id: String = object
                .get("InstanceId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let full_name: String = tag_of_json(record, "Name");
            if id.is_empty() || !full_name.starts_with("mvm-") {
                continue;
            }
            let cores: Option<f64> = object
                .get("CpuOptions")
                .and_then(|cpu| {
                    return cpu.get("CoreCount");
                })
                .and_then(Value::as_f64);
            let threads: Option<f64> = object
                .get("CpuOptions")
                .and_then(|cpu| {
                    return cpu.get("ThreadsPerCore");
                })
                .and_then(Value::as_f64);
            let vcpus: Option<f64> = match (cores, threads) {
                (Some(core_count), Some(thread_count)) => Some(core_count * thread_count),
                _ => None,
            };
            let ends_text: String = tag_of_json(record, "mvm-ends-at");
            let ends_at: Option<String> = if ends_text.is_empty() {
                None
            } else {
                Some(ends_text)
            };
            let state: String = object
                .get("State")
                .and_then(|found| {
                    return found.get("Name");
                })
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let zone: String = object
                .get("Placement")
                .and_then(|found| {
                    return found.get("AvailabilityZone");
                })
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            machines.push(AwsInstance {
                id,
                name: full_name["mvm-".len()..].to_owned(),
                region: region.to_owned(),
                state,
                zone,
                vcpus,
                ends_at,
            });
        }
        parsed_reservations.push(Reservation {
            instances: Some(machines),
        });
    }
    return Ok(InstancesListing {
        reservations: Some(parsed_reservations),
    });
}
