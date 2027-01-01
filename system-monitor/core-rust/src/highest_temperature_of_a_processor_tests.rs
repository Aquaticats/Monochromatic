//! What:
//!     The controls of `highest_temperature_of_a_processor.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('highestTemperature', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './highest_temperature_of_a_processor.ts';
/// ```
use super::*;

/// The number for a processor with this name.
fn of(name: &str) -> Option<f64> {
    return highest_temperature(&format!(
        "processor\t: 0\nvendor_id\t: AuthenticAMD\nmodel name\t: {name}\nstepping\t: 2\n"
    ));
}

/// Names as the kernel writes them find the model AMD names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a processor is found by the name the kernel gives it', () => ...);
/// ```
#[test]
fn a_processor_is_found_by_the_name_the_kernel_gives_it() {
    for (name, degrees) in [
        ("AMD Ryzen 9 7950X 16-Core Processor", 95.0),
        // The model with more memory may only get less hot.
        ("AMD Ryzen 9 7950X3D 16-Core Processor", 89.0),
        ("AMD Ryzen AI 9 HX 370 w/ Radeon 890M", 100.0),
    ] {
        assert_eq!(of(name), Some(degrees), "{name}");
    }
}

/// Nothing is guessed for a processor AMD's list does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unknown processor has no limit', () => ...);
/// ```
#[test]
fn an_unknown_processor_has_no_limit() {
    for name in [
        "AMD Ryzen 9 7950Xé 16-Core Processor",
        "13th Gen Intel(R) Core(TM) i7-13700K",
        "",
    ] {
        assert_eq!(of(name), None, "{name}");
    }
    assert_eq!(highest_temperature("processor\t: 0\n"), None);
}

/// Every row of the table can be read,
/// and holds a temperature a processor can have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the table is whole', () => ...);
/// ```
#[test]
fn the_table_is_whole() {
    assert!(!AMD.is_empty());
    for row in AMD.lines() {
        let (model, number) = row.split_once('\t').expect("a name and a number");
        assert!(model.starts_with("AMD "), "{row}");
        let degrees: f64 = number.parse().expect("a number");
        assert!((50.0..=125.0).contains(&degrees), "{row}");
    }
}
