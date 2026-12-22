//! What:
//!  The `native-test-base-download-control.ts` command body:
//!  validate its options,
//!  find or build the gate base unless one was named,
//!  build the control image and run it with no network.
//! Why:
//!  This is the runnable control that reports the download step's verdict and exit status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/bin/native-test-base-download-control.ts [--base-image <reference>] [--memory <size>] [--cpus <count>] [--pids-limit <count>]
//! ```

/// Import ordered environment maps.
///
/// What:
///     `BTreeMap` owns explicit child environment pairs;
///     its sibling `HashMap` has no stable order.
/// Why:
///     the library entry point takes an injectable environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use std::collections::BTreeMap;
/// Import `Write` for the command's output sinks.
///
/// What:
///     `Write` lets tests capture stdout and stderr;
///     its sibling `println!` writes global output.
/// Why:
///     the control echoes its container's lines and failure summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
use std::io::Write;
/// Import `Duration` for the control container's deadline.
///
/// What:
///     `Duration` is a time span;
///     its sibling `u64` would not say the unit.
/// Why:
///     the control's container gets the captured ten-minute bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controlDeadlineMilliseconds = 600_000;
/// ```
use std::time::Duration;
/// Import the base image error type.
///
/// What:
///     `BaseImageCommandError` carries the captured class name and sentence;
///     its sibling a bare String loses the class name.
/// Why:
///     option refusals and failed builds share the group's error shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import the command runner and its request.
///
/// What:
///     `run_command` and `CommandRequest` run the control image build and run;
///     their sibling raw `Command` bypasses the shared process control.
/// Why:
///     the control container is captured and bounded by a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use crate::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
    run_command,
    write_text,
};
/// Import the base image lookup and shared limit builders.
///
/// What:
///     `ensure_test_base_writing` finds or builds the gate base;
///     `run_limit_arguments_for` builds started-container limits;
///     their siblings local copies would duplicate the base image logic.
/// Why:
///     the control runs inside the host's gate base unless one is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureTestBase } from './native-test-base.ts';
/// import { buildLimitArguments, runLimitArguments } from './container-limits.ts';
/// ```
use crate::base_image_command::{
    EnsureBaseInput,
    ensure_test_base_writing,
    run_limit_arguments_for,
};
/// Import the shared constants and repository root.
///
/// What:
///     `repository_root` locates the control Containerfile and its context folder;
///     its sibling a working-directory relative path would depend on the caller's cwd.
/// Why:
///     the captured script resolves those paths beside its own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'native-test-base', 'control.Containerfile')
/// ```
use crate::container_image_base_image_constants::repository_root;
/// Import the shared limited builder for the control image build.
///
/// What:
///     `build_limit_arguments` builds the memory and CFS bounds;
///     its sibling `memory_arguments` alone would omit CPU bounds.
/// Why:
///     the captured control build passes the shared build limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildLimitArguments(containerLimits)
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
};
/// Import the clap argument reader and shared limit validation.
///
/// What:
///     `parse_download_control_arguments` reads `--base-image` and the limit flags;
///     `limits_from_overrides` validates them through the shared overrides;
///     their siblings raw scanners would duplicate the shared grammar.
/// Why:
///     options and refusals match the captured CLI contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseContainerLimitOptions({ options: process.argv.slice(2), acceptPidsLimit: true });
/// ```
use crate::base_image_command_cli_arguments::{
    parse_download_control_arguments,
    limits_from_overrides,
};
/// Import ECMAScript trimming for output lines.
///
/// What:
///     `trim_javascript_whitespace` matches `String.prototype.trim`;
///     its sibling `str::trim` differs on unusual whitespace.
/// Why:
///     the captured script trims the control's lines before printing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// control.stdout.trim(); control.stdout.trimEnd();
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// What:
///  `BASE_IMAGE_OPTION_NAME` is the option naming an existing gate base image.
/// Why:
///  the captured refusal sentences name this exact spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseImageOptionName = '--base-image';
/// ```
const BASE_IMAGE_OPTION_NAME: &str = "--base-image";
/// What:
///  `CONTROL_DEADLINE_MILLISECONDS` is how long the control container may run.
/// Why:
///  the three slow cases and the container's start need room,
///  and no probe waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controlDeadlineMilliseconds = 600_000;
/// ```
pub const CONTROL_DEADLINE_MILLISECONDS: u64 = 600_000;
/// What:
///  `CONTROL_IMAGE_TAG` is the local tag of the control image.
/// Why:
///  a rebuild after either copied file changes reuses the unchanged layers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controlImageTag = 'localhost/git-policy-native-test-base-control:latest';
/// ```
pub const CONTROL_IMAGE_TAG: &str = "localhost/git-policy-native-test-base-control:latest";

