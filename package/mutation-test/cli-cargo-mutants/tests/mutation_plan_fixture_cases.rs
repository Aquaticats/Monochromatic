//! Replays the committed mutation-plan reference corpus against the Rust port.

use monochromatic_empty_home as _;

#[path = "mutation_plan_fixture_cases/campaign_key_parts.rs"]
mod campaign_key_parts;
#[path = "mutation_plan_fixture_cases/campaign_passes.rs"]
mod campaign_passes;
#[path = "mutation_plan_fixture_cases/fixture_campaign_simulation.rs"]
mod fixture_campaign_simulation;
#[path = "mutation_plan_fixture_cases/in_sequence.rs"]
mod in_sequence;
#[path = "mutation_plan_fixture_cases/plan.rs"]
mod plan;
#[path = "mutation_plan_fixture_cases/replay_support.rs"]
mod replay_support;
#[path = "mutation_plan_fixture_cases/shell_body.rs"]
mod shell_body;
#[path = "mutation_plan_fixture_cases/unit_environment.rs"]
mod unit_environment;

#[test]
fn plan_fixture_cases_match_typescript_capture() {
    plan::replay();
}

#[test]
fn shell_body_fixture_cases_match_typescript_capture() {
    shell_body::replay();
}

#[test]
fn unit_environment_fixture_cases_match_typescript_capture() {
    unit_environment::replay();
}

#[test]
fn campaign_key_parts_fixture_cases_match_typescript_capture() {
    campaign_key_parts::replay();
}

#[tokio::test]
async fn in_sequence_fixture_cases_match_typescript_capture() {
    in_sequence::replay().await;
}

#[tokio::test]
async fn campaign_passes_fixture_cases_match_typescript_capture() {
    campaign_passes::replay().await;
}
