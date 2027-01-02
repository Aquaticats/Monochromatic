//! The fixed Podman argument arrays and context paths one planted control uses.
//!
//! What:
//!  Builds the create,
//!  copy,
//!  start and remove arguments and the indexed context and evidence paths.
//! Why:
//!  The captured campaign and the port must exchange the exact same argument arrays and file names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls.ts: createContainer/runCommand/cp calls
//! ```

/// Import the shared planted-control setting record.
///
/// What:
///     `PlantedControlSetting` owns the image,
///     allowed limits,
///     context directory and evidence directory.
///     Its siblings passing four loose string arguments would hide which is which.
/// Why:
///     argument and path builders read the same setting every control run uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlSetting = { base: string; limits: readonly string[]; context: string; evidence: string };
/// ```
use crate::planted_evidence_ensure::PlantedControlSetting;
/// Import the planted control record for its edited file path.
///
/// What:
///     `PlantedControl` owns the relative file path under the package folder.
///     Its sibling a bare `&str` would lose the rest of the control fields.
/// Why:
///     container copy arguments address the control's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// control.file
/// ```
use crate::planted_evidence_record::PlantedControl;
/// Import the shared Node path join helper.
///
/// What:
///     `join_path` joins parent and child text the way `node:path` join does.
///     Its sibling `PathBuf::join` returns a path type the caller converts back to text.
/// Why:
///     context and evidence file paths must match the TypeScript spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(context, `image-${String(index)}.rs`);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;

/// Source folder inside the tested image.
///
/// What:
///     A borrowed path text because every container argument and error uses this same string.
///     Its sibling an owned `String` would copy the constant for no gain.
/// Why:
///     file copies address the package folder inside the tested image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containerSource = '/work/package/git-policy/cli';
/// ```
pub const CONTAINER_SOURCE: &str = "/work/package/git-policy/cli";
/// Suffix after the context prefix for the image copy.
///
/// What:
///     A borrowed format fragment because the index fills the file name at run time.
///     Its sibling a full file name would omit the control's index.
/// Why:
///     each control writes its own copied source and planted source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `image-${String(index)}.rs`;
/// ```
const IMAGE_COPY_PREFIX: &str = "image-";
/// Suffix after the context prefix for the planted copy.
///
/// What:
///     A borrowed format fragment because the control index distinguishes planted files.
///     Its sibling `image-` would collide with the unedited copy.
/// Why:
///     the planted text is written beside its image copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `planted-${String(index)}.rs`;
/// ```
const PLANTED_COPY_PREFIX: &str = "planted-";
/// Suffix of one Rust source copy file.
///
/// What:
///     A borrowed file suffix shared by the image and planted context copies.
///     Its sibling a format string on every call would repeat the suffix.
/// Why:
///     the runner writes both copied sources with this Rust file suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// .rs / .log / .json
/// ```
const RUST_SUFFIX: &str = ".rs";
/// Suffix of one planted run's evidence log.
///
/// What:
///     A borrowed log suffix used after the control index.
///     Its sibling `RUST_SUFFIX` names source copies instead of logs.
/// Why:
///     each run keeps both output streams in `planted-<index>.log`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `planted-${String(index)}.log`;
/// ```
const LOG_SUFFIX: &str = ".log";
/// Fixed cargo-nextest command tail every planted run uses.
///
/// What:
///     A static list of borrowed arguments containing test-only switches and no-fail-fast.
///     Its sibling formatting per call would repeat the fixed option list.
/// Why:
///     the planted suite runs the same build the gate runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['cargo','nextest','run','--offline','--locked','--features','test-only-switches','--all-targets','--no-fail-fast']
/// ```
const NEXTEST_ARGUMENTS: [&str; 9] = [
    "cargo",
    "nextest",
    "run",
    "--offline",
    "--locked",
    "--features",
    "test-only-switches",
    "--all-targets",
    "--no-fail-fast",
];

