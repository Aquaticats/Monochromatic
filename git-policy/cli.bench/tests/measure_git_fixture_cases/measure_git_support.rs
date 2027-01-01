//! What:
//!  Shared reading of the committed service-measurement fixture JSON documents,
//!  fixed clocks and disposable fixture helpers.
//! Why:
//!  every replay test reads the same corpus shape and normalization placeholders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = JSON.parse(readFileSync(path, 'utf8')); const clock = { nanoseconds: () => readings.shift() };
//! ```

/// What:
///  `RunRequest` and `run_command` let fixture checks read Git without a shell.
/// Why:
///  repository lists,
///  subjects and configuration values come from the real Git program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use git_policy_cli_bench::measure_git_command::{
    CommandOutcome,
    RunRequest,
    run_command,
};
/// What:
///  `MonotonicClock` is implemented by the fixed clock and supplied to production calls.
/// Why:
///  replay tests inject fixed elapsed readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.hrtime.bigint = () => sequence.shift();
/// ```
use git_policy_cli_bench::measure_git_git::MonotonicClock;
/// What:
///  `REAL_GIT` and `environment` build the same direct Git environment as fixtures.
/// Why:
///  checks observe Git exactly as setup commands do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REAL_GIT, environment } from './native-perf-git.ts';
/// ```
use git_policy_cli_bench::measure_git_git::{
    REAL_GIT,
    environment,
};
/// What:
///  `JsonValue` preserves fixture member order for ordered evidence comparisons.
/// Why:
///  evidence records keep JavaScript object insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(line)
/// ```
pub use git_policy_cli_bench::measure_git_json::JsonValue;
/// What:
///  `DeserializeOwned` lets a fixture value deserialize into the expected typed record.
/// Why:
///  typed equality compares captured reports and inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // typed JSON.parse
/// ```
use serde::de::DeserializeOwned;
/// What:
///  `VecDeque`,
///  `Mutex` and `File` hold clock readings and the short directory descriptor.
/// Why:
///  a fixed clock pops its readings and the `/proc` path keeps the directory reachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::collections::VecDeque;
/// What:
///  `File` and `AsRawFd` describe the directory whose `/proc/<pid>/fd/<n>` path is short.
/// Why:
///  a Unix socket path holds at most 107 bytes while the fixture tree path is longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(directory, 'r');
/// ```
use std::fs::File;
use std::os::unix::io::AsRawFd;
/// What:
///  `Path` and `PathBuf` name fixtures,
///  helper symlinks and binaries.
/// Why:
///  each test owns its disposable tree under the build directory.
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
///  `Mutex` serializes fixed clock reading access.
/// Why:
///  the clock trait takes a shared reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // one sequential sequence
/// ```
use std::sync::Mutex;

/// What:
///  `SequenceClock` returns fixed monotonic readings in order.
/// Why:
///  every timed call reads a start and an end value from the captured duration pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = { nanoseconds: () => readings.shift() };
/// ```
pub struct SequenceClock {
    /// Remaining readings in call order.
    readings: Mutex<VecDeque<u128>>,
}

/// What:
///  `impl SequenceClock` builds clocks from durations and implements the monotonic clock trait.
/// Why:
///  captured durations specify elapsed milliseconds while production reads start and end readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.hrtime.bigint = () => BigInt(pair) * 10_000_000_000n + ...
/// ```
impl SequenceClock {
    /// What:
    ///  Build readings whose pair differences equal the given milliseconds.
    /// Why:
    ///  the capture generator offset each pair by ten seconds and added the duration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readings.push(BigInt(index) * 10_000_000_000n, BigInt(index) * 10_000_000_000n + BigInt(Math.round(ms * 1e6)));
    /// ```
    pub fn from_durations(durations: &[f64]) -> SequenceClock {
        // What: `readings` collects start and end nanoseconds for each duration.
        // Why:  one timed call consumes two readings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const readings: bigint[] = [];
        // ```
        let mut readings: VecDeque<u128> = VecDeque::new();
        for (index, duration) in durations.iter().enumerate() {
            // What: Start each pair at index times ten seconds.
            // Why:  pairs stay well separated and monotonic.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = BigInt(index) * 10_000_000_000n;
            // ```
            let start: u128 = (index as u128) * 10_000_000_000;
            // What: Add the rounded duration in nanoseconds to the start.
            // Why:  the timed subtraction yields the recorded millisecond value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = start + BigInt(Math.round(duration * 1_000_000));
            // ```
            let end: u128 = start + ((duration * 1_000_000.0).round() as u128);
            readings.push_back(start);
            readings.push_back(end);
        }
        return SequenceClock {
            readings: Mutex::new(readings),
        };
    }
}

