//! What:
//!  Resolves and pulls the Rust fuzz sidecars' CachyOS base image under measured deadlines.
//! Why:
//!  This is the runtime behavior of `native-fuzz-base-image.ts`:
//!  a registry that refuses or runs past the deadline continues from a local copy with a warning,
//!  and a host with no copy is refused with the deadline or registry sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { fuzzBaseImage } from './native-fuzz-base-image.ts';
//! ```

/// Import an ordered map for explicit child environments.
///
/// What:
///     `BTreeMap` owns the environment pairs;
///     its sibling `HashMap` has no stable order.
/// Why:
///     tests pass the podman stand-in's path through an explicit environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// environment: NodeJS.ProcessEnv
/// ```
use std::collections::BTreeMap;
/// Import `Write` for the command's output and warning sinks.
///
/// What:
///     `Write` lets tests capture stdout and stderr while production writes the process streams;
///     its sibling `println!` touches global output.
/// Why:
///     fixture tests compare the printed base-image line and warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.warn(line);
/// ```
use std::io::Write;
/// Import `Duration` for the pull and inspect bounds.
///
/// What:
///     `Duration` is a time span;
///     its sibling `u64` would mix the millisecond constant with the API value.
/// Why:
///     callers may shorten the bounds in tests while production uses the measured constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// deadlineMilliseconds: number
/// ```
use std::time::Duration;
/// Import the base image error type.
///
/// What:
///     `BaseImageCommandError` keeps the captured class names and deadline flag;
///     its sibling `std::io::Error` would lose the deadline verdict.
/// Why:
///     a deadline-ended pull continues while a refused one may still continue too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import the one-shot command runner and its request.
///
/// What:
///     `run_command` and `CommandRequest` start Podman with captured output and a deadline;
///     their sibling inherited streams would hide the ID text.
/// Why:
///     the fuzz base reads the pull output and image ID from captured streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use crate::base_image_command_process::{
    CommandRequest,
    run_command,
    write_text,
};
/// Import the injectable base image resolver and its result.
///
/// What:
///     `resolve_base_image` and `BaseImageResolution` choose the host's CachyOS image and reason;
///     its sibling calling Node would keep Node in the Rust path.
/// Why:
///     `fuzzBaseImage` resolves the image before pulling it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveBaseImage } from '@monochromatic-dev/test-harness-core-matrix/ts/cachyos-image.ts';
/// ```
use crate::base_image_command_resolver::{
    BaseImageResolution,
    resolve_base_image,
};
/// Import the shared CachyOS build argument name.
///
/// What:
///     `CACHYOS_IMAGE_BUILD_ARGUMENT_NAME` is the build argument the fuzz Containerfiles read;
///     its sibling a literal would duplicate the captured name.
/// Why:
///     the returned build arguments name the resolved image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CACHYOS_IMAGE_BUILD_ARGUMENT_NAME } from '@monochromatic-dev/test-harness-core-matrix/ts';
/// ```
use crate::container_image_base_image_constants::CACHYOS_IMAGE_BUILD_ARGUMENT_NAME;
/// Import the base image name validation.
///
/// What:
///     `base_image_name_problem` refuses a bare ID,
///     digest or image outside the resolver's table;
///     its sibling repeating the checks would duplicate the naming rules.
/// Why:
///     `fuzzBaseImage` validates the resolved reference before pulling it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { baseImageNameProblem, NO_PROBLEM } from './native-fuzz-base-image.ts';
/// ```
use crate::container_image_base_image_names::base_image_name_problem;
/// Import `Serialize` for the fixture-shaped result record.
///
/// What:
///     `Serialize` derives the camelCase `buildArguments` field;
///     its sibling hand formatting could drift from the fixture.
/// Why:
///     the fixture result compares the returned record as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(base)
/// ```
use serde::Serialize;

/// What:
///  `BASE_IMAGE_PULL_DEADLINE_MILLISECONDS` is the pull's measured bound.
/// Why:
///  a campaign waiting on a registry must still end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseImagePullDeadlineMilliseconds = 120_000;
/// ```
pub const BASE_IMAGE_PULL_DEADLINE_MILLISECONDS: u64 = 120_000;
/// What:
///  `BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS` is the image ID read's measured bound.
/// Why:
///  a store another session writes must not hold the campaign forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseImageInspectDeadlineMilliseconds = 60_000;
/// ```
pub const BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS: u64 = 60_000;

