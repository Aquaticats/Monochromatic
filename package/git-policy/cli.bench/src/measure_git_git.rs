//! What:
//!  Git processes,
//!  fixture repositories,
//!  signing setup and timed samples for the latency benchmark.
//! Why:
//!  A direct sample and a wrapper child run the same real Git commands with one environment builder,
//!  and the wrapped run differs only in the PATH entry that names the scratch `git` link.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { straceArguments, environment, timed, setup, repository, enableSshSigning } from './native-perf-git.ts';
//! ```

/// What:
///  `Path` and `PathBuf` hold the fixture directories and optional trace paths.
/// Why:
///  every command receives a directory without consulting this process's working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use crate::measure_git_command::{
    RunRequest,
    run_command,
};
/// What:
///  `MeasureGitError` is the shared failure returned by every operation here.
/// Why:
///  program and tests propagate one typed failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(message);
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `Serialize` and `Deserialize` map the environment and timed result through JSON.
///  Their sibling `std::fmt::Display` would print text instead.
/// Why:
///  fixture replay compares the captured environment object and timed result fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Serialize, Deserialize } from 'serde';
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///  `Path`,
///  `PathBuf` and `OnceLock` name files and keep the process's monotonic clock origin.
/// Why:
///  paths stay owned by each setting and the system clock has one process start point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `OnceLock` stores the one `Instant` that is the monotonic clock origin.
/// Why:
///  two readings of the same clock subtract to elapsed nanoseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.hrtime.bigint()
/// ```
use std::sync::OnceLock;
/// What:
///  `Instant` measures elapsed monotonic time.
/// Why:
///  the production clock returns nanoseconds since this process first read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.hrtime.bigint()
/// ```
use std::time::Instant;

/// What:
///  `REAL_GIT` is the real Git every direct sample and wrapper child runs.
/// Why:
///  the reference benchmark names `/usr/bin/git` rather than searching PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_GIT = '/usr/bin/git';
/// ```
pub const REAL_GIT: &str = "/usr/bin/git";

/// What:
///  `TRACKED_FILE_COUNT` is how many files a default fixture repository tracks.
/// Why:
///  forwarded commands read an index with the same size as the recorded fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACKED_FILE_COUNT = 30;
/// ```
pub const TRACKED_FILE_COUNT: usize = 30;

/// What:
///  `NANOSECONDS_PER_MILLISECOND` converts a monotonic nanosecond difference to milliseconds.
/// Why:
///  the reported sample duration uses the reference divison by one million.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NANOSECONDS_PER_MILLISECOND = 1e6;
/// ```
const NANOSECONDS_PER_MILLISECOND: f64 = 1_000_000.0;

/// What:
///  `MonotonicClock` reads a monotonic nanosecond counter.
/// Why:
///  tests inject fixed start and end readings while production reads the process clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MonotonicClock = { nanoseconds(): bigint };
/// ```
pub trait MonotonicClock {
    /// What:
    ///  Return the current monotonic nanoseconds.
    /// Why:
    ///  the difference between two readings is one sample's elapsed time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.hrtime.bigint();
    /// ```
    fn nanoseconds(&self) -> u128;
}

/// What:
///  `SystemClock` reads the process's monotonic clock.
/// Why:
///  production samples use real elapsed time without an external clock library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = { nanoseconds: () => process.hrtime.bigint() };
/// ```
pub struct SystemClock;

/// What:
///  `HOST_CLOCK_ORIGIN` stores the first instant the system clock read.
/// Why:
///  `std::time::Instant` has no absolute zero,
///  so one stored origin gives increasing readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.hrtime's origin is process start.
/// ```
static HOST_CLOCK_ORIGIN: OnceLock<Instant> = OnceLock::new();

/// What:
///  `impl MonotonicClock for SystemClock` reads elapsed nanoseconds since the stored origin.
/// Why:
///  every production sample reads the same monotonic process clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.hrtime.bigint();
/// ```
impl MonotonicClock for SystemClock {
    /// What:
    ///  Return monotonic nanoseconds since the first call.
    /// Why:
    ///  subtracting two readings yields the elapsed sample duration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return process.hrtime.bigint();
    /// ```
    fn nanoseconds(&self) -> u128 {
        // What: `origin` is the stored first instant, created once.
        // Why:  every reading is relative to the same origin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const origin = processStart;
        // ```
        let origin: &Instant = HOST_CLOCK_ORIGIN.get_or_init(Instant::now);
        // `elapsed().as_nanos()` converts the duration into an unsigned 128-bit count.
        return origin.elapsed().as_nanos();
    }
}

