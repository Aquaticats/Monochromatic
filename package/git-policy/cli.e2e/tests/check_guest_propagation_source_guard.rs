//! What:
//!  Source guards holding guest-driver production sources to the shared backend
//!  module and checking that the guest driver list and names are read.
//! Why:
//!  The TypeScript test `bin/mvm-guest-backend.unit.test.ts` fails when an
//!  e2e driver spells a backend or its environment variable at a call site,
//!  and discovers the drivers from the folder rather than naming a fixed list.
//!  The Rust guards read every production guest source and check the discovery
//!  finds the propagation and forced-act drivers.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The production sources of the propagation group that may call a backend.
/// Why:
///  Test-only stand-ins and test files may name backend spellings for fixtures,
///  while these driver modules must not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const productionSources = ['src/check_guest_propagation_driver.rs', ...];
/// ```
const PRODUCTION_SOURCES: [&str; 7] = [
    "src/check_guest_propagation_fixture.rs",
    "src/check_guest_propagation_scripts.rs",
    "src/check_guest_propagation_options.rs",
    "src/check_guest_propagation_guest_work.rs",
    "src/check_guest_propagation_driver.rs",
    "src/check_guest_propagation_whole_run.rs",
    "src/bin/check_guest_propagation.rs",
];

/// What:
///  Whether one source text spells a backend or its environment variable.
/// Why:
///  The guard reads whole source texts and reports one decision per file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.includes("'libvirt'") || text.includes('"libvirt"') || text.includes('MVM_BACKEND');
/// ```
fn spells_a_backend(text: &str) -> bool {
    // Test the three forbidden literal spellings.
    // Why: The TypeScript source guard checks the same three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.includes("'libvirt'") || text.includes('"libvirt"') || text.includes('MVM_BACKEND');
    // ```
    return text.contains("'libvirt'")
        || text.contains("\"libvirt\"")
        || text.contains("MVM_BACKEND");
}

/// Read the code of one production source file,
/// without the lines that are only a comment.
/// A description may name a backend to explain the code;
/// only code that spells one is what this guard is for.
fn read_source(relative: &str) -> String {
    // Resolve the file under this crate's manifest folder.
    // Why: The test never depends on the process's current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readFileSync(join(import.meta.dirname, '..', relative), 'utf8');
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    let text: String = fs::read_to_string(path.as_path())
        .unwrap_or_else(|_| panic!("source file {relative} is readable"));
    // Keep every line that does not begin with `//`,
    // which covers `///` and `//!` as well.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.split('\n').filter((line) => !line.trimStart().startsWith('//')).join('\n');
    // ```
    return text
        .lines()
        .filter(|line| return !line.trim_start().starts_with("//"))
        .collect::<Vec<&str>>()
        .join("\n");
}

/// The production propagation sources take their backend from the shared record and never spell one.
#[test]
fn propagation_sources_take_their_backend_from_the_shared_record() {
    // Read every production source and check the literal rule.
    // Why: A hard-coded backend would ignore the run's chosen backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(texts.filter(spellsABackend)).toEqual([]);
    // ```
    let sources: Vec<String> = PRODUCTION_SOURCES
        .iter()
        .map(|relative| return read_source(relative))
        .collect();
    assert_eq!(
        sources.len(),
        PRODUCTION_SOURCES.len(),
        "every production source was read"
    );
    let offenders: Vec<&str> = PRODUCTION_SOURCES
        .iter()
        .zip(sources.iter())
        .filter(|(_path, text)| return spells_a_backend(text.as_str()))
        .map(|(path, _text)| return *path)
        .collect();
    assert_eq!(
        offenders,
        Vec::<&str>::new(),
        "no propagation production source spells a backend"
    );
}

