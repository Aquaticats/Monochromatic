//! What:
//!     Chooses the command that runs virsh on this host.
//! Why:
//!     Today's libvirt listing resolves its tool from an environment variable,
//!     from an executable on PATH or from the virt-manager Flatpak,
//!     and a malformed variable must be handed over before anything starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/libvirt-tools.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     Each libvirt command reads its tool variables and PATH from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem call that reads a path's entry facts.
/// What:
///     `std::fs::metadata` follows symbolic links to a path's facts.
///     Its sibling `symlink_metadata` reads the link itself.
/// Why:
///     Today's tool lookup treats an executable entry on PATH as bare `virsh`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.promises.access(path, constants.X_OK).
/// ```
use std::fs;

/// Import the Unix permission bits that say whether a file may be executed.
/// What:
///     `PermissionsExt::mode` answers a file's permission bits.
///     Its sibling `set_readonly` cannot express an executable mode.
/// Why:
///     A PATH entry named `virsh` counts only when it carries an execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.constants.X_OK.
/// ```
use std::os::unix::fs::PermissionsExt as _;

/// Import the path type that joins a PATH folder and an executable name.
/// What:
///     `Path` is a borrowed filesystem path.
///     Its sibling `PathBuf` owns a path that can be changed.
/// Why:
///     Each PATH folder's candidate executable is named by joining the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: path.join.
/// ```
use std::path::Path;

/// Import the configured-command parser and the shared program runner.
/// What:
///     `parse_json_command` reads one JSON array command value,
///     `run_program` starts one program with its words and optional deadline,
///     and `ProgramAnswer` holds the finished status and streams.
///     Their sibling is today's `parseToolCommand` and `spawn`.
/// Why:
///     The Flatpak probe is one program run with no deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
/// Import the configured-command parser,
/// the shared program runner for who asked and the caller's path folders.
/// What:
///     `parse_json_command` reads one JSON array command value,
///     `run_program_for` starts one program with who asked's environment,
///     and `path_folders_for` splits one variable of who asked into folders.
///     Their sibling is `run_program` for this process's own value.
/// Why:
///     The Flatpak probe and the PATH lookup read who asked's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    parse_json_command,
    path_folders_for,
    run_program_for,
};

/// Environment variable holding the command that runs `virsh`,
/// copied from `VIRSH_COMMAND_ENV` in `package/mvm/cli/src/libvirt-tools-configuration.ts:29`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIRSH_COMMAND_ENV = 'MVM_VIRSH_COMMAND';
/// ```
const VIRSH_COMMAND_ENV: &str = "MVM_VIRSH_COMMAND";

/// Environment variable holding the command that runs `qemu-img`,
/// copied from `QEMU_IMG_COMMAND_ENV` in `package/mvm/cli/src/libvirt-tools-configuration.ts:34`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QEMU_IMG_COMMAND_ENV = 'MVM_QEMU_IMG_COMMAND';
/// ```
const QEMU_IMG_COMMAND_ENV: &str = "MVM_QEMU_IMG_COMMAND";

/// Flatpak application whose sandbox ships libvirt and QEMU,
/// copied from `VIRT_MANAGER_FLATPAK` in `package/mvm/cli/src/libvirt-tools-configuration.ts:49`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIRT_MANAGER_FLATPAK = 'org.virt_manager.virt-manager';
/// ```
const VIRT_MANAGER_FLATPAK: &str = "org.virt_manager.virt-manager";

/// Where the virsh command came from,
/// copied from `ToolOrigin` in `package/mvm/cli/src/libvirt-tools-configuration.ts:53`.
/// What:
///     `Environment` means `MVM_VIRSH_COMMAND` named it,
///     `Flatpak` means the virt-manager Flatpak was found,
///     and `Path` means the bare name `virsh`.
///     Its sibling is today's advice sentence that names each origin.
/// Why:
///     The failure advice prints a different start command for each origin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolOrigin = 'environment' | 'flatpak' | 'path';
/// ```
pub(crate) enum ToolOrigin {
    /// The command came from `MVM_VIRSH_COMMAND`.
    Environment,
    /// The command runs inside the virt-manager Flatpak.
    Flatpak,
    /// The command is the bare executable name `virsh`.
    Path,
}

/// One command that runs virsh on this host.
/// What:
///     `VirshTool` holds the executable and its leading arguments plus where it came from.
///     Its sibling is today's `ToolCommand` type.
/// Why:
///     The probe,
/// the listing and their failure advice all use these same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VirshTool = { executable: string; leading: string[]; origin: ToolOrigin };
/// ```
pub(crate) struct VirshTool {
    /// Executable name or path of virsh.
    pub(crate) executable: String,
    /// Arguments placed before virsh's own words.
    pub(crate) leading: Vec<String>,
    /// Where this command was chosen from.
    pub(crate) origin: ToolOrigin,
}

/// The executable and leading words as one JSON array.
/// What:
///     `pub(crate) fn tool_json` builds the word list today's advice prints.
///     Its sibling is today's `JSON.stringify(virsh.argv)`.
/// Why:
///     `sessionDaemonAdvice` quotes the configured command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(virsh.argv)
/// ```
pub(crate) fn tool_json(tool: &VirshTool) -> String {
    // What: the executable followed by its leading arguments, borrowed in order.
    // Why:  serde writes the JSON array today's advice prints.
    let words: Vec<&str> = std::iter::once(tool.executable.as_str())
        .chain(tool.leading.iter().map(String::as_str))
        .collect();
    return serde_json::to_string(&words).unwrap_or_default();
}

