//! Tests of which calls of `podman` can leave something behind.

use super::leaves_something_behind;

#[test]
fn commands_that_make_or_change_objects_are_remembered() {
    for words in [
        vec!["run", "alpine", "true"],
        vec!["create", "alpine"],
        vec!["build", "."],
        vec!["image", "build", "."],
        vec!["buildx", "build", "."],
        vec!["builder", "build", "."],
        vec!["pull", "alpine"],
        vec!["image", "pull", "alpine"],
        vec!["load", "-i", "x.tar"],
        vec!["image", "load", "-i", "x.tar"],
        vec!["import", "x.tar"],
        vec!["image", "import", "x.tar"],
        vec!["commit", "box", "x:y"],
        vec!["container", "commit", "box", "x:y"],
        vec!["container", "cp", "a", "box:/a"],
        vec!["container", "clone", "box", "copy"],
        vec!["container", "start", "box"],
        vec!["volume", "create", "data"],
        vec!["volume", "import", "data", "x.tar"],
        vec!["pod", "create", "--name", "p"],
        vec!["pod", "start", "p"],
        vec!["kube", "play", "-f", "x.yml"],
        vec!["compose", "up", "-d"],
        vec!["network", "create", "n"],
        vec!["secret", "create", "s", "file"],
        vec!["artifact", "add", "a", "file"],
        vec!["manifest", "create", "m"],
        vec!["--root", "/x", "run", "alpine"],
        vec!["--remote=false", "pull", "alpine"],
    ] {
        assert!(leaves_something_behind(&words), "{words:?}");
    }
}

#[test]
fn reading_and_listing_calls_are_not_remembered() {
    for words in [
        vec!["--version"],
        vec!["version"],
        vec!["ps"],
        vec!["images"],
        vec!["inspect", "box"],
        vec!["image", "inspect", "x"],
        vec!["volume", "ls"],
        vec!["pod", "ps"],
        vec!["run", "--help"],
        vec!["build", "--help"],
        vec!["compose", "ps"],
        vec!["system", "info"],
        vec!["--help"],
    ] {
        assert!(!leaves_something_behind(&words), "{words:?}");
    }
}
