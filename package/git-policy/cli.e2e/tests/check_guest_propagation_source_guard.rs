//! What:
//!  A source guard holding the propagation driver's production sources to the
//!  shared backend module.
//! Why:
//!  The TypeScript test `bin/mvm-guest-backend.unit.test.ts` fails when an
//!  e2e driver spells a backend or its environment variable at a call site.
//!  The Rust driver must take its backend from the resolved record only.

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

/// Read one production source file.
fn read_source(relative: &str) -> String {
    // Resolve the file under this crate's manifest folder.
    // Why: The test never depends on the process's current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readFileSync(join(import.meta.dirname, '..', relative), 'utf8');
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    return fs::read_to_string(path.as_path())
        .unwrap_or_else(|_| panic!("source file {relative} is readable"));
}

/// The production propagation sources take their backend from the shared
/// record and never spell one.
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
