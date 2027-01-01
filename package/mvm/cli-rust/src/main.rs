//! What:
//!     `mvm` hands every command line to today's TypeScript program in this checkout,
//!     unchanged and with nothing printed by the wrapper itself.
//! Why:
//!     The first part of step two of `doc/planning/mvm-in-rust.md`:
//!     the Rust program becomes the command while the TypeScript still does all the work.
//!     Reading the command line,
//!     printing the help and the refusals are its own before Node starts.
//!
//!     On Unix `exec` replaces this process with Node,
//!     so arguments, streams, working folder, environment, exit status and signals all pass through.
//!     On every other system the program refuses with one message.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     Answers one command line with help,
///     clap's refusal,
///     our backend refusal,
///     or a hand-over.
/// Why:
///     Help and every refusal clap can print come from the declaration without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer } from './command_line_answer.ts';
/// ```
#[cfg(unix)]
mod command_line_answer;

/// What:
///     Runs the Git reads `mvm scan-a-branch` makes,
///     with today's limits and Git's own words when it fails.
/// Why:
///     The scan reads what a branch adds and what its tree holds without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as gitReads from './branch-scan-what-a-branch-adds.ts';
/// ```
#[cfg(unix)]
mod scan_a_branch_git_reads;

/// What:
///     Reads the words `mvm scan-a-branch` was given and prints its usage.
/// Why:
///     The command reads its own words with today's strict parser and refusal status two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseBranchScanArguments, USAGE } from './branch-scan-main.ts';
/// ```
#[cfg(unix)]
mod scan_a_branch_arguments;

/// What:
///     Runs one program with a deadline and keeps its trimmed standard output.
/// Why:
///     Every Git read of the scan starts `git` by name with today's limit and error words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
#[cfg(unix)]
mod running_git_with_a_deadline;

/// What:
///     Answers `mvm scan-a-branch` when a listing file is handed,
///     or asks for a hand-over when a provider must list the machines.
/// Why:
///     The command answers without Node whenever a listing file gives every live name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBranchScan } from './branch-scan-main.ts';
/// ```
#[cfg(unix)]
mod scan_a_branch_answer;

/// What:
///     Reads the spot-machine log files today's TypeScript program writes.
/// Why:
///     `spot-providers` and later commands answer from the same records without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as spotMachineLog from './backend/run-report/spot-machine-log.ts';
/// ```
#[cfg(unix)]
mod spot_machine_log;

/// What:
///     Answers `mvm --backend beam sizes` from the kept Beam price list.
/// Why:
///     The listing prints today's lines without starting Node while its kept price list is young.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamSizes } from './backend/beam/sizes.ts';
/// ```
#[cfg(unix)]
mod beam_sizes_answer;

/// What:
///     Masks provider addresses,
///     identifiers,
///     links and account names in Beam command output.
/// Why:
///     No identifier or address may reach a listing row or an error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
#[cfg(unix)]
mod beam_text_masking;

/// What:
///     Runs one Beam listing command with today's words,
///     environment and deadline.
/// Why:
///     One listing is one `beam vm list` call with today's limit and stream capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamMachines } from './backend/beam/machine-presence.ts';
/// ```
#[cfg(unix)]
mod beam_list_command;

/// What:
///     Reads Beam's machine list answer into owned machines and failure kinds.
/// Why:
///     The listing prints today's rows and failure sentences from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machinesFromListAnswer } from './backend/beam/records.ts';
/// ```
#[cfg(unix)]
mod beam_list_reading;

/// What:
///     Prints Beam's listing rows and side lines in today's columns and words.
/// Why:
///     A prefix listing names only its round's machines and counts the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showRows } from './list-command.ts';
/// ```
#[cfg(unix)]
mod beam_list_display;

/// What:
///     Answers `mvm --backend beam list` from one Beam listing call.
/// Why:
///     The listing prints today's rows without starting Node while provider records show no ended owner and wait for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
#[cfg(unix)]
mod beam_list_answer;

/// What:
///     Answers `mvm --backend beam destroy <name>` from Beam's listing,
///     delete and provider-record order.
/// Why:
///     The plain destroy prints today's lines and exits with today's status without starting Node,
///     and every other form is handed over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamDestroy } from './backend/beam/destroy-and-list.ts';
/// ```
#[cfg(unix)]
mod beam_destroy_answer;

/// What:
///     Decides whether a destroy call is the plain case this program answers,
///     and words today's refusal of an invalid Google Cloud machine name.
/// Why:
///     Beam's and Podman's destroy calls share these name and logger checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateBeamName } from './backend/beam/config.ts';
/// ```
#[cfg(unix)]
mod destroy_checks;

/// What:
///     Removes the provider record today's wrapper removes after a confirmed destroy.
/// Why:
///     A valid record of the destroyed backend goes with its temporary files,
///     and every other file stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
#[cfg(unix)]
mod provider_record_removal;

