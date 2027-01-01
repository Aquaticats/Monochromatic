//! What:
//! Finds the container name the way Starship's Linux container module does.
//! Why:
//! The prompt shows a container marker where Starship would,
//! and the check order and marker files must match Starship v1.28.0 `src/modules/container.rs:15-77`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readContainerName(machine: MachineThePromptRunsOn): string | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads files and their metadata.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// Container markers are files and folders below the machine's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, existsSync } from 'node:fs';
/// ```
use std::fs;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root.
/// Why:
/// Tests can place container marker files under a disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from './the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The OpenVZ directory Starship checks first.
const OPENVZ_MARKER: &str = "proc/vz";

/// The OpenVZ directory whose presence cancels the OpenVZ marker.
const OPENVZ_BC_MARKER: &str = "proc/bc";

/// The OCI container manager marker.
const OCI_MARKER: &str = "run/host/container-manager";

/// The Incus socket marker.
const INCUS_MARKER: &str = "dev/incus/sock";

/// The podman and others marker file,
/// whose lines may name a container.
const CONTAINER_ENV_MARKER: &str = "run/.containerenv";

/// The systemd container marker file.
const SYSTEMD_CONTAINER_MARKER: &str = "run/systemd/container";

/// The Docker marker file.
const DOCKER_MARKER: &str = ".dockerenv";

/// The line prefix Starship reads a container name from.
const CONTAINER_NAME_PREFIX: &str = "name=\"";

/// The line prefix Starship reads a container image from.
const CONTAINER_IMAGE_PREFIX: &str = "image=\"";

/// The quote character trimmed from a container image line.
const QUOTE: char = '"';

/// The name Starship uses for a podman marker with no readable name or image.
const DEFAULT_PODMAN_NAME: &str = "podman";

/// What:
/// Reads a container name from the lines of the container marker file.
/// Why:
/// Starship looks for a `name="..."` line first and then an `image="..."` line
/// (`src/modules/container.rs:38-54`),
/// falling back to `podman`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameFromContainerEnv(contents: string): string {
///   for (const line of contents.split('\n')) {
///     if (line.startsWith('name="')) {
///       const value = line.slice(6);
///       if (value.endsWith('"')) return value.slice(0, -1);
///     } else if (line.startsWith('image="')) {
///       const rest = line.slice(7);
///       const slash = rest.lastIndexOf('/');
///       return (slash < 0 ? rest : rest.slice(slash + 1)).replace(/"$/, '');
///     }
///   }
///   return 'podman';
/// }
/// ```
fn name_from_container_env(contents: &str) -> String {
    // What:
    // `.lines()` walks the marker text one line at a time.
    // Why:
    // Each marker line is either a name, an image, or something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of contents.split('\n')) {
    // ```
    for line in contents.lines() {
        // What:
        // `.strip_prefix(...)` borrows the text after the prefix when it matches.
        // Why:
        // A `name="..."` line names the container directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.startsWith('name="')) {
        // ```
        if let Some(value) = line.strip_prefix(CONTAINER_NAME_PREFIX) {
            // What:
            // `.strip_suffix('"')` answers the inner name only when the quote closes it.
            // Why:
            // A malformed name line is skipped and a later image line may answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const name = value.endsWith('"') ? value.slice(0, -1) : undefined;
            // ```
            let name: Option<&str> = value.strip_suffix(QUOTE);
            // `if let` returns the present name.
            if let Some(container_name) = name {
                // What: `.to_string()` copies the borrowed name into an owned `String`.
                // Why: The answer outlives the borrowed marker text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return container_name;
                // ```
                return container_name.to_string();
            }
        } else if let Some(rest) = line.strip_prefix(CONTAINER_IMAGE_PREFIX) {
            // What:
            // `.rfind('/')` finds the byte position of the last slash in the image name.
            // Why:
            // Starship keeps only the part after the last slash.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const slash = rest.lastIndexOf('/');
            // ```
            let slash: Option<usize> = rest.rfind('/');
            // What:
            // `match` chooses the suffix after a slash or the whole rest.
            // Why:
            // Both branches yield the image's short name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const short = slash === undefined ? rest : rest.slice(slash + 1);
            // ```
            let short_name: &str = match slash {
                // What: `&rest[slash + 1..]` lends the bytes after the slash.
                // Why: The last path component is the image name Starship shows.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // rest.slice(slash + 1);
                // ```
                Some(position) => &rest[position + 1..],
                // What: `None` means no slash is present.
                // Why: The whole image text is the short name.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // rest;
                // ```
                None => rest,
            };
            // What:
            // `.trim_end_matches('"')` removes every trailing quote character.
            // Why:
            // The closing quote of the marker line is not part of the image name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return short.replace(/"$/, '');
            // ```
            let image_name: &str = short_name.trim_end_matches(QUOTE);
            // `to_string` owns the trimmed image name for the answer.
            return image_name.to_string();
        }
    }
    // What: `DEFAULT_PODMAN_NAME.to_string()` owns a copy of `podman`.
    // Why: Starship uses this name when the marker has no name or image line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'podman';
    // ```
    return DEFAULT_PODMAN_NAME.to_string();
}