/// What:
///  Returns the control Containerfile path beside the package.
/// Why:
///  the control image builds the step's program and its control from this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// controlContainerfilePath = resolve(import.meta.dirname, '..', 'native-test-base', 'control.Containerfile');
/// ```
fn control_containerfile_path() -> std::path::PathBuf {
    // What: `join` appends the captured relative path under the repository root.
    // Why:  The path stays correct from any process working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolve(import.meta.dirname, '..', 'native-test-base', 'control.Containerfile')
    // ```
    return repository_root()
        .join("package/git-policy/cli/native-test-base/control.Containerfile");
}

/// What:
///  Returns the control build context folder beside the program and control.
/// Why:
///  the Containerfile copies both files from this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// controlContextPath = resolve(import.meta.dirname, '..', 'native-test-base');
/// ```
fn control_context_path() -> std::path::PathBuf {
    // What: `join` appends the captured context folder under the repository root.
    // Why:  The build context is the same folder from any working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolve(import.meta.dirname, '..', 'native-test-base')
    // ```
    return repository_root().join("package/git-policy/cli/native-test-base");
}

/// What:
///  Trims the trailing ECMAScript whitespace from one line or block of text.
/// Why:
///  the control prints `stdout.trimEnd()` and `stderr.trimEnd()` after its non-empty check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trimEnd()
/// ```
fn trim_end_javascript(text: &str) -> &str {
    // What: `for` scans backward over trailing characters.
    // Why:  Only trailing whitespace is removed, keeping leading indentation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let end = text.length; end > 0; end--) { ... }
    // ```
    for (index, character) in text.char_indices().rev() {
        // What: `buffer` holds one character's UTF-8 bytes for the shared trim check.
        // Why:  The shared JavaScript whitespace predicate is reachable through that trim function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const piece = character;
        // ```
        let mut buffer: [u8; 4] = [0; 4];
        // What: `piece` borrows the encoded character.
        // Why:  The trim check reads text without allocating.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const piece = text[index];
        // ```
        let piece: &str = character.encode_utf8(&mut buffer);
        // What: `!trim_javascript_whitespace(piece).is_empty()` means this character is not whitespace.
        // Why:  The first kept character marks the trimEnd boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (trim_javascript_whitespace(piece) !== '') return text.slice(0, index + character.length);
        // ```
        if !trim_javascript_whitespace(piece).is_empty() {
            // What: returns the prefix through this non-whitespace character.
            // Why:  Everything after it was ECMAScript whitespace.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return text.slice(0, index + piece.length);
            // ```
            return &text[..index + character.len_utf8()];
        }
    }
    // What: returns empty text when every character was whitespace.
    // Why:  The TypeScript trimEnd of whitespace alone is the empty string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '';
    // ```
    return "";
}

/// What:
///  Builds the refusal sentence for words the control does not accept.
/// Why:
///  the captured sentence names every accepted option and the refused words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(`Only --base-image <reference>, --memory <size>, --cpus <count> and --pids-limit <count> are accepted, got ${remaining.join(' ')}.`);
/// ```
fn extra_arguments_error(remaining: &[String]) -> BaseImageCommandError {
    // What: `joined` joins the refused words with one space.
    // Why:  The captured sentence prints them in one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = remaining.join(' ');
    // ```
    let joined: String = remaining.join(" ");
    // What: returns the NativeVerificationError sentence.
    // Why:  The command reports this class and exact accepted-option list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new NativeVerificationError(`Only ${...} are accepted, got ${joined}.`);
    // ```
    return BaseImageCommandError::native_verification(format!(
        "Only {BASE_IMAGE_OPTION_NAME} <reference>, --memory <size>, --cpus <count> and --pids-limit <count> are accepted, got {joined}."
    ));
}

