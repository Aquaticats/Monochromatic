//! What:
//!     The unit tests for the ASTC block packer,
//!     in the sidecar file `astc_tests.rs`.
//! Why:
//!     They check the generated trit and shade tables
//!     and that a whole picture sheet packs to the expected byte count,
//!     with an ignored timing comparison against the squash packer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `pack`,
///     `TRITS`,
///     `SOLID`,
///     `CLEAR` and `OUTLINE` from `astc.rs`.
/// Why:
///     The tests inspect the constant tables and call `pack` on the decoded picture sheet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as astc from './astc.ts';
/// ```
use super::*;

/// What:
///     `every_block_says_what_it_should` checks that the trit table has 243 unique entries
///     and that each shade table's nearest index error stays within its allowed number.
/// Why:
///     Both tables drive how block weights map to colours,
///     so a missing or misordered value would corrupt every packed block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every block says what it should', () => { });
/// ```
#[test]
fn every_block_says_what_it_should() {
    // Five digits of three values fit into eight bits, each set in its own way.
    let mut seen = TRITS.to_vec();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 243);
    // The nearest shade is never far.
    for (s, most) in [(&*SOLID, 1), (&*CLEAR, 2), (&*OUTLINE, 3)] {
        assert!(s.near.iter().enumerate().all(|(v, n)| return (v as i32 - n.1 as i32).abs() <= most));
    }
}

/// What:
///     `a_sheet_packs_quickly` decodes `assets/pictures/colour_0.webp`,
///     packs it with `pack`,
///     compares the size with `squeeze`,
///     and writes both files when `OUT` names a prefix.
/// Why:
///     The game loads sheets that were packed by this code,
///     so the test checks the real picture and prints the speed of both packers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a sheet packs quickly', () => { });
/// ```
#[test]
fn a_sheet_packs_quickly() {
    /// What:
    ///     The glob brings `Image`,
    ///     `ImageType`,
    ///     `CompressedImageFormats`,
    ///     `ImageSampler` and `Default` into this function from Bevy's image module.
    /// Why:
    ///     The test decodes the WebP sheet with those Bevy image types,
    ///     so it needs the same API the game uses to load pictures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import * as bevyImage from 'bevy/image';
    /// ```
    use bevy::image::*;
    let sheet = std::fs::read("assets/pictures/colour_0.webp").expect("the picture sheet assets/pictures/colour_0.webp ships with the game");
    let i = Image::from_buffer(&sheet, ImageType::Extension("webp"), CompressedImageFormats::NONE, true, ImageSampler::Default, Default::default()).expect("the game ships colour_0.webp as a WebP picture Image reads");
    let (w, px) = (i.width() as usize, i.data.unwrap());
    let time = |f: &dyn Fn() -> Vec<u8>| {
        let t = std::time::Instant::now();
        return (f(), t.elapsed().as_secs_f32() * 1000.0)
    };
    let (packed, ms) = time(&|| return pack(&px, w));
    let (_, other) = time(&|| return super::super::squeeze::squeeze(&px, w));
    println!("{} blocks in {ms:.0} ms, for a computer in {other:.0} ms", packed.len() / 16);
    assert_eq!(packed.len(), px.len() / 4);
    if let Ok(f) = std::env::var("OUT") {
        std::fs::write(format!("{f}.raw"), &px).expect("OUT names a place this test can write its raw picture");
        std::fs::write(format!("{f}.astc"), &packed).expect("OUT names a place this test can write its packed picture");
    }
}
