#![cfg(unix)]
//! What:
//!     Answers `mvm --backend aws destroy <name>` and its hidden `rm` alias
//!     from Amazon EC2's signed requests,
//!     the schedule and launch-template removals,
//!     and today's local record and host-folder removals,
//!     printing today's lines and exit status without starting Node.
//! Why:
//!     The plain destroy finds the machine in its recorded region or in every enabled region,
//!     terminates it and waits until Amazon says each id terminated,
//!     removes its schedules and left launch templates,
//!     then settles the local records and folder in today's order.
//!     Every other form,
//!     such as `--all`,
//!     `--by id` (which is refused),
//!     an invalid name,
//!     a verbose call,
//!     a host alias,
//!     a stand-in `aws` command,
//!     stale credentials or a malformed record,
//!     is handed over or refused before any changing request goes out.
//!
//! The order is today's TypeScript order in `package/mvm/cli/src/backend/aws/destroy.ts`:
//! the name check and machine record read,
//! the recorded region's search then every enabled region's search when it did not answer the question,
//! one terminate request and a wait per region,
//! the schedule and launch-template removals,
//! the unread-region refusal,
//! then the machine record,
//! provider record and host folder removal,
//! the no-machine refusal and the final info line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/destroy.ts
//! ```

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word and the `--all` and `--by` options were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     Destroy reads its settings,
/// records,
/// sign-in files and home from who asked and prints its lines to who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when destroy answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the two hand-over checks shared with the other commands.
/// What:
///     `names_verbose` and `names_host` spot a verbose failure or host alias before `--`.
///     Their sibling is the logger destination check.
/// Why:
///     Today's program answers those calls differently,
///     so they hand over first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostAliasForKind } from './backend/host-backend-kind.ts';
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the shared destroy checks.
/// What:
///     `logging_differs_from_plain_for` spots another logger level or destination,
///     `home_folder_for` finds who asked's home,
///     and `machine_folder` builds the machine's folder under the vms directory.
///     Their sibling is the AWS name and folder check.
/// Why:
///     Every case that is not plain is handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loggingDiffersFromPlain } from './backend/logger-switches.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    home_folder_for,
    logging_differs_from_plain_for,
    machine_folder,
};

/// Import the provider-record folder finder shared with the listing commands.
/// What:
///     `provider_records_dir_for` answers the trimmed `MVM_PROVIDER_RECORDS_DIR` override or the folder under who asked's home.
///     Its sibling is the AWS folder finder.
/// Why:
///     An unresolvable folder is handed over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { providerRecordsDir } from './backend/provider-record-types.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::provider_records_dir_for;

/// Import the Amazon sign-in and stand-in checks.
/// What:
///     `aws_command_is_stand_in` sees a configured `aws` command,
///     `aws_profile` reads the profile name,
///     and `read_cached_credentials` reads the fresh cached role credentials.
///     Their sibling is the cached credential file itself.
/// Why:
///     Today's destroy hands every request to a configured command and reads another sign-in itself,
///     so both cases hand over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { awsCommand } from './backend/aws/config.ts';
/// ```
use crate::aws::aws_requests::aws_credentials::{
    aws_command_is_stand_in,
    aws_profile,
    read_cached_credentials,
};
/// Import the Amazon HTTP context builder.
/// What:
///     `build_context` builds the shared client,
///     or nothing when the local stand-in address is not loopback.
///     Its sibling is the context that signs and sends requests.
/// Why:
///     A context that cannot be built is handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendAwsRequest } from './backend/aws/aws-request.ts';
/// ```
use crate::aws::aws_requests::aws_http_requests::build_context;
/// Import the Amazon machine row shape.
/// What:
///     `AwsInstance` holds one machine row's id,
///     name,
///     region and state.
///     Its sibling is the merged listing that joins reservations.
/// Why:
///     Destroy groups the found machines by region before terminating them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AwsInstance } from './backend/aws/machine-answers.ts';
/// ```
use crate::aws::aws_requests::aws_list_reading::AwsInstance;
/// Import the region and machine requests.
/// What:
///     `read_regions` reads the enabled regions and `search_regions` fans out ending machines by name.
///     Their sibling is the region reader that answers one region.
/// Why:
///     Destroy finds the named machines and their regions through the same reads as the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { searchAwsRegions } from './backend/aws/machines-found.ts';
/// ```
use crate::aws::aws_requests::aws_list_requests::{
    read_regions,
    search_regions,
};
/// Import the AWS data folder finder.
/// What:
///     `aws_data_dir` answers the `MVM_AWS_DATA_DIR` override or the folder under HOME.
///     Its sibling is the provider-record folder above.
/// Why:
///     The destroy reads and removes the machine record there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { awsDataDir } from './backend/aws/kept-on-this-computer.ts';
/// ```
use crate::aws::aws_requests::aws_local_records::aws_data_dir;
/// The machine reads,
/// terminate and wait calls.
/// What:
///     `aws_destroy_machine_reads` finds machines,
///     sends the terminate change,
///     and polls until Amazon says each machine terminated.
/// Why:
///     The wait and its retry rules stay apart from schedule and template cleanup.
#[path = "aws_destroy_machine_reads.rs"]
mod aws_destroy_machine_reads;
/// The local record reading and removal calls.
/// What:
///     `aws_destroy_records` reads the machine record,
///     removes the machine and provider records,
///     and removes the host folder unless it holds a local machine's records.
/// Why:
///     Every local file of the destroy lives together here.
#[path = "aws_destroy_records.rs"]
mod aws_destroy_records;
/// The schedule listing and deletion calls.
/// What:
///     `aws_destroy_schedules` lists a region's schedules and deletes this machine's own.
/// Why:
///     Schedule cleanup carries one client token across retries apart from the wait.
#[path = "aws_destroy_schedules.rs"]
mod aws_destroy_schedules;
/// The launch-template listing and deletion calls.
/// What:
///     `aws_destroy_templates` reads a region's templates and deletes the left ones of this name.
/// Why:
///     Template cleanup follows pages and filters by today's tag and name rule.
#[path = "aws_destroy_templates.rs"]
mod aws_destroy_templates;
/// The AWS destroy words and logger lines.
/// What:
///     `aws_destroy_text` builds every sentence and info or warning line the destroy prints.
/// Why:
///     Every word matches today's program after `mvm: `.
#[path = "aws_destroy_text.rs"]
mod aws_destroy_text;

