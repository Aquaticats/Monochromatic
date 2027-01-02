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
///     Reads the `--no-spot` and `--rental` words and refuses asking for both kinds.
/// Why:
///     The shared reading keeps every command that answers a rental from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as rentalOptions from './rental-options.ts';
/// ```
#[cfg(unix)]
mod rental_options;

/// What:
///     Finds the module that answers one command for one backend.
/// Why:
///     The file that reads the command line stays the same when another command moves here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerOfTheBackend } from './which-backend-answers-a-command.ts';
/// ```
#[cfg(unix)]
mod which_backend_answers_a_command;

/// What:
///     Hands a command line to today's TypeScript program.
/// Why:
///     A command this program does not answer runs there unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from './hand-over.ts';
/// ```
#[cfg(unix)]
mod handing_over_to_the_typescript_program;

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
///     Watches the signals that stop a Beam create and runs one create call.
/// Why:
///     A stopped create removes what Beam made and ends with that signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchingBeamCreateSignals } from './backend/beam/create-interruption.ts';
/// ```
#[cfg(unix)]
mod beam_create_signals;

/// What:
///     Builds the lines,
///     failure sentences,
///     template choices and answer readers a Beam create uses.
/// Why:
///     Every printed byte and every failure words match today's TypeScript program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCreate } from './backend/beam/create.ts';
/// ```
#[cfg(unix)]
mod beam_create_text;

/// What:
///     Reads a Beam create's kept price list,
///     idle limit and recipe lock,
///     and builds its arguments and size and ready lines.
/// Why:
///     The same files,
///     numbers and lines decide today's machine and cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBeamPriceList } from './backend/price-lists/beam-price-list.ts';
/// ```
#[cfg(unix)]
mod beam_create_setup;

/// What:
///     Builds the words and processor counts of a Beam quota wait.
/// Why:
///     The waiting,
///     accepted and refusal lines match today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handleAccountQuotaRefusal } from './backend/beam/quota-wait.ts';
/// ```
#[cfg(unix)]
mod beam_create_quota;

/// What:
///     Answers `mvm --backend beam create` itself.
/// Why:
///     The plain create makes the same machine and lines without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCreate } from './backend/beam/create.ts';
/// ```
#[cfg(unix)]
mod beam_create_answer;

/// What:
///     Checks one Beam create call and prepares its allocation,
///     price list and template.
/// Why:
///     Every form outside the plain case is handed over before anything is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCreate } from './backend/beam/create.ts';
/// ```
#[cfg(unix)]
mod beam_create_plan;

/// What:
///     Tries Beam's tiers for one create,
///     waits for quota room and removes what failed attempts left.
/// Why:
///     The tier order,
///     fallbacks and cleanup match today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCreate } from './backend/beam/create.ts';
/// ```
#[cfg(unix)]
mod beam_create_attempts;

/// What:
///     Lists Beam's machines for cleanup and removes what a failed create left.
/// Why:
///     A failed or stopped create leaves no machine behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { discardFailedCreate } from './backend/beam/create-failure.ts';
/// ```
#[cfg(unix)]
mod beam_create_cleanup;

/// What:
///     Waits for room under Beam's account processor quota and retries the same tier.
/// Why:
///     A quota refusal waits with today's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handleAccountQuotaRefusal } from './backend/beam/quota-wait.ts';
/// ```
#[cfg(unix)]
mod beam_create_quota_wait;

/// What:
///     Counts the running processors Beam's listing holds for a quota wait.
/// Why:
///     The waiting line names both counts or why they could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamQuotaWaitHolders } from './backend/beam/quota-wait.ts';
/// ```
#[cfg(unix)]
mod beam_create_quota_holders;

/// What:
///     Reads Beam's stored template listing into rows and stored template views.
/// Why:
///     A create sweeps expired dev-tools templates and may boot a fresh one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBeamTemplatesAt } from './backend/beam/stored-image-store.ts';
/// ```
#[cfg(unix)]
mod beam_create_template_reading;

/// What:
///     Splits stored templates into fresh and expired and sweeps the expired ones.
/// Why:
///     A create with no recipe lock chooses the newest fresh template and removes expired ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { storedImagesAt } from './backend/stored-cloud-images/stored-image-lifetime.ts';
/// ```
#[cfg(unix)]
mod beam_create_template_choice;