/// What:
///  `impl MonotonicClock for SequenceClock` pops the next fixed reading.
/// Why:
///  a timed call reads its start and end readings in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.hrtime.bigint();
/// ```
impl MonotonicClock for SequenceClock {
    /// What:
    ///  Return the next reading or fail when the fixture supplied too few.
    /// Why:
    ///  a missing reading means a test executed more timed calls than captured.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return readings.shift();
    /// ```
    fn nanoseconds(&self) -> u128 {
        // What: Lock the reading queue and pop its front value.
        // Why:  one reading belongs to one clock query.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return readings.shift();
        // ```
        let mut queue = self.readings.lock().expect("fixed clock lock");
        return queue.pop_front().expect("fixed clock has a reading");
    }
}

/// What:
///  `ShortDirectoryPath` keeps a directory handle open and exposes a short absolute path.
/// Why:
///  Unix sockets and helpers can use `/proc/<pid>/fd/<descriptor>` while bytes stay under the fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(directory, 'r'); const path = `/proc/${process.pid}/fd/${handle.fd}`;
/// ```
pub struct ShortDirectoryPath {
    /// Short path that resolves through the open directory descriptor.
    pub path: String,
    /// Open directory descriptor that keeps the path valid.
    _handle: File,
}

/// What:
///  Open a directory and build its short `/proc` path.
/// Why:
///  service runtime directories and program homes need an absolute path under 40 bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(directory, 'r'); return `/proc/${process.pid}/fd/${handle.fd}`;
/// ```
pub fn short_directory_path(directory: &Path) -> ShortDirectoryPath {
    // What: Open the directory read-only.
    // Why:  `/proc/<pid>/fd/<n>` resolves through this open descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = await open(directory, 'r');
    // ```
    let handle: File = File::open(directory).expect("fixture directory opens");
    // What: Build the short path from this process number and the descriptor number.
    // Why:  child processes of this test can resolve the same parent descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = `/proc/${process.pid}/fd/${handle.fd}`;
    // ```
    let path: String = format!("/proc/{}/fd/{}", std::process::id(), handle.as_raw_fd());
    return ShortDirectoryPath {
        path,
        _handle: handle,
    };
}

/// What:
///  Return the build directory temporary root for test fixtures.
/// Why:
///  fixtures stay in the build directory rather than `/tmp` or the repository source tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // target/tmp
/// ```
pub fn target_tmp() -> PathBuf {
    // What: Read the compile-time test temporary directory path.
    // Why:  Cargo provides one directory under this package's target tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.env.CARGO_TARGET_TMPDIR
    // ```
    let root: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(root.as_path()).expect("target tmp directory exists");
    return root;
}

/// What:
///  Make one disposable fixture directory under the build directory.
/// Why:
///  each test cleans its own fixture tree when dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(scratchParent, prefix));
/// ```
pub fn fixture_directory(prefix: &str) -> tempfile::TempDir {
    // What: Create a uniquely prefixed temporary directory inside the build temp root.
    // Why:  `tempdir_in` avoids the banned system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdtemp(join(scratchParent, prefix));
    // ```
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(target_tmp())
        .expect("fixture directory is created");
}

/// What:
///  Return the compiled path of the native stand-in helper.
/// Why:
///  tests start the same built helper as a service,
///  wrapper,
///  strace or writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path of a fixture program
/// ```
pub fn helper_binary() -> PathBuf {
    // What: Read the Cargo-provided path of the helper integration binary.
    // Why:  the test never compiles or writes a Node or shell stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // '/path/to/program'
    // ```
    return PathBuf::from(env!("CARGO_BIN_EXE_measure_git_stand_in"));
}

/// What:
///  Link the native helper under a chosen stand-in name.
/// Why:
///  the helper selects behavior from its invoked file name and arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await symlink(program, join(folder, name));
/// ```
pub fn link_helper(
    folder: &Path,
    name: &str,
) -> PathBuf {
    // What: Create the folder when it does not exist yet.
    // Why:  symlink targets a path inside an existing directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(folder, { recursive: true });
    // ```
    std::fs::create_dir_all(folder).expect("helper link folder exists");
    // What: Build the link path under the chosen name.
    // Why:  the helper sees that file name as its executed name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = join(folder, name);
    // ```
    let link: PathBuf = folder.join(name);
    // What: Create the symbolic link to the helper binary.
    // Why:  no copy is needed and the helper selects the behavior by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await symlink(program, link);
    // ```
    std::os::unix::fs::symlink(helper_binary(), link.as_path()).expect("helper symlink is created");
    return link;
}