/// What:
///     Builds the lines,
///     refusals and failure sentences today's destroy commands print.
/// Why:
///     Every printed byte outside the clock reading matches today's logger and failure report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyNotConfirmedMessage } from './backend/beam/machine-presence.ts';
/// ```
#[cfg(unix)]
mod destroy_text;

/// What:
///     Waits until two listing reads in a row find the Beam machine gone.
/// Why:
///     A destroy says the machine is destroyed only after Beam's listing lets it go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitUntilBeamGone } from './backend/beam/machine-presence.ts';
/// ```
#[cfg(unix)]
mod beam_destroy_waiting;

/// What:
///     Strips the guest script's end marker from one streaming Beam exec's standard error,
///     forwards the rest of its bytes to the caller,
///     and keeps the tails that recognise Beam's refusals.
/// Why:
///     `exec` forwards the guest command's bytes as they arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forwardBeamStderr } from './backend/beam/beam-stream-stderr.ts';
/// ```
#[cfg(unix)]
mod beam_streamed_stderr;

/// What:
///     Forwards a program's output streams as bytes arrive and holds the shared streaming answer types.
/// Why:
///     Beam's and Podman's `exec` read their pipes and word their messages from these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forwardBeamStderr } from './backend/beam/beam-stream-stderr.ts';
/// ```
#[cfg(unix)]
mod streaming_a_programs_output;

/// What:
///     Starts one program with streamed output and a deadline,
///     forwards both streams while it runs,
///     and answers its bounded tails and status.
/// Why:
///     Beam's and Podman's `exec` show a command's output while it runs without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnBeamSending } from './backend/beam/beam-command-sending.ts';
/// ```
#[cfg(unix)]
mod running_a_program_with_streamed_output;

/// What:
///     Builds the one shell line a Linux guest's shell reads from a caller's words.
/// Why:
///     Beam's and Podman's `exec` quote their command words the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellLineFromWords } from './exec-shell.ts';
/// ```
#[cfg(unix)]
mod shell_line_from_exec_words;

/// What:
///     Answers `mvm --backend beam exec <name> -- <command…>` itself,
///     keeping today's quoting,
///     statuses,
///     gone-machine sentences and output-size refusal,
///     and hands every other form over before Beam is asked.
/// Why:
///     The ordinary Beam exec runs without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamExec } from './backend/beam/exec.ts';
/// ```
#[cfg(unix)]
mod beam_exec_answer;

/// What:
///     Runs Podman commands with today's words,
///     environment and deadlines.
/// Why:
///     Podman's listing and destroy share one configured command and today's limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanList } from './backend/podman/lifecycle.ts';
/// ```
#[cfg(unix)]
mod podman_command;

/// What:
///     Answers `mvm --backend podman destroy <name>` from Podman's delete,
///     confirmation reads and provider-record removal.
/// Why:
///     The plain destroy prints today's words and exits with today's status without starting Node,
///     and every other form is handed over before Podman removes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanDestroy } from './backend/podman/lifecycle.ts';
/// ```
#[cfg(unix)]
mod podman_destroy_answer;

/// What:
///     Answers `mvm --backend podman exec <name> -- <command…>` from one streaming `podman exec` call,
///     keeping today's quoting,
///     deadline sentence and exit status without starting Node.
/// Why:
///     The ordinary exec passes the command's bytes through while it runs,
///     and every other form is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanExec } from './backend/podman/exec.ts';
/// ```
#[cfg(unix)]
mod podman_exec_answer;

/// What:
///     Reads Podman's listing answer into displayed machines and failure sentences.
/// Why:
///     The listing prints today's rows and error words from Podman's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanList } from './backend/podman/lifecycle.ts';
/// ```
#[cfg(unix)]
mod podman_list_reading;

/// What:
///     Answers `mvm --backend podman list` from one Podman listing call.
/// Why:
///     The listing prints today's rows without starting Node while provider records show no ended owner and wait for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
#[cfg(unix)]
mod podman_list_answer;

/// What:
///     Reads a configured tool command and runs one program with its words,
///     environment and optional deadline.
/// Why:
///     Beam's,
///     Podman's and libvirt's listings share the same program start and answer fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
#[cfg(unix)]
mod running_a_program_with_a_deadline;

/// What:
///     Chooses the virsh command and runs the daemon question and libvirt listing,
///     with today's words,
///     environment and deadlines.
/// Why:
///     One listing asks whether the daemon answers and then runs `virsh list --all`,
///     or hands over when today's program must start the daemon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { virsh } from './virsh.ts';
/// ```
#[cfg(unix)]
mod libvirt_tool;

/// What:
///     Builds today's failure sentences for a failed,
///     stopped or unreachable libvirt call.
/// Why:
///     Every failure quotes the command line and the start advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LibvirtUnresponsiveError } from './libvirt-errors.ts';
/// ```
#[cfg(unix)]
mod libvirt_list_failure_texts;

/// What:
///     Asks whether the libvirt session daemon answers and runs one listing.
/// Why:
///     One listing asks whether the daemon answers and then runs `virsh list --all`,
///     or hands over when today's program must start the daemon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { virsh } from './virsh.ts';
/// ```
#[cfg(unix)]
mod libvirt_list_command;

