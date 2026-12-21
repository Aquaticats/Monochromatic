#![cfg(unix)]

//! What:
//! Tests Starship's container and network-namespace marker readers.
//! Why:
//! Both read files below the machine root,
//! so each detection branch runs against a disposable root.

mod common;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use async_prompt::reading_what_is_known_at_once::reading_the_container_name::read_container_name;
use async_prompt::reading_what_is_known_at_once::reading_the_container_or_network_namespace_marker::ContainerOrNetworkNamespaceMarker;
use async_prompt::reading_what_is_known_at_once::reading_the_container_or_network_namespace_marker::read_container_or_network_namespace_marker;
use async_prompt::reading_what_is_known_at_once::reading_the_network_namespace_name::read_network_namespace_name;
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

use crate::common::machine_in;
use crate::common::write_file;

#[test]
fn openvz_needs_vz_without_bc() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = scratch.dir("openvz");
    write_file(&root.join("proc/vz"), "");
    let openvz_machine: MachineThePromptRunsOn = machine_in(&root, &[]);
    assert_eq!(
        read_container_name(&openvz_machine),
        Some(String::from("OpenVZ"))
    );

    write_file(&root.join("proc/bc"), "");
    let both_machine: MachineThePromptRunsOn = machine_in(&root, &[]);
    assert_eq!(read_container_name(&both_machine), None);
}

#[test]
fn later_container_markers_keep_starships_order() {
    let scratch = common::ScratchFolder::new();

    let oci_root: PathBuf = scratch.dir("oci");
    write_file(&oci_root.join("run/host/container-manager"), "podman\n");
    write_file(&oci_root.join("dev/incus/sock"), "");
    let oci_machine: MachineThePromptRunsOn = machine_in(&oci_root, &[]);
    assert_eq!(
        read_container_name(&oci_machine),
        Some(String::from("OCI"))
    );

    let incus_root: PathBuf = scratch.dir("incus");
    write_file(&incus_root.join("dev/incus/sock"), "");
    let incus_machine: MachineThePromptRunsOn = machine_in(&incus_root, &[]);
    assert_eq!(
        read_container_name(&incus_machine),
        Some(String::from("Incus"))
    );

    let docker_root: PathBuf = scratch.dir("docker");
    write_file(&docker_root.join(".dockerenv"), "");
    let docker_machine: MachineThePromptRunsOn = machine_in(&docker_root, &[]);
    assert_eq!(
        read_container_name(&docker_machine),
        Some(String::from("Docker"))
    );

    let empty_root: PathBuf = scratch.dir("empty");
    let empty_machine: MachineThePromptRunsOn = machine_in(&empty_root, &[]);
    assert_eq!(read_container_name(&empty_machine), None);
}

#[test]
fn containerenv_reads_name_image_or_falls_back_to_podman() {
    let scratch = common::ScratchFolder::new();

    let named_root: PathBuf = scratch.dir("named");
    write_file(
        &named_root.join("run/.containerenv"),
        "name=\"my-fedora\"\nimage=\"fedora-toolbox:35\"\n",
    );
    let named_machine: MachineThePromptRunsOn = machine_in(&named_root, &[]);
    assert_eq!(
        read_container_name(&named_machine),
        Some(String::from("my-fedora"))
    );

    let image_root: PathBuf = scratch.dir("image");
    write_file(
        &image_root.join("run/.containerenv"),
        "image=\"registry.example/fedora-toolbox:35\"\n",
    );
    let image_machine: MachineThePromptRunsOn = machine_in(&image_root, &[]);
    assert_eq!(
        read_container_name(&image_machine),
        Some(String::from("fedora-toolbox:35"))
    );

    let plain_image_root: PathBuf = scratch.dir("plain-image");
    write_file(
        &plain_image_root.join("run/.containerenv"),
        "image=\"fedora\"\n",
    );
    let plain_image_machine: MachineThePromptRunsOn = machine_in(&plain_image_root, &[]);
    assert_eq!(
        read_container_name(&plain_image_machine),
        Some(String::from("fedora"))
    );

    let malformed_name_root: PathBuf = scratch.dir("malformed-name");
    write_file(
        &malformed_name_root.join("run/.containerenv"),
        "name=\"unclosed\nimage=\"fedora\"\n",
    );
    let malformed_name_machine: MachineThePromptRunsOn = machine_in(&malformed_name_root, &[]);
    assert_eq!(
        read_container_name(&malformed_name_machine),
        Some(String::from("fedora"))
    );

    let empty_marker_root: PathBuf = scratch.dir("empty-marker");
    write_file(&empty_marker_root.join("run/.containerenv"), "other=value\n");
    let empty_marker_machine: MachineThePromptRunsOn = machine_in(&empty_marker_root, &[]);
    assert_eq!(
        read_container_name(&empty_marker_machine),
        Some(String::from("podman"))
    );

    let unreadable_root: PathBuf = scratch.dir("unreadable");
    fs::create_dir_all(unreadable_root.join("run/.containerenv"))
        .expect("make directory marker");
    let unreadable_machine: MachineThePromptRunsOn = machine_in(&unreadable_root, &[]);
    assert_eq!(
        read_container_name(&unreadable_machine),
        Some(String::from("podman"))
    );
}

