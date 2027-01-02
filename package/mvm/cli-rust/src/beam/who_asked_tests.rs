//! What:
//!  Runs two Beam sizes commands at once in this one process,
//!  each with its own home and environment and kept price list,
//!  and checks that each command answers from its own home and environment.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's home and environment must reach only that command.

/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` is the caller handed to the dispatcher,
///     `WhoAskedParts` builds one from a test's words,
/// home and environment,
///     and `AskedToEnd` is the command's own ending request.
///     Their siblings are the process-wide value `main` builds.
/// Why:
///     Both commands run in this process with different parts,
/// so they must not share process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::{
    AskedToEnd,
    WhoAsked,
    WhoAskedParts,
};

/// Import the dispatcher's answer type and answer function.
/// What:
///     `answer` reads one command line from who asked and answers it,
///     and `Answer` says whether a command was answered or handed over.
///     Their siblings are the provider folders that answer each backend.
/// Why:
///     The dispatcher is the one place the command line reaches the Beam folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/answering_commands/command_line_answer.rs
/// ```
use crate::answering_commands::command_line_answer::{
    Answer,
    answer as answer_command_line,
};

/// Import the current moment and its ISO text for the kept price list's save time.
/// What:
///     `system_clock_ms` answers this moment in milliseconds,
///     and `format_iso_millis` writes a moment as an ISO 8601 timestamp.
///     Their sibling is the fixed read date each kept price list carries.
/// Why:
///     A kept price list is fresh only when its saved time is not in the future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and new Date(now).toISOString().
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;
use crate::files_and_records_of_this_computer::spot_machine_log::format_iso_millis;

/// Import the JSON value type that builds one kept price-list file.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses unknown shapes.
/// Why:
///     Each kept price list is one JSON object holding the three tiers' rates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(object).
/// ```
use serde_json::Value;

/// Import the map that holds one command's environment.
use std::collections::HashMap;

/// Import the owned operating-system string type of environment names and values.
use std::ffi::OsString;

/// Import the filesystem call that writes one kept price list.
use std::fs;

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the barrier that releases both command threads together.
/// What:
///     `Barrier` holds threads until the stated count reaches it.
///     Its sibling `Mutex` guards data,
/// not a shared start moment.
/// Why:
///     Both commands must run while the other is in flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.all([runA(), runB()])
/// ```
use std::sync::{
    Arc,
    Barrier,
};

/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// Calendar day the first command's kept price list was read on.
const FIRST_READ_ON: &str = "2026-12-19";

/// Calendar day the second command's kept price list was read on.
const SECOND_READ_ON: &str = "2026-12-20";

/// USD per vCPU-hour the first command's kept price list names.
const FIRST_CPU_PER_HOUR: f64 = 0.0063;

/// USD per vCPU-hour the second command's kept price list names.
const SECOND_CPU_PER_HOUR: f64 = 0.05;

/// Made-up memory rate in USD per GiB-hour,
/// copied from the fixture rates of `package/mvm/cli/src/backend/price-lists/fixture.price-lists.ts`
/// (`FIXTURE_BEAM_RATES`) for the shared and performance tiers.
const PERFORMANCE_MEMORY_GIB_HOUR: f64 = 0.01;

/// One answered command's streams and status.
/// What:
///     `Answered` holds what the dispatcher printed on both streams and the exit status.
///     Its sibling is the hand-over answer,
/// which this control refuses.
/// Why:
///     Each concurrent command must answer itself instead of handing over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answered = { stdout: string; stderr: string; status: number };
/// ```
type Answered = (String, String, i32);