/// What:
///     Reads libvirt's table answer into owned machines and their recorded sizes.
/// Why:
///     The listing prints today's rows from virsh's table and each `meta.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { list } from './list.ts';
/// ```
#[cfg(unix)]
mod libvirt_list_reading;

/// What:
///     Answers `mvm --backend libvirt list` from one libvirt listing call.
/// Why:
///     The listing prints today's rows without starting Node while provider records show no ended owner and the daemon answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
#[cfg(unix)]
mod libvirt_list_answer;

/// What:
///     Answers `mvm --backend libvirt destroy <name>` and `rm` from today's virsh steps.
/// Why:
///     One named libvirt machine is removed without starting Node,
///     and every other form is handed over before libvirt changes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroy } from './destroy.ts';
/// ```
#[cfg(unix)]
mod libvirt_destroy_answer;

/// What:
///     Reads and removes one libvirt machine's local files and backing links.
/// Why:
///     The destroy keeps today's template check,
///     shared-file count,
///     folder removal and hidden-link removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeMachineFolder } from './vm-folder.ts';
/// ```
#[cfg(unix)]
mod libvirt_destroy_files;

/// What:
///     Builds today's libvirt destroy refusal and step-failure sentences.
/// Why:
///     Every refusal and stopped step prints today's exact words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StopFailedError } from './destroy-errors.ts';
/// ```
#[cfg(unix)]
mod libvirt_destroy_texts;

/// What:
///     Runs one virsh call and asks whether the session daemon answers.
/// Why:
///     Listing and ending libvirt's machines use today's words,
///     environment,
///     deadline and failure sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { virshAnswer } from './virsh.ts';
/// ```
#[cfg(unix)]
mod running_virsh_for_libvirt;

/// What:
///     Sends one request to a libvirt guest's guest agent and builds its launch marker and request JSON.
/// Why:
///     Every agent request shares its shape,
///     environment and failure kinds,
///     and the status answer needs decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { agentCommand } from './agent-command.ts';
/// ```
#[cfg(unix)]
mod libvirt_guest_agent_call;

/// What:
///     Words every guest agent failure of a libvirt machine in today's exact sentences.
/// Why:
///     A refused launch,
///     a lost result and an unattributed result each print several lines with quoted requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestExecLaunchError } from './guest-exec-errors.ts';
/// ```
#[cfg(unix)]
mod libvirt_guest_command_texts;

/// What:
///     Runs one command in a Linux libvirt guest through the QEMU guest agent and words its failures.
/// Why:
///     The guest agent's marker,
///     status requests and error sentences stay out of the exec answer file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGuestCommand } from './guest-exec.ts';
/// ```
#[cfg(unix)]
mod libvirt_guest_command;

/// What:
///     Answers `mvm --backend libvirt exec` for a Linux machine from one marked guest agent run.
/// Why:
///     The command's streams and status are printed without starting Node while other families are handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exec } from './exec.ts';
/// ```
#[cfg(unix)]
mod libvirt_exec_answer;

/// What:
///     Reads the provider records in the account's folder,
///     decides whether a record's owner process still lives,
///     and reads the mark of this computer.
/// Why:
///     Commands answer without Node while the records are plain and no recorded owner ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
#[cfg(unix)]
mod reading_provider_records;

/// What:
///     Reads the provider records and pending sweep lines a listing needs
///     and answers the worktree words each machine name carries.
/// Why:
///     Beam and Podman listings share these checks and differ only in the provider word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
#[cfg(unix)]
mod reading_provider_records_for_a_listing;

/// What:
///     Answers `mvm --backend gcloud sizes` from the kept zone list,
///     machine types and price list.
/// Why:
///     The listing prints today's lines without starting Node while those kept files are young.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudSizes } from './backend/gcloud/sizes.ts';
/// ```
#[cfg(unix)]
mod gcloud_sizes_answer;

/// What:
///     Reads the project,
///     account and auth setting from gcloud's configuration files and environment.
/// Why:
///     The Google Cloud listings name their project and detect an auth setting before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGcloudCoreConfiguration } from './backend/gcloud/gcloud-configuration.ts';
/// ```
#[cfg(unix)]
mod gcloud_configuration;

/// What:
///     Masks Google Cloud provider output and rewrites the project id.
/// Why:
///     No identifier,
///     address or whole project id may reach a listing line or error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskGcloudText } from './backend/gcloud-command-masking.ts';
/// ```
#[cfg(unix)]
mod gcloud_text_masking;

/// What:
///     Sends authenticated Compute Engine HTTPS requests with today's refusals and token renewal.
/// Why:
///     The Google Cloud listing asks Google directly without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGcloudOverHttps } from './backend/gcloud/gcloud-https-reads.ts';
/// ```
#[cfg(unix)]
mod gcloud_https_client;

