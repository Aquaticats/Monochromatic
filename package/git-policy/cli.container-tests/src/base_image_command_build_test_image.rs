//! What:
//!  The `build-git-test-image.ts` command body:
//!  ensure the gate base,
//!  query the image's packages,
//!  Git and compiler releases and write the evidence record.
//! Why:
//!  This is the runnable base-test-image CLI behavior,
//!  including its option refusal,
//!  package count and version checks and final report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/bin/build-git-test-image.ts [--memory <size>] [--cpus <count>] [--pids-limit <count>]
//! ```

/// Import the shared container limit type and builders.
///
/// What:
///     `ContainerLimits` is the parsed limit record;
///     `run_limit_arguments_for` builds the started-container limits;
///     its sibling a local builder would repeat the shared argument spellings.
/// Why:
///     every query container runs under the parsed bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runLimitArguments } from './container-limits.ts';
/// ```
use crate::base_image_command::{
    EnsureBaseInput,
    ensure_test_base_writing,
    run_limit_arguments_for,
};
/// Import the clap argument reader and limit validation.
///
/// What:
///     `parse_build_test_image_arguments` reads the flags with clap,
///     and `limits_from_overrides` validates them through the shared parser;
///     their sibling raw scanners would duplicate the shared grammar.
/// Why:
///     the command line and its refusals match the captured CLI contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseContainerLimitOptions({ options: process.argv.slice(2), acceptPidsLimit: true });
/// ```
use crate::base_image_command_cli_arguments::{
    limits_from_overrides,
    parse_build_test_image_arguments,
};
/// Import the base image error type.
///
/// What:
///     `BaseImageCommandError` carries the captured NativeVerificationError class and sentence;
///     its sibling a bare String loses the class name.
/// Why:
///     every CLI refusal and missing-image failure reports this class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import the command runner and its request.
///
/// What:
///     `run_command` and `CommandRequest` run each Podman query captured;
///     their sibling inherited streams would not give the text to parse.
/// Why:
///     packages,
///     Git version and compiler version are read from captured standard output.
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
/// Import ECMAScript whitespace trimming for command output.
///
/// What:
///     `trim_javascript_whitespace` matches `String.prototype.trim`;
///     its sibling `str::trim` differs on unusual whitespace.
/// Why:
///     the TypeScript trims pacman,
///     Git and compiler output before checking it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stdout.trim()
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import the shared container limit record.
///
/// What:
///     `ContainerLimits` is the parsed bounds of one container:
///     CPU,
///     memory,
///     process count and disk weight.
///     Its sibling `ContainerLimitFlag` names one of those bounds when a flag is read.
/// Why:
///     `build_test_image` takes the parsed limits and passes them to the image build,
///     so the image build runs under the same bounds as every other gate container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContainerLimits } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;
/// Import `Serialize` for the evidence JSON shape.
///
/// What:
///     `Serialize` derives the captured camelCase field names and order;
///     its sibling manual JSON risks key order drift.
/// Why:
///     `result.json` is an artifact compared byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ ...base, version, compiler, packages }, null, 2)
/// ```
use serde::Serialize;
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
/// Import filesystem creation and writing for evidence.
///
/// What:
///     `std::fs` makes the evidence folder and writes `result.json`;
///     its sibling `File` handles would repeat the path plumbing.
/// Why:
///     the command leaves the captured JSON artifact beside its temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, mkdtemp, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// Import `Write` for standard output and stderr sinks.
///
/// What:
///     `Write` lets tests capture lines while production uses process streams;
///     its sibling `println!` writes global output.
/// Why:
///     the final line and warnings are compared by fixture tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.warn(line);
/// ```
use std::io::Write;
/// Import path types for the working directory.
///
/// What:
///     `Path` borrows the caller's working directory;
///     its sibling `PathBuf` would take ownership needlessly.
/// Why:
///     the evidence root is `target/verification` below that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve('target/verification')
/// ```
use std::path::Path;

