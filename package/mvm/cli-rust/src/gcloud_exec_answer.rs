//! What:
//!     Answers `mvm --backend gcloud exec <name> -- <command…>` over today's Google Cloud listing,
//!     managed key and direct `ssh` connection,
//!     keeping today's quoting,
//!     output,
//!     exit status and failure words without starting Node.
//! Why:
//!     The plain call on a machine whose record names its zone and instance number is answered here
//!     with one `ssh` connection of its own;
//!     every other call is handed over before anything is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/run-exec-command.ts and backend/gcloud/{ssh,target,find-machine}.ts
//! ```

/// Import clap's parsed option values of the `exec` command.
use clap::ArgMatches;

/// Import the shared answer type and refusal builder.
use crate::destroy_text::refused;
use crate::gcloud_sizes_settings::{
    GCLOUD_ZONES_ENV,
    SizesAnswer,
};

/// Import the verbose and host hand-over checks.
use crate::beam_list_command::{
    names_host,
    names_verbose,
};

/// Import the name check.
use crate::destroy_checks::gcloud_name_error;

/// Import the gcloud configuration readers.
use crate::gcloud_configuration::{
    gcloud_command_is_stand_in,
    gcloud_project_override,
    looks_like_project_id,
    project_id,
    read_gcloud_core_configuration,
};

use crate::gcloud_destroy_waiting_and_kept_connections::RUN_COMMIT_RUN_LABEL;
use crate::gcloud_https_token::GcloudReadContext;
use crate::gcloud_list_reading::{
    GcloudMachine,
    MachinesRead,
};
/// Import the HTTPS listing readers.
use crate::gcloud_list_requests::{
    listing_context,
    read_instances,
    read_zones,
};
use crate::gcloud_sizes_folders::parse_zone_list;
use crate::gcloud_zone_selection::selected_zones;

/// Import the ssh call and route helpers.
use crate::gcloud_exec_ssh::{
    GcloudSshSettings,
    SshAnswer,
    guest_account,
    load_settings,
    open_ssh_options,
    route_options,
    send_with_ssh,
    socket_folder,
};

use crate::gcloud_text_masking::mask_gcloud_text;
/// Import the JavaScript trim and masking used by a deadline sentence.
use monochromatic_javascript_text::trim_javascript;

/// Import the shell-line builder shared with Beam's and Podman's exec.
use crate::shell_line_from_exec_words::shell_line_from_words;

/// Longest one `gcloud exec` command may take,
/// copied from `GCLOUD_EXEC_TIMEOUT_MS`
/// in `package/mvm/cli/src/backend/gcloud/ssh.ts:48`.
const GCLOUD_EXEC_TIMEOUT_MS: u64 = 3_600_000;

/// Build the exec result today's `execResultOf` answers,
/// or its deadline refusal.
/// What:
///     `fn exec_result` turns one ssh answer into today's status and streams,
/// or the deadline sentence quoting masked output.
///     Its sibling is today's `execResultOf`.
/// Why:
///     `command_line_answer` prints this answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execResultOf({ answer, name, project }): ExecResult { if (answer.timedOut) throw new Error(...); return { exitCode: answer.status ?? 255, stderr: answer.stderr, stdout: answer.stdout }; }
/// ```
fn exec_result(
    answer: SshAnswer,
    name: &str,
    project: &str,
) -> SizesAnswer {
    if answer.timed_out {
        let combined: String = format!("{}{}", answer.stderr, answer.stdout);
        let trimmed: &str = trim_javascript(combined.as_str());
        let masked: String = mask_gcloud_text(
            if project.is_empty() {
                None
            } else {
                Some(project)
            },
            trimmed,
        );
        return refused(format!(
            "the command for exec on {name} did not finish before its {GCLOUD_EXEC_TIMEOUT_MS}ms deadline: {masked}"
        ));
    }
    return SizesAnswer::Answered {
        stdout: answer.stdout,
        stderr: answer.stderr,
        status: answer.status.unwrap_or(255),
    };
}