/// What:
///     Holds one HTTPS read context and obtains its bearer token.
/// Why:
///     The Google Cloud listing finds the sign-in and keeps every token out of messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createGcloudAccessTokenProvider } from './backend/gcloud/gcloud-access-token.ts';
/// ```
#[cfg(unix)]
mod gcloud_https_token;

/// What:
///     Turns a Compute Engine refusal into the answer gcloud would have given.
/// Why:
///     A refused request keeps today's words and masks the project and every token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { refusalAnswer } from './backend/gcloud/gcloud-https-refusal.ts';
/// ```
#[cfg(unix)]
mod gcloud_https_refusal;

/// What:
///     Reads every page of a Compute Engine list and repeats an unanswered read.
/// Why:
///     A listing spans pages and a cut-off answer keeps today's retry and failure words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAllPages } from './backend/gcloud/gcloud-https-listings.ts';
/// ```
#[cfg(unix)]
mod gcloud_https_pages;

/// What:
///     Reads Google Cloud instance,
///     machine-type and zone records and selects zones.
/// Why:
///     The listing prints these rows and keeps today's record failure sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machineOfRecord } from './backend/gcloud/records.ts';
/// ```
#[cfg(unix)]
mod gcloud_list_reading;

/// What:
///     Reads Google Cloud zone records and selects the ordered zones from entries.
/// Why:
///     A region entry or the default zone set expands through these records in the provider's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectedZones } from './backend/gcloud/zones.ts';
/// ```
#[cfg(unix)]
mod gcloud_zone_selection;

/// What:
///     Chooses the machine types a listing prints from the kept file when it covers every wanted type.
/// Why:
///     The size columns come from the young kept file without asking Google Cloud when it answers every pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudMachineTypes } from './backend/gcloud/kept-machine-types.ts';
/// ```
#[cfg(unix)]
mod gcloud_kept_types_choice;

/// What:
///     Reads the zones,
///     instances and machine types of a Google Cloud listing over HTTPS.
/// Why:
///     The listing asks the same paths,
///     pages and filters as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGcloudMachines } from './backend/gcloud/machine-presence.ts';
/// ```
#[cfg(unix)]
mod gcloud_list_requests;

/// What:
///     Reads one selected zone's pages and asks the zones side by side.
/// Why:
///     The listing overlaps every zone's slow answer while each zone is requested once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readZonedList } from './backend/gcloud/gcloud-https-resources.ts';
/// ```
#[cfg(unix)]
mod gcloud_zone_requests;

/// What:
///     Formats one warning line the way today's logger prints it on standard error.
/// Why:
///     A zone failure or unreadable sizes warning keeps today's words and stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatRecord } from '#logger/console';
/// ```
#[cfg(unix)]
mod gcloud_logger_warning;

/// What:
///     Answers `mvm --backend gcloud list` from Compute Engine's HTTPS reads.
/// Why:
///     The listing prints today's rows and failures without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
#[cfg(unix)]
mod gcloud_list_answer;

/// What:
///     Builds and orders the candidate machine types a Google Cloud sizes listing chooses from.
/// Why:
///     `sizes` prices,
///     filters and sorts its candidates through these functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sizesCandidates from './backend/gcloud/sizes-candidates.ts';
/// ```
#[cfg(unix)]
mod gcloud_sizes_candidates;

/// What:
///     Reads the floors in effect and describes them in today's words.
/// Why:
///     `sizes` filters machine types by these floors and prints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sizeRequest from './backend/size-request.ts';
/// ```
#[cfg(unix)]
mod gcloud_sizes_floors;

/// What:
///     Finds the folders,
///     project id and zones the Google Cloud sizes listing reads from.
/// Why:
///     `sizes` locates its kept files and selected zones without asking the provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as gcloudZones from './backend/gcloud/zones.ts';
/// ```
#[cfg(unix)]
mod gcloud_sizes_folders;

/// What:
///     Prices Google Cloud machine types and cards from the dated price list.
/// Why:
///     `sizes` prices each candidate and filters types by a job's needs through these functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as gcloudPriceRows from './backend/gcloud/price-rows.ts';
/// ```
#[cfg(unix)]
mod gcloud_sizes_prices;

/// What:
///     Prints one Google Cloud sizes row in today's words.
/// Why:
///     `sizes` prints every listing line through this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sizesRow } from './backend/gcloud/sizes.ts';
/// ```
#[cfg(unix)]
mod gcloud_sizes_row;

/// What:
///     Holds the fixed numbers,
///     variable names and value types the Google Cloud sizes listing reads.
/// Why:
///     Every sizes module reads the same declarations from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as gcloudConfig from './backend/gcloud/config.ts';
/// ```
#[cfg(unix)]
mod gcloud_sizes_settings;

/// What:
///     Reads the kept machine-types list a backend keeps on disk.
/// Why:
///     `sizes` answers from that file without starting Node,
///     and other backends can read theirs too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as keptMachineTypesFile from './backend/gcloud/kept-machine-types-file.ts';
/// ```
#[cfg(unix)]
mod kept_machine_types_file;

