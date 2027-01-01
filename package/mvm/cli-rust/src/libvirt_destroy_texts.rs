//! What:
//!     Builds the refusal sentences and step-failure diagnostics today's libvirt
//!     destroy prints,
//!     and the name rule and `--by id` refusal it checks before libvirt runs.
//! Why:
//!     Every wrong call and every stopped step must say today's exact words after
//!     `mvm: `,
//!     naming the machine as typed,
//!     what is left and what to type next,
//!     with libvirt's or the operating system's answer under it.
//!     The sources are `package/mvm/cli/src/destroy-errors.ts:1-440`,
//!     `destroy.ts:394-423` and `package/mvm/guest-name/src/index.ts:81-84`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/destroy-errors.ts and destroy.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentences trim command output and caught answers with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = failure.stderr.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import one failed virsh call's command line and answer.
/// What:
///     `FailedStep` holds the rendered command line and the call's nonzero status and streams.
///     Its sibling is this module's own string builders.
/// Why:
///     A step failure's `commandAnswer` block quotes both the command line and its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FailedStep } from './destroy-errors.ts';
/// ```
use crate::libvirt_destroy_virsh::FailedStep;

/// Import the prefix mvm gives every libvirt domain name.
/// What:
///     `VM_PREFIX` is the text `mvm-` before every domain name and in every failure sentence.
///     Its sibling is the caller's unprefixed machine word.
/// Why:
///     Today's failure sentences and template refusal name the prefix where they do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from './config.ts';
/// ```
use crate::beam_list_reading::VM_PREFIX;

/// Whether one character may start an mvm guest name.
/// What:
///     `fn is_name_start` answers true for an ASCII letter or digit.
///     Its sibling `is_name_tail` also allows underscore and hyphen.
/// Why:
///     `validateName` requires the first character to be alphanumeric so a name cannot begin with an option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAlphaNum = (c) => /[A-Za-z0-9]/.test(c);
/// ```
fn is_name_start(character: char) -> bool {
    return character.is_ascii_alphanumeric();
}

/// Whether one character may follow the first character of an mvm guest name.
/// What:
///     `fn is_name_tail` answers true for an ASCII letter,
///     digit,
///     underscore or hyphen.
///     Its sibling `is_name_start` excludes underscore and hyphen.
/// Why:
///     Today's `validateName` accepts only those tail characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isVmNameChar = (c) => /[A-Za-z0-9_-]/.test(c);
/// ```
fn is_name_tail(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_' || character == '-';
}

/// Today's `validateName` refusal sentence for one invalid name,
/// or nothing when the name is valid.
/// What:
///     `pub(crate) fn invalid_name_message` checks a nonempty ASCII-alphanumeric first character
///     and only ASCII letters,
/// digits,
/// underscores and hyphens after it.
///     Its sibling is today's `validateName` throw in `package/mvm/guest-name/src/index.ts:81`.
/// Why:
///     An invalid name changes nothing,
///     and today's program refuses it before any template read or libvirt call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalidNameMessage(name: string): string | undefined { return isValidVmName(name) ? undefined : `invalid VM name: ${name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)`; }
/// ```
pub(crate) fn invalid_name_message(name: &str) -> Option<String> {
    // What: the first character of the name, or nothing for an empty name.
    // Why:  an empty name is refused without reading a character.
    let Some(first) = name.chars().next() else {
        return Some(format!(
            "invalid VM name: {name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)"
        ));
    };
    if !is_name_start(first) {
        return Some(format!(
            "invalid VM name: {name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)"
        ));
    }
    for character in name.chars().skip(1) {
        if !is_name_tail(character) {
            return Some(format!(
                "invalid VM name: {name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)"
            ));
        }
    }
    return None;
}

/// Today's sentence refusing the identifier reading on the libvirt backend,
/// copied from `destroy.ts:399-401`.
/// What:
///     `pub(crate) fn by_id_refusal` answers the sentence printed after `mvm: ` for `--by id`.
///     Its sibling is the name check that runs after this refusal.
/// Why:
///     A libvirt domain has no provider identifier,
///     so today's program refuses `--by id` before touching anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`the libvirt backend has no provider identifier for its machines: ...`);
/// ```
pub(crate) fn by_id_refusal() -> String {
    return String::from(
        "the libvirt backend has no provider identifier for its machines: each is this host's own libvirt domain, which mvm knows by the name it was created with, so --by id has nothing to look one up by. Name the machine instead, as mvm --backend libvirt destroy <name>, and list the names with mvm --backend libvirt list.",
    );
}