/// What:
///  `FuzzBaseImageDeadlines` holds the pull and inspect bounds and their printed milliseconds.
///  Its sibling two loose numbers would not say which bound a sentence quotes.
/// Why:
///  production uses the measured constants while tests can shorten the clock without changing the printed bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Deadlines = { pullMilliseconds: number; inspectMilliseconds: number; pull: number; inspect: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FuzzBaseImageDeadlines {
    /// How long the pull command may run.
    pub pull: Duration,
    /// How long the inspect command may run.
    pub inspect: Duration,
    /// The pull bound printed in refusal and warning sentences.
    pub pull_milliseconds: u64,
    /// The inspect bound printed in its refusal sentence.
    pub inspect_milliseconds: u64,
}

/// What:
///  `FuzzBaseImageDeadlines::measured` returns the production bounds.
/// Why:
///  both the clock and the printed numbers come from the captured constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { pull: BASE_IMAGE_PULL_DEADLINE_MILLISECONDS, inspect: BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS }
/// ```
impl FuzzBaseImageDeadlines {
    /// What:
    ///  Builds the production deadlines from the captured constants.
    /// Why:
    ///  no call site types the measured numbers again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const deadlines = {
    ///   pull: BASE_IMAGE_PULL_DEADLINE_MILLISECONDS,
    ///   inspect: BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS,
    /// };
    /// ```
    pub fn measured() -> FuzzBaseImageDeadlines {
        // What: constructs the record with each bound's duration and printed milliseconds.
        // Why:  callers get the exact measured values in one value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { pull: 120_000, pullMilliseconds: 120_000, inspect: 60_000, inspectMilliseconds: 60_000 };
        // ```
        return FuzzBaseImageDeadlines {
            pull: Duration::from_millis(BASE_IMAGE_PULL_DEADLINE_MILLISECONDS),
            inspect: Duration::from_millis(BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS),
            pull_milliseconds: BASE_IMAGE_PULL_DEADLINE_MILLISECONDS,
            inspect_milliseconds: BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS,
        };
    }
}

/// What:
///  `FuzzBaseImageInput` names the sidecar and optional child environment.
///  Its sibling separate parameters would be easy to swap at call sites.
/// Why:
///  `fuzzBaseImage` takes the image name and an optional environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzBaseImageInput = { imageName: string; environment?: NodeJS.ProcessEnv };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct FuzzBaseImageInput<'input> {
    /// Image name the resolver's refusal names.
    pub image_name: &'input str,
    /// Explicit child environment,
    /// or nothing to inherit this process's environment.
    pub environment: Option<&'input BTreeMap<String, String>>,
}

/// What:
///  `FuzzBaseImage` is the resolved image reference,
///  its local ID and the build arguments a fuzz Containerfile receives.
///  Its siblings a bare image string would lose the ID and argument pair.
/// Why:
///  the fuzz sidecar passes all three to its two container builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzBaseImage = { image: string; id: string; buildArguments: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FuzzBaseImage {
    /// Resolved image reference on its latest tag.
    pub image: String,
    /// Local content-addressed ID without the digest prefix.
    pub id: String,
    /// `podman build` argument pair naming the image.
    pub build_arguments: Vec<String>,
}

/// What:
///  `BaseImagePull` is how one pull ended.
///  Its sibling `CommandOutcome` would also carry stdout text the pull never uses.
/// Why:
///  the fallback sentences need only the deadline flag,
///  status and stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BaseImagePull = { endedAtItsDeadline: boolean; status?: number; stderr: string };
/// ```
struct BaseImagePull {
    /// Whether the pull's own deadline ended it.
    ended_at_deadline: bool,
    /// Exit status when the pull answered by itself.
    status: Option<i32>,
    /// Captured standard error text.
    stderr: String,
}

/// What:
///  `BaseImageIdRead` is the printed image ID or that its read hit the deadline.
///  Its sibling `BaseImagePull` carries a status this read ignores.
/// Why:
///  a missing copy is an empty ID rather than a refused command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BaseImageIdRead = { endedAtItsDeadline: boolean; id: string };
/// ```
struct BaseImageIdRead {
    /// Whether the inspect read's deadline ended it.
    ended_at_deadline: bool,
    /// ID digits without the digest prefix,
    /// or empty when the host holds no copy.
    id: String,
}

