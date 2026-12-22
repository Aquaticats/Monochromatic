//! What:
//!  Integration controls for the compiled concurrent suite's image inputs.
//! Why:
//!  The old TypeScript control walked the mounted file's import closure and
//!  refused an import outside the mounts,
//!  a missing file and an undeclared package.
//!  The compiled suite has no Node import closure:
//!  production compiles its four
//!  binaries from the source snapshot the image build copies,
//!  embeds the catalog
//!  at compile time,
//!  and installs the trace and helper executables at image paths.
//!  These controls hold the inspected embedded and copied inputs,
//!  the wrapper snapshot entries and the Containerfile resources to what the image build can see,
//!  and prove the guard names all three failure shapes on disposable fixture trees.
//!
//! Bound:
//!  The controls inspect the fixture-listed production inputs,
//!  the generated Containerfile,
//!  the base Containerfile and the production run arguments without
//!  building or starting an image or service.
//!  A new embedded input must be added to
//!  the fixture list;
//!  runtime scenario work paths are outside this proof.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the compiled analogue of
//! // e2e/the-container-suite-imports-nothing-it-does-not-mount.unit.test.ts
//! ```

/// Import the private guard and recording layers.
/// What:
///     `find_unavailable_image_inputs` classifies missing,
/// outside and undeclared inputs;
///     `RecordingImageLayers` drives the production image action without Podman.
/// Why:
///     The integration test keeps checking logic separate from its fixture controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findUnavailableImageInputs } from './support/image-inputs-guard.ts';
/// ```
#[path = "concurrent_image_inputs_support/mod.rs"]
mod concurrent_image_inputs_support;

/// Import the inert image build recording layer.
/// What:
///     `RecordingImageLayers` implements the production layer traits and records commands;
///     its optional inspector reads the live build context before removal.
/// Why:
///     The production image action copies and renders the real image source inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecordingImageLayers } from './image-build-recording-layers.ts';
/// ```
use concurrent_image_inputs_support::image_build_recording_layers::RecordingImageLayers;
/// Import the guard's finding and requirement types and functions.
/// What:
///     `RequiredImageInput` is one input path and its requester;
///     `find_unavailable_image_inputs` returns `ImageInputFinding` records;
///     their sibling a bare bool would hide which path and failure shape failed.
/// Why:
///     The real and disposable checks call the same guard function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findUnavailableImageInputs } from './image-inputs-guard.ts';
/// ```
use concurrent_image_inputs_support::image_inputs_guard::{
    RequiredImageInput,
    find_unavailable_image_inputs,
};

/// Import the production concurrent image action entry point.
/// What:
///     `run_concurrent_image_from_arguments` parses and runs one image or run action;
///     its sibling direct action function would skip argument parsing and request wiring.
/// Why:
///     The tests exercise the same entry point the compiled host command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runConcurrentImageFromArguments } from './concurrent-image-actions.ts';
/// ```
use git_policy_cli_container_tests::concurrent_image_actions::run_concurrent_image_from_arguments;
/// Import the production monotonic clock.
/// What:
///     `SystemClock` satisfies `ConcurrentImageRequest`'s clock seam;
///     its sibling a fixed clock would add test-only state the base line does not inspect.
/// Why:
///     The action reads start and end times even when the image line is unchecked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use git_policy_cli_container_tests::concurrent_image_clock::SystemClock;
/// Import the production program names,
/// installed consumer and trace path.
/// What:
///     the four binary names drive compilation and installation;
///     `installed_consumer` names the runtime entry and `TRACE_PATH` names the installed trace;
///     their siblings local literals could drift from what the image installs.
/// Why:
///     The checks compare the image resources against the names the executable and Containerfile use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installedConsumer, TRACE_PATH, CONSUMER } from './concurrent-image-programs.ts';
/// ```
use git_policy_cli_container_tests::concurrent_image_programs::{
    CONSUMER,
    HOLDING_EDITOR_FILE_NAME,
    HOOK_PROGRAM_FILE_NAME,
    SCRIPTED_EDITOR_FILE_NAME,
    TRACE_PATH,
    installed_consumer,
};
/// Import the production request,
/// consumer choice and image reference builder.
/// What:
///     `ConcurrentImageRequest` bundles environment,
/// working folder,
/// layout,
/// consumer and clock;
///     `ConcurrentSuiteConsumer` selects the compiled consumer;
///     `native_image_reference` spells the image name from the tag environment;
///     their siblings free arguments would repeat parser and runtime rules.
/// Why:
///     The tests call production actions through the typed request record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConcurrentImageRequest, ConcurrentSuiteConsumer, nativeImageReference } from './concurrent-image-request.ts';
/// ```
use git_policy_cli_container_tests::concurrent_image_request::{
    ConcurrentImageRequest,
    ConcurrentSuiteConsumer,
    native_image_reference,
};
/// Import the captured output buffer.
/// What:
///     `BufferedOutput` implements the runner's output sink without touching process streams;
///     its sibling `ProcessOutput` writes terminal output in a test.
/// Why:
///     The actions report success or failure through the output sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = { stdout: '', stderr: '' };
/// ```
use git_policy_cli_container_tests::fuzz_command_output::BufferedOutput;
/// Import the repository layout record.
/// What:
///     `TestBaseLocations` names the package directory and repository root the action reads;
///     its sibling `TestBaseLocations::in_this_repository` would not use the test worktree root.
/// Why:
///     The real check reads the current checkout's Containerfiles and source tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const locations = { packageDirectory, repositoryRoot };
/// ```
use git_policy_cli_container_tests::gate_checks_test_base_layers::TestBaseLocations;
/// Import the wrapper snapshot entry table.
/// What:
///     `wrapper_snapshot_entries` lists every copied wrapper crate source and destination;
///     its sibling a duplicated path list would drift from production copying.
/// Why:
///     Each destination must exist in the real build context for the image to build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::source_snapshot_wrapper::wrapper_snapshot_entries;
/// Import the runtime work root and installed Git path from the compiled consumer.
/// What:
///     `CONTAINER_WORK_ROOT` is the directory the base image creates for scenario work;
///     `INSTALLED_GIT_PATH` is the distribution Git the image installs and the suite runs;
///     their siblings literal paths in the test would not follow production constants.
/// Why:
///     The base Containerfile checks the paths the compiled suite needs at runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONTAINER_WORK_ROOT, INSTALLED_GIT_PATH } from './concurrent-catalog-consumer.ts';
/// ```
use git_policy_cli_e2e::concurrent_catalog_consumer::{
    CONTAINER_WORK_ROOT,
    INSTALLED_GIT_PATH,
};
/// Import JSON values for the disposable fixture cases.
/// What:
///     `Value` reads case names,
/// requirement paths and expected finding kinds;
///     its sibling untrusted string splitting would hide malformed case records.
/// Why:
///     The fixture data is a committed JSON document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFileSync('fixtures/concurrent-image-inputs/cases.json', 'utf8'));
/// ```
use serde_json::Value;
/// Import ordered environment maps.
/// What:
///     `BTreeMap` owns explicit environment entries in key order;
///     its sibling `HashMap` has unstable order.
/// Why:
///     The production request and run argument builder read an injected environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Record<string, string>;
/// ```
use std::collections::BTreeMap;
/// Import filesystem helpers for fixture materialization and reads.
/// What:
///     `fs` creates fixture directories,
/// copies fixture data and reads Containerfile text;
///     its sibling async filesystem would need a runtime dependency the tests avoid.
/// Why:
///     The controls run synchronously over disposable data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFileSync, mkdirSync, readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import borrowed and owned path types.
/// What:
///     `Path` borrows paths for reads and arguments,
///     and `PathBuf` owns paths returned by repository and fixture helpers;
///     their sibling `String` would lose path component handling.
/// Why:
///     Inputs,
/// contexts and fixture roots are filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// How many ancestors above this crate's manifest directory hold the repository root.
///
/// What:
///     `3` steps climb from `package/git-policy/cli.e2e` to the checkout root;
///     a hardcoded absolute checkout path would not follow worktrees.
/// Why:
///     The test reads repository-relative copied inputs from its own checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPOSITORY_ROOT_ANCESTOR = 3;
/// ```
const REPOSITORY_ROOT_ANCESTOR: usize = 3;

