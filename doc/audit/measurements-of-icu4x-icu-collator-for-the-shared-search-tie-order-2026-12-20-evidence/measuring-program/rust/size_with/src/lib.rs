//! One exported function that makes the Search tie-order key with ICU4X.

use icu_collator::Collator;
use icu_collator::CollatorPreferences;
use icu_collator::options::CollatorOptions;
use icu_collator::options::Strength;

/// Writes the root PRIMARY sort key of `input` into `out`;
/// returns its length
/// or `usize::MAX` when `out` is too small or the collator cannot be built.
#[unsafe(no_mangle)]
pub extern "Rust" fn search_tie_order_key(input: &str, out: &mut [u8]) -> usize {
    let mut options = CollatorOptions::default();
    options.strength = Some(Strength::Primary);
    let collator = match Collator::try_new(CollatorPreferences::default(), options) {
        Ok(collator) => collator,
        Err(_) => return usize::MAX,
    };
    match collator.write_sort_key_to(input, out) {
        Ok(length) => length,
        Err(_) => usize::MAX,
    }
}