/// What:
///  Formats an optional status the way the captured sentences do.
/// Why:
///  a signalled or unstarted pull has no status number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(pulled.status ?? 'none')
/// ```
fn status_text(status: Option<i32>) -> String {
    // What: `match` renders the code or the captured word.
    // Why:  The warning and refusal quote the exact value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(status ?? 'none');
    // ```
    return match status {
        Some(code) => code.to_string(),
        None => String::from("none"),
    };
}

/// What:
///  Reads the digits of an image ID without the client's digest prefix.
/// Why:
///  podman prints `sha256:<digits>` while records keep the digits alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// printed.startsWith('sha256:') ? printed.slice(7) : printed
/// ```
fn image_id_digits_of(printed: &str) -> String {
    // What: `match` strips the prefix when present.
    // Why:  The ID is stored without the prefix in every record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return printed.startsWith('sha256:') ? printed.slice(7) : printed;
    // ```
    return match printed.strip_prefix(crate::container_image_base_image_constants::DIGEST_PREFIX)
    {
        Some(digits) => digits.to_owned(),
        None => printed.to_owned(),
    };
}

/// What:
///  Pulls one base image under a deadline and keeps how the pull ended.
/// Why:
///  the caller tells a deadline ending apart from a registry refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pullBaseImage({ image, environment }): Promise<BaseImagePull>
/// ```
fn pull_base_image(
    image: &str,
    environment: Option<&BTreeMap<String, String>>,
    deadline: Duration,
) -> Result<BaseImagePull, BaseImageCommandError> {
    // What: `args` owns the exact fuzz pull argument array.
    // Why:  `--quiet` and `--policy=newer` are the captured flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['pull', '--quiet', '--policy=newer', image];
    // ```
    let args: Vec<String> = vec![
        String::from("pull"),
        String::from("--quiet"),
        String::from("--policy=newer"),
        image.to_owned(),
    ];
    // What: `request` describes the captured pull under its measured bound.
    // Why:  A deadline ending must be distinguishable below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { command: 'podman', args, capture: true, allowFailure: true, deadlineMilliseconds };
    // ```
    let request = CommandRequest {
        program: "podman",
        args: args.as_slice(),
        capture: true,
        allow_failure: true,
        environment,
        deadline: Some(deadline),
    };
    // What: `match` converts only a deadline ending into the deadline record.
    // Why:  A start failure still fails the campaign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return { endedAtItsDeadline: false, status: outcome.status, stderr: outcome.stderr }; }
    // catch (error) { if (error instanceof CommandStoppedAtItsDeadlineError) return { endedAtItsDeadline: true, stderr: '' }; throw error; }
    // ```
    return match run_command(&request) {
        Ok(outcome) => Ok(BaseImagePull {
            ended_at_deadline: false,
            status: outcome.status,
            stderr: outcome.stderr,
        }),
        Err(error) => {
            // What: `if` recognizes the deadline ending class.
            // Why:  Only that failure becomes the ended-at-deadline answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error instanceof CommandStoppedAtItsDeadlineError) return { endedAtItsDeadline: true, stderr: '' };
            // ```
            if error.was_stopped_at_deadline() {
                // What: returns the deadline ending with no status.
                // Why:  The registry said nothing when the deadline stopped the pull.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { endedAtItsDeadline: true, stderr: '' };
                // ```
                return Ok(BaseImagePull {
                    ended_at_deadline: true,
                    status: None,
                    stderr: String::new(),
                });
            }
            // What: returns any other command failure unchanged.
            // Why:  A refused start still fails the campaign.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            Err(error)
        }
    };
}

