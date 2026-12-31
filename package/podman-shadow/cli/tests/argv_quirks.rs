//! What:
//! The proxy quirk of the built shadow:
//! `--http-proxy=false` is added for `run`,
//! `create` and `build` when a proxy variable names an address on this computer,
//! no proxy option was given and no Podman configuration chose the setting,
//! and the option goes before the image or context with the container's own words untouched.

use monochromatic_empty_home as _;

#[path = "support/world.rs"]
mod world;

use std::fs;
use std::path::PathBuf;
use std::process::Output;

use crate::world::{
    World,
    arguments_of,
    make_world,
    run_shadow,
    words,
};

#[test]
fn a_local_proxy_adds_the_option_before_the_image_and_leaves_container_words_alone() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &[
            "run",
            "--rm",
            "--env",
            "GH_TOKEN=x",
            "alpine",
            "echo",
            "--http-proxy=true",
        ],
        &[("HTTPS_PROXY", "http://127.0.0.1:39241")],
    );

    assert_eq!(
        arguments_of(&output),
        words(&[
            "run",
            "--http-proxy=false",
            "--rm",
            "--env",
            "GH_TOKEN=x",
            "alpine",
            "echo",
            "--http-proxy=true",
        ])
    );
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("--http-proxy=false"), "{stderr}");
}

#[test]
fn localhost_and_ipv6_loopback_are_this_computer_too() {
    for value in [
        "http://localhost:3128",
        "http://[::1]:3128",
        "http://127.4.5.6:8080",
    ] {
        let world: World = make_world();
        let output: Output =
            run_shadow(&world, &["run", "alpine", "true"], &[("HTTP_PROXY", value)]);
        assert_eq!(
            arguments_of(&output),
            words(&["run", "--http-proxy=false", "alpine", "true"]),
            "proxy {value}"
        );
    }
}

#[test]
fn an_external_proxy_is_left_alone_and_stays_silent() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["run", "alpine", "true"],
        &[("HTTPS_PROXY", "http://proxy.example:3128")],
    );

    assert_eq!(arguments_of(&output), words(&["run", "alpine", "true"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn an_explicit_http_proxy_option_is_a_choice_of_the_person() {
    for given in ["--http-proxy=true", "--http-proxy=false"] {
        let world: World = make_world();
        let output: Output = run_shadow(
            &world,
            &["run", given, "alpine", "true"],
            &[("HTTPS_PROXY", "http://127.0.0.1:39241")],
        );
        assert_eq!(
            arguments_of(&output),
            words(&["run", given, "alpine", "true"]),
            "given {given}"
        );
        assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    }
}

#[test]
fn a_containers_conf_choice_is_left_alone() {
    let world: World = make_world();
    let config: PathBuf = world.home.join("containers.conf");
    fs::write(&config, "[containers]\nhttp_proxy = false\n")
        .expect("write the containers.conf fixture");
    let path: &str = config.to_str().expect("the fixture path is text");
    let output: Output = run_shadow(
        &world,
        &["run", "alpine", "true"],
        &[
            ("HTTPS_PROXY", "http://127.0.0.1:39241"),
            ("CONTAINERS_CONF_OVERRIDE", path),
        ],
    );

    assert_eq!(arguments_of(&output), words(&["run", "alpine", "true"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn create_and_build_also_get_the_option() {
    let world: World = make_world();
    let create: Output = run_shadow(
        &world,
        &["create", "--name", "box", "alpine"],
        &[("HTTPS_PROXY", "http://127.0.0.1:39241")],
    );
    assert_eq!(
        arguments_of(&create),
        words(&["create", "--http-proxy=false", "--name", "box", "alpine"])
    );
    let build: Output = run_shadow(
        &world,
        &["build", "--tag", "local/x", "."],
        &[("HTTPS_PROXY", "http://127.0.0.1:39241")],
    );
    assert_eq!(
        arguments_of(&build),
        words(&["build", "--http-proxy=false", "--tag", "local/x", "."])
    );
}

#[test]
fn a_host_network_keeps_the_proxy_that_already_works_there() {
    for arguments in [
        vec!["run", "--network=host", "alpine", "true"],
        vec!["build", "--network", "host", "."],
    ] {
        let world: World = make_world();
        let output: Output = run_shadow(
            &world,
            &arguments,
            &[("HTTPS_PROXY", "http://127.0.0.1:39241")],
        );
        assert_eq!(arguments_of(&output), words(&arguments));
        assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    }
}

#[test]
fn an_unknown_option_before_the_image_changes_nothing() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["run", "--not-an-option-of-podman", "alpine"],
        &[("HTTPS_PROXY", "http://127.0.0.1:39241")],
    );
    assert_eq!(
        arguments_of(&output),
        words(&["run", "--not-an-option-of-podman", "alpine"])
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn a_container_command_word_that_looks_like_the_option_is_not_the_option() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["run", "alpine", "--http-proxy=true"],
        &[("HTTPS_PROXY", "http://127.0.0.1:39241")],
    );
    assert_eq!(
        arguments_of(&output),
        words(&["run", "--http-proxy=false", "alpine", "--http-proxy=true"])
    );
}