/// Import the terminate and wait call.
use crate::aws::aws_destroy_answer::aws_destroy_machine_reads::terminate_region;
/// Import the local record reader and removal calls.
use crate::aws::aws_destroy_answer::aws_destroy_records::{
    AwsMachineRecord,
    RecordRead,
    folder_readable,
    read_machine_record,
    remove_cloud_machine_folder,
    remove_machine_record,
    remove_provider_record,
};
/// Import the schedule removal call.
use crate::aws::aws_destroy_answer::aws_destroy_schedules::remove_schedules;
/// Import the launch-template removal call.
use crate::aws::aws_destroy_answer::aws_destroy_templates::remove_left_templates;
/// Import the AWS destroy sentences and info line.
use crate::aws::aws_destroy_answer::aws_destroy_text::{
    aws_name_error,
    by_id_refusal,
    full_machine_name,
    no_machine_sentence,
    say_info,
    terminate_failure_sentence,
    unread_sentence,
};
/// Import the refusal answer builder.
/// What:
///     `refused` answers exit status one with one `mvm: ` line on standard error.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::refused;

/// Answer a `destroy` or `rm` call on the Amazon backend,
/// or ask for a hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerAwsDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word, or nothing for the `--all` form.
    // Why:  a sweep over every machine is handed over before Amazon starts.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    if matches.get_flag("all") {
        return SizesAnswer::HandOver;
    }
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    if logging_differs_from_plain_for(who) {
        return SizesAnswer::HandOver;
    }
    if let Some(reading) = matches.get_one::<String>("by") {
        if reading == "id" {
            return refused(by_id_refusal());
        }
        if reading != "name" {
            return SizesAnswer::HandOver;
        }
    }
    if let Some(message) = aws_name_error(name.as_str()) {
        return refused(message);
    }
    if aws_command_is_stand_in(who) {
        return SizesAnswer::HandOver;
    }
    // What: the home folder holding the host folder,
    // or nothing when who asked has none.
    // Why:  an unknown home cannot name the folder today's destroy removes.
    let Some(home) = home_folder_for(who) else {
        return SizesAnswer::HandOver;
    };
    let Some(records_dir) = provider_records_dir_for(who) else {
        return SizesAnswer::HandOver;
    };
    let Some(data_dir) = aws_data_dir(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the profile every AWS call names.
    // Why:  credentials are read for that profile.
    let profile: String = aws_profile(who);
    let Some(credentials) = read_cached_credentials(who, profile.as_str()) else {
        return SizesAnswer::HandOver;
    };
    let Some(context) = build_context(who, credentials, profile.clone()) else {
        return SizesAnswer::HandOver;
    };
    // What: what this computer keeps of the name,
    // or a refusal or hand-over from reading its file.
    // Why:  the record names the region to ask first and the schedule to remove.
    let record: Option<AwsMachineRecord> = match read_machine_record(data_dir.as_path(), name) {
        RecordRead::Absent => None,
        RecordRead::Present {
            record,
        } => Some(record),
        RecordRead::Refused {
            message,
        } => return refused(message),
        RecordRead::HandOver => return SizesAnswer::HandOver,
    };
    // What: the host folder today's destroy removes at the end.
    // Why:  an unreadable folder is handed over before any changing request.
    let folder = machine_folder(home.as_path(), name);
    if !folder_readable(folder.as_path()) {
        return SizesAnswer::HandOver;
    }
    // What: the region the record names, or empty text.
    // Why:  the destroy asks that region first for the machine.
    let recorded: String = match record.as_ref() {
        Some(found) => found.region.clone(),
        None => String::new(),
    };
    // What: what the recorded region holds of the name,
    // or empty when no record names one.
    // Why:  a machine there answers without listing every enabled region.
    let (near_found, near_unread): (Vec<AwsInstance>, Vec<(String, String)>) =
        if recorded.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            search_regions(
                who,
                &context,
                profile.as_str(),
                std::slice::from_ref(&recorded),
                Some(name.as_str()),
            )
        };
    // What: the machines every enabled region holds,
    // asked only when the record's region did not answer the question.
    // Why:  a missing or unread recorded region needs every enabled region asked.
    let (found_machines, unread): (Vec<AwsInstance>, Vec<(String, String)>) =
        if !near_found.is_empty() && near_unread.is_empty() {
            (near_found, near_unread)
        } else {
            let regions: Vec<String> = match read_regions(who, &context, profile.as_str()) {
                Ok(listed) => listed,
                Err(message) => return refused(message),
            };
            search_regions(
                who,
                &context,
                profile.as_str(),
                regions.as_slice(),
                Some(name.as_str()),
            )
        };
    // What: the found machines grouped by region,
    // in the order their regions first appear.
    // Why:  the terminate, wait and cleanup steps run region by region,
    // and today's info lines name the region.
    let mut groups: Vec<(String, Vec<&AwsInstance>)> = Vec::new();
    for machine in found_machines.iter() {
        let mut placed: bool = false;
        for (region, machines) in groups.iter_mut() {
            if *region == machine.region {
                machines.push(machine);
                placed = true;
                break;
            }
        }
        if !placed {
            groups.push((machine.region.clone(), vec![machine]));
        }
    }
    for (region, machines) in groups.iter() {
        for machine in machines.iter() {
            say_info(
                who,
                format!(
                    "terminating {} in {region}",
                    full_machine_name(machine.name.as_str())
                ),
            );
        }
    }
    // What: why each region did not confirm its machines terminated.
    // Why:  today's program collects every region's failure before refusing once.
    let mut failures: Vec<String> = Vec::new();
    for (region, machines) in groups.iter() {
        let mut ids: Vec<String> = Vec::with_capacity(machines.len());
        for machine in machines.iter() {
            ids.push(machine.id.clone());
        }
        match terminate_region(
            who,
            &context,
            profile.as_str(),
            region.as_str(),
            ids.as_slice(),
        ) {
            Ok(()) => {}
            Err(message) => failures.push(message),
        }
    }
    if !failures.is_empty() {
        return refused(terminate_failure_sentence(failures.as_slice()));
    }
    // What: the regions whose schedules and templates may name this machine.
    // Why:  each found region and the recorded one are cleaned in that order.
    let mut clean_regions: Vec<String> = Vec::new();
    for (region, _machines) in groups.iter() {
        if !clean_regions.contains(region) {
            clean_regions.push(region.clone());
        }
    }
    if !recorded.is_empty() && !clean_regions.contains(&recorded) {
        clean_regions.push(recorded.clone());
    }
    // What: how many schedules and left launch templates were removed.
    // Why:  one removed alone lets a name with nothing else standing succeed.
    let mut removed: usize = 0;
    for region in clean_regions.iter() {
        // What: the schedule the record names for this region,
        // or nothing when the record names none there.
        // Why:  a known schedule skips listing schedules and looking for templates.
        let known: Option<&str> = match record.as_ref() {
            Some(held_record) if held_record.region == *region => {
                held_record.schedule_name.as_deref()
            }
            _ => None,
        };
        match remove_schedules(
            who,
            &context,
            profile.as_str(),
            name.as_str(),
            region.as_str(),
            known,
        ) {
            Ok(count) => removed += count,
            Err(message) => return refused(message),
        }
        if known.is_none() {
            match remove_left_templates(
                who,
                &context,
                profile.as_str(),
                name.as_str(),
                region.as_str(),
            ) {
                Ok(count) => removed += count,
                Err(message) => return refused(message),
            }
        }
    }
    if !unread.is_empty() {
        return refused(unread_sentence(name.as_str(), unread.as_slice()));
    }
    if let Err(message) = remove_machine_record(data_dir.as_path(), name) {
        return refused(message);
    }
    if let Err(message) = remove_provider_record(records_dir.as_path(), name) {
        return refused(message);
    }
    // What: whether this computer kept a folder under the name,
    // or the refusal or failure of its removal.
    // Why:  a folder holding a local machine's records belongs to libvirt and stays.
    let had_folder: bool = match remove_cloud_machine_folder(who, folder.as_path(), name) {
        Ok(went) => went,
        Err(message) => return refused(message),
    };
    if found_machines.is_empty() && record.is_none() && !had_folder && removed == 0 {
        return refused(no_machine_sentence(name.as_str()));
    }
    if found_machines.is_empty() {
        say_info(
            who,
            format!(
                "no AWS machine named {} stands any more; what was kept for it is removed",
                full_machine_name(name.as_str())
            ),
        );
    } else {
        say_info(who, format!("VM {name} destroyed: Amazon says terminated"));
    }
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status: 0,
    };
}