/// What:
///  `SampleEnvironment` is the complete environment of one sample with the reference key order.
///       Its fields own `String` values (siblings `&str`) because the environment outlives the builder.
/// Why:
///  no host variable leaks into a sample and fixtures compare the exact object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SampleEnvironment = Readonly<Record<string, string>>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SampleEnvironment {
    /// Runtime directory of the wrapped commit service;
    /// absent for direct and forwarded runs.
    #[serde(rename = "XDG_RUNTIME_DIR", skip_serializing_if = "Option::is_none")]
    pub xdg_runtime_dir: Option<String>,
    /// Program search path,
    /// with the scratch `bin` first only for wrapped runs.
    #[serde(rename = "PATH")]
    pub path: String,
    /// Scratch home directory of the run.
    #[serde(rename = "HOME")]
    pub home: String,
    /// Disables system Git configuration.
    #[serde(rename = "GIT_CONFIG_NOSYSTEM")]
    pub git_config_nosystem: String,
    /// Points global Git configuration at a nonexistent file.
    #[serde(rename = "GIT_CONFIG_GLOBAL")]
    pub git_config_global: String,
    /// Author name used by fixture commits.
    #[serde(rename = "GIT_AUTHOR_NAME")]
    pub git_author_name: String,
    /// Author email used by fixture commits.
    #[serde(rename = "GIT_AUTHOR_EMAIL")]
    pub git_author_email: String,
    /// Committer name used by fixture commits.
    #[serde(rename = "GIT_COMMITTER_NAME")]
    pub git_committer_name: String,
    /// Committer email used by fixture commits.
    #[serde(rename = "GIT_COMMITTER_EMAIL")]
    pub git_committer_email: String,
}

/// What:
///  `impl SampleEnvironment` converts the typed environment into command variable pairs.
/// Why:
///  the shared runner takes an ordered list of names and values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(environment({ root, wrapped, runtime }));
/// ```
impl SampleEnvironment {
    /// What:
    ///  Return the variables in the reference insertion order,
    ///  omitting an absent runtime directory.
    /// Why:
    ///  wrapped samples receive XDG_RUNTIME_DIR only when a runtime directory exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return Object.entries(env);
    /// ```
    pub fn to_pairs(&self) -> Vec<(String, String)> {
        // What: `pairs` holds one owned name and value per variable.
        // Why:  the command request owns its environment list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pairs: [string, string][] = [];
        // ```
        let mut pairs: Vec<(String, String)> = Vec::new();
        if let Some(runtime) = self.xdg_runtime_dir.as_ref() {
            // `clone` owns the runtime text in the pair.
            pairs.push((String::from("XDG_RUNTIME_DIR"), runtime.clone()));
        }
        pairs.push((String::from("PATH"), self.path.clone()));
        pairs.push((String::from("HOME"), self.home.clone()));
        pairs.push((
            String::from("GIT_CONFIG_NOSYSTEM"),
            self.git_config_nosystem.clone(),
        ));
        pairs.push((
            String::from("GIT_CONFIG_GLOBAL"),
            self.git_config_global.clone(),
        ));
        pairs.push((
            String::from("GIT_AUTHOR_NAME"),
            self.git_author_name.clone(),
        ));
        pairs.push((
            String::from("GIT_AUTHOR_EMAIL"),
            self.git_author_email.clone(),
        ));
        pairs.push((
            String::from("GIT_COMMITTER_NAME"),
            self.git_committer_name.clone(),
        ));
        pairs.push((
            String::from("GIT_COMMITTER_EMAIL"),
            self.git_committer_email.clone(),
        ));
        return pairs;
    }
}

/// What:
///  `TimedSetting` names one sample's root,
///  wrapper choice,
///  runtime directory,
///  repository,
///  Git arguments and optional trace file.
/// Why:
///  one record carries every input the timed runner needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimedSetting = { root: string; wrapped: boolean; runtime?: string; directory: string; arguments_: readonly string[]; trace?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TimedSetting {
    /// Scratch root that holds the wrapper copy and home.
    pub root: PathBuf,
    /// Whether the scratch wrapper runs instead of real Git.
    pub wrapped: bool,
    /// Runtime directory of the commit service for a wrapped run.
    pub runtime: Option<PathBuf>,
    /// Repository directory the sample runs in.
    pub directory: PathBuf,
    /// Git arguments passed to the program.
    pub arguments: Vec<String>,
    /// File that receives the trace record;
    /// absent runs untraced.
    pub trace: Option<PathBuf>,
}