/// Build the complete `podman create` argument array.
///
/// What:
///     `create_arguments` starts with `create`,
///     appends the setting limits,
///     the base image and the fixed nextest tail.
///     Its sibling building arguments at the call site would let the order drift.
/// Why:
///     each control runs the full suite inside a fresh bounded container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args: ['create', ...limits, base, 'cargo', 'nextest', 'run', '--offline', '--locked', '--features', 'test-only-switches', '--all-targets', '--no-fail-fast']
/// ```
pub fn create_arguments(setting: &PlantedControlSetting) -> Vec<String> {
    // What: `arguments` collects the complete create command in order.
    // Why:  Podman receives one argument array without shell interpretation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['create'];
    // ```
    let mut arguments: Vec<String> = vec![String::from("create")];
    // What: Append each container limit argument in the caller's order.
    // Why:  The limits bound the planted run exactly as the campaign asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push(...setting.limits);
    // ```
    arguments.extend(setting.limits.iter().cloned());
    // What: Append the tested base image after the limits.
    // Why:  Podman reads the image before the command it runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push(setting.base);
    // ```
    arguments.push(setting.base.clone());
    // What: Append the fixed cargo nextest tail in order.
    // Why:  The planted suite runs with the switch and no-fail-fast options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // arguments.push('cargo', 'nextest', 'run', '--offline', '--locked', '--features', 'test-only-switches', '--all-targets', '--no-fail-fast');
    // ```
    for argument in NEXTEST_ARGUMENTS.iter() {
        arguments.push(String::from(*argument));
    }
    // What: Return the complete argument array.
    // Why:  The host passes it straight to Podman.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arguments;
    // ```
    return arguments;
}

/// Build the context path of one image copy.
///
/// What:
///     `image_copy_path` joins the setting context with `image-<index>.rs`.
///     Its sibling formatting `index` as `u64` would differ only on overflow sizes.
/// Why:
///     Podman copies the image's source to this exact host path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(context, `image-${String(index)}.rs`);
/// ```
pub fn image_copy_path(
    setting: &PlantedControlSetting,
    index: usize,
) -> String {
    // What: Format the indexed copy file name.
    // Why:  Each control keeps its own unedited copy beside the others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = `image-${String(index)}.rs`;
    // ```
    let name: String = format!("{IMAGE_COPY_PREFIX}{index}{RUST_SUFFIX}");
    // What: Join the context directory and file name with Node path rules.
    // Why:  The captured calls record this host path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(context, name);
    // ```
    return join_path(setting.context.as_str(), name.as_str());
}

/// Build the context path of one planted source copy.
///
/// What:
///     `planted_copy_path` joins the setting context with `planted-<index>.rs`.
///     Its sibling `image_copy_path` names the unedited source instead.
/// Why:
///     the replaced text is written to this host path before copying into the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(context, `planted-${String(index)}.rs`);
/// ```
pub fn planted_copy_path(
    setting: &PlantedControlSetting,
    index: usize,
) -> String {
    // What: Format the indexed planted file name.
    // Why:  The edited text stays beside the image copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = `planted-${String(index)}.rs`;
    // ```
    let name: String = format!("{PLANTED_COPY_PREFIX}{index}{RUST_SUFFIX}");
    // What: Join the context directory and file name with Node path rules.
    // Why:  The captured calls record this host path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(context, name);
    // ```
    return join_path(setting.context.as_str(), name.as_str());
}

/// Build the evidence path of one planted run's log.
///
/// What:
///     `evidence_log_path` joins the setting evidence directory with `planted-<index>.log`.
///     Its sibling `planted_copy_path` writes in the context directory with a Rust suffix.
/// Why:
///     every control keeps both output streams as evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(evidence, `planted-${String(index)}.log`);
/// ```
pub fn evidence_log_path(
    setting: &PlantedControlSetting,
    index: usize,
) -> String {
    // What: Format the indexed evidence log file name.
    // Why:  The campaign can inspect each control's output separately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = `planted-${String(index)}.log`;
    // ```
    let name: String = format!("{PLANTED_COPY_PREFIX}{index}{LOG_SUFFIX}");
    // What: Join the evidence directory and log file name with Node path rules.
    // Why:  The captured evidence listing records this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(evidence, name);
    // ```
    return join_path(setting.evidence.as_str(), name.as_str());
}

