//! Sidecar tests for the single guest script command helpers.

use super::*;

fn backend() -> GuestScriptBackendWords {
    return GuestScriptBackendWords {
        mvm_argument_words: vec![String::from("--backend"), String::from("libvirt")],
        root_words: Vec::new(),
        action_words: None,
        guest_shared_folder: String::from("/mnt/shared"),
        push_destination_prefix: String::from("/shared/"),
        makes_the_shared_folder: None,
        hostname_rule:
            git_policy_rented_try::guest_script_backend_words::GuestHostnameRule::TheNameItself,
    };
}

#[test]
fn guest_step_argument_words_place_the_command_line_after_the_double_dash() {
    let chosen: GuestScriptBackendWords = backend();
    assert_eq!(
        guest_step_argument_words(&chosen, "guest-a", "test \"$(hostname)\" = guest-a"),
        vec![
            String::from("--backend"),
            String::from("libvirt"),
            String::from("exec"),
            String::from("guest-a"),
            String::from("--"),
            String::from("test \"$(hostname)\" = guest-a"),
        ]
    );
}

#[test]
fn guest_exit_status_accepts_zero_and_refuses_any_other_status() {
    assert!(guest_exit_status(0, "guest-pool.log").is_ok());
    let refused: GuestScriptRefusal =
        guest_exit_status(1, "guest-pool.log").expect_err("status 1 refuses");
    assert_eq!(refused.message(), "mvm exec exited 1; see guest-pool.log");
    assert_eq!(refused.name(), "GuestDriverError");
    assert_eq!(
        guest_exit_status(-1, "log with space")
            .expect_err("status -1 refuses")
            .message(),
        "mvm exec exited -1; see log with space"
    );
}