/// Answer one `exec` call or ask for a hand-over before anything is asked.
/// What:
///     `pub(crate) fn answer` reads the name and words,
///     hands over unusual forms,
///     lists the machine over HTTPS,
///     opens one direct `ssh` connection with today's options and route,
///     and answers today's result or refusal.
///     Its sibling is today's `gcloudExec` and `runOnGcloudMachine`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerGcloudExec(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    if matches.get_flag("stdin") {
        return SizesAnswer::HandOver;
    }
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    if std::env::var("MONOCHROMATIC_VERBOSE").as_deref() == Ok("true") {
        return SizesAnswer::HandOver;
    }
    if gcloud_command_is_stand_in() {
        return SizesAnswer::HandOver;
    }
    if gcloud_name_error(name.as_str()).is_some() {
        return SizesAnswer::HandOver;
    }
    let words: Vec<String> = match matches.get_many::<String>("command") {
        Some(values) => values.cloned().collect(),
        None => Vec::new(),
    };
    if words.is_empty() {
        return SizesAnswer::HandOver;
    }
    let Some(configuration) = read_gcloud_core_configuration() else {
        return SizesAnswer::HandOver;
    };
    if !configuration.auth_setting.is_empty() {
        return SizesAnswer::HandOver;
    }
    let override_text: String = gcloud_project_override();
    let (project, project_args): (String, Vec<String>) = if !override_text.is_empty() {
        if !looks_like_project_id(override_text.as_str()) {
            return SizesAnswer::HandOver;
        }
        (
            override_text.clone(),
            vec![format!("--project={override_text}")],
        )
    } else {
        let Some(configured) = project_id() else {
            return SizesAnswer::HandOver;
        };
        (configured, Vec::new())
    };
    let Some(settings): Option<GcloudSshSettings> = load_settings() else {
        return SizesAnswer::HandOver;
    };
    let Some(folder) = socket_folder() else {
        return SizesAnswer::HandOver;
    };
    let command: String = shell_line_from_words(words.as_slice());
    let Some(base): Option<GcloudReadContext> = listing_context() else {
        return SizesAnswer::HandOver;
    };
    let entries: Vec<String> =
        parse_zone_list(std::env::var(GCLOUD_ZONES_ENV).unwrap_or_default().as_str());
    let needs_zone_list: bool = entries.is_empty()
        || entries.iter().any(|entry| {
            return !crate::kept_zones_file::is_zone_name(entry.as_str());
        });
    let known_zones = if needs_zone_list {
        match read_zones(project.as_str(), &base) {
            Ok(records) => records,
            Err(message) => return refused(message),
        }
    } else {
        Vec::new()
    };
    let zones: Vec<String> = match selected_zones(entries.as_slice(), known_zones.as_slice()) {
        Ok(selected) => selected,
        Err(message) => return refused(message),
    };
    let read: MachinesRead = match read_instances(project.as_str(), zones.as_slice(), &base) {
        Ok(listing) => listing,
        Err(message) => return refused(message),
    };
    if !read.problems.is_empty() {
        return SizesAnswer::HandOver;
    }
    let full_name: String = format!("mvm-{name}");
    let named: Vec<&GcloudMachine> = read
        .machines
        .iter()
        .filter(|machine| return machine.full_name == full_name)
        .collect();
    if named.is_empty() {
        return refused(format!(
            "no Google Cloud machine is named {full_name} in the selected zones ({}): list the machines with `mvm --backend gcloud list`",
            zones.join(", ")
        ));
    }
    if named.len() > 1 {
        let held_zones: Vec<String> = named
            .iter()
            .map(|machine| return machine.zone.clone())
            .collect();
        return refused(format!(
            "more than one Google Cloud machine is named {full_name}, in zones {}: mvm reaches one machine by a name, and `mvm --backend gcloud destroy {name}` ends every one of them",
            held_zones.join(", ")
        ));
    }
    let machine: &GcloudMachine = named[0];
    if machine.labels.contains_key(RUN_COMMIT_RUN_LABEL) {
        return SizesAnswer::HandOver;
    }
    if machine.instance_id.is_empty()
        || (settings.network_route == "external-ip" && machine.external_address.is_empty())
    {
        return SizesAnswer::HandOver;
    }
    let destination: String = format!(
        "{}@compute.{}",
        guest_account(&machine.labels),
        machine.instance_id
    );
    let mut options: Vec<String> = open_ssh_options(&settings);
    options.extend(route_options(
        settings.network_route.as_str(),
        machine.zone.as_str(),
        name.as_str(),
        project_args.as_slice(),
        machine.external_address.as_str(),
    ));
    options.push(String::from("-o"));
    options.push(String::from("ControlPath=none"));
    options.push(String::from("-T"));
    options.push(destination);
    options.push(String::from("--"));
    options.push(command);
    let sent: Result<SshAnswer, String> = send_with_ssh(
        &settings,
        options.as_slice(),
        GCLOUD_EXEC_TIMEOUT_MS,
        folder.as_path(),
    );
    return match sent {
        Ok(answer) => exec_result(answer, name.as_str(), project.as_str()),
        Err(message) => refused(message),
    };
}
