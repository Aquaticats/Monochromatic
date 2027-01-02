//! Controls for the default bound of one guest agent request,
//! pinned without waiting it out.

/// Import the request timeout and its margin under test.
use super::{
    AGENT_CALL_TIMEOUT_SECONDS,
    VIRSH_MARGIN_SECONDS,
};

/// The default bound stays today's ninety seconds:
/// a sixty-second request plus the thirty-second margin.
/// Copied from `agentCallTimeoutSeconds` in `package/mvm/cli/src/guest-exec.ts:95`.
/// Copied from `VIRSH_MARGIN_SECONDS` in `package/mvm/cli/src/agent-command.ts:384`.
#[test]
fn the_default_agent_bound_is_todays_ninety_seconds() {
    assert_eq!(AGENT_CALL_TIMEOUT_SECONDS, 60);
    assert_eq!(VIRSH_MARGIN_SECONDS, 30);
    assert_eq!(
        (AGENT_CALL_TIMEOUT_SECONDS + VIRSH_MARGIN_SECONDS) * 1_000,
        90_000
    );
}