/// What:
///  Runs the download control CLI body with explicit streams and environment.
/// Why:
///  the binary passes the process streams while tests capture the control lines and exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level script body of native-test-base-download-control.ts
/// ```
pub fn run_download_control_cli(
    arguments: &[String],
    environment: Option<&BTreeMap<String, String>>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<i32, BaseImageCommandError> {
    // What: `parsed` holds the clap limit flags,
    //  `--base-image` occurrences and leftover words.
    // Why:  The control validates the options before any image lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { limits: containerLimits, rest: remaining } = parseContainerLimitOptions({ options, acceptPidsLimit: true });
    // ```
    let parsed = parse_download_control_arguments(arguments)?;
    // What: `remaining` rebuilds the leftover words the TypeScript parser reports.
    // Why:  A refused word keeps the captured sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remaining = []; // words after limit options
    // ```
    let mut remaining: Vec<String> = Vec::new();
    // What: `if` puts the base-image option and its value back in leftover order.
    // Why:  The TypeScript parser leaves that option among the remaining words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parsed.baseImage.length === 1) remaining.push('--base-image', parsed.baseImage[0]);
    // ```
    if parsed.base_image.len() == 1 {
        // What: `.push` adds the option then its value.
        // Why:  The captured remainder joins both words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // remaining.push('--base-image', value);
        // ```
        remaining.push(BASE_IMAGE_OPTION_NAME.to_owned());
        // What: `.clone` copies the first base-image value.
        // Why:  `parsed` is borrowed for the rest of this function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // remaining.push(parsed.baseImage[0]);
        // ```
        remaining.push(match parsed.base_image.first() {
            Some(value) => value.clone(),
            None => String::new(),
        });
    }
    // What: `.extend` appends every leftover word from clap.
    // Why:  The control refuses any word outside its options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // remaining.push(...parsed.extra);
    // ```
    remaining.extend(parsed.extra.iter().cloned());
    // What: `if parsed.base_image.len() > 1` reports repeated base-image values as extra words.
    // Why:  The TypeScript accepts exactly one base-image option and its value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (moreRemaining.length > 0) throw ...
    // ```
    if parsed.base_image.len() > 1 {
        // What: `for` appends every repeated option and value pair.
        // Why:  Each occurrence contributes its flag and value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const value of parsed.baseImage) remaining.push('--base-image', value);
        // ```
        for value in &parsed.base_image {
            // What: `.push` adds the option then its value.
            // Why:  The captured remainder joins both words.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // remaining.push('--base-image', value);
            // ```
            remaining.push(BASE_IMAGE_OPTION_NAME.to_owned());
            remaining.push(value.clone());
        }
    }
    // What: `named_base_image` is the single explicit value when one was given.
    // Why:  An explicit base image skips the host gate base lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [firstRemaining, secondRemaining] = remaining;
    // ```
    let named_base_image: Option<&String> = match parsed.base_image.len() {
        1 => parsed.base_image.first(),
        _other => None,
    };
    // What: `if parsed.extra nonempty or repeated base-image` refuses the remaining words.
    // Why:  The TypeScript refuses any more words after the one option pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (moreRemaining.length > 0 || (firstRemaining !== undefined && firstRemaining !== baseImageOptionName)) throw ...
    // ```
    if !parsed.extra.is_empty() || parsed.base_image.len() > 1 {
        // What: returns the extra-argument refusal.
        // Why:  The sentence lists the refused words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Only ... are accepted, got ${remaining.join(' ')}.`);
        // ```
        return Err(extra_arguments_error(remaining.as_slice()));
    }
    // What: `if` checks an explicit base-image value for emptiness.
    // Why:  The captured sentence reports a missing reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (firstRemaining === baseImageOptionName && (secondRemaining === undefined || secondRemaining === '')) throw new NativeVerificationError(`${baseImageOptionName} needs an image reference.`);
    // ```
    if let Some(value) = named_base_image {
        // What: `if value.is_empty()` refuses an empty reference.
        // Why:  An image reference must name an image.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value === '') throw new NativeVerificationError(`${baseImageOptionName} needs an image reference.`);
        // ```
        if value.is_empty() {
            // What: returns the missing-reference sentence.
            // Why:  The message names the option a person fixes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`${baseImageOptionName} needs an image reference.`);
            // ```
            return Err(BaseImageCommandError::native_verification(format!(
                "{BASE_IMAGE_OPTION_NAME} needs an image reference."
            )));
        }
    }
    // What: `limits` validates the clap limit values through the shared rules.
    // Why:  Bad limits fail before any image work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limits = containerLimits;
    // ```
    let limits: ContainerLimits = limits_from_overrides(
        parsed.memory.as_slice(),
        parsed.cpus.as_slice(),
        parsed.pids_limit.as_slice(),
    )?;
    // What: `base_image` is the image the control image starts from.
    // Why:  An explicit reference wins, else the gate base's ID is used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builtBase = firstRemaining === undefined ? await ensureTestBase({ limits }) : undefined;
    // const baseImage = builtBase === undefined ? secondRemaining ?? '' : builtBase.id;
    // ```
    let base_image: String = match named_base_image {
        Some(value) => value.clone(),
        None => {
            // What: `built` is the gate base this host finds or builds.
            // Why:  The control starts from an image carrying the step's Python.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const builtBase = await ensureTestBase({ limits: containerLimits });
            // ```
            let built = ensure_test_base_writing(
                &EnsureBaseInput {
                    limits: &limits,
                    source: None,
                    environment,
                },
                stderr,
            )?;
            // What: `line` is the status line naming the found or built base.
            // Why:  The captured script reports it before the control's own lines.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.log(`Found or built the gate base ${builtBase.tag} (${builtBase.id}) on ${builtBase.cachyosImage} (${builtBase.cachyosImageId}).`);
            // ```
            let line: String = format!(
                "Found or built the gate base {} ({}) on {} ({}).\n",
                built.tag, built.id, built.cachyos_image, built.cachyos_image_id
            );
            // What: writes the status line to standard output.
            // Why:  A reader sees which base the control used.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.log(line);
            // ```
            write_text(stdout, line.as_str())?;
            // What: `.clone` copies the built base ID as the control base image.
            // Why:  The build argument carries the ID digits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // builtBase.id
            // ```
            built.id.clone()
        }
    };
    // What: `build_args` owns the complete control image build command.
    // Why:  The control image copies the step program and control from the repository folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['build', '--pull=never', '--build-arg', `CONTROL_BASE_IMAGE=${baseImage}`, ...buildLimitArguments(limits), '--tag', controlImageTag, '--file', controlContainerfilePath, controlContextPath];
    // ```
    let containerfile = control_containerfile_path();
    let context = control_context_path();
    let mut build_args: Vec<String> = vec![
        String::from("build"),
        String::from("--pull=never"),
        String::from("--build-arg"),
        format!("CONTROL_BASE_IMAGE={base_image}"),
    ];
    // What: `.extend` adds the shared memory and CFS build bounds.
    // Why:  The control build runs under the same parsed limits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // buildArgs.push(...buildLimitArguments(containerLimits));
    // ```
    build_args.extend(build_limit_arguments(&limits));
    // What: `.extend` adds the fixed tag,
    //  Containerfile path and build context.
    // Why:  The cached control image tag is the captured one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // buildArgs.push('--tag', controlImageTag, '--file', controlContainerfilePath, controlContextPath);
    // ```
    for word in [
        String::from("--tag"),
        CONTROL_IMAGE_TAG.to_owned(),
        String::from("--file"),
        containerfile.to_string_lossy().into_owned(),
        context.to_string_lossy().into_owned(),
    ] {
        // What: `.push` appends one fixed build word.
        // Why:  The command request borrows one owned array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // buildArgs.push(word);
        // ```
        build_args.push(word);
    }
    // What: `build_request` describes the inherited-output control build.
    // Why:  A failed build is a refusal and its log streams to stderr/stdout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command: 'podman', args, env });
    // ```
    let build_request = CommandRequest {
        program: "podman",
        args: build_args.as_slice(),
        capture: false,
        allow_failure: false,
        environment,
        deadline: None,
    };
    // What: `built` discards the successful build outcome.
    // Why:  Only a failed build returns an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand(buildRequest);
    // ```
    let _built = run_command(&build_request)?;
    // What: `run_args` owns the complete control container command.
    // Why:  The container runs with no network,
    //  an init process and the parsed limits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runArgs = ['run', '--rm', '--init', '--network=none', ...runLimitArguments({ limits, withPidsLimit: true }), controlImageTag];
    // ```
    let mut run_args: Vec<String> = vec![
        String::from("run"),
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
    ];
    // What: `.extend` adds the shared started-container limits.
    // Why:  The control container is bounded like every container of the gate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runArgs.push(...runLimitArguments({ limits, withPidsLimit: true }));
    // ```
    run_args.extend(run_limit_arguments_for(&limits, environment));
    // What: `.push` adds the control image tag.
    // Why:  The container runs the image just built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runArgs.push(controlImageTag);
    // ```
    run_args.push(CONTROL_IMAGE_TAG.to_owned());
    // What: `run_request` describes the captured control container under its deadline.
    // Why:  The control's lines and nonzero exit are the verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const control = await runCommand({ command: 'podman', args, capture: true, allowFailure: true, deadlineMilliseconds: controlDeadlineMilliseconds });
    // ```
    let run_request = CommandRequest {
        program: "podman",
        args: run_args.as_slice(),
        capture: true,
        allow_failure: true,
        environment,
        deadline: Some(Duration::from_millis(CONTROL_DEADLINE_MILLISECONDS)),
    };
    // What: `control` holds the control's captured lines and status.
    // Why:  The runner prints them and exits with the control's status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const control = await runCommand(runRequest);
    // ```
    let control: CommandOutcome = run_command(&run_request)?;
    // What: `if !trim_javascript_whitespace(control.stdout).is_empty()` prints the output.
    // Why:  Blank output writes nothing, matching the captured script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (control.stdout.trim() !== '') console.log(control.stdout.trimEnd());
    // ```
    if !trim_javascript_whitespace(control.stdout.as_str()).is_empty() {
        // What: `line` is the trimmedEnd stdout plus one newline.
        // Why:  The captured console.log adds the line break.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(control.stdout.trimEnd());
        // ```
        let line: String = format!("{}\n", trim_end_javascript(control.stdout.as_str()));
        // What: writes the control's output to the caller's stdout.
        // Why:  The runner passes the control's lines through.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(line);
        // ```
        write_text(stdout, line.as_str())?;
    }
    // What: `if !trim_javascript_whitespace(control.stderr).is_empty()` prints its error.
    // Why:  Blank error output writes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (control.stderr.trim() !== '') console.error(control.stderr.trimEnd());
    // ```
    if !trim_javascript_whitespace(control.stderr.as_str()).is_empty() {
        // What: `line` is the trimmedEnd stderr plus one newline.
        // Why:  The captured console.error adds the line break.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(control.stderr.trimEnd());
        // ```
        let line: String = format!("{}\n", trim_end_javascript(control.stderr.as_str()));
        // What: writes the control's error output to the caller's stderr.
        // Why:  A reader sees the control's own finding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(line);
        // ```
        write_text(stderr, line.as_str())?;
    }
    // What: `if control.status != Some(0)` reports the control's failure.
    // Why:  A nonzero or signalled control fails the command with its status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (control.status !== 0) {
    //   console.error(`The control of the gate base image's download step refused what the step did (status ${status}, signal ${signal}).`);
    //   process.exitCode = control.status ?? 1;
    // }
    // ```
    if control.status != Some(0) {
        // What: `summary` is the captured refusal sentence with status and signal.
        // Why:  The line names the control and how it ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const summary = `The control of the gate base image's download step refused what the step did (status ${status}, signal ${signal}).\n`;
        // ```
        let summary: String = format!(
            "The control of the gate base image's download step refused what the step did (status {}, signal {}).\n",
            control.status_text(),
            control.signal_text()
        );
        // What: writes the failure summary to stderr.
        // Why:  The TypeScript prints it before setting the exit status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(summary);
        // ```
        write_text(stderr, summary.as_str())?;
        // What: returns the control's status or one when a signal ended it.
        // Why:  `process.exitCode = control.status ?? 1`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exitCode = control.status ?? 1;
        // ```
        return Ok(match control.status {
            Some(code) => code,
            None => 1,
        });
    }
    // What: returns zero after a passing control.
    // Why:  The control's own verdict is the runner's exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 0;
    // ```
    return Ok(0);
}