/// What:
///  `TimedResult` is one sample's elapsed milliseconds,
///  optional exit status and captured stderr.
///       `status` is an optional signed integer (siblings `u32`,
///  `i32`) because a signal leaves it absent.
/// Why:
///  the measure loop records status and elapsed and keeps stderr of failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimedResult = { elapsed: number; status?: number; stderr: string };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimedResult {
    /// Wall-clock milliseconds between the two clock readings.
    pub elapsed: f64,
    /// Exit status when the command exited with a code.
    pub status: Option<i32>,
    /// Captured standard error text.
    pub stderr: String,
}

/// What:
///  Build the `strace` arguments for one traced command.
/// Why:
///  the record carries absolute timestamps,
///  syscall times and descriptor paths with the recorded option order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function straceArguments(output: string): readonly string[]
/// ```
pub fn strace_arguments_with(
    output: &str,
    trace_calls: Option<&str>,
) -> Vec<String> {
    // What: `arguments` collects the ordered strace arguments.
    // Why:  each option precedes the output path and the traced command separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args: string[] = [];
    // ```
    let mut arguments: Vec<String> = Vec::new();
    if let Some(calls) = trace_calls {
        // What: Build `--trace=<calls>` and enable the seccomp filter.
        // Why:  a narrow syscall set keeps traced times closer to untraced ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push(`--trace=${calls}`, '--seccomp-bpf');
        // ```
        arguments.push(format!("--trace={calls}"));
        arguments.push(String::from("--seccomp-bpf"));
    }
    arguments.push(String::from("--follow-forks"));
    arguments.push(String::from("--absolute-timestamps=unix,precision:us"));
    arguments.push(String::from("--syscall-times"));
    arguments.push(String::from("--decode-fds=path"));
    arguments.push(String::from("--string-limit=160"));
    arguments.push(String::from("--output"));
    arguments.push(String::from(output));
    arguments.push(String::from("--"));
    return arguments;
}

/// What:
///  Build the `strace` arguments using the process's `NATIVE_PERF_TRACE_CALLS` value.
/// Why:
///  the environment narrows traced calls when the operator sets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function straceArguments(output: string): readonly string[] {
///   return straceArgumentsWith(output, process.env.NATIVE_PERF_TRACE_CALLS);
/// }
/// ```
pub fn strace_arguments(output: &str) -> Vec<String> {
    // What: Read the optional trace call list from the process environment.
    // Why:  the reference reads it at each call rather than caching it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = process.env.NATIVE_PERF_TRACE_CALLS;
    // ```
    let calls: Option<String> = std::env::var("NATIVE_PERF_TRACE_CALLS").ok();
    // What: Borrow the optional call text for the builder.
    // Why:  the builder copies it into the trace option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return straceArgumentsWith(output, calls);
    // ```
    return strace_arguments_with(output, calls.as_deref());
}

/// What:
///  Build the complete sample environment for a direct or wrapped command.
/// Why:
///  direct and wrapped samples differ only in PATH order and optional XDG_RUNTIME_DIR.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function environment({ root, wrapped, runtime }: ...): Readonly<Record<string, string>>
/// ```
pub fn environment(
    root: &Path,
    wrapped: bool,
    runtime: Option<&Path>,
) -> SampleEnvironment {
    // What: `bin` and `tools` are the scratch directories that lead or follow the standard paths.
    // Why:  wrapped runs find the scratch git link first and hooks find linked tools after `/bin`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(root, 'bin'); const tools = join(root, 'tools');
    // ```
    let bin: String = root.join("bin").to_string_lossy().into_owned();
    let tools: String = root.join("tools").to_string_lossy().into_owned();
    // What: Build PATH with the wrapper directory first only for a wrapped run.
    // Why:  the direct run resolves real Git from `/usr/bin` as the reference does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = wrapped ? `${bin}:/usr/bin:/bin:${tools}` : `/usr/bin:/bin:${tools}`;
    // ```
    let path: String = if wrapped {
        format!("{bin}:/usr/bin:/bin:{tools}")
    } else {
        format!("/usr/bin:/bin:{tools}")
    };
    // What: Include XDG_RUNTIME_DIR only for a wrapped command with a runtime directory.
    // Why:  a forwarded command and a direct command must never see the person's runtime directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtimeValue = wrapped && runtime !== undefined ? runtime : undefined;
    // ```
    let runtime_value: Option<String> = if wrapped {
        runtime.map(|directory| {
            return directory.to_string_lossy().into_owned();
        })
    } else {
        None
    };
    // What: `built` is the typed environment record in the reference key order.
    // Why:  spawning and fixture comparison read the same fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...(runtimeValue === undefined ? {} : { XDG_RUNTIME_DIR: runtimeValue }), PATH: path, HOME: join(root, 'home'), ... };
    // ```
    let built: SampleEnvironment = SampleEnvironment {
        xdg_runtime_dir: runtime_value,
        path,
        home: root.join("home").to_string_lossy().into_owned(),
        git_config_nosystem: String::from("1"),
        git_config_global: String::from("/nonexistent-global-config"),
        git_author_name: String::from("Perf"),
        git_author_email: String::from("perf@example.invalid"),
        git_committer_name: String::from("Perf"),
        git_committer_email: String::from("perf@example.invalid"),
    };
    return built;
}

