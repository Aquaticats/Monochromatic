//! The baked collation root-order data and the provider that serves it.
//!
//! What:
//! the generated 2.4.0 baked data macros for the collator root order and the NFD normalizer tables,
//! wrapped in the provider `RootOrderCollatorData`.
//! Why:
//! the root-only collator build turns off `icu_collator` compiled data,
//! so this module supplies the same root data from baked tables in the crate.

// What: `#![allow(clippy::implicit_return)]` exempts only this generated-data module from the crate's denied tail-expression lint.
// Why: the generated ICU4X data macros return their last expression without `return`, and a module boundary confines the exemption;
// see `doc/troubleshooting/icu4x-datagen-baked-macros-implicit-return.md`.
#![allow(clippy::implicit_return)]

include!("generated_data.rs.data");

/// What:
///     the `icu` paths the generated data macros spell their crate names with.
/// Why:
///     the macros name `icu::collator`,
///     `icu::collections` and `icu::normalizer`,
///     so this module maps those names to the crates this module uses.
pub mod icu {
    /// What:
    ///     `icu_collator` as `icu::collator` for the generated macros.
    /// Why:
    ///     the collator data markers live in that crate.
    pub use icu_collator as collator;
    /// What:
    ///     `icu_collections` as `icu::collections` for the generated macros.
    /// Why:
    ///     the collation root trie uses that crate's code point trie type.
    pub use icu_collections as collections;
    /// What:
    ///     `icu_normalizer` as `icu::normalizer` for the generated macros.
    /// Why:
    ///     the NFD data markers live in that crate.
    pub use icu_normalizer as normalizer;
}

/// What:
///     `RootOrderCollatorData` is the baked provider that serves the collation root order and
///     the NFD normalizer tables.
/// Why:
///     `Collator::try_new_unstable` reads every root-order marker through this provider.
pub struct RootOrderCollatorData;

/// What:
///     the compile-time provider impls for `RootOrderCollatorData`.
/// Why:
///     they register each baked data marker on the provider at compile time.
#[allow(dead_code)]
const _: () = {
    make_provider!(RootOrderCollatorData);
    impl_collation_root_v1!(RootOrderCollatorData);
    impl_collation_tailoring_v1!(RootOrderCollatorData);
    impl_collation_diacritics_v1!(RootOrderCollatorData);
    impl_collation_jamo_v1!(RootOrderCollatorData);
    impl_collation_metadata_v1!(RootOrderCollatorData);
    impl_collation_special_primaries_v1!(RootOrderCollatorData);
    impl_collation_reordering_v1!(RootOrderCollatorData);
    impl_normalizer_nfd_data_v1!(RootOrderCollatorData);
    impl_normalizer_nfd_tables_v1!(RootOrderCollatorData);
};