/// Today's sentence refusing a name that is a kept local run-commit template,
/// copied from `destroy.ts:410-413`.
/// What:
///     `pub(crate) fn template_refusal` names the template and the command that removes it.
///     Its sibling is the no-machine sentence for a name neither libvirt nor disk has.
/// Why:
///     A kept template is a warm cache and not a machine,
///     so destroying it must point at `remove-template`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`the name ${word} is a kept local run-commit template, not a machine: remove it with \`mvm --backend libvirt remove-template ${word}\``);
/// ```
pub(crate) fn template_refusal(name: &str) -> String {
    return format!(
        "the name {name} is a kept local run-commit template, not a machine: remove it with `mvm --backend libvirt remove-template {name}`"
    );
}

/// Today's sentence for a name neither libvirt defines nor the disk holds,
/// copied from `destroy.ts:324-326`.
/// What:
///     `pub(crate) fn no_vm_message` names the word and the missing folder path.
///     Its sibling is the template refusal for a kept template name.
/// Why:
///     A mistyped name still says so instead of succeeding silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`no VM named ${name}: libvirt defines none, and ${folder} does not exist`);
/// ```
pub(crate) fn no_vm_message(
    name: &str,
    folder: &str,
) -> String {
    return format!("no VM named {name}: libvirt defines none, and {folder} does not exist");
}

/// Lines quoting one failed virsh call under a label naming the call,
/// copied from `commandAnswer` in `destroy-errors.ts:62-88`.
/// What:
///     `fn command_answer` names the rendered command line,
///     how it ended and each trimmed standard-error line indented by two spaces,
///     or says it wrote nothing.
///     Its sibling is `call_answer` for an error that is not a virsh answer.
/// Why:
///     Every stopped step keeps libvirt's own words under its own explanation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandAnswer(step) { const ended = failure.exitCode === undefined ? `was ended by ${failure.signal ?? 'a signal'}` : `exited with status ${failure.exitCode}`; const written = failure.stderr.trim(); return [`the command's answer (${step.commandLine}), which ${ended}:`, ...(written === '' ? ['  it wrote nothing to standard error'] : written.split('\n').map((line) => `  ${line}`))]; }
/// ```
fn command_answer(step: &FailedStep) -> Vec<String> {
    // What: how the failed call ended in today's words.
    // Why:  a nonzero exit and a signal have different phrases.
    let ended: String = match step.failure.status {
        Some(code) => format!("exited with status {code}"),
        None => String::from("was ended by a signal"),
    };
    // What: the standard error with JavaScript's whitespace trimmed.
    // Why:  today's label quotes it without its blank edges.
    let written: String = trim_javascript(step.failure.stderr.as_str()).to_owned();
    // What: the label line naming the command and how it ended.
    // Why:  every answer block begins with this line.
    let mut lines: Vec<String> = vec![format!(
        "the command's answer ({}), which {ended}:",
        step.command_line
    )];
    if written.is_empty() {
        lines.push(String::from("  it wrote nothing to standard error"));
        return lines;
    }
    for line in written.split('\n') {
        lines.push(format!("  {line}"));
    }
    return lines;
}

/// Lines quoting one caught non-virsh answer under a caller-chosen label,
/// copied from `callAnswer` in `destroy-errors.ts:104-118`.
/// What:
///     `fn call_answer` writes the label naming who answered and what was being done,
///     then each trimmed line of the caught text indented by two spaces.
///     Its sibling is `command_answer` for a virsh failure.
/// Why:
///     A failed folder removal and a failed listing keep the answering side's words under a label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callAnswer({ failure, label, work }) { const written = caughtValueText(failure).trim(); return [`${label} (${work}):`, ...written.split('\n').map((line) => `  ${line}`)]; }
/// ```
fn call_answer(
    failure_text: &str,
    label: &str,
    work: &str,
) -> Vec<String> {
    // What: the answering side's text with JavaScript's whitespace trimmed.
    // Why:  today's label quotes it without its blank edges.
    let written: String = trim_javascript(failure_text).to_owned();
    // What: the label line naming who answered and the work in hand.
    // Why:  every non-virsh answer block begins with this line.
    let mut lines: Vec<String> = vec![format!("{label} ({work}):")];
    for line in written.split('\n') {
        lines.push(format!("  {line}"));
    }
    return lines;
}