/// Path of the trace below the compile stage's `package` directory.
///
/// What:
///     names the committed trace copied to the compile stage and installed beside the binaries;
///     its sibling `TRACE_PATH` is the runtime image destination instead.
/// Why:
///     The generated Containerfile's COPY line names this path under `/work/package`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACE_PACKAGE_PATH = 'git-policy/cli/e2e/commit-shape-trace.json';
/// ```
const TRACE_PACKAGE_PATH: &str = "git-policy/cli/e2e/commit-shape-trace.json";

/// The committed list of inspected compile and runtime input paths.
///
/// What:
///     holds the manifest,
///     source,
///     embedded and trace paths production needs;
///     its sibling a regex walk over Rust source would be unreliable and miss reachability.
/// Why:
///     The list is the manual inspection of production arguments,
///     Containerfile and embedded paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IMAGE_INPUTS_JSON = '../fixtures/concurrent-image-inputs/image-inputs.json';
/// ```
const IMAGE_INPUTS_JSON: &str =
    include_str!("../fixtures/concurrent-image-inputs/image-inputs.json");

/// Locate the repository root above this integration test's crate.
///
/// What:
///     walks up from `CARGO_MANIFEST_DIR` with the named ancestor depth;
///     its sibling `current_dir` would depend on the test runner's working directory.
/// Why:
///     Relative inputs and Containerfiles resolve from the checkout root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryRoot = resolve(import.meta.dirname, '../../..');
/// ```
fn repository_root() -> PathBuf {
    // What: `manifest_directory` is this package's absolute folder at compile time.
    // Why:  The checkout root sits a fixed number of ancestors above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifestDirectory = __dirname;
    // ```
    let manifest_directory: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    // What: `found` is the ancestor at the repository depth, absent only for a short path.
    // Why:  A brief path must not make the test silently read the package folder as root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = ancestors[3];
    // ```
    let found: Option<&Path> = manifest_directory.ancestors().nth(REPOSITORY_ROOT_ANCESTOR);
    return match found {
        Some(root) => root.to_path_buf(),
        None => manifest_directory.to_path_buf(),
    };
}

/// Create one uniquely named disposable folder under Cargo's integration test scratch.
///
/// What:
///     creates a temporary directory under `CARGO_TARGET_TMPDIR`;
///     its sibling system temporary directory would put fixtures outside the build tree.
/// Why:
///     The controls materialize disposable trees without touching the checkout or home state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtempSync(join(process.env.CARGO_TARGET_TMPDIR, prefix));
/// ```
fn scratch_directory(prefix: &str) -> tempfile::TempDir {
    // What: `base` is Cargo's integration-test temporary parent.
    // Why:  Every fixture lives under the build directory instead of `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = process.env.CARGO_TARGET_TMPDIR;
    // ```
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    // What: `created` reports whether the scratch parent was created.
    // Why:  `tempdir_in` needs its parent to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(base, { recursive: true });
    // ```
    fs::create_dir_all(base.as_path()).expect("Cargo's target temporary folder is created");
    // What: `folder` is the new unique disposable directory including a `TempDir` guard.
    // Why:  Dropping the guard removes the fixture after the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = mkdtempSync(join(base, prefix));
    // ```
    let folder: tempfile::TempDir = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("a disposable scratch folder is created");
    return folder;
}