/// What:
///     Reads the kept Google Cloud zone list and selects zones from it.
/// Why:
///     `sizes` answers regions and the default zone set from that file without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as keptZonesFile from './backend/gcloud/kept-zones-file.ts';
/// ```
#[cfg(unix)]
mod kept_zones_file;

/// What:
///     Reads a provider's dated price-list copy from disk.
/// Why:
///     `sizes` prices its rows from that file without starting Node,
///     and other backends can read theirs too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as priceListFile from './backend/price-lists/dated-price-copy.ts';
/// ```
#[cfg(unix)]
mod price_list_file;

/// What:
///     Answers `mvm spot-providers` from the spot-machine log without starting Node.
/// Why:
///     The command prints today's lines and exits with today's status from the shared reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printSpotProviders } from './spot-providers-command.ts';
/// ```
#[cfg(unix)]
mod spot_providers_answer;

/// What:
///     Builds today's sentence for a missing,
///     retired or unknown backend word.
/// Why:
///     Clap does not know backend names,
///     so this one refusal stays ours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { backendRefusal } from './backend-refusal.ts';
/// ```
#[cfg(unix)]
mod backend_refusal;

/// Import the string types that carry one argument without requiring UTF-8.
/// What:
///     `OsStr` is a borrowed operating-system string and `OsString` owns one.
///     Their sibling `String` can hold only UTF-8 text,
/// which a command line need not be.
/// Why:
///     Every argument is handed to Node exactly as the caller wrote it,
///     including bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.argv values are strings, and the raw bytes come from /proc/self/cmdline.
/// ```
#[cfg(unix)]
use std::ffi::{
    OsStr,
    OsString,
};

/// Import the filesystem call that reads the parent process's executable link.
/// What:
///     `std::fs::read_link` reads a symbolic link's target without following it.
///     Its sibling `read_to_string` reads file contents.
/// Why:
///     On Linux `/proc/<parent>/exe` names the Node that started this wrapper when `PATH` holds none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readlinkSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs;

/// Import the error type and its `NotFound` kind.
/// What:
///     `io::Error` is the standard library's input/output failure value and `io::ErrorKind::NotFound`
///     is its name for "the system found no such program or file".
///     Its siblings are the other `ErrorKind` values,
/// such as `PermissionDenied`.
/// Why:
///     A missing `node` on `PATH` is the one failure that falls back to the parent Node;
///     any other failure is reported with its own cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node throws an Error with `error.code === 'ENOENT'`.
/// ```
#[cfg(unix)]
use std::io::{
    self,
    ErrorKind,
};

/// Import the Unix extension that turns a configured command into the current process.
/// What:
///     `CommandExt::exec` replaces the running program's memory with the new program's image,
///     keeping its process number.
///     Its sibling `Command::spawn` starts a second process and returns a handle to it.
/// Why:
///     Replacing this process keeps the caller's signals reaching Node once and preserves its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: there is no one-process replacement in child_process; process.binding('uv') execve is internal.
/// ```
#[cfg(unix)]
use std::os::unix::process::CommandExt;

/// Import the function that returns the number of the process that started this one.
/// What:
///     `parent_id()` is the operating system's parent process number.
///     Its sibling is `std::process::id()`,
/// this process's own number.
/// Why:
///     The executable of that parent is the Node to use when `PATH` holds no `node`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.ppid.
/// ```
#[cfg(unix)]
use std::os::unix::process::parent_id;

/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments or walk ancestors.
/// Why:
///     The TypeScript program and Node are found as paths and passed to the command builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, dirname } from 'node:path';
/// ```
#[cfg(unix)]
use std::path::{
    Path,
    PathBuf,
};

/// Import the builder that describes a program to start.
/// What:
///     `std::process::Command` collects the program,
/// its arguments and its inherited settings
///     before `.exec()` replaces this process.
///     Its sibling `Child` is the handle `spawn` returns.
/// Why:
///     It passes each argument as an `OsStr` without a shell or text conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn() takes a program and an array of arguments.
/// ```
#[cfg(unix)]
use std::process::Command;

/// The TypeScript program's path from the checkout root.
/// What:
///     This relative path names today's `mvm` source file.
/// Why:
///     Walking up from the built executable finds the checkout that built it and this file inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TODAY_PROGRAM_FROM_CHECKOUT_ROOT = 'package/mvm/cli/src/cli.ts';
/// ```
#[cfg(unix)]
const TODAY_PROGRAM_FROM_CHECKOUT_ROOT: &str = "package/mvm/cli/src/cli.ts";

/// This crate's manifest path from the checkout root.
/// What:
///     This relative path marks the checkout this executable belongs to.
/// Why:
///     The first ancestor holding it is this checkout's root,
/// so a missing script stops there instead of searching outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_CRATE_MANIFEST_FROM_CHECKOUT_ROOT = 'package/mvm/cli-rust/Cargo.toml';
/// ```
#[cfg(unix)]
const OWN_CRATE_MANIFEST_FROM_CHECKOUT_ROOT: &str = "package/mvm/cli-rust/Cargo.toml";