/// What:
///     Answers `mvm --backend beam sizes` from the kept price list.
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
///     Answers `mvm --backend beam leftovers` from Beam's machine and template listings and this host's folders.
/// Why:
///     The listing prints today's lines without starting Node and removes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamLeftovers } from './backend/beam/destroy-and-list.ts';
/// ```
#[cfg(unix)]
mod beam_leftovers_answer;
/// What:
///     Answers `mvm --backend beam remove-template <name>` from Beam's template
///     and machine listings,
///     removal call and confirming listing.
/// Why:
///     The command removes one kept Beam template without starting Node,
///     and every other form is refused in today's words or handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamRemoveCommitTemplate } from './backend/beam/remove-template.ts';
/// ```
#[cfg(unix)]
mod beam_remove_template_answer;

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
///     Answers a plain create at the Podman backend for the plain image and sizes.
/// Why:
///     The plain create makes today's machine without Node and cleans up when it fails or stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanCreate } from './backend/podman/create.ts';
/// ```
#[cfg(unix)]
mod podman_create_answer;

/// What:
///     Reads whether the cgroup hierarchy can carry the shared Podman disk-weight options.
/// Why:
///     Both programs must pass the container engine the same create words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diskWeightArguments } from '@monochromatic-dev/container-limit-core/ts';
/// ```
#[cfg(unix)]
mod podman_create_disk_weight;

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
///     Answers `mvm --backend auto exec` through the exec answer of the recorded provider.
/// Why:
///     A ready record names one provider whose exec answer this program already answers.
#[cfg(unix)]
mod auto_exec_answer;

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
///     Reads the hosts file that names the computers `mvm` reaches over SSH.
/// Why:
///     Host backends pick their computer before any host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostsForBackend } from './backend/hosts/config.ts';
/// ```
#[cfg(unix)]
mod hosts_file_reading;

/// What:
///     Runs commands on a host computer over SSH with today's kept connection,
///     deadlines and failure words.
/// Why:
///     `list` at Hyper-V reaches another computer and later host backends share this layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './backend/hosts/ssh-command-run.ts';
/// ```
#[cfg(unix)]
mod ssh_to_a_host;

/// What:
///     Answers `mvm --backend hyper-v list` from the notes and states read over SSH.
/// Why:
///     The listing prints today's rows without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hyperVBackend } from './backend/hyper-v/operations.ts';
/// ```
#[cfg(unix)]
mod hyper_v_list_answer;

/// What:
///     Answers `mvm --backend hyper-v exec` from the machine's note,
///     PowerShell Direct or the relay and guest ssh.
/// Why:
///     A command runs inside a Hyper-V machine without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hyperVExec } from './backend/hyper-v/machine-command.ts';
/// ```
#[cfg(unix)]
mod hyper_v_exec_answer;

/// What:
///     Answers `mvm --backend utm list` from the Mac's notes and UTM's machine list.
/// Why:
///     The listing prints today's rows without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmBackend } from './backend/utm/operations.ts';
/// ```
#[cfg(unix)]
mod utm_list_answer;

/// What:
///     Answers `mvm --backend utm exec <name> -- <command…>` for a Linux guest of a Mac.
/// Why:
///     The ordinary exec runs the guest command over SSH without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmBackend } from './backend/utm/operations.ts';
/// ```
#[cfg(unix)]
mod utm_exec_answer;

/// What:
///     Holds the Mac calls,
///     settings and clean-up steps the UTM answers share.
/// Why:
///     Listing,
///     exec and destroy ask the Mac the same questions and end its machines the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmList, utmIpAddress } from './backend/utm/utm-list.ts';
/// ```
#[cfg(unix)]
mod utm_on_a_mac;

/// What:
///     Answers `mvm --backend utm destroy <name>` from the Mac's notes and today's machine-ending calls.
/// Why:
///     One named Linux UTM machine ends without starting Node,
///     and every other case is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroy } from './backend/utm/utm-destroy-operations.ts';
/// ```
#[cfg(unix)]
mod utm_destroy_answer;

/// What:
///     Answers a host backend's `list` and its `ls` alias from the hosts file and the printed rows.
/// Why:
///     Hyper-V and Windows Sandbox share the same listing flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
#[cfg(unix)]
mod host_list_answering;