/// Whether a path may be executed by this user.
/// What:
///     `fn is_executable` reads the path's metadata and checks an execute permission bit.
///     Its sibling is a path probe that follows no symbolic link.
/// Why:
///     Today's tool lookup accepts a PATH entry only when the user may execute it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isExecutable(path) { try { await access(path, constants.X_OK); return true; } catch { return false; } }
/// ```
fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    return (metadata.permissions().mode() & 0o111) != 0;
}

/// Whether a bare executable name resolves through `PATH`.
/// What:
///     `fn is_on_path` checks each non-empty PATH folder for an executable named `name`.
///     Its sibling is today's `isOnPath`.
/// Why:
///     Without a configured command,
///today's program uses bare `virsh` when it is on PATH and the Flatpak otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOnPath = (name) => (process.env.PATH ?? '').split(':').filter(Boolean).some((dir) => isExecutable(join(dir, name)));
/// ```
fn is_on_path(
    who: &WhoAsked,
    name: &str,
) -> bool {
    for directory in path_folders_for(who, "PATH") {
        if directory.as_os_str().is_empty() {
            continue;
        }
        if is_executable(directory.join(name).as_path()) {
            return true;
        }
    }
    return false;
}

/// Whether the virt-manager Flatpak is installed.
/// What:
///     `fn is_flatpak_installed` runs `flatpak info --show-ref org.virt_manager.virt-manager`
///     and answers whether it exited zero.
///     Its sibling is today's `isFlatpakInstalled`.
/// Why:
///     When bare virsh is missing a host may still run it inside this Flatpak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isFlatpakInstalled() { try { await spawn({ command: 'flatpak', args: ['info', '--show-ref', VIRT_MANAGER_FLATPAK] }); return true; } catch { return false; } }
/// ```
fn is_flatpak_installed(who: &WhoAsked) -> bool {
    let answer = run_program_for(
        who,
        "flatpak",
        &[],
        &["info", "--show-ref", VIRT_MANAGER_FLATPAK],
        &[],
        Option::None,
        None,
    );
    return match answer {
        Ok(finished) => finished.status == Some(0),
        Err(_cannot_start) => false,
    };
}

/// Choose the command that runs virsh on this host.
/// What:
///     `pub(crate) fn tool_command` reads both libvirt tool variables,
///     checks whether bare virsh or the Flatpak is present when either variable is empty,
///     and answers the chosen command or nothing when a variable is malformed.
///     Its sibling is today's `libvirtTools` and `chooseLibvirtTools`.
/// Why:
///     A malformed variable is handed over to today's precise refusal before any program asks libvirt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function libvirtTools() { ... return { virsh: choose(...) }; }
/// ```
pub(crate) fn tool_command(who: &WhoAsked) -> Option<VirshTool> {
    // What: the virsh variable's text, empty when unset.
    // Why:  empty means virsh is looked up on PATH or in the Flatpak.
    let virsh_value: &str = who.environment_text(VIRSH_COMMAND_ENV).unwrap_or_default();
    // What: the qemu-img variable's text, empty when unset.
    // Why:  today's resolution parses it too, even though a listing never runs qemu-img.
    let qemu_img_value: &str = who
        .environment_text(QEMU_IMG_COMMAND_ENV)
        .unwrap_or_default();
    // What: the configured virsh executable and leading words, when the variable is nonempty.
    // Why:  a malformed variable answers nothing and hands the whole call over.
    let configured: Option<(String, Vec<String>)> = if virsh_value.is_empty() {
        None
    } else {
        Some(parse_json_command(virsh_value)?)
    };
    if !qemu_img_value.is_empty() {
        parse_json_command(qemu_img_value)?;
    }
    // What: whether the host must be probed for a tool the variables did not name.
    // Why:  today's resolution probes once when either variable is empty.
    let needs_host_facts: bool = virsh_value.is_empty() || qemu_img_value.is_empty();
    // What: whether bare virsh is executable on PATH.
    // Why:  a missing bare virsh makes today's program try the Flatpak.
    let virsh_on_path: bool = needs_host_facts && is_on_path(who, "virsh");
    // What: whether the virt-manager Flatpak is installed.
    // Why:  it stands in for both tools only when bare virsh is missing.
    let flatpak_installed: bool = needs_host_facts && !virsh_on_path && is_flatpak_installed(who);
    // What: the command the variable named, when it named one.
    // Why:  an explicit variable wins over PATH and the Flatpak.
    if let Some((executable, leading)) = configured {
        return Some(VirshTool {
            executable,
            leading,
            origin: ToolOrigin::Environment,
        });
    }
    if !virsh_on_path && flatpak_installed {
        return Some(VirshTool {
            executable: String::from("flatpak"),
            leading: vec![
                String::from("run"),
                String::from("--command=virsh"),
                String::from(VIRT_MANAGER_FLATPAK),
            ],
            origin: ToolOrigin::Flatpak,
        });
    }
    return Some(VirshTool {
        executable: String::from("virsh"),
        leading: Vec::new(),
        origin: ToolOrigin::Path,
    });
}