#[test]
fn systemd_container_marker_handles_docker_wsl_and_others() {
    let scratch = common::ScratchFolder::new();

    let docker_root: PathBuf = scratch.dir("systemd-docker");
    write_file(
        &docker_root.join("run/systemd/container"),
        "docker\n",
    );
    let docker_machine: MachineThePromptRunsOn = machine_in(&docker_root, &[]);
    assert_eq!(
        read_container_name(&docker_machine),
        Some(String::from("Docker"))
    );

    let wsl_root: PathBuf = scratch.dir("systemd-wsl");
    write_file(&wsl_root.join("run/systemd/container"), "wsl\n");
    let wsl_machine: MachineThePromptRunsOn = machine_in(&wsl_root, &[]);
    assert_eq!(read_container_name(&wsl_machine), None);

    let wsl_docker_root: PathBuf = scratch.dir("systemd-wsl-docker");
    write_file(
        &wsl_docker_root.join("run/systemd/container"),
        "wsl\n",
    );
    write_file(&wsl_docker_root.join(".dockerenv"), "");
    let wsl_docker_machine: MachineThePromptRunsOn = machine_in(&wsl_docker_root, &[]);
    assert_eq!(
        read_container_name(&wsl_docker_machine),
        Some(String::from("Docker"))
    );

    let other_root: PathBuf = scratch.dir("systemd-other");
    write_file(
        &other_root.join("run/systemd/container"),
        "systemd-nspawn\n",
    );
    let other_machine: MachineThePromptRunsOn = machine_in(&other_root, &[]);
    assert_eq!(
        read_container_name(&other_machine),
        Some(String::from("Systemd"))
    );

    let unreadable_root: PathBuf = scratch.dir("systemd-unreadable");
    fs::create_dir_all(unreadable_root.join("run/systemd/container"))
        .expect("make directory marker");
    let unreadable_machine: MachineThePromptRunsOn = machine_in(&unreadable_root, &[]);
    assert_eq!(read_container_name(&unreadable_machine), None);
}

fn root_with_namespace(
    scratch: &common::ScratchFolder,
    relative: &str,
) -> (PathBuf, PathBuf) {
    let root: PathBuf = scratch.dir(relative);
    let namespace_file: PathBuf = root.join("proc/self/ns/net");
    write_file(&namespace_file, "namespace");
    fs::create_dir_all(root.join("var/run/netns")).expect("make netns folder");
    return (root, namespace_file);
}

#[test]
fn network_namespace_matches_the_inode_of_proc_self_ns_net() {
    let scratch = common::ScratchFolder::new();
    let (root, namespace_file): (PathBuf, PathBuf) = root_with_namespace(&scratch, "matching");
    fs::hard_link(&namespace_file, root.join("var/run/netns/ vpn "))
        .expect("link named namespace");
    let machine: MachineThePromptRunsOn = machine_in(&root, &[]);
    assert_eq!(
        read_network_namespace_name(&machine),
        Some(String::from("vpn"))
    );

    let (other_root, _other_namespace): (PathBuf, PathBuf) =
        root_with_namespace(&scratch, "nonmatching");
    write_file(&other_root.join("var/run/netns/other"), "different inode");
    let other_machine: MachineThePromptRunsOn = machine_in(&other_root, &[]);
    assert_eq!(read_network_namespace_name(&other_machine), None);
}