/// What:
/// Finds the container name that Starship's container module detects.
/// Why:
/// The prompt shows the same marker and name as Starship under its check order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readContainerName(machine: MachineThePromptRunsOn): string | undefined;
/// ```
pub fn read_container_name(machine: &MachineThePromptRunsOn) -> Option<String> {
    // What:
    // The OpenVZ check needs `/proc/vz` present and `/proc/bc` absent.
    // `&&` short-circuits, so the second check runs only after the first passes.
    // Why:
    // Starship's first branch is exactly this pair of markers
    // (`src/modules/container.rs:18-22`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (exists('/proc/vz') && !exists('/proc/bc')) return 'OpenVZ';
    // ```
    if machine.path_from_root(OPENVZ_MARKER).exists()
        && !machine.path_from_root(OPENVZ_BC_MARKER).exists()
    {
        // What: `"OpenVZ".to_string()` owns a copy of the literal name.
        // Why: The answer type is an owned `String`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'OpenVZ';
        // ```
        return Some("OpenVZ".to_string());
    }
    // The OCI marker comes second in Starship's order.
    if machine.path_from_root(OCI_MARKER).exists() {
        // The OCI marker found its branch.
        return Some("OCI".to_string());
    }
    // The Incus socket comes third.
    if machine.path_from_root(INCUS_MARKER).exists() {
        // The Incus marker found its branch.
        return Some("Incus".to_string());
    }
    // What:
    // The podman marker is checked before the systemd and Docker markers.
    // Why:
    // Starship prefers the name in this file when it exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const envPath = machine.pathFromRoot('run/.containerenv');
    // if (exists(envPath)) {
    // ```
    let container_env_path = machine.path_from_root(CONTAINER_ENV_MARKER);
    if container_env_path.exists() {
        // Read the marker, or use the default when it cannot be read.
        let contents: Result<String, std::io::Error> = fs::read_to_string(&container_env_path);
        // What:
        // `match` handles the read result without a thrown error.
        // Why:
        // Starship falls back to `podman` when the marker cannot be read
        // (`src/modules/container.rs:38-54`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = tryReadFile(envPath) ?? '';
        // ```
        let container_name: String = match contents {
            // What: `Ok(text)` carries the marker text read from disk.
            // Why: The parser looks for the name or image line in it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // nameFromContainerEnv(text);
            // ```
            Ok(text) => name_from_container_env(&text),
            // What: `Err(_)` means the file could not be read.
            // Why: The default podman name is still a marker.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 'podman';
            // ```
            Err(_) => DEFAULT_PODMAN_NAME.to_string(),
        };
        // The marker exists, so its name is the answer.
        return Some(container_name);
    }
    // What:
    // Read the systemd marker file, if it can be read.
    // Why:
    // Its contents distinguish Docker, WSL and other systemd containers
    // (`src/modules/container.rs:59-69`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const systemd = tryReadFile(machine.pathFromRoot('run/systemd/container'));
    // ```
    let systemd_contents: Result<String, std::io::Error> =
        fs::read_to_string(machine.path_from_root(SYSTEMD_CONTAINER_MARKER));
    // `if let` runs only when the file was readable.
    if let Ok(contents) = systemd_contents {
        // What: `.trim()` lends the contents without surrounding whitespace.
        // Why: The marker file ends with a newline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = contents.trim();
        // ```
        let kind: &str = contents.trim();
        // What:
        // `match` compares the trimmed contents with the known marker words.
        // Why:
        // Docker and Systemd become names, while WSL falls through.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'docker') return 'Docker';
        // if (kind !== 'wsl') return 'Systemd';
        // ```
        match kind {
            // What: `"docker"` is the Docker marker word.
            // Why: Starship names Docker when systemd runs in it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'Docker';
            // ```
            "docker" => return Some("Docker".to_string()),
            // What: `"wsl"` is the WSL marker word.
            // Why: Starship deliberately does not show a container in WSL.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // continue to the Docker marker check
            // ```
            "wsl" => {}
            // What: `_` matches every other readable marker word.
            // Why: Starship calls that a systemd container.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'Systemd';
            // ```
            _ => return Some("Systemd".to_string()),
        }
    }
    // The Docker marker is Starship's last container check.
    if machine.path_from_root(DOCKER_MARKER).exists() {
        // The Docker marker found its branch.
        return Some("Docker".to_string());
    }
    // What: `None` means no container marker was found.
    // Why: The prompt shows no container marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
