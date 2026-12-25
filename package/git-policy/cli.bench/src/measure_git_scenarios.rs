//! What:
//!  The forwarded Git read commands the latency benchmark measures.
//! Why:
//!  Every forwarded scenario is held to the added p95 bound and its argument order is captured by the corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const forwarded = [{ name: 'rev-parse', arguments_: ['rev-parse', 'HEAD'] }, ...];
//! ```

/// What:
///  `serde` derives the JSON reader and writer for the scenario record.
///  Its sibling `std::fmt::Display` would print a text form instead.
/// Why:
///  Fixture replay compares the ordered list through the same JSON field names.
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
///  `ForwardedScenario` names one forwarded command and its complete argument array.
///       Both fields own `String` text (sibling `&str`) because the scenario table is static data the program reads by value.
/// Why:
///  The program filters scenarios by name and passes the arguments to a sample unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForwardedScenario = { readonly name: string; readonly arguments_: readonly string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ForwardedScenario {
    /// Scenario name shown on report lines and selected by `--only`.
    pub name: String,
    /// Git arguments the wrapper receives as one array.
    pub arguments: Vec<String>,
}

/// What:
///  Build one forwarded scenario from static strings.
/// Why:
///  A const table cannot allocate `String` values,
///  so the public list is built once by a function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entry(name: string, arguments_: readonly string[]): ForwardedScenario { return { name, arguments_ }; }
/// ```
fn scenario(
    name: &str,
    arguments: &[&str],
) -> ForwardedScenario {
    // What: Convert the borrowed argument names into owned `String` values.
    // Why:  `ForwardedScenario` owns its arguments so callers can build command arrays from them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: String(name), arguments_: arguments_.map(String) };
    // ```
    return ForwardedScenario {
        name: String::from(name),
        // What: `.map` turns each borrowed `&str` into an owned `String`.
        // Why:  the record owns its text past the static table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // arguments_.map((value) => String(value))
        // ```
        arguments: arguments
            .iter()
            .map(|value| {
                return String::from(*value);
            })
            .collect::<Vec<String>>(),
    };
}

/// What:
///  Return the forwarded scenarios in the reference order.
/// Why:
///  The program and fixture replay read one ordered list instead of rebuilding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return forwarded;
/// ```
pub fn forwarded_scenarios() -> Vec<ForwardedScenario> {
    // What: Build the four entries in the recorded order.
    // Why:  report order follows this list when `--only` is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [scenario('rev-parse', ['rev-parse', 'HEAD']), ...];
    // ```
    return vec![
        scenario("rev-parse", &["rev-parse", "HEAD"]),
        scenario("status", &["status", "--porcelain"]),
        scenario("log", &["log", "-1", "--format=%H"]),
        scenario("diff-stat", &["diff", "--stat"]),
    ];
}