/// Read the string words of every JSON exec-form line in a Containerfile.
///
/// What:
///     parses `RUN [...]` lines and continuation JSON arrays into their command words;
///     its sibling a text substring match would accept a package word inside a comment.
/// Why:
///     The base Containerfile check reads installed packages and commands structurally.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execFormWords(text: string): string[] { ... }
/// ```
fn exec_form_words(text: &str) -> Vec<String> {
    // What: `words` collects every string token from exec-form JSON arrays.
    // Why:  The base image package and program checks ask whether a word is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: string[] = [];
    // ```
    let mut words: Vec<String> = Vec::new();
    // What: `line` is the next Containerfile line.
    // Why:  Continuation JSON arrays stand on their own trimmed line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) { ... }
    // ```
    for line in text.lines() {
        // What: `trimmed` is the line without indentation and trailing whitespace.
        // Why:  Both `RUN [` and a bare `[` continuation can carry exec-form JSON.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = line.trim();
        // What: `array_text` is the JSON array text when this line holds one.
        // Why:  Parsing only real JSON arrays avoids matching prose comments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const json = trimmed.startsWith('RUN [') ? trimmed.slice(4) : trimmed.startsWith('[') ? trimmed : null;
        // ```
        let array_text: Option<&str> = if trimmed.starts_with("RUN [") {
            Some(&trimmed[4..])
        } else if trimmed.starts_with('[') {
            Some(trimmed)
        } else {
            None
        };
        // What: `json_text` is the array text for this line, if any.
        // Why:  A non-array line contributes no command words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (jsonText === null) continue;
        // ```
        let json_text: &str = match array_text {
            Some(found) => found,
            None => continue,
        };
        // What: `parsed` is the array of string words when the JSON parses.
        // Why:  A malformed array is not a command word source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = JSON.parse(jsonText);
        // ```
        let parsed: Vec<String> = match serde_json::from_str::<Vec<String>>(json_text) {
            Ok(found) => found,
            Err(_error) => continue,
        };
        words.extend(parsed);
    }
    return words;
}

/// Check the generated native image Containerfile installs every required program and trace.
///
/// What:
///     checks the compile stage copies the package context and builds all four binaries offline locked;
///     checks the runtime stage installs each binary,
///     the trace and the wrapper link;
///     its sibling only checking text occurrence would accept a line in the wrong stage.
/// Why:
///     The compiled suite runs with no mounted checkout,
///     so every runtime path must come from these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerfileFindings(text: string): string[] { ... }
/// ```
fn containerfile_findings(text: &str) -> Vec<String> {
    // What: `findings` collects every required Containerfile line that is absent.
    // Why:  The caller asserts the list is empty and else sees each missing image resource.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings: string[] = [];
    // ```
    let mut findings: Vec<String> = Vec::new();
    // What: `stages` splits the compiled compiler stage from the runtime stage.
    // Why:  A binary install line in the compile stage would not reach the final image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [compileStage, runtimeStage] = text.split('\nFROM ', 2);
    // ```
    let (compile_stage, runtime_stage): (&str, &str) = match text.split_once("\nFROM ") {
        Some((before, after)) => (before, after),
        None => (text, ""),
    };
    if !compile_stage
        .lines()
        .any(|line| return line.trim() == "COPY package /work/package")
    {
        findings.push(String::from(
            "compile stage does not copy only the build context's package tree",
        ));
    }
    if !compile_stage.contains("\"cargo\", \"build\"")
        || !compile_stage.contains("\"--offline\"")
        || !compile_stage.contains("\"--locked\"")
    {
        findings.push(String::from(
            "compile stage does not run the locked offline Cargo build",
        ));
    }
    // What: `program` is one compiled suite binary name.
    // Why:  Every binary that compilation builds must also be installed in the final image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const program of [CONSUMER, HOOK_PROGRAM_FILE_NAME, HOLDING_EDITOR_FILE_NAME, SCRIPTED_EDITOR_FILE_NAME]) { ... }
    // ```
    for program in [
        CONSUMER,
        HOOK_PROGRAM_FILE_NAME,
        HOLDING_EDITOR_FILE_NAME,
        SCRIPTED_EDITOR_FILE_NAME,
    ] {
        // What: `compile_flag` is the `--bin` word pair the Cargo command carries.
        // Why:  A program installed but not built would stop the image build.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const compileFlag = `"--bin", "${program}"`;
        // ```
        let compile_flag: String = format!("\"--bin\", \"{program}\"");
        if !compile_stage.contains(compile_flag.as_str()) {
            findings.push(format!(
                "compile stage does not build suite program {program}"
            ));
        }
        // What: `install_line` is the exact runtime-stage COPY line for this program.
        // Why:  The suite locates sibling helpers beside its own executable in `/fixture/e2e`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const installLine = `COPY --from=compile /work/package/git-policy/cli/target/release/${program} /fixture/e2e/${program}`;
        // ```
        let install_line: String = format!(
            "COPY --from=compile /work/package/git-policy/cli/target/release/{program} /fixture/e2e/{program}"
        );
        if !runtime_stage
            .lines()
            .any(|line| return line.trim() == install_line.as_str())
        {
            findings.push(format!(
                "runtime stage does not install suite program {program} at its sibling path"
            ));
        }
    }
    // What: `trace_install` is the exact runtime-stage COPY line for the trace.
    // Why:  The compiled consumer opens `TRACE_PATH` before running scenarios.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const traceInstall = `COPY --from=compile /work/package/${TRACE_PACKAGE_PATH} ${TRACE_PATH}`;
    // ```
    let trace_install: String =
        format!("COPY --from=compile /work/package/{TRACE_PACKAGE_PATH} {TRACE_PATH}");
    if !runtime_stage
        .lines()
        .any(|line| return line.trim() == trace_install.as_str())
    {
        findings.push(String::from(
            "runtime stage does not install the committed trace at TRACE_PATH",
        ));
    }
    // What: `wrapper_program` is the service executable path the compiled suite starts.
    // Why:  The image must install the compiled wrapper where the scenario service starts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperProgram = '/opt/native/monochromatic-git-policy-cli';
    // ```
    let wrapper_program: &str = "/opt/native/monochromatic-git-policy-cli";
    // What: `wrapper_install` is the exact compile-to-runtime COPY line for the wrapper.
    // Why:  Without this binary the suite cannot start its commit service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperInstall = `COPY --from=compile /work/package/git-policy/cli/target/release/monochromatic-git-policy-cli ${wrapperProgram}`;
    // ```
    let wrapper_install: String = format!(
        "COPY --from=compile /work/package/git-policy/cli/target/release/monochromatic-git-policy-cli {wrapper_program}"
    );
    if !runtime_stage
        .lines()
        .any(|line| return line.trim() == wrapper_install.as_str())
    {
        findings.push(String::from(
            "runtime stage does not install the wrapper at its service path",
        ));
    }
    // What: `wrapper_link` is the wrapper bin path `git` link the suite puts first on PATH.
    // Why:  The scenario repositories invoke Git through that link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperLink = '/opt/native/bin/git';
    // ```
    let wrapper_link: &str = "/opt/native/bin/git";
    if !runtime_stage.lines().any(|line| {
        return line.contains("--symbolic")
            && line.contains(wrapper_program)
            && line.contains(wrapper_link);
    }) {
        findings.push(String::from(
            "runtime stage does not link the wrapper as /opt/native/bin/git",
        ));
    }
    if runtime_stage.contains("node_modules") {
        findings.push(String::from(
            "runtime stage still depends on node_modules instead of installed binaries",
        ));
    }
    return findings;
}