/// Write one kept Beam price list into a folder the caller owns.
/// What:
///     `write_price_list` writes `beam.json` with the named read day and vCPU rate.
///     Its sibling is the second command's kept price list.
/// Why:
///     Each command's answer names the read day and prices of its own kept file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePriceList(dir: string, readOn: string, cpuPerHour: number) { writeFileSync(join(dir, 'beam.json'), JSON.stringify({ version: 1, source: 'test', readOn, savedAt: new Date().toISOString(), entries: { spot: { cpuPerHour, memoryGiBHour: 0.00135 }, shared: { cpuPerHour, memoryGiBHour: 0.0055 }, performance: { cpuPerHour, memoryGiBHour: 0.01 } } })); }
/// ```
fn write_price_list(
    directory: &Path,
    read_on: &str,
    cpu_per_hour: f64,
) {
    // What: the entries object keyed by Beam's three published tiers.
    // Why:  a price list missing any tier reads as no price list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = { spot: ..., shared: ..., performance: ... };
    // ```
    let mut entries = serde_json::Map::new();
    for (tier, memory_gib_hour) in [
        ("spot", 0.00135),
        ("shared", 0.0055),
        ("performance", PERFORMANCE_MEMORY_GIB_HOUR),
    ] {
        // What: one tier's two rate fields.
        // Why:  the parser requires finite numbers in both fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries[tier] = { cpuPerHour, memoryGiBHour };
        // ```
        let mut rates = serde_json::Map::new();
        rates.insert("cpuPerHour".to_owned(), Value::from(cpu_per_hour));
        rates.insert("memoryGiBHour".to_owned(), Value::from(memory_gib_hour));
        entries.insert(tier.to_owned(), Value::Object(rates));
    }
    // What: the whole dated price-list file.
    // Why:  the reader checks its version, read day and save time before pricing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = { version: 1, source: 'test', readOn, savedAt: new Date().toISOString(), entries };
    // ```
    let mut file_map = serde_json::Map::new();
    file_map.insert("version".to_owned(), Value::from(1));
    file_map.insert("source".to_owned(), Value::String(String::from("test")));
    file_map.insert("readOn".to_owned(), Value::String(read_on.to_owned()));
    file_map.insert(
        "savedAt".to_owned(),
        Value::String(format_iso_millis(system_clock_ms())),
    );
    file_map.insert("entries".to_owned(), Value::Object(entries));
    fs::write(
        directory.join("beam.json").as_path(),
        Value::Object(file_map).to_string(),
    )
    .expect("the kept price list must be writable");
}

