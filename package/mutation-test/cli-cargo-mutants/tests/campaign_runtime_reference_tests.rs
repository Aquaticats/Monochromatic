//! What:
//!  Replays the committed campaign runtime and signal reference corpora.
//! Why:
//!  Every captured installed path,
//!  campaign run,
//!  error,
//!  progress file and cancellation outcome is the durable oracle for the port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replay every captured runtime case against the Rust port
//! ```

use monochromatic_empty_home as _;

/// Import the rendered before-build context helper.
#[path = "campaign_runtime_support/campaign_runtime_context_value.rs"]
mod campaign_runtime_context_value;
/// Import the runtime corpus driver.
#[path = "campaign_runtime_support/campaign_runtime_corpus_replay.rs"]
mod campaign_runtime_corpus_replay;
/// Import the replay of direct installed path and start cases.
#[path = "campaign_runtime_support/campaign_runtime_direct_replay.rs"]
mod campaign_runtime_direct_replay;
/// Import the fake Podman recorder.
#[path = "campaign_runtime_support/campaign_runtime_fake_podman.rs"]
mod campaign_runtime_fake_podman;
/// Import the simulated cargo-mutants report writer.
#[path = "campaign_runtime_support/campaign_runtime_fake_simulation.rs"]
mod campaign_runtime_fake_simulation;
/// Import the replay of the runtime corpus.
#[path = "campaign_runtime_support/campaign_runtime_runtime_replay.rs"]
mod campaign_runtime_runtime_replay;
/// Import the scripted signal and diagnostics adapters.
#[path = "campaign_runtime_support/campaign_runtime_scripted_adapters.rs"]
mod campaign_runtime_scripted_adapters;
/// Import the replay of the signal corpus.
#[path = "campaign_runtime_support/campaign_runtime_signal_replay.rs"]
mod campaign_runtime_signal_replay;
/// Import shared fixture normalization and comparison helpers.
#[path = "campaign_runtime_support/campaign_runtime_value_helpers.rs"]
mod campaign_runtime_value_helpers;

/// What:
///  Replays every captured runtime case through the Rust runtime.
/// Why:
///  Installed paths,
///  campaign runs,
///  progress files,
///  hooks and direct starts must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await replayRuntime();
/// ```
#[tokio::test]
async fn campaign_runtime_reference_cases_match_typescript_capture() {
    // What: Run every case from the committed runtime fixture.
    // Why:  Each case compares its complete captured outcome.
    campaign_runtime_corpus_replay::replay_runtime().await;
}

/// What:
///  Replays every captured cancellation and stopped-container case.
/// Why:
///  Signals,
///  stop calls,
///  notices and attached results must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await replaySignals();
/// ```
#[tokio::test]
async fn campaign_runtime_signal_cases_match_typescript_capture() {
    // What: Run every case from the committed signals fixture.
    // Why:  Each case compares result,
    //  stderr and recorded calls.
    campaign_runtime_signal_replay::replay_signals().await;
}