/// What:
///  Parse one committed fixture document with member order kept.
/// Why:
///  fixture replays navigate the same `cases` array and expected records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
pub fn load_fixture(text: &str) -> JsonValue {
    // What: Parse the JSON document through the ordered value visitor.
    // Why:  nested evidence records keep the captured order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str::<JsonValue>(text).expect("the committed fixture is valid JSON");
}

/// What:
///  Return one member of a fixture object.
/// Why:
///  cases and expected records are addressed by their recorded key names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key]
/// ```
pub fn field<'a>(
    value: &'a JsonValue,
    key: &str,
) -> &'a JsonValue {
    // What: Match only the ordered object variant.
    // Why:  every field lookup expects an object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object = value;
    // ```
    let JsonValue::Object(entries) = value else {
        panic!("fixture value is an object looking for {key}");
    };
    for (entry_key, entry_value) in entries {
        if entry_key.as_str() == key {
            return entry_value;
        }
    }
    panic!("fixture object holds key {key}");
}

/// What:
///  Return one optional member of a fixture object.
/// Why:
///  absent optional inputs such as runtime stay absent rather than becoming null.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key]
/// ```
pub fn maybe_field<'a>(
    value: &'a JsonValue,
    key: &str,
) -> Option<&'a JsonValue> {
    // What: Match only the ordered object variant.
    // Why:  absent members return no value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = Object.entries(value);
    // ```
    let JsonValue::Object(entries) = value else {
        panic!("fixture value is an object looking for {key}");
    };
    for (entry_key, entry_value) in entries {
        if entry_key.as_str() == key {
            return Some(entry_value);
        }
    }
    return None;
}

/// What:
///  Return the items of a fixture array.
/// Why:
///  cases and expected string lists are arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as readonly unknown[]
/// ```
pub fn array_items(value: &JsonValue) -> &[JsonValue] {
    // What: Match only the ordered array variant.
    // Why:  callers iterate captured cases and lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    let JsonValue::Array(items) = value else {
        panic!("fixture value is an array");
    };
    return items.as_slice();
}

/// What:
///  Return a fixture string value.
/// Why:
///  case ids,
///  operations and messages are strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as string
/// ```
pub fn string_value(value: &JsonValue) -> &str {
    // What: Match only the string variant.
    // Why:  the fixture corpus stores text fields as JSON strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    let JsonValue::String(text) = value else {
        panic!("fixture value is a string");
    };
    return text.as_str();
}

/// What:
///  Return one case's operation name.
/// Why:
///  tests select the captured cases belonging to the function they execute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// case.operation
/// ```
pub fn operation(case: &JsonValue) -> &str {
    return string_value(field(case, "operation"));
}

/// What:
///  Return one case's stable identifier.
/// Why:
///  assertion messages name the captured case that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// case.id
/// ```
pub fn case_id(case: &JsonValue) -> &str {
    return string_value(field(case, "id"));
}

/// What:
///  Select every case with one operation name and fail when none match.
/// Why:
///  an empty replay would pass without checking the implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.cases.filter((entry) => entry.operation === wanted)
/// ```
pub fn cases_with_operation<'a>(
    fixture: &'a JsonValue,
    wanted: &str,
) -> Vec<&'a JsonValue> {
    // What: `selected` collects matching cases in file order.
    // Why:  replay order follows the corpus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selected = [];
    // ```
    let mut selected: Vec<&JsonValue> = Vec::new();
    for case in array_items(field(fixture, "cases")) {
        if operation(case) == wanted {
            selected.push(case);
        }
    }
    assert!(!selected.is_empty(), "fixture holds one {wanted} case");
    return selected;
}

/// What:
///  Return one case's expected value member.
/// Why:
///  accepted operations compare their result with the captured value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// case.expected.value
/// ```
pub fn expected_value(case: &JsonValue) -> &JsonValue {
    return field(field(case, "expected"), "value");
}

/// What:
///  Return one case's expected error name and message.
/// Why:
///  rejected operations compare both the error class and exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { name, message } = case.expected.error;
/// ```
pub fn expected_error(case: &JsonValue) -> (&str, &str) {
    // What: Borrow the nested expected error object.
    // Why:  both fields are read from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = case.expected.error;
    // ```
    let error: &JsonValue = field(field(case, "expected"), "error");
    return (
        string_value(field(error, "name")),
        string_value(field(error, "message")),
    );
}