/// Make who asked for one Beam sizes command with its own home and optional price-list folder.
/// What:
///     `who_for_sizes` builds the words,
/// environment,
/// home and streams for one command.
///     Its sibling is the second command built from the other home and folder.
/// Why:
///     Two commands in one process differ only in the home and environment that name their kept price list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForSizes({ home, priceListsDir }): WhoAsked { ... }
/// ```
fn who_for_sizes(
    home: &Path,
    price_lists_dir: Option<&Path>,
) -> WhoAsked {
    // What: the environment of this one command.
    // Why:  only a command given a price-list folder override carries that variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map(priceListsDir === undefined ? [] : [['MVM_PRICE_LISTS_DIR', priceListsDir]]);
    // ```
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    if let Some(folder) = price_lists_dir {
        environment.insert(
            OsString::from("MVM_PRICE_LISTS_DIR"),
            folder.as_os_str().to_owned(),
        );
    }
    // What: the command's caller with the sizes words,
    // its own home and its own environment.
    // Why:  the dispatcher reads every part from this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WhoAsked.fromParts({ words: ['--backend', 'beam', 'sizes', '--rental', 'spot', '--vcpus', '1'], environment, home, ... });
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words: vec![
            OsString::from("--backend"),
            OsString::from("beam"),
            OsString::from("sizes"),
            OsString::from("--rental"),
            OsString::from("spot"),
            OsString::from("--vcpus"),
            OsString::from("1"),
        ],
        environment,
        working_folder: Option::None,
        home: Some(home.to_path_buf()),
        output: Box::new(std::io::sink()),
        error: Box::new(std::io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// Run one command line in this process and answer its streams and status.
/// What:
///     `answered` calls the dispatcher and answers its answered streams and status,
///     or an error word when the call handed over.
///     Its sibling is the dispatcher answer `Answer`.
/// Why:
///     The control wants one answered command,
/// never a hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answered(who: WhoAsked): Answered | Error { ... }
/// ```
fn answered(who: &WhoAsked) -> Result<Answered, String> {
    // What: the dispatcher's answer to this command line.
    // Why:  only the answered variant proves the Beam folder used this caller's home and environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = answerCommandLine(who);
    // ```
    let found: Answer = answer_command_line(who);
    return match found {
        // Both streams and the status are the answer this command produced.
        Answer::Answered {
            stdout,
            stderr,
            status,
        } => Ok((stdout, stderr, status)),
        // Any other answer means the call did not reach this caller's own kept price list.
        _ => Err(String::from("the command was not answered")),
    };
}

/// Two commands at once in one process each answer from their own home and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two beam commands at once keep their homes and environments apart', () => { ... });
/// ```
#[test]
fn two_commands_at_once_each_answer_from_their_own_home_and_environment() {
    // What: a disposable folder holding both callers' homes and the second caller's price-list folder.
    // Why:  each caller's kept price list stands in a folder this test owns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtemp('mvm-beam-who-');
    // ```
    let root: TempDir = Builder::new()
        .prefix("mvm-beam-who-")
        .tempdir()
        .expect("the case folder must be creatable");
    // What: the first caller's home.
    // Why:  its kept price list stands under its own cache folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstHome = join(root, 'first');
    // ```
    let first_home: PathBuf = root.path().join("first");
    // What: the second caller's home.
    // Why:  the environment override points away from this home to prove the variable is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondHome = join(root, 'second');
    // ```
    let second_home: PathBuf = root.path().join("second");
    // What: the folder the second caller's environment names for its kept price list.
    // Why:  its answer must come from this folder rather than its home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondPrices = join(root, 'second-prices');
    // ```
    let second_prices: PathBuf = root.path().join("second-prices");
    // What: the first caller's cache price-list folder.
    // Why:  without an override the kept file stands under the home's cache.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstPrices = join(firstHome, '.cache', 'mvm', 'price-lists');
    // ```
    let first_prices: PathBuf = first_home.join(".cache").join("mvm").join("price-lists");
    for folder in [first_prices.as_path(), second_prices.as_path()] {
        fs::create_dir_all(folder).expect("the price-list folder must be creatable");
    }
    fs::create_dir_all(second_home.as_path()).expect("the second home must be creatable");
    write_price_list(first_prices.as_path(), FIRST_READ_ON, FIRST_CPU_PER_HOUR);
    write_price_list(
        second_prices.as_path(),
        SECOND_READ_ON,
        SECOND_CPU_PER_HOUR,
    );
    // What: the first command's caller.
    // Why:  its answer reads the kept file under its own home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstWho = whoForSizes({ home: firstHome });
    // ```
    let first_who: WhoAsked = who_for_sizes(first_home.as_path(), Option::None);
    // What: the second command's caller.
    // Why:  its answer reads the kept file its own environment names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondWho = whoForSizes({ home: secondHome, priceListsDir: secondPrices });
    // ```
    let second_who: WhoAsked =
        who_for_sizes(second_home.as_path(), Some(second_prices.as_path()));
    // What: the gate that releases both command threads together.
    // Why:  both commands must be in flight while the other answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = new Barrier(2);
    // ```
    let start: Arc<Barrier> = Arc::new(Barrier::new(2));
    // What: the first command thread's gate handle.
    // Why:  each thread waits on the same barrier.
    let first_start: Arc<Barrier> = Arc::clone(&start);
    // What: the second command thread's gate handle.
    // Why:  each thread waits on the same barrier.
    let second_start: Arc<Barrier> = Arc::clone(&start);
    // What: the first command's thread.
    // Why:  both commands must run at the same time in this one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstResult = Promise.resolve().then(() => { start.wait(); return answered(firstWho); });
    // ```
    let first_thread = std::thread::spawn(move || {
        first_start.wait();
        return answered(&first_who);
    });
    // What: the second command's thread.
    // Why:  both commands must run at the same time in this one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondResult = Promise.resolve().then(() => { start.wait(); return answered(secondWho); });
    // ```
    let second_thread = std::thread::spawn(move || {
        second_start.wait();
        return answered(&second_who);
    });
    // What: what the first command answered, or why its thread ended without an answer.
    // Why:  both results are compared with their own kept price list.
    let first_result: Result<Answered, String> = match first_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the first command thread panicked")),
    };
    // What: what the second command answered, or why its thread ended without an answer.
    // Why:  both results are compared with their own kept price list.
    let second_result: Result<Answered, String> = match second_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the second command thread panicked")),
    };
    // What: the first command's answer.
    // Why:  the first thread must have answered rather than handed over.
    let first_answer: Answered = match first_result {
        // The first command answered with its own streams and status.
        Ok(answer) => answer,
        // The first command did not answer itself.
        Err(message) => panic!("the first command failed: {message}"),
    };
    // What: the second command's answer.
    // Why:  the second thread must have answered rather than handed over.
    let second_answer: Answered = match second_result {
        // The second command answered with its own streams and status.
        Ok(answer) => answer,
        // The second command did not answer itself.
        Err(message) => panic!("the second command failed: {message}"),
    };
    assert_eq!(first_answer.2, 0);
    assert_eq!(second_answer.2, 0);
    assert_eq!(first_answer.1, "");
    assert_eq!(second_answer.1, "");
    assert!(first_answer.0.contains(FIRST_READ_ON));
    assert!(second_answer.0.contains(SECOND_READ_ON));
    assert!(!first_answer.0.contains(SECOND_READ_ON));
    assert!(!second_answer.0.contains(FIRST_READ_ON));
}