/// Build the container path of one control's edited file.
///
/// What:
///     `container_file` places a path under `package/` at the image's `/work` root,
///     and every other control's file under this crate's package folder.
///     Its sibling using the host's file path would address the wrong machine side.
/// Why:
///     copy-out reads this path and copy-in replaces it inside the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${containerSource}/${control.file}`
/// ```
pub fn container_file(control: &PlantedControl) -> String {
    // What: Take the repository-relative path into the image's `/work` copy.
    // Why:  A control may name a file of a lifted package, which stands at `/work/package`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (control.file.startsWith('package/')) return `/work/${control.file}`;
    // ```
    if control.file.starts_with("package/") {
        return format!("/work/{}", control.file);
    }
    // What: Join the container source folder and the control's relative file path.
    // Why:  Both Podman copies address this exact container path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${containerSource}/${control.file}`;
    // ```
    return format!("{CONTAINER_SOURCE}/{}", control.file);
}

/// Build the arguments copying a control's source out of the container.
///
/// What:
///     `copy_out_arguments` builds `cp <container>:<file> <host image copy>`.
///     Its sibling a shell command string would let a shell interpret the paths.
/// Why:
///     the runner reads the tested image's source rather than the host's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['cp', `${container.id}:${containerSource}/${control.file}`, imageCopy]
/// ```
pub fn copy_out_arguments(
    container_id: &str,
    control: &PlantedControl,
    image_copy: &str,
) -> Vec<String> {
    // What: `source` names the control file inside the created container.
    // Why:  Copy starts from the image's own copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = `${container.id}:${containerSource}/${control.file}`;
    // ```
    let source: String = format!("{container_id}:{}", container_file(control));
    // What: Return the complete direct copy argument array.
    // Why:  The host runs Podman without a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['cp', source, imageCopy];
    // ```
    return vec![String::from("cp"), source, String::from(image_copy)];
}

/// Build the arguments copying one planted source into the container.
///
/// What:
///     `copy_in_arguments` builds `cp <host planted copy> <container>:<file>`.
///     Its sibling `copy_out_arguments` copies in the other direction.
/// Why:
///     the container suite compiles and tests the replaced source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['cp', planted, `${container.id}:${containerSource}/${control.file}`]
/// ```
pub fn copy_in_arguments(
    container_id: &str,
    control: &PlantedControl,
    planted: &str,
) -> Vec<String> {
    // What: `destination` names the control file inside the created container.
    // Why:  Copy replaces the source the tested image compiled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destination = `${container.id}:${containerSource}/${control.file}`;
    // ```
    let destination: String = format!("{container_id}:{}", container_file(control));
    // What: Return the complete direct copy argument array.
    // Why:  The host runs Podman without a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['cp', planted, destination];
    // ```
    return vec![String::from("cp"), String::from(planted), destination];
}

/// Build the arguments starting one created container attached with captured streams.
///
/// What:
///     `start_arguments` builds `start --attach <container id>`.
///     Its sibling `run` would create another container.
/// Why:
///     the runner starts the container whose source it planted and reads the suite output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['start', '--attach', container.id]
/// ```
pub fn start_arguments(container_id: &str) -> Vec<String> {
    // What: Return the direct start argument array.
    // Why:  The host captures both output streams with allow-failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['start', '--attach', container.id];
    // ```
    return vec![
        String::from("start"),
        String::from("--attach"),
        String::from(container_id),
    ];
}

/// Build the arguments force-removing one created container.
///
/// What:
///     `remove_arguments` builds `rm --force <container id>`.
///     Its sibling leaving removal to the caller would leak failed containers.
/// Why:
///     every created container is removed on success and failure paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['rm', '--force', container.id]
/// ```
pub fn remove_arguments(container_id: &str) -> Vec<String> {
    // What: Return the direct removal argument array.
    // Why:  The runner removes the container after the body returns or fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['rm', '--force', container.id];
    // ```
    return vec![
        String::from("rm"),
        String::from("--force"),
        String::from(container_id),
    ];
}