/// What:
///     Reads the notes a host backend keeps and holds the host paths and PowerShell helpers.
/// Why:
///     Hyper-V and Windows Sandbox note their machines on the same computer in the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostNotes } from './backend/hosts/host-note.ts';
/// ```
#[cfg(unix)]
mod notes_on_a_host;

/// What:
///     Answers `mvm --backend hyper-v destroy <name>` from notes read over SSH
///     and today's host destroy script.
/// Why:
///     One named Hyper-V machine ends without starting Node,
///     and every other case is handed over before a changing command goes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyHyperVMachine } from './backend/hyper-v/destroy.ts';
/// ```
#[cfg(unix)]
mod hyper_v_destroy_answer;

/// What:
///     Builds the PowerShell that removes one machine's deadline task on a Windows host.
/// Why:
///     The Hyper-V listing's clean-up and its destroy both end a machine's task along with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeDeadlineTaskScript } from './backend/hyper-v/scheduled-task.ts';
/// ```
#[cfg(unix)]
mod hyper_v_deadline_task_script;

/// What:
///     Answers `mvm --backend windows-sandbox list` from the notes and open sandboxes read over SSH.
/// Why:
///     The listing prints today's rows without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsSandboxBackend } from './backend/windows-sandbox/index.ts';
/// ```
#[cfg(unix)]
mod windows_sandbox_list_answer;

/// What:
///     Answers `mvm --backend windows-sandbox destroy <name>` from the host's note and today's sandbox tasks.
/// Why:
///     One named sandbox ends without starting Node,
///     and every other case is handed over before a changing command goes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyWindowsSandbox } from './backend/windows-sandbox/destroy-sandbox.ts';
/// ```
#[cfg(unix)]
mod windows_sandbox_destroy_answer;

/// What:
///     Runs the opening guards both host destroys share before they ask a host.
/// Why:
///     Hyper-V and Windows Sandbox destroy refuse and hand over the same cases in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the opening of destroyHyperVMachine and destroyWindowsSandbox
/// ```
#[cfg(unix)]
mod host_destroy_preflight;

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
///     Reads one project-wide aggregated instances listing and keeps the selected zones' records in zone order.
/// Why:
///     A default listing asks every zone's instances in one request on the shared connection pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAggregatedInstances } from './backend/gcloud/gcloud-https-listings.ts';
/// ```
#[cfg(unix)]
mod gcloud_instances_aggregated;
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
///     Shares Amazon's sign-in,
///     signed requests,
///     XML and JSON answers,
///     pages,
///     fallback reads and local records between `list` and `destroy`.
/// Why:
///     Both commands ask Amazon and read the same local files the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as aws from './backend/aws/index.ts';
/// ```
mod aws_requests;

///     Sends the Compute Engine writes a destroy needs over HTTPS.
/// Why:
///     A delete waits for its operation and retries only where today's program retries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeGcloudOverHttps } from './backend/gcloud/gcloud-https-writes.ts';
/// ```
#[cfg(unix)]
mod gcloud_https_writes;

/// What:
///     Sends one Compute Engine delete request and waits for its operation.
/// Why:
///     A delete and an operation wait share the read client's sign-in and deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendStep } from './backend/gcloud/gcloud-https-write-steps.ts';
/// ```
#[cfg(unix)]
mod gcloud_https_write_requests;

/// What:
///     Reads sixteen random bytes from the operating system for request ids and launch markers.
/// Why:
///     Both the Google Cloud request id and the libvirt exec marker need unpredictable bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomBytes } from 'node:crypto';
/// ```
#[cfg(unix)]
mod os_random_bytes;

/// What:
///     Reads Google Cloud disk records and lists disks over HTTPS.
/// Why:
///     The destroy waits until its boot disk leaves the listing and scans kept templates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listGcloudDisks } from './backend/gcloud/machine-presence.ts';
/// ```
#[cfg(unix)]
mod gcloud_disk_reading;

/// What:
///     Builds the sentences a Google Cloud destroy prints when its delete fails or the listing does not confirm it gone.
/// Why:
///     Today's program masks a failed delete's words and names both commands in one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyNotConfirmedMessage } from './backend/gcloud/wait-until-a-gcloud-machine-is-gone.ts';
/// ```
#[cfg(unix)]
mod gcloud_destroy_text;

