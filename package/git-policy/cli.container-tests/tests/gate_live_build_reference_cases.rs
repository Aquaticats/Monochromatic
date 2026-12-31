//! Replays the committed gate live build reference corpus against the Rust port.

use monochromatic_empty_home as _;

/// The recorded crates a replay declares in its made-up repository.
#[path = "recorded_wrapper_crates/mod.rs"]
mod recorded_wrapper_crates;

#[path = "gate_live_build_corpus/gate_live_build_fixture_support.rs"]
mod gate_live_build_fixture_support;

#[path = "gate_live_build_corpus/gate_live_build_fixture_index.rs"]
mod gate_live_build_fixture_index;

#[path = "gate_live_build_corpus/gate_live_build_tag_settings_cases.rs"]
mod gate_live_build_tag_settings_cases;

#[path = "gate_live_build_corpus/gate_live_build_step_cases.rs"]
mod gate_live_build_step_cases;

#[path = "gate_live_build_corpus/gate_live_build_context_summary.rs"]
mod gate_live_build_context_summary;

#[path = "gate_live_build_corpus/gate_live_build_live_path_cases.rs"]
mod gate_live_build_live_path_cases;
