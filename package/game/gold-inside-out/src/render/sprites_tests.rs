//! What:
//!     The unit tests for the baked picture names and the sheet loader,
//!     in the sidecar file `sprites_tests.rs`.
//! Why:
//!     They check that the picture list matches its generated `pictures` table
//!     and hold an ignored loader timing test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `Pic`,
///     `ALL`,
///     `SHEETS`,
///     `load_sheets` and `Packing` from `sprites.rs`.
/// Why:
///     The tests index the picture list by enum value and call the sheet loader with each packing mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sprites from './sprites.ts';
/// ```
use super::*;

/// What:
///     `pictures_have_their_own_names` checks that `ALL` is the same length and order as `pictures::PICTURES`,
///     that each `Pic` debug name matches its table entry,
///     and that `SHEETS` holds the generated number of layers.
/// Why:
///     The sprite table is generated from the picture sheets,
///     so a mismatch would index the wrong texture or name a picture wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('pictures have their own names', () => { });
/// ```
#[test]
fn pictures_have_their_own_names() {
    let last = Pic::Blade as usize;
    assert_eq!(last + 1, pictures::PICTURES.len());
    for (i, p) in pictures::PICTURES.iter().enumerate() {
        let pic = ALL[i];
        assert_eq!(pic as usize, i);
        assert_eq!(format!("{pic:?}").to_lowercase(), p.0.replace('_', ""));
    }
    assert_eq!(SHEETS.len(), pictures::LAYERS as usize);
}

/// What:
///     `loading` loads every sheet in the packing mode named by the `HOW` environment variable
///     and prints the time and peak memory it took.
/// Why:
///     This is a measurement test,
///     kept out of the normal run by `#[ignore = "to measure"]`,
///     for comparing phone,
///     small and computer loading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('loading sheets', () => { });
/// ```
#[test]
#[ignore = "to measure"]
fn loading() {
    let how = match std::env::var("HOW").as_deref() {
        Ok("phone") => (false, Packing::Phone),
        Ok("small") => (true, Packing::None),
        _ => (false, Packing::Computer),
    };
    let t = std::time::Instant::now();
    let (a, b, icons) = load_sheets(how.0, how.1);
    let peak = std::fs::read_to_string("/proc/self/status").expect("Linux offers this process's status at /proc/self/status").lines().find(|l| return l.starts_with("VmHWM")).unwrap().to_owned();
    println!("{how:?}: {:.1} s, {peak}, pictures {} MB, {} icons", t.elapsed().as_secs_f32(), (a.data.unwrap().len() + b.data.unwrap().len()) >> 20, icons.len());
}