/// What:
///  Deserialize one fixture value into the expected typed record.
/// Why:
///  typed values compare captured reports and inputs directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as T
/// ```
pub fn from_json<T: DeserializeOwned>(value: &JsonValue) -> T {
    // What: Serialize the ordered value back to JSON text.
    // Why:  serde_json deserializes that text into the caller's type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(JSON.stringify(value));
    // ```
    let text: String = serde_json::to_string(value).expect("fixture value serializes");
    // What: Deserialize the text into the requested type.
    // Why:  typed equality checks every field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return serde_json::from_str::<T>(text.as_str()).expect("fixture value matches the type");
}

/// What:
///  Replace every occurrence of each source text with its placeholder.
/// Why:
///  only disposable absolute paths and random names are normalized by the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let result = text; for (const [needle, token] of replacements) result = result.split(needle).join(token);
/// ```
pub fn normalize_text(
    text: &str,
    replacements: &[(&str, &str)],
) -> String {
    // What: `result` accumulates each replacement in order.
    // Why:  earlier placeholders can be protected from later replacements by order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = text;
    // ```
    let mut result: String = String::from(text);
    for (needle, token) in replacements {
        if needle.is_empty() {
            continue;
        }
        // What: Replace every occurrence of this needle with its placeholder.
        // Why:  paths and random names differ between runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result = result.split(needle).join(token);
        // ```
        result = result.replace(*needle, token);
    }
    return result;
}

/// What:
///  Normalize each string in a captured list.
/// Why:
///  trace arguments and events may carry the disposable fixture path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// items.map((item) => normalizeText(item, replacements))
/// ```
pub fn normalize_list(
    items: &[String],
    replacements: &[(&str, &str)],
) -> Vec<String> {
    // What: `normalized` collects each normalized string in order.
    // Why:  list order is part of the captured output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const normalized: string[] = [];
    // ```
    let mut normalized: Vec<String> = Vec::new();
    for item in items {
        // `item` borrows one list entry; normalization allocates its replaced text.
        normalized.push(normalize_text(item.as_str(), replacements));
    }
    return normalized;
}

/// What:
///  Write the status and stderr fixture files used by the stand-in wrapper.
/// Why:
///  the helper reads them beside the sample home to answer or fail the status question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(home, 'status'), `${status}\n`); await writeFile(join(home, 'stderr'), stderr);
/// ```
pub fn write_wrapper_status(
    home: &Path,
    status: &str,
    stderr: &str,
) {
    // What: Ensure the home directory exists.
    // Why:  the helper reads status files from that directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(home, { recursive: true });
    // ```
    std::fs::create_dir_all(home).expect("wrapper home exists");
    std::fs::write(home.join("status"), format!("{status}\n")).expect("status file is written");
    std::fs::write(home.join("stderr"), stderr).expect("stderr file is written");
}

/// Run one direct real-Git read command for a fixture check.
/// Why:
///  repository lists,
/// subjects and configuration values come from real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command: REAL_GIT, args, capture: true, env: environment({ root, wrapped: false }) });
/// ```
pub async fn git_capture(
    root: &Path,
    arguments: &[String],
) -> CommandOutcome {
    // What: Build a direct real-Git request with the fixture environment.
    // Why:  fixture checks read Git's output the same way setup commands do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command: REAL_GIT, args, capture: true, env: environment({ root, wrapped: false }) });
    // ```
    let request = RunRequest {
        program: String::from(REAL_GIT),
        arguments: arguments.to_vec(),
        cwd: None,
        clear_environment: true,
        environment: environment(root, false, None).to_pairs(),
        allow_failure: false,
    };
    return run_command(&request)
        .await
        .expect("fixture Git command runs");
}

/// What:
///  Read a UTF-8 text file for a test assertion.
/// Why:
///  logs,
///  trace files and report artifacts are compared as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile(path, 'utf8')
/// ```
pub fn read_text(path: &Path) -> String {
    return std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
}

/// What:
///  Collect the non-empty lines of a log file.
/// Why:
///  the measure corpus records one event line per wrapped invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim().split('\n').filter(Boolean)
/// ```
pub fn log_lines(path: &Path) -> Vec<String> {
    // What: Read the log text or return no lines when the file does not exist.
    // Why:  a case with no wrapped invocation may leave no log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return readFile(path, 'utf8').trim().split('\n').filter(Boolean); } catch { return []; }
    // ```
    let text: String = std::fs::read_to_string(path).unwrap_or_default();
    // What: Collect each non-empty trimmed line in order.
    // Why:  the captured events omit blank lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.trim().split('\n').filter(Boolean)
    // ```
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            lines.push(String::from(trimmed));
        }
    }
    return lines;
}
