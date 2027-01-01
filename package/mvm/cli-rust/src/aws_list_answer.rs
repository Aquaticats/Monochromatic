//! What:
//!     Answers `mvm --backend aws list` and its `ls` alias from Amazon EC2's signed HTTPS reads,
//!     printing today's rows,
//!     errors and exit status without starting Node.
//! Why:
//!     The listing reads the profile's cached Identity Center role credentials,
//!     the enabled regions,
//!     every standing machine and the local records for memory and worktrees,
//!     and hands the call over before any request when today's program would use another sign-in,
//!     write a cache or read a record this program does not know.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts and backend/aws/list.ts
//! ```

/// Import clap's parsed option values of the `list` command.
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
use crate::gcloud_sizes_settings::SizesAnswer;

/// Import the two hand-over checks shared with the other listings.
use crate::beam_list_command::{
    names_host,
    names_verbose,
};

/// Import the shared provider-record read and worktree lookup.
use crate::reading_provider_records_for_a_listing::worktrees_for_listing;

/// Import the Amazon profile and cached role-credential readers.
use crate::aws_list_answer::aws_credentials::{
    aws_command_is_stand_in,
    aws_profile,
    read_cached_credentials,
};
/// Import the Amazon HTTP context builder.
use crate::aws_list_answer::aws_http_requests::{
    AwsHttpContext,
    build_context,
};
/// Import the Amazon machine shape and XML readers.
use crate::aws_list_answer::aws_list_reading::AwsInstance;
/// Import the region and machine requests.
use crate::aws_list_answer::aws_list_requests::{
    read_regions,
    search_regions,
};
/// Import the local machine records.
use crate::aws_list_answer::aws_local_records::{
    LocalRecord,
    read_machine_records,
};
/// Import the shared row printer.
/// What:
///     `show_rows` formats today's listing rows and side lines.
///     Its sibling is the record the shared printer reads.
/// Why:
///     Amazon's rows use the same printer as every other provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showRows } from './list-command.ts';
/// ```
use crate::beam_list_display::show_rows;
/// Import the shared machine record and its name prefix.
use crate::beam_list_reading::{
    Machine,
    VM_PREFIX,
};
/// Import the map of local records by machine name.
use std::collections::HashMap;

/// The credential-cache reader.
mod aws_credentials;
/// The `aws` command fallback reads.
mod aws_fallback_reads;
/// The failure wording and retry classification.
mod aws_http_failures;
/// The signed HTTP requests,
/// retries and error mapping.
mod aws_http_requests;
/// The region and instance XML readers and local records.
mod aws_list_reading;
/// The region requests and concurrent fan-out.
mod aws_list_requests;
/// The local machine record reader.
mod aws_local_records;
/// The Amazon signature module.
mod aws_signature;
/// The masking and profile wording module.
mod aws_text_masking;
/// The XML tree and refusal reader.
mod aws_xml_reading;

/// Provider word this listing's sweep belongs to.
const AWS_PROVIDER: &str = "aws";

/// Build today's refusal answer for a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
fn refusal(message: String) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("mvm: {message}\n"),
        status: 1,
    };
}

/// Build one printed row from a machine and the local records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rowOf(machine): Promise<VmInfo> { const record = await readAwsRecord(machine.name); const memoryGiB = record !== NO_AWS_RECORD && record.instanceId === machine.id ? record.memoryGiB : undefined; return { identifier: machine.id, name: machine.name, region: machine.zone === '' ? machine.region : machine.zone, state: machine.state, ...(memoryGiB === undefined ? {} : { memoryGiB }), ...(machine.endsAt === undefined ? {} : { terminatesAt: machine.endsAt }), ...(machine.vcpus === undefined ? {} : { vcpus: machine.vcpus }) }; }
/// ```
fn row_of(
    machine: &AwsInstance,
    records: &HashMap<String, LocalRecord>,
) -> Machine {
    let memory_gib: Option<f64> = match records.get(machine.name.as_str()) {
        Some(record) => match record.instance_id.as_deref() {
            Some(id) if id == machine.id.as_str() => record.memory_gib,
            _ => None,
        },
        None => None,
    };
    let region: String = if machine.zone.is_empty() {
        machine.region.clone()
    } else {
        machine.zone.clone()
    };
    return Machine {
        full_name: format!("{VM_PREFIX}{}", machine.name),
        status: machine.state.clone(),
        region: Some(region),
        terminates_at: machine.ends_at.clone(),
        vcpus: machine.vcpus,
        memory_gib,
        reason: None,
        provider: None,
        owner: None,
        identifier: Some(machine.id.clone()),
    };
}

/// Answer a `list` or `ls` call on the Amazon backend,
/// or ask for a hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerAwsList(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    let prefix: Option<String> = matches.get_one::<String>("prefix").cloned();
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    if aws_command_is_stand_in() {
        return SizesAnswer::HandOver;
    }
    let Some(worktrees) = worktrees_for_listing(AWS_PROVIDER) else {
        return SizesAnswer::HandOver;
    };
    let profile: String = aws_profile();
    let Some(credentials) = read_cached_credentials(profile.as_str()) else {
        return SizesAnswer::HandOver;
    };
    let Some(context): Option<AwsHttpContext> = build_context(credentials, profile.clone()) else {
        return SizesAnswer::HandOver;
    };
    let Some(records) = read_machine_records() else {
        return SizesAnswer::HandOver;
    };
    let regions: Vec<String> = match read_regions(&context, profile.as_str()) {
        Ok(found) => found,
        Err(message) => return refusal(message),
    };
    let (found, unread) = search_regions(&context, profile.as_str(), regions.as_slice());
    let mut rows: Vec<Machine> = Vec::with_capacity(found.len());
    for machine in found.iter() {
        rows.push(row_of(machine, &records));
    }
    let complete: bool = unread.is_empty();
    let (stdout, rows_stderr) =
        match show_rows(rows.as_slice(), prefix.as_deref(), complete, &worktrees) {
            Ok(printed) => printed,
            Err(message) => return refusal(message),
        };
    if !complete {
        let unread_regions: Vec<String> = unread
            .iter()
            .map(|entry| {
                return entry.0.clone();
            })
            .collect();
        let unavailable: String = format!("AWS regions {}", unread_regions.join(", "));
        let summary: String = format!(
            "VM listing incomplete. Could not read {unavailable}. Additional machines may exist. Retry the listing before relying on a name being free."
        );
        let message: String = if prefix.is_some() {
            summary
        } else {
            let reasons: Vec<String> = unread
                .iter()
                .map(|entry| {
                    return entry.1.clone();
                })
                .collect();
            format!("{summary} {}", reasons.join("; "))
        };
        return SizesAnswer::Answered {
            stdout,
            stderr: format!("{rows_stderr}mvm: {message}\n"),
            status: 1,
        };
    }
    return SizesAnswer::Answered {
        stdout,
        stderr: rows_stderr,
        status: 0,
    };
}