/// Build today's `StopFailedError` message,
/// copied from `destroy-errors.ts:179-188`.
/// What:
///     `pub(crate) fn stop_failed_message` names the stop step,
///     the state libvirt reported,
///     the disk and folder still standing,
///     the next command and the failed stop's answer.
///     Its sibling is `undefine_failed_message` for the next step.
/// Why:
///     A force-stop that failed while the domain still runs leaves everything in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new StopFailedError({ diskPath, folder, name, state, step }).message
/// ```
pub(crate) fn stop_failed_message(
    disk_path: &str,
    folder: &str,
    name: &str,
    state: &str,
    step: &FailedStep,
) -> String {
    // What: every line of the stop failure in today's order.
    // Why:  the command line prints them joined by newlines after `mvm: `.
    let mut lines: Vec<String> = vec![
        format!(
            "stopping VM {name} did not finish: the force-stop, the step that switches the machine off, failed, and libvirt still reports {VM_PREFIX}{name} as {state}"
        ),
        format!(
            "what may be left: the domain, still {state}, with its libvirt definition and its disk at {disk_path}, and the machine's folder {folder} with everything in it, which mvm did not touch"
        ),
        format!(
            "next: run `mvm --backend libvirt destroy {name}` again; if the guest will not stop, shut it down from its own console with `mvm --backend libvirt shell {name}` and run the destroy again"
        ),
    ];
    lines.extend(command_answer(step));
    return lines.join("\n");
}

/// Build today's `UndefineFailedError` message,
/// copied from `destroy-errors.ts:224-236`.
/// What:
///     `pub(crate) fn undefine_failed_message` names the failed undefine,
///     what may be left,
///     whether the stop also failed,
///     that nothing was removed from disk and the next command,
///     then quotes the failed stop when there was one and the failed undefine.
///     Its sibling is `destruction_unknown_message` for a listing that also failed.
/// Why:
///     A definition still standing must not lose its disk;
/// the person learns which step stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new UndefineFailedError({ diskPath, folder, name, step, stop }).message
/// ```
pub(crate) fn undefine_failed_message(
    disk_path: &str,
    folder: &str,
    name: &str,
    step: &FailedStep,
    stop: Option<&FailedStep>,
) -> String {
    // What: every line of the undefine failure in today's order.
    // Why:  the command line prints them joined by newlines after `mvm: `.
    let mut lines: Vec<String> = vec![
        format!(
            "removing VM {name} did not finish: the undefine, the step that deletes libvirt's definition of the machine and the storage that definition names, failed, and libvirt still defines {VM_PREFIX}{name}"
        ),
        format!(
            "what may be left: the definition, and its storage volumes, which for a machine mvm made is the disk at {disk_path} and any other volume the definition names"
        ),
    ];
    match stop {
        None => lines.push(String::from(
            "nothing of the machine is running: this destroy stopped it, or libvirt reported it already stopped, before the undefine was asked",
        )),
        Some(_failed) => lines.push(String::from(
            "what mvm cannot tell: whether the guest is still running, because the force-stop before this step failed too, and that command's answer is the first block below",
        )),
    }
    lines.push(format!(
        "mvm removed nothing from this host: the folder {folder} and everything in it is as it was"
    ));
    lines.push(format!(
        "next: run `mvm --backend libvirt destroy {name}` again, which sends the same steps; if libvirt keeps refusing, the command's answer at the end of this message says why"
    ));
    if let Some(failed_stop) = stop {
        lines.extend(command_answer(failed_stop));
    }
    lines.extend(command_answer(step));
    return lines.join("\n");
}

