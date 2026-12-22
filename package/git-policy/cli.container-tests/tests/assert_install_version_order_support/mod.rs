//! What:
//!  Shared reading of the committed install version order fixture and its two
//!  captured case groups.
//! Why:
//!  The floor rule and machine-global lock checks read one deterministic capture
//!  from the live TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const fixture = JSON.parse(readFileSync('fixtures/assert-install-version-order/captured-cases.json', 'utf8'));
//! ```

/// Import the JSON value tree for the captured fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse
/// ```
use serde_json::Value;
/// Import `Path` and `PathBuf` for the crate-relative fixture path.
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
///  `captured_cases_fixture` loads the install version order capture from the
///  committed fixture folder.
/// Why:
///  Every assertion in this suite reads the same deterministic oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile(join(fixtureFolder, 'captured-cases.json'), 'utf8'));
/// ```
pub fn captured_cases_fixture() -> Value {
    // `path` joins the crate manifest directory,
    // the new fixture folder and its file name.
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("assert-install-version-order")
        .join("captured-cases.json");
    // `text` owns the fixture file's UTF-8 bytes.
    let text: String =
        std::fs::read_to_string(path.as_path()).expect("the install version order fixture is readable");
    // `Value` is the parsed JSON document.
    return serde_json::from_str(text.as_str()).expect("the install version order fixture is JSON");
}

/// Import the captured release floor case check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkTheFloorRule } from './floor_rule_cases.ts';
/// ```
pub mod floor_rule_cases;
/// Import the disposable install checkout and stand-in tool path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInstallFixture } from './stand-in-install-programs-for-tests.ts';
/// ```
pub mod install_command_fixture;
/// Import the captured machine-global lock install case check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkMachineGlobalLockRows } from './machine_global_lock_install_cases.ts';
/// ```
pub mod machine_global_lock_install_cases;
