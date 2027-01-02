//! What:
//!     The unit tests for the squash texture block packer,
//!     in the sidecar file `squeeze_tests.rs`.
//! Why:
//!     They decode the blocks the packer writes and check flat,
//!     sloped and real picture data,
//!     since the game ships these packed sheets.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `block`,
///     `slope`,
///     `squeeze`,
///     `FEW` and `STEPS` from `squeeze.rs`.
/// Why:
///     The tests pack fixture blocks and the real colour sheet and decode them with the same tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as squeeze from './squeeze.ts';
/// ```
use super::*;

/// What:
///     `open` decodes one 16-byte squash block back into sixteen RGBA pixels
///     and fails on an unknown mode.
/// Why:
///     The tests need to check what a graphics card would decode from the packed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function open(b: Uint8Array): [number, number, number, number][] { /* unpack the bit fields */ }
/// ```
fn open(b: &[u8]) -> [[u8; 4]; 16] {
    let bits = u128::from_le_bytes(b.try_into().expect("a squash block is sixteen bytes"));
    let outline = bits & 0x3f == 1 << 5;
    assert!(outline || bits & 0x7f == 1 << 6, "an unknown mode");
    let mut n = if outline { 8 } else { 7 };
    let mut take = |len: u32| {
        let v = (bits >> n) as u32 & ((1 << len) - 1);
        n += len;
        return v
    };
    let mut ends = [[0u32; 4]; 2];
    let mix = |left: u32, right: u32, share: u32| return (((64 - share) * left + share * right + 32) >> 6) as u8;
    if outline {
        for k in 0..3 {
            for e in &mut ends {
                let v = take(7);
                e[k] = v << 1 | v >> 6;
            }
        }
        for e in &mut ends {
            e[3] = take(8);
        }
        let [col, see]: [[u32; 16]; 2] = std::array::from_fn(|_| return std::array::from_fn(|i| return FEW[take(if i == 0 { 1 } else { 2 }) as usize]));
        return std::array::from_fn(|i| return std::array::from_fn(|k| return mix(ends[0][k], ends[1][k], if k == 3 { see[i] } else { col[i] })));
    }
    for k in 0..4 {
        for e in &mut ends {
            e[k] = take(7) << 1;
        }
    }
    for e in &mut ends {
        let more = take(1);
        e.iter_mut().for_each(|v| *v |= more);
    }
    return std::array::from_fn(|i| {
        let s = STEPS[take(if i == 0 { 3 } else { 4 }) as usize];
        return std::array::from_fn(|k| return mix(ends[0][k], ends[1][k], s))
    })
}

/// What:
///     `flat_and_sloping_blocks_come_back` packs solid colours and a two-way colour slope,
///     then decodes each block and checks the values stay within one or three steps.
/// Why:
///     Flat and sloped blocks are the simplest inputs,
///     so any error in the block encoding or decoding shows here first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('flat and sloping blocks come back', () => { });
/// ```
#[test]
fn flat_and_sloping_blocks_come_back() {
    for c in [[0, 0, 0, 0], [255, 255, 255, 255], [12, 200, 77, 255], [90, 90, 91, 128]] {
        for q in open(&block(&[c; 16])) {
            assert!(q.iter().zip(&c).all(|(a, b)| return a.abs_diff(*b) <= 1), "{q:?} for {c:?}");
        }
    }
    // A slope from one colour to another, both ways round.
    for back in [false, true] {
        let p: [[u8; 4]; 16] = std::array::from_fn(|i| {
            let t = if back { 15 - i } else { i } as u8;
            return [20 + t * 9, 200 - t * 7, 60 + t * 2, 255]
        });
        for (a, b) in open(&block(&p)).iter().zip(&p) {
            assert!(a.iter().zip(b).all(|(pixel, expected)| return pixel.abs_diff(*expected) <= 3), "{a:?} for {b:?}");
        }
    }
}

