//! What:
//!  Replays the committed concurrent image host runner corpus and direct controls.
//! Why:
//!  The corpus is the durable oracle captured from the TypeScript before any Rust edit,
//!  and the controls cover the typed arguments,
//!  scripted layers,
//!  clock seam and failure cleanup through the same library API.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './e2e-native-container.ts' cases and assert outcomes
//! ```

use monochromatic_empty_home as _;

/// The recorded crates a replay declares in its made-up repository.
#[path = "recorded_wrapper_crates/mod.rs"]
mod recorded_wrapper_crates;

/// One captured case through the real binary.
#[path = "concurrent_image_support/case_runner.rs"]
mod case_runner;
/// Direct controls of grammar and environment options.
#[path = "concurrent_image_support/controls_arguments.rs"]
mod controls_arguments;
/// Direct controls of failure cleanup and refused starts.
#[path = "concurrent_image_support/controls_failures.rs"]
mod controls_failures;
/// Shared expected argument builders for direct controls.
#[path = "concurrent_image_support/controls_helpers.rs"]
mod controls_helpers;
/// Direct controls of scripted run and base actions.
#[path = "concurrent_image_support/controls_scripted.rs"]
mod controls_scripted;
/// Scripted monotonic clock readings.
#[path = "concurrent_image_support/fixed_clock.rs"]
mod fixed_clock;
/// Corpus field readers.
#[path = "concurrent_image_support/fixture_json.rs"]
mod fixture_json;
/// Disposable mirror and stand-in response materialization.
#[path = "concurrent_image_support/fixture_tree.rs"]
mod fixture_tree;
/// Path and error normalization.
#[path = "concurrent_image_support/normalize.rs"]
mod normalize;
/// Inert recording layers for direct controls.
#[path = "concurrent_image_support/scripted_layers.rs"]
mod scripted_layers;

/// Import JSON values for corpus case fields.
use serde_json::Value;

/// Import corpus readers and the captured case runner.
use crate::case_runner::assert_captured_case;
use crate::fixture_json::{
    cases_of_group,
    load_corpus,
};

#[test]
fn concurrent_image_captured_cases_match_the_rust_runner() {
    let corpus: Value = load_corpus();
    let mut total: usize = 0;
    for group in ["base", "image", "run", "refusal"] {
        for case in cases_of_group(&corpus, group) {
            assert_captured_case(&case);
            total += 1;
        }
    }
    assert!(total > 0, "the corpus holds captured cases");
}