/// What:
///  Run Git once and return its elapsed milliseconds and exit outcome.
/// Why:
///  every sample measures one direct or wrapped command with the same runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function timed(setting, clock): Promise<{ elapsed: number; status?: number; stderr: string }>
/// ```
pub async fn timed(
    setting: &TimedSetting,
    clock: &dyn MonotonicClock,
) -> Result<TimedResult, MeasureGitError> {
    // What: `program` is the wrapper link for a wrapped run and real Git otherwise.
    // Why:
    //  the two arms differ in which executable answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = wrapped ? join(root, 'bin', 'git') : REAL_GIT;
    // ```
    let program: PathBuf = if setting.wrapped {
        setting.root.join("bin").join("git")
    } else {
        PathBuf::from(REAL_GIT)
    };
    // What: `program_text` is the program string handed to the command runner.
    // Why:  the runner takes one program name or path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programText = String(program);
    // ```
    let program_text: String = program.to_string_lossy().into_owned();
    // What: Read the monotonic start reading immediately before the command starts.
    // Why:  preparation and clock reads outside the timer never count as latency.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = process.hrtime.bigint();
    // ```
    let started: u128 = clock.nanoseconds();
    // What: Build the traced or untraced command program and arguments.
    // Why:  a traced sample wraps the program with the reference `strace` argument array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = trace === undefined ? program : 'strace';
    // const args = trace === undefined ? arguments_ : [...straceArguments(trace), program, ...arguments_];
    // ```
    let command_name: String;
    let mut command_arguments: Vec<String>;
    if let Some(trace_path) = setting.trace.as_ref() {
        command_name = String::from("strace");
        // What: `trace_output` is the output path text given to strace.
        // Why:  strace writes its record to the scenario's trace file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const traceOutput = String(trace);
        // ```
        let trace_output: String = trace_path.to_string_lossy().into_owned();
        command_arguments = strace_arguments(trace_output.as_str());
        command_arguments.push(program_text.clone());
        command_arguments.extend(setting.arguments.iter().cloned());
    } else {
        command_name = program_text.clone();
        command_arguments = setting.arguments.clone();
    }
    // What: Build the request with the sample environment and allowed failure.
    // Why:  `timed` reports a nonzero exit to its caller instead of throwing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command, args, capture: true, allowFailure: true, cwd: directory, env: environment({ root, wrapped, runtime }) });
    // ```
    let request: RunRequest = RunRequest {
        program: command_name,
        arguments: command_arguments,
        cwd: Some(setting.directory.clone()),
        clear_environment: true,
        environment: environment(
            setting.root.as_path(),
            setting.wrapped,
            setting.runtime.as_deref(),
        )
        .to_pairs(),
        allow_failure: true,
    };
    // What: Await the command's outcome.
    // Why:  the elapsed reading is taken once the command answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runCommand(...);
    // ```
    let outcome = run_command(&request).await?;
    // What: Read the end reading and subtract the start reading.
    // Why:  the difference in nanoseconds becomes elapsed milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elapsed = Number(process.hrtime.bigint() - started) / 1e6;
    // ```
    let ended: u128 = clock.nanoseconds();
    let difference: i128 = (ended as i128) - (started as i128);
    let elapsed: f64 = (difference as f64) / NANOSECONDS_PER_MILLISECOND;
    // What: Return the elapsed duration and command status and stderr.
    // Why:  the measure loop records the sample or its failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { elapsed, ...(status === undefined ? {} : { status }), stderr };
    // ```
    return Ok(TimedResult {
        elapsed,
        status: outcome.status,
        stderr: outcome.stderr,
    });
}