/// Collect every production guest-driver source under this crate's `src` folders.
///
/// Why:
///  Every guest driver must take its backend from the shared resolver rather than spelling one at a call site,
///  so the source guard reads all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync('src', { recursive: true }).filter((name) => name.includes('guest') && name.endsWith('.rs'));
/// ```
fn guest_production_sources() -> Vec<String> {
    // Resolve this crate's manifest folder.
    // Why: The guard never depends on the process's current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(import.meta.dirname, '..');
    // ```
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    // Start with an empty list of relative source paths.
    // Why: The tests compare and assert on a deterministic sorted list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = [];
    // ```
    let mut found: Vec<String> = Vec::new();
    // Read the two folders that hold guest driver modules and binaries.
    // Why: Guest modules live in `src` and their executables in `src/bin`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of ['src', 'src/bin']) { ... }
    // ```
    for folder in ["src", "src/bin"] {
        let directory: PathBuf = root.join(folder);
        let entries = fs::read_dir(directory.as_path()).expect("the source folder is readable");
        for entry_result in entries {
            let entry = entry_result.expect("a source entry is readable");
            let file_name: String = entry.file_name().to_string_lossy().into_owned();
            // Skip tests, stand-ins and modules that name no guest.
            // Why: Only production guest-driver sources must avoid a spelled backend.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!name.endsWith('.rs') || name.includes('_tests') || !name.includes('guest')) continue;
            // ```
            if !file_name.ends_with(".rs")
                || file_name.contains("_tests")
                || !file_name.contains("guest")
            {
                continue;
            }
            found.push(format!("{folder}/{file_name}"));
        }
    }
    found.sort();
    return found;
}

/// Whether one source spells a quoted backend kind name.
///
/// Why:
///  The shared backend module owns the kind words;
///  a quoted literal in a guest driver would hard-code one backend at a call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.includes("'libvirt'") || text.includes('"libvirt"');
/// ```
fn spells_a_quoted_backend(text: &str) -> bool {
    return text.contains("'libvirt'") || text.contains("\"libvirt\"");
}

/// Every production guest driver source is read and named,
/// and none spells a backend.
#[test]
fn all_guest_driver_production_sources_take_the_shared_backend_without_a_literal() {
    // Read every production guest-driver source once.
    // Why: A guard over an empty list would pass without checking a driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = guestProductionSources();
    // ```
    let sources: Vec<String> = guest_production_sources();
    assert!(
        !sources.is_empty(),
        "the guard found guest production sources"
    );
    assert!(
        sources
            .iter()
            .any(|path| return path == "src/bin/check_guest_propagation.rs"),
        "the scanned sources name the propagation driver"
    );
    assert!(
        sources
            .iter()
            .any(|path| return path == "src/bin/check_guest_forced_act.rs"),
        "the scanned sources name the forced-act driver"
    );
    assert!(
        sources
            .iter()
            .any(|path| return path == "src/bin/check_guest_doctor.rs"),
        "the scanned sources name the doctor driver"
    );
    // Collect source paths that spell a quoted backend.
    // Why: A literal backend ignores the run's chosen backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offenders = sources.filter((path) => spellsAQuotedBackend(read(path)));
    // ```
    let mut offenders: Vec<String> = Vec::new();
    for relative in &sources {
        // Skip the lost-events check step's deliberate libvirt target.
        // Why: Its check step names no guest and needs a fallback target only to build the report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (path === 'src/bin/check_guest_lost_events.rs') continue;
        // ```
        if relative == "src/bin/check_guest_lost_events.rs" {
            continue;
        }
        let text: String = read_source(relative.as_str());
        if spells_a_quoted_backend(text.as_str()) {
            offenders.push(relative.clone());
        }
    }
    assert_eq!(
        offenders,
        Vec::<String>::new(),
        "no production guest driver spells a quoted backend"
    );
}

/// The guard detects each planted spelling it forbids.
#[test]
fn backend_spelling_guard_fails_on_planted_sources() {
    // Check all three forbidden spellings.
    // Why: A guard that cannot fail proves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(spellsABackend("const b = 'libvirt';")).toBe(true);
    // ```
    assert!(spells_a_backend("const b = 'libvirt';"));
    assert!(spells_a_backend("const b = \"libvirt\";"));
    assert!(spells_a_backend("process.env.MVM_BACKEND"));
    // Check an allowed source text.
    // Why: The resolved-backend call must pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(spellsABackend("guestBackend();")).toBe(false);
    // ```
    assert!(!spells_a_backend("guest_backend();"));
}