/// Build today's `DestructionUnknownError` message,
/// copied from `destroy-errors.ts:288-304`.
/// What:
///     `pub(crate) fn destruction_unknown_message` names the failed undefine and failed listing,
///     what may be left,
///     the next commands,
///     and quotes both failures.
///     Its sibling is `undefine_failed_message` when the listing answered.
/// Why:
///     A listing that failed too leaves it unknown whether the definition stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new DestructionUnknownError({ diskPath, folder, listingFailure, name, undefine }).message
/// ```
pub(crate) fn destruction_unknown_message(
    disk_path: &str,
    folder: &str,
    listing_failure: &str,
    name: &str,
    undefine: &FailedStep,
) -> String {
    // What: every line of the unknown-state failure in today's order.
    // Why:  the command line prints them joined by newlines after `mvm: `.
    let mut lines: Vec<String> = vec![
        format!(
            "VM {name} is in an unknown state: the undefine failed, and the listing that says whether libvirt still defines {VM_PREFIX}{name} failed too, so mvm cannot tell what is left"
        ),
        format!(
            "what may be left: the libvirt definition, and the storage volumes that definition names (the disk at {disk_path} for a machine mvm made), or neither, or one of them"
        ),
        format!(
            "mvm removed nothing from this host: the folder {folder} and everything in it is as it was"
        ),
        format!(
            "next: run `mvm --backend libvirt list` to see whether {VM_PREFIX}{name} is still defined, then run `mvm --backend libvirt destroy {name}` again"
        ),
    ];
    lines.extend(command_answer(undefine));
    lines.extend(call_answer(
        listing_failure,
        "the listing's answer",
        &format!("the listing mvm asks after a failed undefine, {VM_PREFIX}{name}"),
    ));
    return lines.join("\n");
}

/// Build today's `StorageLeftError` message,
/// copied from `destroy-errors.ts:342-350`.
/// What:
///     `pub(crate) fn storage_left_message` names the definition that went,
///     the possible volume outside the removed folder,
///     the next action and the failed undefine's answer.
///     Its sibling is `folder_left_message` when the folder removal also failed.
/// Why:
///     Libvirt can drop a definition and then fail to remove storage,
/// and the person must learn the volume may remain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new StorageLeftError({ diskPath, folder, name, step }).message
/// ```
pub(crate) fn storage_left_message(
    disk_path: &str,
    folder: &str,
    name: &str,
    step: &FailedStep,
) -> String {
    // What: every line of the storage-left failure in today's order.
    // Why:  the command line prints them joined by newlines after `mvm: `.
    let mut lines: Vec<String> = vec![
        format!(
            "VM {name}'s definition is gone, but libvirt reported that it could not remove the machine's storage: libvirt defined {VM_PREFIX}{name} when mvm asked for the undefine, and after the undefine failed it defines no machine of that name, so a volume the definition named may still be there"
        ),
        format!(
            "what may be left: a storage volume the definition named, at the path the command's answer names, which is outside {folder} because mvm removed that folder and the disk it kept at {disk_path}"
        ),
        format!(
            "next: delete the file the answer names if it should go; `mvm --backend libvirt list` names no machine called {name}"
        ),
    ];
    lines.extend(command_answer(step));
    return lines.join("\n");
}

/// Build today's `FolderLeftError` message,
/// copied from `destroy-errors.ts:400-421`.
/// What:
///     `pub(crate) fn folder_left_message` names the folder removal that failed,
///     what is still inside the folder,
///     the next commands,
///     and quotes any failed storage removal and the operating system's answer.
///     Its sibling is `storage_left_message` when the folder was removed.
/// Why:
///     The folder holds the guest's shared files,
/// so a failure to remove it must name it and the OS refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new FolderLeftError({ cause, folder, name, storageLeft }).message
/// ```
pub(crate) fn folder_left_message(
    cause_text: &str,
    folder: &str,
    name: &str,
    storage_left: Option<&FailedStep>,
) -> String {
    // What: every line of the folder-left failure in today's order.
    // Why:  the command line prints them joined by newlines after `mvm: `.
    let mut lines: Vec<String> = vec![
        format!(
            "removing the folder of VM {name} did not finish: libvirt defines no machine named {VM_PREFIX}{name}, and the folder {folder} is still there"
        ),
        String::from(
            "the step that failed is the folder removal, the last step of a destroy, which deletes everything this host kept under the machine's name",
        ),
        String::from(
            "what may be left: the folder, and everything still inside it, which is its domain XML, the machine's metadata, and any files in its shared folder",
        ),
        format!(
            "next: run `mvm --backend libvirt destroy {name}` again, which removes the folder now that libvirt holds nothing of the machine, or delete it by hand with `rm --recursive --force -- {folder}`"
        ),
    ];
    if let Some(failed_storage) = storage_left {
        lines.push(String::from(
            "libvirt also reported that it could not remove the machine's storage, so a volume the definition named may be left outside this folder, and its answer follows",
        ));
        lines.extend(command_answer(failed_storage));
    }
    lines.extend(call_answer(
        cause_text,
        "the operating system's answer",
        &format!("removing {folder}"),
    ));
    return lines.join("\n");
}