/// What:
///  Run real Git for fixture setup and fail when it exits nonzero.
/// Why:
///  a fixture that Git could not prepare must stop the run with Git's own stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function setup({ root, directory, arguments_: args }): Promise<void>
/// ```
pub async fn setup(
    root: &Path,
    directory: &Path,
    arguments: &[String],
) -> Result<(), MeasureGitError> {
    // What: Build the direct real-Git request for fixture setup.
    // Why:  setup is never routed through the measured wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runCommand({ command: REAL_GIT, args, capture: true, allowFailure: true, cwd: directory, env: environment({ root, wrapped: false }) });
    // ```
    let request: RunRequest = RunRequest {
        program: String::from(REAL_GIT),
        arguments: arguments.to_vec(),
        cwd: Some(directory.to_path_buf()),
        clear_environment: true,
        environment: environment(root, false, None).to_pairs(),
        allow_failure: true,
    };
    let outcome = run_command(&request).await?;
    if outcome.status != Some(0) {
        // What: Join the arguments into the command description of the failure sentence.
        // Why:  the reference error names the whole Git command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`git ${arguments_.join(' ')} failed in ${directory}: ${result.stderr}`);
        // ```
        let joined: String = arguments.join(" ");
        let message: String = format!(
            "git {joined} failed in {}: {}",
            directory.to_string_lossy(),
            outcome.stderr
        );
        return Err(MeasureGitError::message(message));
    }
    return Ok(());
}

/// What:
///  Create one fixture repository with the recorded tracked files and base commit.
/// Why:
///  forwarded scenarios need a realistic thirty-file index in a disposable repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function repository({ root, name }): Promise<string>
/// ```
pub async fn repository(
    root: &Path,
    name: &str,
) -> Result<PathBuf, MeasureGitError> {
    // What: `directory` is the new repository folder inside the scratch root.
    // Why:  the run never touches a repository outside its scratch tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(root, name);
    // ```
    let directory: PathBuf = root.join(name);
    // What: Create the repository directory itself.
    // Why:  Git init expects the directory to exist before it writes metadata.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(directory);
    // ```
    std::fs::create_dir(directory.as_path())?;
    setup(
        root,
        directory.as_path(),
        &[
            String::from("init"),
            String::from("--quiet"),
            String::from("--initial-branch=main"),
        ],
    )
    .await?;
    // What: Write the thirty tracked files one per index.
    // Why:  focused commands then read a realistic index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(Array.from({ length: 30 }, (_, index) => writeFile(join(directory, `file-${index}.txt`), `content ${index}\n`)));
    // ```
    for index in 0..TRACKED_FILE_COUNT {
        // What: Build the file name and content for one tracked file.
        // Why:  both fixtures need byte-identical tracked files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = `file-${String(index)}.txt`; const content = `content ${String(index)}\n`;
        // ```
        let file_name: String = format!("file-{index}.txt");
        let content: String = format!("content {index}\n");
        std::fs::write(directory.join(file_name), content)?;
    }
    setup(
        root,
        directory.as_path(),
        &[String::from("add"), String::from("--"), String::from(".")],
    )
    .await?;
    setup(
        root,
        directory.as_path(),
        &[
            String::from("commit"),
            String::from("--quiet"),
            String::from("--message=base"),
        ],
    )
    .await?;
    return Ok(directory);
}

/// What:
///  Configure a fixture repository to SSH-sign every commit with the throwaway key.
/// Why:
///  the signed scenarios then measure the same signing route as the person's commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function enableSshSigning({ root, directory, key, allowedSigners }): Promise<void>
/// ```
pub async fn enable_ssh_signing(
    root: &Path,
    directory: &Path,
    key: &Path,
    allowed_signers: &Path,
) -> Result<(), MeasureGitError> {
    // What: `key_text` and `signers_text` are the path values Git stores in local configuration.
    // Why:  Git config expects strings even though the paths are owned file-system values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settings = [['gpg.format', 'ssh'], ['user.signingkey', key], ...];
    // ```
    let key_text: String = key.to_string_lossy().into_owned();
    let signers_text: String = allowed_signers.to_string_lossy().into_owned();
    let settings: [(&str, &str); 4] = [
        ("gpg.format", "ssh"),
        ("user.signingkey", key_text.as_str()),
        ("gpg.ssh.allowedsignersfile", signers_text.as_str()),
        ("commit.gpgsign", "true"),
    ];
    for (name, value) in settings {
        // `name` and `value` borrow one configuration pair; the setup call copies both.
        setup(
            root,
            directory,
            &[
                String::from("config"),
                String::from(name),
                String::from(value),
            ],
        )
        .await?;
    }
    return Ok(());
}