/// Check the base Containerfile installs every tool and folder the compiled suite uses.
///
/// What:
///     checks the package transaction names `git` and `openssh`,
///     that an exec-form command runs `/usr/bin/git --version`,
///     and that `WORKDIR` is the suite's `CONTAINER_WORK_ROOT`;
///     its sibling checking the comment prose would pass on a removed package.
/// Why:
///     The compiled suite runs `/usr/bin/git`,
///     starts `ssh-keygen` for signing,
///     and creates scenario repositories under `/work`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function baseContainerfileFindings(text: string): string[] { ... }
/// ```
fn base_containerfile_findings(text: &str) -> Vec<String> {
    // What: `findings` collects every required base image resource that is absent.
    // Why:  The caller asserts the base image recipe still installs the suite's runtime tools.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings: string[] = [];
    // ```
    let mut findings: Vec<String> = Vec::new();
    // What: `words` is every exec-form JSON string token in the base Containerfile.
    // Why:  The package and command checks read tokens instead of arbitrary prose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = execFormWords(text);
    // ```
    let words: Vec<String> = exec_form_words(text);
    // What: `package` is one package the base image must install.
    // Why:  Git is the program under test and openssh supplies ssh-keygen for signing scenarios.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const packageName of ['git', 'openssh']) { ... }
    // ```
    for package in ["git", "openssh"] {
        if !words.iter().any(|word| return word == package) {
            findings.push(format!(
                "base Containerfile does not install the required package {package}"
            ));
        }
    }
    if !words.iter().any(|word| return word == INSTALLED_GIT_PATH) {
        findings.push(format!(
            "base Containerfile does not run the installed Git at {INSTALLED_GIT_PATH}"
        ));
    }
    if !words.iter().any(|word| return word == "--version") {
        findings.push(String::from(
            "base Containerfile does not version-check the installed Git",
        ));
    }
    // What: `work_directory_line` is the WORKDIR line for the suite's container work root.
    // Why:  The compiled consumer creates scenario repositories under that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workDirectoryLine = `WORKDIR ${CONTAINER_WORK_ROOT}`;
    // ```
    let work_directory_line: String = format!("WORKDIR {CONTAINER_WORK_ROOT}");
    if !text
        .lines()
        .any(|line| return line.trim() == work_directory_line.as_str())
    {
        findings.push(format!(
            "base Containerfile does not set WORKDIR {CONTAINER_WORK_ROOT}"
        ));
    }
    return findings;
}

/// Check the compiled run arguments mount no checkout and start the installed consumer.
///
/// What:
///     checks one podman run argument array starts the installed consumer,
///     uses `--init` and `--network=none`,
///     leaves out `--volume`,
///     and carries no Node entry;
///     its sibling only checking the command count would accept mounted checkout folders.
/// Why:
///     The compiled image must run from its installed files without a host checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runArgumentFindings(args: string[], environment: Environment): string[] { ... }
/// ```
fn run_argument_findings(
    arguments: &[String],
    environment: &BTreeMap<String, String>,
) -> Vec<String> {
    // What: `findings` collects every required run argument property that is absent or unexpected.
    // Why:  The caller asserts the list is empty to prove the compiled invocation stays self-contained.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings: string[] = [];
    // ```
    let mut findings: Vec<String> = Vec::new();
    if arguments.first().map(String::as_str) != Some("run") {
        findings.push(String::from("run action does not start with podman run"));
    }
    if !arguments.iter().any(|argument| return argument == "--init") {
        findings.push(String::from(
            "compiled run does not use --init to reap orphaned processes",
        ));
    }
    if !arguments
        .iter()
        .any(|argument| return argument == "--network=none")
    {
        findings.push(String::from(
            "compiled run does not disable the container network",
        ));
    }
    if arguments
        .iter()
        .any(|argument| return argument == "--volume" || argument.contains(":/fixture/"))
    {
        findings.push(String::from(
            "compiled run mounts a checkout volume although the image is self-contained",
        ));
    }
    if !arguments
        .windows(2)
        .any(|pair| return pair[0] == "--env" && pair[1] == "E2E_WRAPPER=native")
    {
        findings.push(String::from(
            "compiled run does not select the native wrapper",
        ));
    }
    // What: `image_reference` is the image name the request environment configures.
    // Why:  The run must start the same local image the image action built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const imageReference = nativeImageReference(environment);
    // ```
    let image_reference: String = native_image_reference(environment);
    if !arguments
        .iter()
        .any(|argument| return argument == &image_reference)
    {
        findings.push(format!(
            "compiled run does not name the configured image {image_reference}"
        ));
    }
    // What: `consumer` is the installed compiled consumer path.
    // Why:  The final command word must be the image's installed consumer, not Node or a checkout script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const consumer = installedConsumer();
    // ```
    let consumer: String = installed_consumer();
    if arguments.last() != Some(&consumer) {
        findings.push(format!(
            "compiled run does not end at the installed consumer {consumer}"
        ));
    }
    if arguments.iter().any(|argument| {
        return argument == "node" || argument.contains("concurrent-e2e-consumer.ts");
    }) {
        findings.push(String::from(
            "compiled run still names the removed Node consumer entry",
        ));
    }
    return findings;
}