/// What:
///  Reads the local image ID under a deadline.
/// Why:
///  an empty ID means no local copy after the pull attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readBaseImageId({ image, environment }): Promise<BaseImageIdRead>
/// ```
fn read_base_image_id(
    image: &str,
    environment: Option<&BTreeMap<String, String>>,
    deadline: Duration,
) -> Result<BaseImageIdRead, BaseImageCommandError> {
    // What: `args` owns the exact inspect argument array.
    // Why:  The format asks for the ID alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['image', 'inspect', image, '--format', '{{.Id}}'];
    // ```
    let args: Vec<String> = vec![
        String::from("image"),
        String::from("inspect"),
        image.to_owned(),
        String::from("--format"),
        String::from("{{.Id}}"),
    ];
    // What: `request` describes the captured inspect under its measured bound.
    // Why:  A deadline ending leaves no ID at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { command: 'podman', args, capture: true, allowFailure: true, deadlineMilliseconds };
    // ```
    let request = CommandRequest {
        program: "podman",
        args: args.as_slice(),
        capture: true,
        allow_failure: true,
        environment,
        deadline: Some(deadline),
    };
    // What: `match` turns the deadline ending into an empty read.
    // Why:  The caller reports that no ID was read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return { endedAtItsDeadline: false, id: imageIdDigitsOf({ printed: outcome.stdout.trim() }) }; }
    // catch (error) { if (error instanceof CommandStoppedAtItsDeadlineError) return { endedAtItsDeadline: true, id: '' }; throw error; }
    // ```
    return match run_command(&request) {
        Ok(outcome) => {
            // What: `printed` borrows the trimmed inspect output.
            // Why:  The client ends the ID line with a newline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const printed = outcome.stdout.trim();
            // ```
            let printed: &str =
                crate::rented_options_javascript_text::trim_javascript_whitespace(
                    outcome.stdout.as_str(),
                );
            // What: returns the ID digits without the client prefix.
            // Why:  Records keep the digits alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { endedAtItsDeadline: false, id: imageIdDigitsOf({ printed }) };
            // ```
            Ok(BaseImageIdRead {
                ended_at_deadline: false,
                id: image_id_digits_of(printed),
            })
        }
        Err(error) => {
            // What: checks whether this was the deadline ending.
            // Why:  Only a deadline ending leaves the read empty.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error instanceof CommandStoppedAtItsDeadlineError) return { endedAtItsDeadline: true, id: '' };
            // ```
            if error.was_stopped_at_deadline() {
                // What: returns the deadline-ended empty read.
                // Why:  The campaign reports the inspect bound.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { endedAtItsDeadline: true, id: '' };
                // ```
                return Ok(BaseImageIdRead {
                    ended_at_deadline: true,
                    id: String::new(),
                });
            }
            // What: returns any other failure unchanged.
            // Why:  A start refusal still fails the campaign.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            Err(error)
        }
    };
}

/// What:
///  Builds the no-copy refusal sentence.
/// Why:
///  it names the image and whether a deadline or the registry ended the pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noCopySentence({ image, pulled }): string
/// ```
fn no_copy_sentence(
    image: &str,
    pulled: &BaseImagePull,
    pull_milliseconds: u64,
) -> String {
    // What: `if pulled.ended_at_deadline` picks the deadline sentence.
    // Why:  A deadline ending is not a registry verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pulled.endedAtItsDeadline) return `Pulling ${image} was ended at its ${milliseconds} ms deadline, and the host holds no copy to continue from.`;
    // ```
    if pulled.ended_at_deadline {
        // What: returns the deadline no-copy sentence.
        // Why:  The capture compares this exact sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `Pulling ${image} was ended at its ${pullMilliseconds} ms deadline, and the host holds no copy to continue from.`;
        // ```
        return format!(
            "Pulling {image} was ended at its {pull_milliseconds} ms deadline, and the host holds no copy to continue from."
        );
    }
    // What: returns the failed-pull no-copy sentence with status and stderr.
    // Why:  The sentence keeps the registry's own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Pulling ${image} failed (status ${String(pulled.status ?? 'none')}) and the host holds no copy. ${pulled.stderr}`;
    // ```
    return format!(
        "Pulling {image} failed (status {}) and the host holds no copy. {}",
        status_text(pulled.status),
        pulled.stderr
    );
}

/// What:
///  Builds the continued-on-the-local-copy warning.
/// Why:
///  it names the image,
///  the local ID and whether a deadline or registry ended the pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continuedOnTheHostCopySentence({ image, id, pulled }): string
/// ```
fn continued_sentence(
    image: &str,
    id: &str,
    pulled: &BaseImagePull,
    pull_milliseconds: u64,
) -> String {
    // What: `if pulled.ended_at_deadline` picks the deadline warning.
    // Why:  A deadline ending warns differently from a registry failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pulled.endedAtItsDeadline) return `Pulling ${image} was ended at its ${ms} ms deadline, so the campaign continues from the copy the host holds (${id}), which may not be the registry's latest.`;
    // ```
    if pulled.ended_at_deadline {
        // What: returns the deadline warning naming the local copy.
        // Why:  The printed warning explains the fallback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `Pulling ${image} was ended at its ${pullMilliseconds} ms deadline, so the campaign continues from the copy the host holds (${id}), which may not be the registry's latest.`;
        // ```
        return format!(
            "Pulling {image} was ended at its {pull_milliseconds} ms deadline, so the campaign continues from the copy the host holds ({id}), which may not be the registry's latest."
        );
    }
    // What: returns the failed-pull warning with status and registry words.
    // Why:  The warning keeps the child's stderr text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Pulling ${image} failed (status ${status}); continuing with the copy the host holds, which may not be the registry's latest. ${pulled.stderr}`;
    // ```
    return format!(
        "Pulling {image} failed (status {}); continuing with the copy the host holds, which may not be the registry's latest. {}",
        status_text(pulled.status),
        pulled.stderr
    );
}

