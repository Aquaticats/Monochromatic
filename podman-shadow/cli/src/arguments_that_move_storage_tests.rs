//! Tests of the option words that move storage or name a remote Podman.

/// Import the argument scanner.
use super::arguments_move_storage;

#[test]
fn a_container_command_word_is_not_a_podman_option() {
    for words in [
        vec!["run", "alpine", "sh", "-c", "echo hi"],
        vec!["run", "--rm", "alpine", "sh", "-c", "echo hi"],
        vec!["run", "alpine", "sh", "-r", "x"],
        vec!["create", "alpine", "sh", "-c", "true"],
        vec!["run", "alpine", "echo", "--root=/other"],
        vec!["run", "alpine", "echo", "--remote"],
        vec!["run", "-c", "512", "alpine", "true"],
    ] {
        assert!(!arguments_move_storage(&words), "{words:?}");
    }
}

#[test]
fn a_long_storage_option_before_the_image_or_end_is_a_move() {
    for words in [
        vec!["run", "--root=/other", "alpine"],
        vec!["run", "--root", "/other", "alpine"],
        vec!["create", "--imagestore", "/other", "alpine"],
        vec!["pull", "--root", "/other", "alpine"],
        vec!["volume", "create", "--root", "/other", "data"],
        vec!["run", "--tmpdir", "/other", "alpine", "true"],
        vec!["run", "--volumepath=/other", "alpine", "true"],
        vec!["run", "--remote", "alpine", "true"],
        vec!["--root=/other", "run", "alpine"],
    ] {
        assert!(arguments_move_storage(&words), "{words:?}");
    }
}

#[test]
fn short_remote_and_connection_move_storage_only_before_the_command() {
    for words in [
        vec!["--remote", "run", "alpine"],
        vec!["-r", "run", "alpine"],
        vec!["--connection", "box", "pull", "alpine"],
        vec!["-c", "box", "pull", "alpine"],
    ] {
        assert!(arguments_move_storage(&words), "{words:?}");
    }
}

#[test]
fn an_option_value_that_looks_like_a_storage_option_is_only_a_value() {
    assert!(!arguments_move_storage(&[
        "run", "--name", "--root", "alpine",
    ]));
    assert!(arguments_move_storage(&[
        "run", "--name", "box", "--root", "/other", "alpine",
    ]));
}