/// Build a typed image request for the current checkout and environment.
///
/// What:
///     fills the request record with the repository layout,
///     working folder,
///     compiled consumer and a production monotonic clock;
///     its sibling inline records would repeat the same fields in both real checks.
/// Why:
///     The image and run actions share one request shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestFor(checkoutRoot, environment, locations, workingDirectory, clock): ConcurrentImageRequest { ... }
/// ```
fn request_for<'context>(
    environment: &'context BTreeMap<String, String>,
    working_directory: &'context Path,
    locations: &'context TestBaseLocations,
    clock: &'context SystemClock,
) -> ConcurrentImageRequest<'context> {
    return ConcurrentImageRequest {
        environment,
        working_directory,
        locations,
        consumer: ConcurrentSuiteConsumer::RustEntry {
            program: installed_consumer(),
            arguments: Vec::new(),
        },
        clock,
    };
}

/// The compiled suite's image inputs come only from the copies its build can see.
///
/// What:
///     loads the inspected compile and embedded inputs from fixture data,
///     checks each against the source context production `build_image` copies and
///     every wrapper snapshot entry,
///     checks the generated and base Containerfiles
///     install every runtime resource,
///     and checks the production run arguments mount no checkout;
///     its sibling only checking source text would miss an uncopied embedded fixture.
/// Why:
///     The compiled analogue of the old mounted-import closure check needs every
///     inspected input and fixed runtime resource to resolve inside the self-contained image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('holds only files under the image build copies, and only inputs it can resolve', () => { ... });
/// ```
#[test]
fn the_compiled_suite_image_holds_only_files_the_build_copies_can_see_and_inputs_it_can_resolve() {
    // What: `repository` is the checkout root holding the package sources and Containerfiles.
    // Why:  Production snapshot entries and fixture input paths both resolve from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = repositoryRoot();
    // ```
    let repository: PathBuf = repository_root();
    // What: `inputs_document` is the committed list of inspected compile and runtime inputs.
    // Why:  It records the manual inspection of production arguments and embedded Rust paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inputsDocument = JSON.parse(IMAGE_INPUTS_JSON);
    // ```
    let inputs_document: Value =
        serde_json::from_str(IMAGE_INPUTS_JSON).expect("fixture image inputs JSON parses");
    // What: `input_rows` is the compile input array from the fixture document.
    // Why:  Every inspected compile or runtime source path is checked by the guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inputRows = inputsDocument.compileInputs;
    // ```
    let input_rows: &Vec<Value> = inputs_document
        .get("compileInputs")
        .and_then(Value::as_array)
        .expect("fixture image inputs hold compileInputs");
    assert!(
        !input_rows.is_empty(),
        "fixture image inputs list compile inputs"
    );
    // What: `required` is every inspected compile, embedded or runtime input path.
    // Why:  The guard checks them against the image build context production copies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const required: RequiredImageInput[] = [];
    // ```
    let mut required: Vec<RequiredImageInput> = Vec::new();
    // What: `row` is one fixture compile input record.
    // Why:  It names the requester and the repository-relative path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of inputRows) { ... }
    // ```
    for row in input_rows {
        // What: `required_by` is the fixture row's requester description.
        // Why:  A finding names the component that requires the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const requiredBy = row.requiredBy;
        // ```
        let required_by: &str = row
            .get("requiredBy")
            .and_then(Value::as_str)
            .expect("each image input names its requester");
        // What: `path_text` is the fixture row's required path.
        // Why:  The guard resolves it against the copied context and checkout roots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText = row.path;
        // ```
        let path_text: &str = row
            .get("path")
            .and_then(Value::as_str)
            .expect("each image input names its path");
        required.push(RequiredImageInput {
            required_by: String::from(required_by),
            path: PathBuf::from(path_text),
        });
    }
    // What: `scratch` owns disposable context folders for the scripted actions.
    // Why:  Production `build_image` creates and removes its own context inside the scratch base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = scratchDirectory('concurrent-image-inputs-image-');
    // ```
    let scratch: tempfile::TempDir = scratch_directory("concurrent-image-inputs-image-");
    // What: `required_for_inspector` is the requirement list captured by the context callback.
    // Why:  The callback runs inside the layer while the temporary context directory stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requiredForInspector = [...required];
    // ```
    let required_for_inspector: Vec<RequiredImageInput> = required.clone();
    // What: `repository_for_inspector` is the checkout root captured by the context callback.
    // Why:  The callback needs it for the guard and the base Containerfile path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repositoryForInspector = repository;
    // ```
    let repository_for_inspector: PathBuf = repository.clone();
    // What: `inspector` checks the live native context and its generated Containerfile.
    // Why:  `build_image` deletes the context when it returns, so findings are collected now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inspector = (contextRoot) => { ... };
    // ```
    let inspector = move |context_root: &Path| -> Vec<String> {
        // What: `snapshot_findings` records any wrapper snapshot destination absent from the context.
        // Why:  Snapshot entries include directories, so this checks their existence directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const snapshotFindings: string[] = [];
        // ```
        let mut snapshot_findings: Vec<String> = Vec::new();
        // What: `package_root` is the repository package folder production snapshots.
        // Why:  `wrapper_snapshot_entries` derives every copied source and destination from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packageRoot = join(repositoryForInspector, 'package');
        // ```
        let package_root: PathBuf = repository_for_inspector.join("package");
        // What: `entry` is one copied wrapper crate source and destination.
        // Why:  Every destination must stand in the real build context for the image to build.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of wrapperSnapshotEntries({ packageRoot, contextRoot })) { ... }
        // ```
        for entry in wrapper_snapshot_entries(package_root.as_path(), context_root) {
            if !entry.to.exists() {
                snapshot_findings.push(format!(
                    "wrapper snapshot destination {} stands in no image build context",
                    entry.to.display()
                ));
            }
        }
        // What: `findings` begins with guard findings for inaccessible required inputs.
        // Why:  Each finding sentence names the requesting component and path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const findings = findUnavailableImageInputs(...).map((finding) => finding.sentence);
        // ```
        let mut findings: Vec<String> = find_unavailable_image_inputs(
            context_root,
            repository_for_inspector.as_path(),
            required_for_inspector.as_slice(),
        )
        .into_iter()
        .map(|finding| return finding.sentence)
        .collect();
        findings.extend(snapshot_findings);
        // What: `containerfile_path` is the generated native image recipe in the context.
        // Why:  Its compile and runtime stages state what the image can build and run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const containerfilePath = join(contextRoot, 'Containerfile');
        // ```
        let containerfile_path: PathBuf = context_root.join("Containerfile");
        // What: `containerfile_text` is the generated Containerfile's complete text.
        // Why:  The Containerfile resource checks read its two stages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const containerfileText = readFileSync(containerfilePath, 'utf8');
        // ```
        let containerfile_text: String = fs::read_to_string(containerfile_path.as_path())
            .expect("the generated native image Containerfile is readable");
        findings.extend(containerfile_findings(containerfile_text.as_str()));
        // What: `base_containerfile_path` is the current base image recipe in the checkout.
        // Why:  The base image supplies Git, ssh-keygen and the work root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const baseContainerfilePath = join(repository, 'package/git-policy/cli/e2e/concurrent-commits.Containerfile');
        // ```
        let base_containerfile_path: PathBuf = repository_for_inspector
            .join("package/git-policy/cli/e2e/concurrent-commits.Containerfile");
        // What: `base_containerfile_text` is the base image recipe's text.
        // Why:  The base image resource check reads its package and workdir lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const baseContainerfileText = readFileSync(baseContainerfilePath, 'utf8');
        // ```
        let base_containerfile_text: String = fs::read_to_string(base_containerfile_path.as_path())
            .expect("the base Containerfile is readable");
        findings.extend(base_containerfile_findings(
            base_containerfile_text.as_str(),
        ));
        return findings;
    };
    // What: `layers` answers the production image action with recorded inert commands.
    // Why:  No Podman, Node or Cargo process runs for the real image source check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layers = new RecordingImageLayers(scratch.path, inspector);
    // ```
    let layers: RecordingImageLayers =
        RecordingImageLayers::new(scratch.path().to_path_buf(), Some(Box::new(inspector)));
    // What: `environment` fixes the tag and disables host disk-weight inspection.
    // Why:  Both actions read only these injected values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { CONTAINER_LIMIT_DISK_WEIGHT: 'off', GIT_POLICY_NATIVE_IMAGE_TAG: 'inputs-check' };
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
        String::from("off"),
    );
    environment.insert(
        String::from("GIT_POLICY_NATIVE_IMAGE_TAG"),
        String::from("inputs-check"),
    );
    // What: `locations` names the current checkout and wrapper package layout.
    // Why:  Production reads both Containerfiles and the lock files from this layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locations = { packageDirectory: ..., repositoryRoot: repository };
    // ```
    let locations: TestBaseLocations = TestBaseLocations {
        package_directory: repository.join("package/git-policy/cli"),
        repository_root: repository.clone(),
    };
    // What: `working_directory` is the wrapper package folder the action runs from.
    // Why:  The production request carries a working folder for child commands and volumes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingDirectory = join(repository, 'package/git-policy/cli');
    // ```
    let working_directory: PathBuf = repository.join("package/git-policy/cli");
    // What: `clock` satisfies the request's monotonic clock seam.
    // Why:  The base action reads it even though this check asserts the image line only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clock = new SystemClock();
    // ```
    let clock: SystemClock = SystemClock::new();
    // What: `request` is the production request shared by the image and run actions.
    // Why:  Both actions must use the installed consumer and current checkout layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = requestFor(environment, workingDirectory, locations, clock);
    // ```
    let request: ConcurrentImageRequest<'_> = request_for(
        &environment,
        working_directory.as_path(),
        &locations,
        &clock,
    );
    // What: `output` buffers the action's stdout and stderr.
    // Why:  The production action writes its `built` line to this sink.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = new BufferedOutput();
    // ```
    let mut output: BufferedOutput = BufferedOutput::default();
    // What: `image_result` is the production image action's answer.
    // Why:  A failure means the real source snapshot copy or Containerfile write stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const imageResult = runConcurrentImageFromArguments(['image'], request, layers, output);
    // ```
    let image_result = run_concurrent_image_from_arguments(
        &[String::from("image")],
        &request,
        &layers,
        &mut output,
    );
    assert!(
        image_result.is_ok(),
        "production image action succeeds with inert layers: {image_result:?}"
    );
    // What: `findings` is every unavailable input or missing image resource the inspector saw.
    // Why:  Joined to one line so a failure prints each finding's full path and requester.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings = layers.contextFindings().join('\n');
    // ```
    let findings: String = layers.context_findings().join("\n");
    assert_eq!(findings, "", "image inputs the build cannot see or install");
    // What: `run_scratch` owns the run action's scratch base.
    // Why:  The run action creates no context but shares the layer constructor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runScratch = scratchDirectory('concurrent-image-inputs-run-');
    // ```
    let run_scratch: tempfile::TempDir = scratch_directory("concurrent-image-inputs-run-");
    // What: `run_layers` records the production run action's one Podman command.
    // Why:  No real container starts; arguments prove the image is self-contained.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runLayers = new RecordingImageLayers(runScratch.path, null);
    // ```
    let run_layers: RecordingImageLayers =
        RecordingImageLayers::new(run_scratch.path().to_path_buf(), None);
    // What: `run_output` buffers the run action's output.
    // Why:  The production run action reports through the caller's sink.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runOutput = new BufferedOutput();
    // ```
    let mut run_output: BufferedOutput = BufferedOutput::default();
    // What: `run_result` is the production run action's answer.
    // Why:  A failure means argument building or dispatch stopped before the scripted command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runResult = runConcurrentImageFromArguments(['run', '--memory', '1g', '--cpus', '2'], request, runLayers, runOutput);
    // ```
    let run_result = run_concurrent_image_from_arguments(
        &[
            String::from("run"),
            String::from("--memory"),
            String::from("1g"),
            String::from("--cpus"),
            String::from("2"),
        ],
        &request,
        &run_layers,
        &mut run_output,
    );
    assert!(
        run_result.is_ok(),
        "production run action succeeds with inert layer: {run_result:?}"
    );
    // What: `commands` is every command the run action asked the layer to start.
    // Why:  The compiled run should produce exactly one podman invocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commands = runLayers.commands();
    // ```
    let commands = run_layers.commands();
    assert_eq!(commands.len(), 1, "run action starts one podman command");
    // What: `command` is that one recorded Podman request.
    // Why:  Its program and argument list are what a real container start would receive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commands[0];
    // ```
    let command = &commands[0];
    assert_eq!(command.program, "podman", "run action starts podman");
    // What: `run_findings` lists every self-contained run-argument check that failed.
    // Why:  A checkout volume or Node entry would make the compiled suite depend on the host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runFindings = runArgumentFindings(command.args, environment);
    // ```
    let run_findings: Vec<String> = run_argument_findings(command.args.as_slice(), &environment);
    assert_eq!(
        run_findings.join("\n"),
        "",
        "compiled run mounts no checkout and names the installed consumer"
    );
}