/// The program name of Node,
/// as the pnpm shim and `cli.ts`'s shebang look it up on `PATH`.
/// What:
///     This is the word `env node` and the `mvm` shim give the system to find.
/// Why:
///     One name keeps the lookup the same as today's callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NODE_PROGRAM = 'node';
/// ```
#[cfg(unix)]
const NODE_PROGRAM: &str = "node";

/// Hand every argument to today's TypeScript program,
/// or print one refusal and exit nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if handOver fails, print the message and set the exit status to 1; on success exec replaces this process.
/// ```
#[cfg(unix)]
fn main() {
    // What:     read every caller argument as an owned operating-system string.
    // Why:      the help answer and the hand-over both need the caller's words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    // What:     ask this program to answer or hand over the command line.
    // Why:      help and refusals must answer without starting Node or reading the checkout's script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = answerCommandLine(args);
    // ```
    match command_line_answer::answer(arguments.as_slice()) {
        command_line_answer::Answer::Help {
            error,
        } => {
            // What: `error.print()` writes clap's help to standard output with clap's colour choice.
            // Why:  a help call prints on standard output and exits zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write(answer.message); return;
            // ```
            let _ = error.print();
        }
        command_line_answer::Answer::Refusal {
            error,
        } => {
            // What: `error.print()` writes clap's refusal to standard error with its usage and suggestion.
            // Why:  a wrong call ends with clap's own message and status one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write(answer.message); process.exit(1);
            // ```
            let _ = error.print();
            std::process::exit(1);
        }
        command_line_answer::Answer::Answered {
            stdout,
            stderr,
            status,
        } => {
            // What: write the command's lines on the stream each goes to and end with its status.
            // Why:  spot-providers and scan-a-branch print today's streams and exit statuses themselves.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write(stdout); process.stderr.write(stderr); process.exit(status);
            // ```
            print!("{stdout}");
            eprint!("{stderr}");
            std::process::exit(status);
        }
        command_line_answer::Answer::Backend {
            sentence,
        } => {
            // What: prefix the backend sentence with `mvm: ` as today's program does.
            // Why:  the reader sees today's refusal and the call never starts Node.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`mvm: ${sentence}`); process.exit(1);
            // ```
            eprintln!("mvm: {sentence}");
            std::process::exit(1);
        }
        command_line_answer::Answer::HandOver => {
            // What:     `if let Err(message) = ...` runs the body only when the call answered an error.
            // Why:      On success `exec` never returns; an error is the one time this program speaks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { handOver(); } catch (error) { console.error(error.message); process.exit(1); }
            // ```
            if let Err(message) = run() {
                // `eprintln!` writes one line to standard error, as `console.error` does.
                eprintln!("{message}");
                // `std::process::exit(1)` ends this process with status 1.
                std::process::exit(1);
            }
        }
    }
}

/// Refuse on a system where `exec` does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('this wrapper hands calls over only on Unix');
/// ```
#[cfg(not(unix))]
fn main() {
    // One message names the limit and what to run instead.
    eprintln!(
        "mvm: this wrapper hands every call over only on Unix, because it replaces itself with Node using exec; on this system run `node /path/to/checkout/package/mvm/cli/src/cli.ts` with the caller's arguments"
    );
    // Nonzero status says no call was handed over.
    std::process::exit(1);
}

/// Find today's TypeScript program and hand the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = todayProgramPath();
/// handOver(program);
/// ```
#[cfg(unix)]
fn run() -> Result<(), String> {
    // What:     find the checkout's TypeScript program.
    // Why:      the hand-over needs the file path Node will run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = todayProgramPath();
    // ```
    let program: PathBuf = today_program_path()?;
    // What:     hand the call over, which returns only when it could not.
    // Why:      a failure is the only value this function's caller ever sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handOver(program);
    // ```
    return hand_over(program.as_path());
}

/// Explain a failure to read this executable's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function explainMissingCurrentExe(error: Error): string { return `mvm: cannot tell ...`; }
/// ```
#[cfg(unix)]
fn explain_missing_current_exe(error: io::Error) -> String {
    // What:     build the refusal text around the operating system's error.
    // Why:      the reader learns what was looked for, where, and the build command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `mvm: cannot tell where this mvm executable is (${error}), ...`;
    // ```
    return format!(
        "mvm: cannot tell where this mvm executable is ({error}), so it cannot find {TODAY_PROGRAM_FROM_CHECKOUT_ROOT}; build mvm inside a checkout with `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`"
    );
}