/// What:
///  Resolves and pulls one fuzz base image with injectable resolver,
///  deadlines and output sinks.
/// Why:
///  tests drive every branch and deadline without a real registry or waiting minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fuzzBaseImageWith({ input, deadlines, resolve, stdout, stderr }): Promise<FuzzBaseImage>
/// ```
pub fn fuzz_base_image_with(
    input: &FuzzBaseImageInput<'_>,
    deadlines: &FuzzBaseImageDeadlines,
    resolver: &mut dyn FnMut(&str) -> Result<BaseImageResolution, BaseImageCommandError>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<FuzzBaseImage, BaseImageCommandError> {
    // What: `resolution` is the image and reason the resolver chose.
    // Why:  Its image reference feeds the pull and naming validation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolution = await resolveBaseImage({ imageName: input.imageName, alpineVariant: false });
    // ```
    let resolution: BaseImageResolution = resolver(input.image_name)?;
    // What: `problem` is the naming violation or nothing.
    // Why:  A resolved reference outside the allowed table is refused before pulling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const problem = baseImageNameProblem({ base: resolution.image });
    // ```
    let problem: Option<String> = base_image_name_problem(resolution.image.as_str());
    // What: `if let Some` refuses a forbidden reference.
    // Why:  No digest,
    //  bare ID or foreign image may be pulled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (problem !== NO_PROBLEM) throw new NativeVerificationError(`The base image resolved for ${imageName} cannot be used: ${problem}.`);
    // ```
    if let Some(violation) = problem {
        // What: returns the naming refusal sentence.
        // Why:  The TypeScript names the image and the rule it broke.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`The base image resolved for ${input.imageName} cannot be used: ${violation}.`);
        // ```
        return Err(BaseImageCommandError::native_verification(format!(
            "The base image resolved for {} cannot be used: {violation}.",
            input.image_name
        )));
    }
    // What: `image` borrows the resolved reference.
    // Why:  Every command and sentence below names it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const image = resolution.image;
    // ```
    let image: &str = resolution.image.as_str();
    // What: `pulled` is how the pull ended under its own deadline.
    // Why:  A deadline or refused pull falls back to the local copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await pullBaseImage({ image, environment });
    // ```
    let pulled: BaseImagePull = pull_base_image(image, input.environment, deadlines.pull)?;
    // What: `id_read` is the local ID read under its own deadline.
    // Why:  No local ID means the campaign cannot continue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const idRead = await readBaseImageId({ image, environment });
    // ```
    let id_read: BaseImageIdRead = read_base_image_id(
        image,
        input.environment,
        deadlines.inspect,
    )?;
    // What: `if id_read.ended_at_deadline` refuses a timed-out inspect.
    // Why:  The campaign holds no ID to record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (idRead.endedAtItsDeadline) throw new NativeVerificationError(`Reading the ID of ${image} was ended at its ${ms} ms deadline, ...`);
    // ```
    if id_read.ended_at_deadline {
        // What: returns the inspect deadline refusal.
        // Why:  The sentence quotes the inspect bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Reading the ID of ${image} was ended at its ${deadlines.inspectMilliseconds} ms deadline, so the campaign holds no ID to record for the base image it starts from.`);
        // ```
        return Err(BaseImageCommandError::native_verification(format!(
            "Reading the ID of {image} was ended at its {} ms deadline, so the campaign holds no ID to record for the base image it starts from.",
            deadlines.inspect_milliseconds
        )));
    }
    // What: `id` borrows the local ID text.
    // Why:  An empty ID means no local copy exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = idRead.id;
    // ```
    let id: &str = id_read.id.as_str();
    // What: `if id.is_empty()` refuses when the host holds no copy.
    // Why:  The campaign cannot start a container from an absent image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (id === '') throw new NativeVerificationError(noCopySentence({ image, pulled }));
    // ```
    if id.is_empty() {
        // What: returns the no-copy refusal sentence.
        // Why:  The sentence distinguishes deadline from registry failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(noCopySentence({ image, pulled }));
        // ```
        return Err(BaseImageCommandError::native_verification(
            no_copy_sentence(image, &pulled, deadlines.pull_milliseconds),
        ));
    }
    // What: `if` warns when the pull did not work but a local copy exists.
    // Why:  The campaign goes on with the copy and says it may be stale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pulled.endedAtItsDeadline || pulled.status !== 0) console.warn(continuedOnTheHostCopySentence({ image, id, pulled }));
    // ```
    if pulled.ended_at_deadline || pulled.status != Some(0) {
        // What: `warning` owns the warning line with console.warn's newline.
        // Why:  The captured stderr ends with the line break.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.warn(warning);
        // ```
        let warning: String = format!(
            "{}\n",
            continued_sentence(image, id, &pulled, deadlines.pull_milliseconds)
        );
        // What: writes the warning to the caller's stderr sink.
        // Why:  Tests capture it and production prints it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.warn(warning);
        // ```
        write_text(stderr, warning.as_str())?;
    }
    // What: `printed` is the base image line with the ID and resolver reason.
    // Why:  The line names the image the campaign will build from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`Base image ${image} (${id}): ${resolution.reason}`);
    // ```
    let printed: String = format!("Base image {image} ({id}): {}\n", resolution.reason);
    // What: writes the base image line to standard output.
    // Why:  Both the TypeScript and the campaign log show this line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(line);
    // ```
    write_text(stdout, printed.as_str())?;
    // What: returns the resolved base record with its build argument pair.
    // Why:  The fuzz sidecar hands this to both container builds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { image, id, buildArguments: ['--build-arg', `CACHYOS_IMAGE=${image}`] };
    // ```
    return Ok(FuzzBaseImage {
        // What: `.clone()` copies the resolved image into the result.
        // Why:  `resolution` is dropped when this function returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // image
        // ```
        image: resolution.image.clone(),
        // What: `.to_owned` copies the local ID into the result.
        // Why:  `id_read` is dropped when this function returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // id
        // ```
        id: id.to_owned(),
        // What: builds the two build-argument words.
        // Why:  The Containerfiles read the CACHYOS_IMAGE argument.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // buildArguments: ['--build-arg', `CACHYOS_IMAGE=${image}`]
        // ```
        build_arguments: vec![
            String::from("--build-arg"),
            format!("{CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}={image}"),
        ],
    });
}

/// What:
///  Resolves and pulls one fuzz base image.
/// Why:
///  This is the plain TypeScript-compatible entry point with the host resolver and process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function fuzzBaseImage({ imageName, environment = process.env }): Promise<FuzzBaseImage>
/// ```
pub fn fuzz_base_image(
    input: &FuzzBaseImageInput<'_>
) -> Result<FuzzBaseImage, BaseImageCommandError> {
    // What: `deadlines` carries the measured pull and inspect bounds.
    // Why:  Production uses the captured constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadlines = { pull: BASE_IMAGE_PULL_DEADLINE_MILLISECONDS, inspect: BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS };
    // ```
    let deadlines: FuzzBaseImageDeadlines = FuzzBaseImageDeadlines::measured();
    // What: `resolver` closes over the host base image resolver.
    // Why:  The injectable core takes one resolver function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolve = (imageName) => resolveBaseImage({ imageName, alpineVariant: false });
    // ```
    let mut resolver = |image_name: &str| return resolve_base_image(image_name, false);
    // What: `standard_output` borrows this process's standard output sink.
    // Why:  The base image line goes to stdout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(...);
    // ```
    let mut standard_output = std::io::stdout();
    // What: `standard_error` borrows this process's standard error sink.
    // Why:  The fallback warning goes to stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.warn(...);
    // ```
    let mut standard_error = std::io::stderr();
    // What: returns the fuzz base using production resolver,
    //  deadlines and streams.
    // Why:  This is the entry point the fuzz sidecar calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await fuzzBaseImageWith({ input, deadlines, resolver, stdout, stderr });
    // ```
    return fuzz_base_image_with(
        input,
        &deadlines,
        &mut resolver,
        &mut standard_output,
        &mut standard_error,
    );
}