/// What:
///     Waits until two listing reads in a row find a Google Cloud machine and its boot disk gone,
///     and checks whether a kept SSH connection socket stands for it.
/// Why:
///     A destroy answers done only after Google Cloud's listings let the machine go,
///     and a kept connection socket needs today's SSH client,
///     so that call is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitUntilGcloudGone } from './backend/gcloud/wait-until-a-gcloud-machine-is-gone.ts';
/// ```
#[cfg(unix)]
mod gcloud_destroy_waiting_and_kept_connections;

/// What:
///     Answers `mvm --backend gcloud destroy <name>` from Compute Engine's HTTPS writes.
/// Why:
///     The command ends a Google Cloud machine and removes its record without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudDestroy } from './backend/gcloud/destroy-and-list.ts';
/// ```
#[cfg(unix)]
mod gcloud_destroy_answer;

/// What:
///     Answers `mvm --backend gcloud remove-template <name>` from Compute Engine's HTTPS writes.
/// Why:
///     The command removes a kept template disk without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudRemoveCommitTemplate } from './backend/gcloud/remove-template.ts';
/// ```
#[cfg(unix)]
mod gcloud_remove_template_answer;

/// What:
///     Finds,
///     in one disks listing,
///     the disks that belong to the typed name.
/// Why:
///     One listing read whole cannot split a disk a saving run labels between two listings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listGcloudDisks } from './backend/gcloud/machine-presence.ts';
/// ```
#[cfg(unix)]
mod gcloud_remove_template_finding;

/// What:
///     Builds today's refusals of a template removal when no disk of the name stands.
/// Why:
///     Each missing case prints a different sentence naming what stands instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The refusal sentences of remove-template.ts.
/// ```
#[cfg(unix)]
mod gcloud_remove_template_refusals;

/// What:
///     Removes every matched disk,
///     waiting until Google's listing omits each one.
/// Why:
///     Today's order deletes and confirms one disk before the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deleteGcloudRunCommitDisk } from './backend/gcloud/run-commit-templates.ts';
/// ```
#[cfg(unix)]
mod gcloud_remove_template_removing;

/// What:
///     Holds and reads the local run-commit lock that guards a leftover disk.
/// Why:
///     Today's remove-template refuses while a live run of the name holds its lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { acquireRunCommitLock } from './backend/run-commit/run-commit-lock.ts';
/// ```
#[cfg(unix)]
mod run_commit_lock;

/// What:
///     Runs the ssh and gcloud connection calls a Google Cloud exec makes.
/// Why:
///     The exec answer shares today's key,
///     route,
///     kept socket and message handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnGcloudMachine } from './backend/gcloud/kept-ssh-connection.ts';
/// ```
#[cfg(unix)]
mod gcloud_exec_ssh;

/// What:
///     Answers `mvm --backend gcloud exec <name> -- <command…>` over today's listing and ssh call.
/// Why:
///     The plain exec runs the command in a Google machine without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gcloudExec } from './backend/gcloud/ssh.ts';
/// ```
#[cfg(unix)]
mod gcloud_exec_answer;

/// What:
///     Answers `mvm --backend aws list` from Amazon EC2's signed HTTPS reads.
/// Why:
///     The listing prints today's rows and failures without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printListing } from './list-command.ts';
/// ```
#[cfg(unix)]
mod aws_list_answer;

/// What:
///     Answers `mvm --backend aws destroy <name>` from Amazon EC2's signed requests,
///     the schedule and launch template removals,
///     the local records and the host folder.
/// Why:
///     The plain destroy prints today's lines and exits with today's status without starting Node,
///     and every other form is handed over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { awsDestroy } from './backend/aws/destroy.ts';
/// ```
mod aws_destroy_answer;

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

/// Import the operating-system string that holds one caller argument.
/// What:
///     `OsString` owns one argument as the system gave it.
///     Its sibling `String` holds only valid UTF-8.
/// Why:
///     An argument reaches the answer and the hand-over unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.argv holds strings.
/// ```
#[cfg(unix)]
use std::ffi::OsString;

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
            if let Err(message) = handing_over_to_the_typescript_program::run() {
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
