//! What:
//!  The label one process is named by,
//!  read from its own argument array.
//! Why:
//!  A nextest test process is started as the test binary with `--exact <test name>`,
//!  so naming it by its first argument would only say `--exact`;
//!  the test name is what a reader needs.
//!  Other processes are named by their program's basename and its first argument.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! processLabelOf({ argv }); // 'node -e' or 'mod::tests::name'
//! ```

/// What:
///  `basename` takes the last component of a path as Node's `path.posix.basename` does.
/// Why:
///  A program path's label is its last component with Node's trailing-slash and dot rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.basename(program);
/// ```
use monochromatic_fs_path::basename;

/// The exact-filter flag nextest starts one test with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exactFilterFlag = '--exact';
/// ```
const EXACT_FILTER_FLAG: &str = "--exact";

/// The label of one process from its own argument array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processLabelOf({ argv }: { argv: readonly string[] }): string | typeof NO_PROCESS_LABEL
/// ```
pub fn process_label_of(argv: &[String]) -> Option<String> {
    let mut found_exact: Option<usize> = None;
    for (index, argument) in argv.iter().enumerate() {
        if argument == EXACT_FILTER_FLAG {
            found_exact = Some(index);
            break;
        }
    }
    if let Some(exact_index) = found_exact {
        let next_argument: Option<&String> = argv.get(exact_index + 1);
        return next_argument.map(|found| return found.clone());
    }
    let program: &String = argv.first()?;
    let program_name: String = basename(program.as_str()).to_owned();
    let first: &String = match argv.get(1) {
        Some(found) => found,
        None => return Some(program_name),
    };
    return Some(format!("{program_name} {first}"));
}