/// Find today's TypeScript program from the checkout that holds this executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function todayProgramPath(): string {
///   const executable = currentExecutable();
///   for (const folder of ancestorsOf(executable)) {
///     const candidate = join(folder, TODAY_PROGRAM_FROM_CHECKOUT_ROOT);
///     if (isFile(candidate)) return candidate;
///   }
///   throw new Error('...');
/// }
/// ```
#[cfg(unix)]
fn today_program_path() -> Result<PathBuf, String> {
    // What:     `std::env::current_exe()` names this running executable, following symbolic links.
    // Why:      its ancestors are the checkout's folders, wherever the caller's working folder is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = realpathSync('/proc/self/exe');
    // ```
    let executable: PathBuf = std::env::current_exe().map_err(explain_missing_current_exe)?;
    // What:     `executable.ancestors()` walks the executable path and then each folder above it,
    //           one borrowed `Path` at a time.
    // Why:      the built mvm sits under `target/` inside the checkout that holds the TypeScript file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current = executable;
    // while (true) { ...; const parent = dirname(current); if (parent === current) break; current = parent; }
    // ```
    for ancestor in executable.ancestors() {
        // What:     ask whether this ancestor is the checkout root holding this crate's manifest.
        // Why:      the nearest one belongs to this executable; no folder above it is its checkout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isFile(join(ancestor, OWN_CRATE_MANIFEST_FROM_CHECKOUT_ROOT))) continue;
        // ```
        let own_manifest: PathBuf = ancestor.join(OWN_CRATE_MANIFEST_FROM_CHECKOUT_ROOT);
        if !own_manifest.is_file() {
            continue;
        }
        // What:     join the checkout's relative program path onto this ancestor.
        // Why:      a file found there is today's program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(ancestor, TODAY_PROGRAM_FROM_CHECKOUT_ROOT);
        // ```
        let candidate: PathBuf = ancestor.join(TODAY_PROGRAM_FROM_CHECKOUT_ROOT);
        // What:     `.is_file()` asks the filesystem whether a regular file stands at that path.
        // Why:      only an existing file can be handed to Node.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (statSync(candidate).isFile()) return candidate;
        // ```
        if candidate.is_file() {
            // The found program is this call's answer.
            return Ok(candidate);
        }
        // What:     name the checkout that holds this executable and the missing TypeScript file.
        // Why:      the caller learns what was looked for, where, and the build command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`mvm: looked for ${TODAY_PROGRAM_FROM_CHECKOUT_ROOT} in the checkout at ${ancestor} (of executable ${executable}) and found none; ...`);
        // ```
        return Err(format!(
            "mvm: looked for {TODAY_PROGRAM_FROM_CHECKOUT_ROOT} in the checkout at {} (of executable {}) and found none; build mvm inside that checkout with `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`",
            ancestor.display(),
            executable.display(),
        ));
    }
    // What:     `Err(format!(...))` constructs the failure value with one message.
    // Why:      the message names the relative path, the executable and each place searched, then the fix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`mvm: looked for ${TODAY_PROGRAM_FROM_CHECKOUT_ROOT} beside this executable (${executable}) and in each folder above it, and found none; ...`);
    // ```
    return Err(format!(
        "mvm: looked for {TODAY_PROGRAM_FROM_CHECKOUT_ROOT} beside this executable ({}) and in each folder above it, and found none; build mvm inside a checkout with `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`",
        executable.display(),
    ));
}