/// Name the input an executable reaches outside the image copies and the two other shapes.
///
/// What:
///     materializes disposable copied/checkout/outside fixture trees from committed data,
///     checks each case's finding kind through the guard,
///     and checks the combined walk reports
///     exactly one missing,
///     one outside and one undeclared input;
///     its sibling only checking the real tree could pass while every failure branch was broken.
/// Why:
///     The old TypeScript control's fixture exercised all three rejected import shapes;
///     this is the compiled analogue proving missing,
///     outside and undeclared inputs fail the guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the input an executable reaches outside the image copies, and the two other shapes', () => { ... });
/// ```
#[test]
fn names_the_input_an_executable_reaches_outside_the_image_copies_and_the_two_other_shapes() {
    // What: `fixture_root` is the committed data folder for these disposable cases.
    // Why:  The fixture tree and case expectations are static files under the package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixtureRoot = join(__dirname, '../fixtures/concurrent-image-inputs');
    // ```
    let fixture_root: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/concurrent-image-inputs");
    // What: `scratch` owns the disposable fixture root for this test.
    // Why:  The guard reads only these temporary trees and never the checkout sources.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = scratchDirectory('concurrent-image-inputs-fixture-');
    // ```
    let scratch: tempfile::TempDir = scratch_directory("concurrent-image-inputs-fixture-");
    // What: `context_root` is the copied image context root under the disposable tree.
    // Why:  Required paths resolve against it and containment is checked from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contextRoot = join(scratch, 'context');
    // ```
    let context_root: PathBuf = scratch.path().join("context");
    // What: `checkout_root` is the disposable checkout tree holding one uncopied file.
    // Why:  It distinguishes an undeclared file from a missing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkoutRoot = join(scratch, 'checkout');
    // ```
    let checkout_root: PathBuf = scratch.path().join("checkout");
    // What: `copies` pairs each committed fixture file with its disposable destination.
    // Why:  The fixture data has one copied, one uncopied checkout and one outside file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copies = [
    //   ['context/package/git-policy/cli.e2e/fixtures/declared.json', join(contextRoot, 'package/.../declared.json')],
    //   ...
    // ];
    // ```
    let copies: &[(&str, PathBuf)] = &[
        (
            "context/package/git-policy/cli.e2e/fixtures/declared.json",
            context_root.join("package/git-policy/cli.e2e/fixtures/declared.json"),
        ),
        (
            "checkout/package/git-policy/cli.e2e/fixtures/undeclared.json",
            checkout_root.join("package/git-policy/cli.e2e/fixtures/undeclared.json"),
        ),
        (
            "outside/secret.txt",
            scratch.path().join("outside/secret.txt"),
        ),
    ];
    // What: `source_relative` is the fixture data path for one copied file.
    // Why:  Each fixture file is read from the committedfolder and copied into disposable roots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [sourceRelative, destination] of copies) { ... }
    // ```
    for (source_relative, destination) in copies {
        // What: `parent` is the destination file's parent directory.
        // Why:  The fixture tree's nested folders may not exist in the new disposable root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(destination);
        // ```
        let parent: &Path = destination
            .parent()
            .expect("a fixture destination file has a parent folder");
        fs::create_dir_all(parent).expect("fixture destination folder is created");
        fs::copy(fixture_root.join(source_relative), destination.as_path())
            .expect("fixture file is copied into its disposable tree");
    }
    // What: `cases_text` is the committed JSON fixture's text.
    // Why:  It names each case, its requirement and its expected failure kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const casesText = readFileSync(join(fixtureRoot, 'cases.json'), 'utf8');
    // ```
    let cases_text: &str = include_str!("../fixtures/concurrent-image-inputs/cases.json");
    // What: `document` is the parsed fixture JSON.
    // Why:  Reading fields from JSON keeps the control data-driven.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(casesText);
    // ```
    let document: Value = serde_json::from_str(cases_text).expect("fixture cases JSON parses");
    // What: `cases` is the fixture's list of case objects.
    // Why:  Every case is checked through the same guard function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = document.cases;
    // ```
    let cases: &Vec<Value> = document
        .get("cases")
        .and_then(Value::as_array)
        .expect("fixture document holds a cases array");
    assert!(!cases.is_empty(), "fixture document holds cases");
    // What: `combined` collects every case's requirement for one full guard pass.
    // Why:  The combined walk proves the three unavailable shapes are all reported together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined: RequiredImageInput[] = [];
    // ```
    let mut combined: Vec<RequiredImageInput> = Vec::new();
    // What: `case` is one fixture case object.
    // Why:  Each case states its path, requester and expected finding kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of cases) { ... }
    // ```
    for case in cases {
        // What: `name` is this case's identifier for failing assertion messages.
        // Why:  A failure should name the case whose expectation disagreed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = testCase.name;
        // ```
        let name: &str = case
            .get("name")
            .and_then(Value::as_str)
            .expect("each fixture case names itself");
        // What: `required_by` is the case's stated requester.
        // Why:  The finding sentence should carry the same requester.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const requiredBy = testCase.requiredBy;
        // ```
        let required_by: &str = case
            .get("requiredBy")
            .and_then(Value::as_str)
            .expect("each fixture case names its requester");
        // What: `path_text` is the case's required path as written.
        // Why:  The guard resolves it against the disposable context and checkout roots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText = testCase.path;
        // ```
        let path_text: &str = case
            .get("path")
            .and_then(Value::as_str)
            .expect("each fixture case names a required path");
        // What: `requirement` is the typed input record for this case.
        // Why:  The guard takes typed requirements rather than raw JSON.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const requirement = { requiredBy, path: pathText };
        // ```
        let requirement: RequiredImageInput = RequiredImageInput {
            required_by: String::from(required_by),
            path: PathBuf::from(path_text),
        };
        // What: `findings` is what the guard reports for this one requirement.
        // Why:  Each fixture case expects no finding or exactly one classified finding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const findings = findUnavailableImageInputs({ contextRoot, checkoutRoot, inputs: [requirement] });
        // ```
        let findings = find_unavailable_image_inputs(
            context_root.as_path(),
            checkout_root.as_path(),
            std::slice::from_ref(&requirement),
        );
        // What: `expected_kind` is the case's expected finding word, absent for an allowed input.
        // Why:  Null expectedKind means the guard must answer no finding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expectedKind = testCase.expectedKind ?? null;
        // ```
        let expected_kind: Option<&str> = case.get("expectedKind").and_then(Value::as_str);
        // What: `expected` is matched against the case's allowed or rejected shape.
        // Why:  Allowed, missing, outside and undeclared expectations each assert their exact result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (expectedKind === null) expect(findings).toEqual([]); else expect(findings[0].kind).toBe(expectedKind);
        // ```
        match expected_kind {
            None => {
                assert!(
                    findings.is_empty(),
                    "case {name} expects no finding, got: {findings:?}"
                );
            }
            Some(expected_word) => {
                assert_eq!(
                    findings.len(),
                    1,
                    "case {name} expects one finding, got: {findings:?}"
                );
                assert_eq!(
                    findings[0].kind.word(),
                    expected_word,
                    "case {name} finding kind"
                );
                assert_eq!(
                    findings[0].required_by, required_by,
                    "case {name} names its requester"
                );
                assert_eq!(
                    findings[0].path, path_text,
                    "case {name} names the required path"
                );
                assert!(
                    findings[0].sentence.contains(path_text),
                    "case {name} sentence names the required path: {}",
                    findings[0].sentence
                );
            }
        }
        combined.push(requirement);
    }
    // What: `all_findings` is the guard's answer for all fixture cases at once.
    // Why:  It proves the three failure shapes are each found once in one walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allFindings = findUnavailableImageInputs({ contextRoot, checkoutRoot, inputs: combined });
    // ```
    let all_findings = find_unavailable_image_inputs(
        context_root.as_path(),
        checkout_root.as_path(),
        combined.as_slice(),
    );
    assert_eq!(
        all_findings.len(),
        3,
        "combined fixture reports three unavailable inputs: {all_findings:?}"
    );
    // What: `words` is the ordered finding kinds from the combined walk.
    // Why:  The fixture cases appear in missing, outside, undeclared order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = allFindings.map((finding) => finding.kind);
    // ```
    let words: Vec<&str> = all_findings
        .iter()
        .map(|finding| return finding.kind.word())
        .collect();
    assert_eq!(
        words,
        vec!["missing", "outside", "undeclared"],
        "combined fixture names all three unavailable input shapes"
    );
}
