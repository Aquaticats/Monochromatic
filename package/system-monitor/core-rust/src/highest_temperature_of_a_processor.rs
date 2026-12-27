//! What:
//!     The highest temperature a processor may have.
//! Why:
//!     Intel's chip tells it to the kernel.
//!     For AMD processors since Zen the kernel's driver hides it
//!     (`k10temp_is_visible` in `drivers/hwmon/k10temp.c`,
//!     read on 2026-12-26),
//!     and AMD publishes it for each model.
//!     `bin/highest-temperatures-amd-publishes.ts` writes AMD's list into the table this file reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const highestTemperature = (cpuinfo: string): number | undefined => ...;
//! ```

/// What:
///     A row for each processor:
///     its name,
///     a tab and degrees Celsius.
///     `include_str!` puts the text of a file into the program when it is built.
/// Why:
///     The program needs no file beside it and no network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import AMD from './highest_temperatures_amd_publishes.tsv' with { type: 'text' };
/// ```
const AMD: &str = include_str!("highest_temperatures_amd_publishes.tsv");

/// How `/proc/cpuinfo` starts the row with the name of the processor.
const NAME: &str = "model name";

/// The name of the processor in the text of `/proc/cpuinfo`.
fn name_in(cpuinfo: &str) -> Option<&str> {
    for row in cpuinfo.lines() {
        // `split_once` cuts at the first colon.
        if let Some((title, name)) = row.split_once(':')
            && title.trim() == NAME
        {
            return Some(name.trim());
        }
    }
    return None;
}

/// What:
///     Whether a processor is this model.
///     The kernel writes more behind the model,
///     like `16-Core Processor` or `w/ Radeon 780M Graphics`.
/// Why:
///     A `7950X3D` is no `7950X`,
///     so the model has to end where a word ends.
fn is_model(
    name: &str,
    model: &str,
) -> bool {
    return match name.strip_prefix(model) {
        Some(rest) => rest.is_empty() || rest.starts_with(' '),
        None => false,
    };
}

/// What:
///     The highest temperature of the processor that `/proc/cpuinfo` names,
///     in degrees Celsius,
///     or `None` for one that is not in the table.
///     Of two models that both fit,
///     the longer name is the right one:
///     `Ryzen 7 PRO` and `Ryzen 7`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const highestTemperature = (cpuinfo: string): number | undefined => ...;
/// ```
pub fn highest_temperature(cpuinfo: &str) -> Option<f64> {
    let name: &str = name_in(cpuinfo)?;
    let mut longest: usize = 0;
    let mut degrees: Option<f64> = None;
    for row in AMD.lines() {
        let Some((model, number)) = row.split_once('\t') else {
            continue;
        };
        if model.len() > longest && is_model(name, model) {
            longest = model.len();
            // `ok` turns a number that cannot be read into `None`.
            degrees = number.parse::<f64>().ok();
        }
    }
    return degrees;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "highest_temperature_of_a_processor_tests.rs"]
mod tests;