/// Hand the caller's arguments to Node running today's TypeScript program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOver(program: string): never {
///   const args = process.argv.slice(2);
///   tryExec('node', [program, ...args]);
///   const parent = parentExe();
///   if (basename(parent) === 'node') tryExec(parent, [program, ...args]);
///   throw new Error('mvm: looked for `node` on PATH ...');
/// }
/// ```
#[cfg(unix)]
fn hand_over(program: &Path) -> Result<(), String> {
    // What:     read every argument after this program's own name as an owned `OsString`.
    // Why:      `Command::arg` takes its arguments without interpreting bytes as UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsList = process.argv.slice(2);
    // ```
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    // What:     try Node found as `node` on `PATH`, with the script path inserted before the arguments.
    // Why:      that is how today's pnpm shim and `#!/usr/bin/env node` start `cli.ts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = execOnPath('node', [program, ...argumentsList]);
    // ```
    let first_error: io::Error = exec_node(OsStr::new(NODE_PROGRAM), program, arguments.as_slice());
    // What:     `error.kind()` classifies the failure, compared with `ErrorKind::NotFound`.
    // Why:      only "no node on PATH" falls back to the parent Node; other errors are reported whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first.code !== 'ENOENT') throw new Error(`... ${first.message}`);
    // ```
    if first_error.kind() != ErrorKind::NotFound {
        // What:     read `PATH` only for the refusal's words, keeping its exact text.
        // Why:      the reader can see which folders were searched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const searchPath = process.env.PATH;
        // ```
        let search_path: OsString = match std::env::var_os("PATH") {
            // A set PATH is reported as written.
            Some(value) => value,
            // An unset PATH is reported as absent.
            None => OsString::from("(unset)"),
        };
        // What:     return the failure naming this mvm, the Node word and what to check.
        // Why:      the caller learns what failed and how to try the real program directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`mvm: looked for \`node\` on PATH (${searchPath}) and could not start the program found there for ${program}: ${first.message}; ...`);
        // ```
        return Err(format!(
            "mvm: looked for `{NODE_PROGRAM}` on PATH ({}) and could not start it for {}: {first_error}; check that `{NODE_PROGRAM}` is an executable file and run `{NODE_PROGRAM} {}` to test it directly",
            search_path.to_string_lossy(),
            program.display(),
            program.display(),
        ));
    }
    // What:     ask the kernel which executable started this process when `PATH` held no `node`.
    // Why:      a Node test runner with a stripped `PATH` starts this wrapper from Node itself;
    //           a shell on a machine without Node starts it from a shell, which is no Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = nodeThatStartedThisProcess();
    // ```
    if let Some(node) = node_that_started_this_process() {
        // What:     try that Node executable by its absolute path.
        // Why:      its directory need not be on the caller's restricted PATH.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // tryExec(node, [program, ...argumentsList]);
        // ```
        let second_error: io::Error = exec_node(node.as_os_str(), program, arguments.as_slice());
        // What:     return the failure from the second attempt as one message.
        // Why:      exec returned, so this Node exists but could not be started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`mvm: could not start Node at ${node} for ${program}: ${second.message}; ...`);
        // ```
        return Err(format!(
            "mvm: could not start Node at {} for {}: {second_error}; check that this file is an executable Node and run `{} {}` directly",
            node.display(),
            program.display(),
            node.display(),
            program.display(),
        ));
    }
    // What:     read `PATH` for the refusal's words when neither attempt found a Node.
    // Why:      the message names where `node` was looked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = process.env.PATH ?? '(unset)';
    // ```
    let search_path: String = match std::env::var_os("PATH") {
        // A set PATH is reported as written, lossily converted for the message only.
        Some(value) => value.to_string_lossy().into_owned(),
        // An unset PATH is reported as absent.
        None => String::from("(unset)"),
    };
    // What:     return the refusal naming the missed Node, its search place and both fixes.
    // Why:      the caller can install Node, widen PATH, or run today's program directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`mvm: looked for \`node\` on PATH (${searchPath}) and found none, and the program that started this mvm is not Node; put \`node\` on PATH or run \`node ${program}\` directly`);
    // ```
    return Err(format!(
        "mvm: looked for `{NODE_PROGRAM}` on PATH ({search_path}) and found none, and the program that started this mvm is not Node; install Node or put `{NODE_PROGRAM}` on PATH, or run `{NODE_PROGRAM} {}` directly",
        program.display(),
    ));
}

/// Run one Node attempt by replacing this process,
/// answering only its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execNode(node: string, program: string, argumentsList: string[]): Error {
///   try { execve(node, [node, program, ...argumentsList], process.env); } catch (error) { return error; }
/// }
/// ```
#[cfg(unix)]
fn exec_node(
    node: &OsStr,
    program: &Path,
    arguments: &[OsString],
) -> io::Error {
    // What:     build a command for the chosen Node executable.
    // Why:      each attempt may name a different Node while the arguments stay the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(node);
    // ```
    let mut command = Command::new(node);
    // What:     put today's TypeScript file first in Node's argument list.
    // Why:      Node treats the first argument as the script to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.arg(program);
    // ```
    command.arg(program);
    // What:     append every caller argument unchanged and in order.
    // Why:      `mvm` sees exactly the words the caller typed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(argumentsList);
    // ```
    command.args(arguments);
    // What:     `command.exec()` replaces this process with Node, inheriting cwd, environment and all streams.
    // Why:      `exec` never returns on success; its `io::Error` is the failure value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return execveError;
    // ```
    return command.exec();
}

/// Find Node as the executable of the process that started this wrapper,
/// when that is Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeThatStartedThisProcess(): string | undefined {
///   const executable = try { readlinkSync(`/proc/${process.ppid}/exe`); } catch { return undefined; }
///   return basename(executable) === 'node' ? executable : undefined;
/// }
/// ```
#[cfg(unix)]
fn node_that_started_this_process() -> Option<PathBuf> {
    // What:     ask Linux's process filesystem for the parent executable's link.
    // Why:      it answers the real path of the Node binary that started this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = readlinkSync(`/proc/${process.ppid}/exe`);
    // ```
    let executable: PathBuf = match fs::read_link(format!("/proc/{}/exe", parent_id())) {
        // The link's target is the executable path; it is used when its file name is `node`.
        Ok(path) => path,
        // A system without `/proc` or a parent that is gone has no such answer.
        Err(_) => return None,
    };
    // What:     `file_name()` borrows the last path segment and compares it with `OsStr::new("node")`.
    // Why:      a parent named `bash` or another program must not be started as Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (basename(executable) !== 'node') return undefined;
    // ```
    if executable.file_name() != Some(OsStr::new(NODE_PROGRAM)) {
        // Another program started this wrapper, so it is not the Node to use.
        return None;
    }
    // What:     return the parent's own Node path as the fallback executable.
    // Why:      the caller starts it by absolute path without changing PATH for today's program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return executable;
    // ```
    return Some(executable);
}
