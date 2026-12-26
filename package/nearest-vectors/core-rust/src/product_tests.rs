//! What:
//!     Tests that every version of the product function agrees with the plain version,
//!     on widths that hit every remainder class and on the extreme signed bytes.
//! Why:
//!     The AVX2 version is chosen at run time and must give exactly the plain version's 64-bit sum,
//!     or a processor with AVX2 would answer different neighbours from one without it.

/// What:
///     `crate::product::{dot_i8_plain, selected_dot_function}` are the plain product and the dispatcher that picks a version for this processor.
/// Why:
///     The tests call both directly and compare every available version against the plain one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dotI8Plain, selectedDotFunction } from "./product.ts";
/// ```
use crate::product::{
    dot_i8_plain,
    selected_dot_function,
};
/// What:
///     `crate::test_support_tests::generate_i8` makes deterministic signed-byte rows.
/// Why:
///     The test needs rows covering the whole signed-byte range without a random-number dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { generateI8 } from "./test_support_tests.ts";
/// ```
use crate::test_support_tests::generate_i8;

/// What:
///     `const WIDTHS: [usize; 15]` lists widths from zero through remainder classes of 16 and 32 up to two blocks of 1024.
///     `[usize; 15]` is a fixed-length array of fifteen whole numbers (sibling:
///     `Vec<usize>`).
/// Why:
///     Every tail path and the one-block and two-block loops must be exercised by the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WIDTHS = [0, 1, 2, 3, 7, 15, 16, 17, 31, 32, 33, 1023, 1024, 1025, 2048];
/// ```
const WIDTHS: [usize; 15] = [
    0, 1, 2, 3, 7, 15, 16, 17, 31, 32, 33, 1023, 1024, 1025, 2048,
];

/// What:
///     `fn check_versions(a: &[i8], b: &[i8], label: &str)` compares every version's answer with the plain answer.
///     `&str` is borrowed text (sibling:
///     `String`,
///     owned).
/// Why:
///     One assertion helper reports the width and label when a version disagrees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkVersions(a: Int8Array, b: Int8Array, label: string): void { /* assert every version equals plain */ }
/// ```
fn check_versions(
    a: &[i8],
    b: &[i8],
    label: &str,
) {
    // What:     `let expected: i64 = dot_i8_plain(a, b);` runs the plain product once.
    // Why:      Every other version must give this exact 64-bit sum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = dotI8Plain(a, b);
    // ```
    let expected: i64 = dot_i8_plain(a, b);
    // What:     `let selected = selected_dot_function()(a, b);` calls the function pointer the dispatcher chose.
    // Why:      The search calls through this pointer, so it must agree with the plain answer on every processor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selected = selectedDotFunction()(a, b);
    // ```
    let selected: i64 = selected_dot_function()(a, b);
    // What:     `assert_eq!(selected, expected, ...)` stops the test if the selected version disagrees, naming the label and width.
    // Why:      A mismatch would make neighbours differ by processor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(selected).toBe(expected);
    // ```
    assert_eq!(
        selected,
        expected,
        "selected product differed on {label} at width {}",
        a.len()
    );
    // What:     `#[cfg(target_arch = "x86_64")]` compiles the AVX2 comparison only on x86-64.
    // Why:      The AVX2 function exists only on that architecture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.arch === "x64") { /* check AVX2 */ }
    // ```
    #[cfg(target_arch = "x86_64")]
    {
        // What:     `if std::arch::is_x86_feature_detected!("avx2")` checks whether this processor can execute the AVX2 function.
        // Why:      Calling the AVX2 function on a processor without AVX2 would be invalid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hasAvx2()) { /* call AVX2 safely */ }
        // ```
        if std::arch::is_x86_feature_detected!("avx2") {
            // What:     Calls the safe AVX2 wrapper directly, since the feature check just passed.
            // Why:      This tests the AVX2 version even when `selected_dot_function` picked it for another reason.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const avx2 = dotAvx2Safe(a, b);
            // ```
            let avx2: i64 = crate::product::dot_i8_avx2_safe(a, b);
            // What:     Asserts the AVX2 version equals the plain answer.
            // Why:      Both versions must produce the same product on the same rows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(avx2).toBe(expected);
            // ```
            assert_eq!(
                avx2,
                expected,
                "AVX2 product differed on {label} at width {}",
                a.len()
            );
        }
    }
}

/// What:
///     `#[test] fn every_product_version_matches_the_plain_one_on_many_widths()` runs the comparison for each width in `WIDTHS`.
/// Why:
///     The widths cover empty rows,
///     every small tail and both block boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("matches the plain product on many widths", () => { /* widths loop */ });
/// ```
#[test]
fn every_product_version_matches_the_plain_one_on_many_widths() {
    // What:     `for width in WIDTHS` visits each width; `width` is copied from the array.
    // Why:      Each width exercises a different tail and block path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const width of WIDTHS) { /* check one width */ }
    // ```
    for width in WIDTHS {
        // What:     Generates two rows of this width with different seeds.
        // Why:      Two independent rows give a product whose individual byte signs matter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = generateI8(1, width); const b = generateI8(2, width);
        // ```
        let a: Vec<i8> = generate_i8(1 + width as u32, width);
        // What:     The second row uses another seed.
        // Why:      Two different rows exercise mixed signs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const b = generateI8(2, width);
        // ```
        let b: Vec<i8> = generate_i8(2 + width as u32, width);
        // What:     Checks every version against the plain one for this width.
        // Why:      One call covers the whole width's paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // checkVersions(a, b, `width ${width}`);
        // ```
        check_versions(&a, &b, &format!("seed width {width}"));
    }
}

/// What:
///     `#[test] fn every_product_version_matches_the_plain_one_on_extreme_bytes()` checks rows of -128 and 127 bytes and their product.
/// Why:
///     -128 times -128 is 16384, the largest 16-bit product, and a block of them must still fit the 32-bit lanes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("matches on extreme bytes", () => { /* all -128 and all 127 rows */ });
/// ```
#[test]
fn every_product_version_matches_the_plain_one_on_extreme_bytes() {
    // What:     Makes two rows of 1024 copies of the extreme signed bytes -128 and 127.
    // Why:      This is the widest 16-bit product and one full 1024-number block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const low = new Int8Array(1024).fill(-128); const high = new Int8Array(1024).fill(127);
    // ```
    let low: Vec<i8> = vec![-128; 1024];
    // What:     The second row is all 127s.
    // Why:      The product is -16256 per number, exercising negative sums across lanes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const high = new Int8Array(1024).fill(127);
    // ```
    let high: Vec<i8> = vec![127; 1024];
    // What:     Checks all versions on the two extreme rows.
    // Why:      The expected sum must equal -16256 * 1024 with no lane overflow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // checkVersions(low, high, "extreme bytes");
    // ```
    check_versions(&low, &high, "extreme bytes");
    // What:     Asserts the plain product equals the arithmetic value of 1024 products of -128 and 127.
    // Why:      The comparison must not merely agree on a wrong constant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(dotI8Plain(low, high)).toBe(-16256 * 1024);
    // ```
    assert_eq!(dot_i8_plain(&low, &high), -16_256 * 1024);
}