/// What:
///     `slopes_come_back` encodes a single-channel gradient with `slope`,
///     then decodes their 3-bit weights and checks the reconstructed values stay close.
/// Why:
///     The squash slope field carries interpolated heights,
///     so the quantised endpoints and weights must reproduce the input within their step size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('slopes come back', () => { });
/// ```
#[test]
fn slopes_come_back() {
    let v: [u8; 16] = std::array::from_fn(|i| return (40 + i % 4 * 9 + i / 4 * 13) as u8);
    for case in [v, v.map(|value| return 255 - value), [7; 16]] {
        let b = u64::from_le_bytes(slope(case));
        let (a, z) = ((b & 255) as f32, (b >> 8 & 255) as f32);
        for (i, was) in case.into_iter().enumerate() {
            let k = b >> (16 + i * 3) & 7;
            let back = match k {
                0 => a,
                1 => z,
                weight => ((8 - weight) as f32 * a + (weight - 1) as f32 * z) / 7.0,
            };
            assert!((back - was as f32).abs() <= (a - z) / 14.0 + 0.01, "{was} became {back}");
        }
    }
}

/// What:
///     `a_sheet_keeps_its_looks` squeezes the real colour picture sheet,
///     decodes every block,
///     measures the mean squared alpha-weighted error and checks the peak ratio in decibels.
/// Why:
///     The shipped sheets are packed at build time,
///     so the test pins the visual loss of the real artwork above 37.5 dB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a sheet keeps its looks', () => { });
/// ```
#[test]
fn a_sheet_keeps_its_looks() {
    /// What:
    ///     The glob brings `Image`,
    ///     `ImageType`,
    ///     `CompressedImageFormats`,
    ///     `ImageSampler` and `Default` into this function from Bevy's image module.
    /// Why:
    ///     The test decodes the WebP sheet with those Bevy image types,
    ///     so it starts from the same pixels the game packs at build time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import * as bevyImage from 'bevy/image';
    /// ```
    use bevy::image::*;
    let sheet = std::fs::read("assets/pictures/colour_0.webp").expect("the picture sheet assets/pictures/colour_0.webp ships with the game");
    let image = Image::from_buffer(&sheet, ImageType::Extension("webp"), CompressedImageFormats::NONE, true, ImageSampler::Default, Default::default()).expect("the game ships colour_0.webp as a WebP picture Image reads");
    let (w, px) = (image.width() as usize, image.data.unwrap());
    let t = std::time::Instant::now();
    let packed = squeeze(&px, w);
    println!("{} blocks in {:.0} ms", packed.len() / 16, t.elapsed().as_secs_f32() * 1000.0);
    assert_eq!(packed.len(), px.len() / 4);
    let (mut sum, mut n) = (0.0f64, 0.0f64);
    for (k, block) in packed.as_chunks::<16>().0.iter().enumerate() {
        let (x, y) = (k % (w / 4) * 4, k / (w / 4) * 4);
        for (i, q) in open(block).iter().enumerate() {
            let at = ((y + i / 4) * w + x + i % 4) * 4;
            let was = &px[at..at + 4];
            let (a, b) = (was[3] as f64 / 255.0, q[3] as f64 / 255.0);
            if a > 0.0 || b > 0.0 {
                sum += (0..3).map(|c| return (was[c] as f64 * a - q[c] as f64 * b).powi(2)).sum::<f64>() / 3.0;
                n += 1.0;
            }
        }
    }
    if let Ok(f) = std::env::var("OUT") {
        let mut all = vec![0u8; px.len()];
        for (k, block) in packed.as_chunks::<16>().0.iter().enumerate() {
            let (x, y) = (k % (w / 4) * 4, k / (w / 4) * 4);
            for (i, q) in open(block).iter().enumerate() {
                let at = ((y + i / 4) * w + x + i % 4) * 4;
                all[at..at + 4].copy_from_slice(q);
            }
        }
        std::fs::write(f, all).expect("OUT names a place this test can write the decoded sheet");
    }
    let db = 10.0 * (255.0f64 * 255.0 / (sum / n)).log10();
    println!("{db:.1} dB");
    assert!(db > 37.5, "only {db:.1} dB");
}
