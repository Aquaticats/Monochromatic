//! What:
//!  The Rust port comparison tests against the committed split package contents reference corpus.
//! Why:
//!  The corpus was captured from the live TypeScript modules before Rust was written,
//!  and each test materializes its own disposable fixture tree.
//!  See `fixtures/split-package-contents/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-what-a-lifted-package-holds.ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-what-the-program-may-take.ts
//! ```

use monochromatic_empty_home as _;

#[path = "split_package_contents_support/mod.rs"]
mod support;

#[path = "split_package_contents_support/split_package_contents_program_packages_cases.rs"]
mod program_packages_cases;

#[path = "split_package_contents_support/split_package_contents_package_facts_cases.rs"]
mod package_facts_cases;

#[path = "split_package_contents_support/split_package_contents_source_count_cases.rs"]
mod source_count_cases;

#[path = "split_package_contents_support/split_package_contents_why_package_falls_short_cases.rs"]
mod why_package_falls_short_cases;

#[path = "split_package_contents_support/split_package_contents_typescript_cases.rs"]
mod typescript_cases;

#[path = "split_package_contents_support/split_package_contents_fixture_index.rs"]
mod fixture_index;

#[path = "split_package_contents_support/split_package_contents_direct_cases.rs"]
mod direct_cases;