#[test]
fn network_namespace_skips_broken_entries_and_blank_names() {
    let scratch = common::ScratchFolder::new();
    let (broken_root, broken_namespace): (PathBuf, PathBuf) =
        root_with_namespace(&scratch, "broken");
    symlink(
        "missing-target",
        broken_root.join("var/run/netns/broken"),
    )
    .expect("make broken symlink");
    fs::hard_link(&broken_namespace, broken_root.join("var/run/netns/good"))
        .expect("link good namespace");
    let broken_machine: MachineThePromptRunsOn = machine_in(&broken_root, &[]);
    assert_eq!(
        read_network_namespace_name(&broken_machine),
        Some(String::from("good"))
    );

    let (blank_root, blank_namespace): (PathBuf, PathBuf) =
        root_with_namespace(&scratch, "blank");
    fs::hard_link(&blank_namespace, blank_root.join("var/run/netns/   "))
        .expect("link blank namespace");
    let blank_machine: MachineThePromptRunsOn = machine_in(&blank_root, &[]);
    assert_eq!(read_network_namespace_name(&blank_machine), None);
}

#[test]
fn network_namespace_is_absent_without_its_two_paths() {
    let scratch = common::ScratchFolder::new();

    let missing_proc_root: PathBuf = scratch.dir("missing-proc");
    fs::create_dir_all(missing_proc_root.join("var/run/netns"))
        .expect("make netns folder");
    let missing_proc_machine: MachineThePromptRunsOn = machine_in(&missing_proc_root, &[]);
    assert_eq!(read_network_namespace_name(&missing_proc_machine), None);

    let (missing_dir_root, _namespace_file): (PathBuf, PathBuf) =
        root_with_namespace(&scratch, "missing-dir");
    fs::remove_dir(missing_dir_root.join("var/run/netns")).expect("remove netns folder");
    let missing_dir_machine: MachineThePromptRunsOn = machine_in(&missing_dir_root, &[]);
    assert_eq!(read_network_namespace_name(&missing_dir_machine), None);

    let (file_dir_root, _file_namespace): (PathBuf, PathBuf) =
        root_with_namespace(&scratch, "file-dir");
    fs::remove_dir(file_dir_root.join("var/run/netns")).expect("remove netns folder");
    write_file(&file_dir_root.join("var/run/netns"), "not a folder");
    let file_dir_machine: MachineThePromptRunsOn = machine_in(&file_dir_root, &[]);
    assert_eq!(read_network_namespace_name(&file_dir_machine), None);
}

#[test]
fn the_combined_marker_prefers_a_container_over_a_namespace() {
    let scratch = common::ScratchFolder::new();
    let (both_root, both_namespace): (PathBuf, PathBuf) = root_with_namespace(&scratch, "both");
    fs::hard_link(&both_namespace, both_root.join("var/run/netns/vpn"))
        .expect("link namespace");
    write_file(&both_root.join(".dockerenv"), "");
    let both_machine: MachineThePromptRunsOn = machine_in(&both_root, &[]);
    assert_eq!(
        read_container_or_network_namespace_marker(&both_machine),
        Some(ContainerOrNetworkNamespaceMarker::Container(String::from("Docker")))
    );

    let (namespace_root, namespace_file): (PathBuf, PathBuf) =
        root_with_namespace(&scratch, "namespace-only");
    fs::hard_link(&namespace_file, namespace_root.join("var/run/netns/vpn"))
        .expect("link namespace");
    let namespace_machine: MachineThePromptRunsOn = machine_in(&namespace_root, &[]);
    assert_eq!(
        read_container_or_network_namespace_marker(&namespace_machine),
        Some(ContainerOrNetworkNamespaceMarker::NetworkNamespace(
            String::from("vpn")
        ))
    );

    let empty_root: PathBuf = scratch.dir("nothing");
    let empty_machine: MachineThePromptRunsOn = machine_in(&empty_root, &[]);
    assert_eq!(
        read_container_or_network_namespace_marker(&empty_machine),
        None
    );
}