/// What:
///  `REPORTED_PACKAGES` are the pacman packages the base reports.
/// Why:
///  these are the tools the tests run;
///  the count check uses this list's length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reportedPackages = ['git', 'git-lfs', 'nodejs', 'pnpm', 'strace', 'cargo-nextest'];
/// ```
pub const REPORTED_PACKAGES: [&str; 6] = [
    "git",
    "git-lfs",
    "nodejs",
    "pnpm",
    "strace",
    "cargo-nextest",
];

/// What:
///  `BuildTestImageEvidence` is the `result.json` record.
///  Its sibling `TestBase` alone would lose the package and version evidence.
/// Why:
///  the file records the base image fields beside the reported releases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Evidence = TestBase & { version: string; compiler: string; packages: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct BuildTestImageEvidence {
    /// The pulled CachyOS image reference.
    cachyos_image: String,
    /// The pulled CachyOS image ID without its digest prefix.
    cachyos_image_id: String,
    /// The derived base image ID.
    id: String,
    /// The derived base image tag.
    tag: String,
    /// Whether this run built the derived base.
    built: bool,
    /// The Git version line the base printed.
    version: String,
    /// The compiler version line the base printed.
    compiler: String,
    /// One package and release line per reported package.
    packages: Vec<String>,
}

/// What:
///  Runs one Podman container query with captured output.
/// Why:
///  the three evidence queries share the same flags,
///  container ID and parsed container limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCommand({ command: 'podman', args: ['run', '--rm', '--init', '--network=none', ...limits, base.id, ...command], capture: true });
/// ```
fn run_container_query(
    container_id: &str,
    command: &[&str],
    limits: &ContainerLimits,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<CommandOutcome, BaseImageCommandError> {
    // What: `args` owns the fixed run flags before the limits.
    // Why:  The command passes each word whole without a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['run', '--rm', '--init', '--network=none'];
    // ```
    let mut args: Vec<String> = vec![
        String::from("run"),
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
    ];
    // What: `.extend` adds the shared memory,
    //  CPU,
    //  process and disk-weight bounds.
    // Why:  Every query container runs under the same parsed limits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args.push(...runLimitArguments({ limits, withPidsLimit: true }));
    // ```
    args.extend(run_limit_arguments_for(limits, environment));
    // What: `.push` adds the container ID.
    // Why:  The command runs inside the derived base image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args.push(base.id);
    // ```
    args.push(container_id.to_owned());
    // What: `for` appends every command word after the image ID.
    // Why:  The base image runs pacman,
    //  Git or rustc with its own arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args.push(...command);
    // ```
    for word in command {
        // What: `.push` copies one borrowed word into the argument array.
        // Why:  The command request borrows an owned argument slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push(word);
        // ```
        args.push((*word).to_owned());
    }
    // What: `request` describes the captured container query.
    // Why:  Its output is parsed and a nonzero exit fails the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runCommand({ command: 'podman', args, capture: true });
    // ```
    let request = CommandRequest {
        program: "podman",
        args: args.as_slice(),
        capture: true,
        allow_failure: false,
        environment,
        deadline: None,
    };
    // What: returns the captured query outcome.
    // Why:  The caller reads the query's stdout or its failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runCommand(request);
    // ```
    return run_command(&request);
}

/// What:
///  Formats the missing compiler word the refusal sentence uses.
/// Why:
///  a blank compiler answer reads `nothing` in the captured sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// compiler || 'nothing'
/// ```
fn compiler_text(compiler: &str) -> &str {
    // What: `if compiler.is_empty()` selects the captured standalone word.
    // Why:  The refusal must not leave a gap where the version would stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return compiler || 'nothing';
    // ```
    if compiler.is_empty() {
        // What: returns the captured standalone word.
        // Why:  The sentence names what the compiler answered when it was blank.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'nothing';
        // ```
        return "nothing";
    }
    // What: returns the compiler's own line unchanged.
    // Why:  The sentence quotes the unexpected answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return compiler;
    // ```
    return compiler;
}

/// What:
///  Runs the `build-git-test-image` CLI body with explicit streams and environment.
/// Why:
///  the binary passes the process streams while tests can capture them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level script body of build-git-test-image.ts
/// ```
pub fn run_build_test_image_cli(
    arguments: &[String],
    working_directory: &Path,
    environment: Option<&BTreeMap<String, String>>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), BaseImageCommandError> {
    // What: `parsed` holds the clap flags and leftover extra words.
    // Why:  The TypeScript refuses any extra word before touching images.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { limits: containerLimits, rest: extra } = parseContainerLimitOptions({ options: process.argv.slice(2), acceptPidsLimit: true });
    // ```
    let parsed = parse_build_test_image_arguments(arguments)?;
    // What: `if !parsed.extra.is_empty()` refuses the leftover words.
    // Why:  Only the three limit options are accepted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (extra.length > 0) throw new NativeVerificationError(`Only --memory <size>, --cpus <count> and --pids-limit <count> are accepted, got ${extra.join(' ')}.`);
    // ```
    if !parsed.extra.is_empty() {
        // What: returns the captured extra-argument refusal sentence.
        // Why:  The sentence lists the refused words with spaces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Only --memory <size>, --cpus <count> and --pids-limit <count> are accepted, got ${extra.join(' ')}.`);
        // ```
        return Err(BaseImageCommandError::native_verification(format!(
            "Only --memory <size>, --cpus <count> and --pids-limit <count> are accepted, got {}.",
            parsed.extra.join(" ")
        )));
    }
    // What: `limits` validates the clap values through the shared rules.
    // Why:  Bad memory,
    //  CPU or process text fails before any image work.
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
    // What: `evidence_root` is `target/verification` under the working directory.
    // Why:  The captured script resolves that relative path against its cwd.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidenceRoot = resolve('target/verification');
    // ```
    let evidence_root = working_directory.join("target/verification");
    // What: `match` maps a folder creation failure to an ordinary Error.
    // Why:  No evidence can be written without the parent folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(evidenceRoot, { recursive: true });
    // ```
    if let Err(error) = fs::create_dir_all(evidence_root.as_path()) {
        // What: returns the evidence folder failure.
        // Why:  A filesystem error is not a verification class.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        return Err(BaseImageCommandError::other(format!(
            "could not create {}: {error}",
            evidence_root.display()
        )));
    }
    // What: `evidence` is this run's unique `git-image-` folder.
    // Why:  The captured script creates it with `mkdtemp` and keeps it after the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = await mkdtemp(join(evidenceRoot, 'git-image-'));
    // ```
    let evidence = match tempfile::Builder::new()
        .prefix("git-image-")
        .tempdir_in(evidence_root.as_path())
    {
        Ok(created) => created,
        Err(error) => {
            // What: returns the evidence folder failure.
            // Why:  No artifact can be written without it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(BaseImageCommandError::other(format!(
                "could not create an evidence folder: {error}"
            )));
        }
    };
    // What: `base` is the gate base image and whether this run built it.
    // Why:  Every query runs inside that image's ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = await ensureTestBase({ limits: containerLimits });
    // ```
    let base = ensure_test_base_writing(
        &EnsureBaseInput {
            limits: &limits,
            source: None,
            environment,
        },
        stderr,
    )?;
    // What: `pacman_words` builds the package query command words.
    // Why:  The query asks for every reported package in table order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['pacman', '--query', ...reportedPackages]
    // ```
    let mut pacman_words: Vec<&str> = vec!["pacman", "--query"];
    // What: `.extend` appends each reported package name.
    // Why:  The count check compares the answer with this same table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pacmanWords.push(...reportedPackages);
    // ```
    pacman_words.extend(REPORTED_PACKAGES);
    // What: `reported` is the captured pacman query outcome.
    // Why:  Its stdout holds one package release line per package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reported = await runCommand({ command: 'podman', args: [..., 'pacman', '--query', ...reportedPackages], capture: true });
    // ```
    let reported: CommandOutcome = run_container_query(
        base.id.as_str(),
        pacman_words.as_slice(),
        &limits,
        environment,
    )?;
    // What: `packages` splits the trimmed stdout into package lines.
    // Why:  The TypeScript checks the line count against the asked-for packages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packages = reported.stdout.trim().split('\n');
    // ```
    let trimmed_packages: &str = trim_javascript_whitespace(reported.stdout.as_str());
    // What: `packages` owns each package line.
    // Why:  The evidence JSON records the lines and the join prints them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packages: string[] = trimmedPackages.split('\n');
    // ```
    let packages: Vec<String> = trimmed_packages
        .split('\n')
        .map(|line| return line.to_owned())
        .collect::<Vec<String>>();
    // What: `if packages.len() != REPORTED_PACKAGES.len()` refuses a short or long answer.
    // Why:  A missing package would leave a test tool unreported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (packages.length !== reportedPackages.length) throw new NativeVerificationError(`The base image reported ${packages.length} packages, not the ${reportedPackages.length} asked for: ${reported.stdout}`);
    // ```
    if packages.len() != REPORTED_PACKAGES.len() {
        // What: returns the package count refusal with the raw stdout.
        // Why:  The TypeScript quotes the untrimmed stdout in this sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`The base image reported ${String(packages.length)} packages, not the ${String(reportedPackages.length)} asked for: ${reported.stdout}`);
        // ```
        return Err(BaseImageCommandError::native_verification(format!(
            "The base image reported {} packages, not the {} asked for: {}",
            packages.len(),
            REPORTED_PACKAGES.len(),
            reported.stdout
        )));
    }
    // What: `git_reported` is the captured Git version query outcome.
    // Why:  The base's Git release is evidence and must be a Git version line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitReported = await runCommand({ command: 'podman', args: [..., base.id, '/usr/bin/git', '--version'], capture: true });
    // ```
    let git_reported: CommandOutcome = run_container_query(
        base.id.as_str(),
        &["/usr/bin/git", "--version"],
        &limits,
        environment,
    )?;
    // What: `version` borrows the trimmed Git version line.
    // Why:  The evidence and final line print the trimmed release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = gitReported.stdout.trim();
    // ```
    let version: String = trim_javascript_whitespace(git_reported.stdout.as_str()).to_owned();
    // What: `if !version.starts_with("git version ")` refuses another program's line.
    // Why:  A distribution wrapper could print something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!version.startsWith('git version ')) throw new NativeVerificationError(`The base image returned an unexpected Git version line: ${version}`);
    // ```
    if !version.starts_with("git version ") {
        // What: returns the unexpected Git version refusal.
        // Why:  The sentence quotes the line the base returned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`The base image returned an unexpected Git version line: ${version}`);
        // ```
        return Err(BaseImageCommandError::native_verification(format!(
            "The base image returned an unexpected Git version line: {version}"
        )));
    }
    // What: `compiler_reported` is the captured rustc version query outcome.
    // Why:  The image must hold the lock's nightly and not a distribution compiler.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compilerReported = await runCommand({ command: 'podman', args: [..., base.id, 'rustc', '--version'], capture: true });
    // ```
    let compiler_reported: CommandOutcome = run_container_query(
        base.id.as_str(),
        &["rustc", "--version"],
        &limits,
        environment,
    )?;
    // What: `compiler` borrows the trimmed compiler version line.
    // Why:  The evidence records the compiler's own line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiler = compilerReported.stdout.trim();
    // ```
    let compiler: String = trim_javascript_whitespace(compiler_reported.stdout.as_str()).to_owned();
    // What: `if !compiler.contains("-nightly")` refuses a release compiler.
    // Why:  Only a nightly shows the compiler the releases use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!compiler.includes('-nightly')) throw new NativeVerificationError(`The base image's compiler answered ${compiler || 'nothing'}, which is no nightly toolchain; it installs the name chromapm.lock.json records and nothing else.`);
    // ```
    if !compiler.contains("-nightly") {
        // What: returns the non-nightly compiler refusal.
        // Why:  A blank answer reads `nothing` in the sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`The base image's compiler answered ${compiler || 'nothing'}, which is no nightly toolchain; it installs the name chromapm.lock.json records and nothing else.`);
        // ```
        return Err(BaseImageCommandError::native_verification(format!(
            "The base image's compiler answered {}, which is no nightly toolchain; it installs the name chromapm.lock.json records and nothing else.",
            compiler_text(compiler.as_str())
        )));
    }
    // What: `evidence_record` holds the captured result JSON fields.
    // Why:
    //  `result.json` is the durable artifact of this run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { ...base, version, compiler, packages };
    // ```
    let evidence_record = BuildTestImageEvidence {
        cachyos_image: base.cachyos_image.clone(),
        cachyos_image_id: base.cachyos_image_id.clone(),
        id: base.id.clone(),
        tag: base.tag.clone(),
        built: base.built,
        version: version.clone(),
        compiler: compiler.clone(),
        packages: packages.clone(),
    };
    // What: `json_text` is the pretty JSON with a trailing newline.
    // Why:  The captured `writeFile` writes `JSON.stringify(..., null, 2) + '\n'`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const jsonText = JSON.stringify(record, null, 2) + '\n';
    // ```
    let json_text: String = match serde_json::to_string_pretty(&evidence_record) {
        Ok(serialized) => format!("{serialized}\n"),
        Err(error) => {
            // What: returns the serialization failure.
            // Why:  No evidence file can be written without JSON text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(BaseImageCommandError::other(format!(
                "could not serialize the evidence record: {error}"
            )));
        }
    };
    // What: `result_path` is `result.json` inside the evidence folder.
    // Why:  The captured artifact keeps that exact name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultPath = join(evidence, 'result.json');
    // ```
    let result_path = evidence.path().join("result.json");
    // What: `if let Err` returns a plain Error when writing fails.
    // Why:  A missing artifact fails the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(resultPath, jsonText);
    // ```
    if let Err(error) = fs::write(result_path.as_path(), json_text.as_bytes()) {
        // What: returns the evidence write failure.
        // Why:  The command must not report success without its record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        return Err(BaseImageCommandError::other(format!(
            "could not write {}: {error}",
            result_path.display()
        )));
    }
    // What: `verb` is `Built` or `Found` from the base's built flag.
    // Why:  The final line says whether this run built the image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verb = base.built ? 'Built' : 'Found';
    // ```
    let verb: &str = match base.built {
        true => "Built",
        false => "Found",
    };
    // What: `final_line` is the captured summary line with the evidence path.
    // Why:  The line is the command's stdout artifact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`${verb} the gate base ${base.tag} (${base.id}) on ${base.cachyosImage} (${base.cachyosImageId}); ${compiler}; ${version}; ${packages.join(', ')}; evidence ${evidence}`);
    // ```
    let final_line: String = format!(
        "{verb} the gate base {} ({}) on {} ({}); {compiler}; {version}; {}; evidence {}\n",
        base.tag,
        base.id,
        base.cachyos_image,
        base.cachyos_image_id,
        packages.join(", "),
        evidence.path().display()
    );
    // What: writes the final summary line to standard output.
    // Why:  The caller reads the tag,
    //  releases and evidence path there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(finalLine);
    // ```
    write_text(stdout, final_line.as_str())?;
    // What: drops the hand guard so the evidence folder stays after the command.
    // Why:  `mkdtemp` leaves the folder for the person reading the evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // mkdtemp folder is kept
    // ```
    let _kept = evidence.keep();
    // What: returns success after the evidence file and summary were written.
    // Why:  The CLI exits zero only after both artifacts exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
