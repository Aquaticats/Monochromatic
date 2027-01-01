//! What:
//!  Runs the generated rented-machine shell scripts in a scratch root with a
//!  stand-in dev-tools marker and stand-in programs.
//! Why:
//!  The recorded fixtures lock the script text,
//!  while these controls show that the generated shell uses the image only when the marker names the wanted
//!  release and installs when it is absent,
//!  damaged or names another release.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::remote_prepare_dev_tools::{
    dev_tools_log_line_of,
    dev_tools_marker_lines_of,
    guest_rust_toolchain_lines_of,
};
use git_policy_cli_container_tests::remote_prepare_downloaded_release_constants::RENTED_GIT_RELEASE;
use git_policy_cli_container_tests::remote_prepare_gate_call_script::gate_call_prepare_script_of;
use git_policy_cli_container_tests::remote_prepare_gate_prepare_script::gate_preparation_script_of;
use git_policy_cli_container_tests::remote_prepare_machine_constants::NEXTEST_DOWNLOAD_URL;
use git_policy_cli_container_tests::remote_prepare_prepare_script::prepare_script_of;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

mod rented_machine_world_support;

use rented_machine_world_support::{
    marker_text,
    new_world,
    run_script,
    wanted_releases,
    write_marker,
};

/// What:
///  `snapshot_tree` records every file path and its bytes under the image folder.
/// Why:
///  A marker-match run must not add or change anything in the shared image folder.
fn snapshot_tree(path: &Path) -> Vec<(String, Vec<u8>)> {
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![path.to_path_buf()];
    while let Some(folder) = stack.pop() {
        for entry in fs::read_dir(folder.as_path()).expect("image folder reads") {
            let item = entry.expect("image entry");
            let item_path: PathBuf = item.path();
            let metadata = fs::symlink_metadata(item_path.as_path()).expect("item metadata");
            if metadata.file_type().is_dir() {
                stack.push(item_path);
            } else {
                let relative: String = item_path
                    .strip_prefix(path)
                    .expect("relative path")
                    .to_string_lossy()
                    .into_owned();
                let bytes: Vec<u8> = if metadata.file_type().is_symlink() {
                    fs::read_link(item_path.as_path())
                        .expect("link target")
                        .to_string_lossy()
                        .as_bytes()
                        .to_vec()
                } else {
                    fs::read(item_path.as_path()).expect("file reads")
                };
                entries.push((relative, bytes));
            }
        }
    }
    entries.sort();
    return entries;
}

#[test]
fn prepare_script_with_matching_marker_uses_image_and_installs_nothing() {
    let world = new_world("prepare-marker-match-");
    let releases: Vec<(String, String)> = wanted_releases(&world.pins);
    write_marker(&world, releases.as_slice());
    fs::write(
        world.root.join("var/lib/dpkg/missing.packages").as_path(),
        "git-lfs\n",
    )
    .expect("missing package list writes");
    let image_before = snapshot_tree(world.root.join("opt/mvm-dev-tools").as_path());
    let script: String = prepare_script_of(&world.pins);
    let (status, stdout, stderr) = run_script(&world, script.as_str());
    assert_eq!(status, 0, "stderr: {stderr}");
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    assert!(!calls.contains("apt-get "), "no apt-get ran: {calls}");
    assert!(
        !calls.lines().any(|line| {
            return line.starts_with("curl ")
                && !line.contains("api.github.com/repos/Aquaticats/Monochromatic/releases")
                && !line.contains("podman-shadow");
        }),
        "no download ran but the podman-shadow release: {calls}"
    );
    assert!(
        !calls
            .lines()
            .any(|line| return line.starts_with("tar ") && !line.contains("podman-shadow")),
        "no archive extract ran but the podman-shadow archive: {calls}"
    );
    assert!(!calls.contains("make "), "no build ran: {calls}");
    assert!(
        !calls.contains("rustup-init"),
        "no rustup installer ran: {calls}"
    );
    assert!(
        calls.contains("git lfs install --skip-repo --system"),
        "the pinned Git's system LFS filters were installed: {calls}"
    );
    assert!(
        world.root.join("opt/mvm-dev-tools/git/etc").is_dir(),
        "the pinned Git's system configuration folder exists"
    );
    assert!(calls.contains("CARGO_HOME="), "cargo ran: {calls}");
    assert!(
        calls.contains(&format!(
            "RUSTUP_HOME={}/opt/mvm-dev-tools/rustup",
            world.root.to_string_lossy()
        )),
        "the build used the image Rust home: {calls}"
    );
    assert!(
        calls.contains(&format!(
            "CARGO_HOME={}/home/ubuntu/.cargo",
            world.root.to_string_lossy()
        )),
        "the account kept its own Cargo folder: {calls}"
    );
    let image = world.root.join("opt/mvm-dev-tools");
    for (link, target) in [
        (world.root.join("opt/git"), image.join("git")),
        (world.root.join("opt/git-lfs"), image.join("git-lfs")),
        (world.root.join("opt/openssh"), image.join("openssh")),
        (
            world.root.join("home/ubuntu/git-policy-cli-rented/pnpm"),
            image.join("pnpm"),
        ),
        (
            world.root.join("home/ubuntu/git-policy-cli-rented/pants"),
            image.join("pants"),
        ),
        (
            world.root.join("home/ubuntu/.cargo/bin/cargo-nextest"),
            image.join("cargo-nextest/cargo-nextest"),
        ),
    ] {
        assert_eq!(fs::read_link(link.as_path()).expect("link target"), target);
    }
    let toolchain_cargo = world.root.join(format!("home/ubuntu/.cargo/bin/cargo"));
    let image_cargo = image.join(format!(
        "rustup/toolchains/{}-x86_64-unknown-linux-gnu/bin/cargo",
        world.pins.rust
    ));
    assert_eq!(
        fs::read_link(toolchain_cargo.as_path()).expect("cargo link"),
        image_cargo
    );
    assert_eq!(
        snapshot_tree(image.as_path()),
        image_before,
        "the image folder changed"
    );
    assert!(
        stdout.contains(
            "used from image: packages git git-lfs pnpm pants pwsh openssh rust cargo-nextest"
        ),
        "{stdout}"
    );
    assert!(stdout.contains("installed: none"), "{stdout}");
    assert!(stdout.contains("found git="), "{stdout}");
}

#[test]
fn prepare_script_installs_only_missing_packages() {
    let world = new_world("prepare-missing-packages-");
    let releases: Vec<(String, String)> = wanted_releases(&world.pins);
    write_marker(&world, releases.as_slice());
    fs::write(
        world.root.join("var/lib/dpkg/missing.packages").as_path(),
        "bc\nxz-utils\ngit-lfs\n",
    )
    .expect("missing package list writes");
    let script: String = prepare_script_of(&world.pins);
    let (status, stdout, stderr) = run_script(&world, script.as_str());
    assert_eq!(status, 0, "stderr: {stderr}");
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    let apt_install: &str = calls
        .lines()
        .find(|line| {
            return line.starts_with("apt-get ") && line.contains(" install ");
        })
        .expect("apt-get install ran");
    assert!(apt_install.contains("bc"), "{apt_install}");
    assert!(apt_install.contains("xz-utils"), "{apt_install}");
    assert!(
        !apt_install.contains("bash"),
        "only missing packages install: {apt_install}"
    );
    assert!(
        !apt_install.contains("git-lfs"),
        "the apt git-lfs package is not asked for: {apt_install}"
    );
    assert!(!calls.contains("curl "), "no tool download ran: {calls}");
    assert!(
        stdout.contains("used from image: git git-lfs pnpm pants pwsh openssh rust cargo-nextest"),
        "{stdout}"
    );
    assert!(
        stdout.contains("installed: packages= bc xz-utils"),
        "{stdout}"
    );
}

#[test]
fn prepare_script_with_damaged_marker_installs_every_tool() {
    let world = new_world("prepare-damaged-marker-");
    let marker: PathBuf = world.root.join("opt/mvm-dev-tools/manifest");
    fs::write(
        marker.as_path(),
        format!("digest=short\ngit={RENTED_GIT_RELEASE}\n"),
    )
    .expect("damaged marker writes");
    let script: String = prepare_script_of(&world.pins);
    let (status, stdout, stderr) = run_script(&world, script.as_str());
    assert_eq!(status, 0, "stderr: {stderr}");
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    assert!(calls.contains("git-2.56.1.tar.xz"), "git installs: {calls}");
    assert!(calls.contains("rustup-init"), "rust installs: {calls}");
    assert!(stdout.contains("found none"), "{stdout}");
}

#[test]
fn prepare_script_without_marker_installs_every_tool() {
    let world = new_world("prepare-no-marker-");
    fs::write(
        world.root.join("var/lib/dpkg/missing.packages").as_path(),
        "git-lfs\n",
    )
    .expect("missing package list writes");
    let script: String = prepare_script_of(&world.pins);
    let (status, stdout, stderr) = run_script(&world, script.as_str());
    assert_eq!(status, 0, "stderr: {stderr}");
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    assert!(!calls.contains("apt-get "), "no apt-get ran: {calls}");
    assert!(
        calls.contains("git lfs install --skip-repo --system"),
        "the pinned Git's system LFS filters were installed: {calls}"
    );
    assert!(
        world.root.join("opt/git/etc").is_dir(),
        "the pinned Git's system configuration folder exists"
    );
    for needle in [
        "git-2.56.1.tar.xz",
        "git-lfs-linux-amd64",
        "openssh-10.6p2.tar.gz",
        &world.pins.pnpm.tarball_url,
        &world.pins.pants.tarball_url,
        "rustup-init",
        &format!("{NEXTEST_DOWNLOAD_URL}/{}/linux", world.pins.nextest),
    ] {
        assert!(
            calls.contains(needle),
            "missing install of {needle}: {calls}"
        );
    }
    assert!(stdout.contains("found none"), "{stdout}");
    assert!(stdout.contains("used from image: packages"), "{stdout}");
    assert!(
        stdout.contains("installed: git git-lfs pnpm pants pwsh openssh rust cargo-nextest"),
        "{stdout}"
    );
}

#[test]
fn prepare_script_installs_each_tool_when_marker_names_another_release() {
    let tool_cases: [(&str, &str); 7] = [
        ("git", "git-2.56.1.tar.xz"),
        ("git-lfs", "git-lfs-linux-amd64"),
        ("openssh", "openssh-10.6p2.tar.gz"),
        ("pnpm", "pnpm-"),
        ("pants", "pants."),
        ("rust", "rustup-init"),
        ("cargo-nextest", "cargo-nextest-"),
    ];
    for (tool, needle) in tool_cases {
        let world = new_world(format!("prepare-other-{tool}-").as_str());
        let mut releases: Vec<(String, String)> = wanted_releases(&world.pins);
        for (name, release) in &mut releases {
            if name == tool {
                *release = String::from("0.0.0-other");
            }
        }
        write_marker(&world, releases.as_slice());
        if tool == "git" {
            fs::remove_file(
                world
                    .root
                    .join("usr/local/share/man/man1/git-merge.1")
                    .as_path(),
            )
            .expect("manual page removed for the guard scenario");
        }
        let script: String = prepare_script_of(&world.pins);
        let (status, stdout, stderr) = run_script(&world, script.as_str());
        assert_eq!(status, 0, "{tool} stderr: {stderr}");
        let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
        let needle_text: String = match tool {
            "pnpm" => world.pins.pnpm.tarball_url.clone(),
            "pants" => world.pins.pants.tarball_url.clone(),
            "cargo-nextest" => format!("{NEXTEST_DOWNLOAD_URL}/{}/linux", world.pins.nextest),
            "git-lfs" => String::from(needle),
            "openssh" => String::from(needle),
            "git" => String::from(needle),
            _ => String::from(needle),
        };
        assert!(
            calls.contains(needle_text.as_str()),
            "{tool} marker with another release must install: {calls}"
        );
        let installed_name: &str = tool;
        assert!(
            stdout.contains(installed_name),
            "{tool} installed recorded: {stdout}"
        );
        if tool == "git" {
            assert!(
                calls.contains("git-manpages-2.56.1.tar.xz"),
                "git manual pages install too: {calls}"
            );
        }
    }
}

#[test]
fn gate_preparation_with_matching_marker_uses_image_and_installs_nothing() {
    let world = new_world("gate-marker-match-");
    let releases: Vec<(String, String)> = wanted_releases(&world.pins);
    write_marker(&world, releases.as_slice());
    let image_before = snapshot_tree(world.root.join("opt/mvm-dev-tools").as_path());
    let script: String = gate_preparation_script_of(&world.pins);
    let (status, stdout, stderr) = run_script(&world, script.as_str());
    assert_eq!(status, 0, "stderr: {stderr}");
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    assert!(
        !calls.lines().any(|line| {
            return line.starts_with("curl ")
                && !line.contains("api.github.com/repos/Aquaticats/Monochromatic/releases")
                && !line.contains("podman-shadow");
        }),
        "no download ran but the podman-shadow release: {calls}"
    );
    assert!(
        !calls
            .lines()
            .any(|line| return line.starts_with("tar ") && !line.contains("podman-shadow")),
        "no archive extract ran but the podman-shadow archive: {calls}"
    );
    let image = world.root.join("opt/mvm-dev-tools");
    for (link, target) in [
        (
            world.root.join("home/ubuntu/git-policy-cli-rented/node"),
            image.join("node"),
        ),
        (
            world.root.join("home/ubuntu/git-policy-cli-rented/pnpm"),
            image.join("pnpm"),
        ),
        (
            world
                .root
                .join("home/ubuntu/git-policy-cli-rented/monochromatic-lint"),
            image.join("linter"),
        ),
    ] {
        assert_eq!(fs::read_link(link.as_path()).expect("link target"), target);
    }
    assert_eq!(
        snapshot_tree(image.as_path()),
        image_before,
        "the image folder changed"
    );
    assert!(stdout.contains("used from image: podman node pwsh pnpm monochromatic-lint"));
    assert!(
        !calls.contains("pants "),
        "the gate preparation starts no second Pants: {calls}"
    );
    assert!(stdout.contains("installed: none"), "{stdout}");
}

#[test]
fn gate_preparation_without_marker_installs_every_tool() {
    let world = new_world("gate-no-marker-");
    let script: String = gate_preparation_script_of(&world.pins);
    let (status, stdout, stderr) = run_script(&world, script.as_str());
    assert_eq!(status, 0, "stderr: {stderr}");
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    for needle in [
        "podman-static",
        world.pins.node.tarball_url.as_str(),
        world.pins.pnpm.tarball_url.as_str(),
        world.pins.lint.tarball_url.as_str(),
    ] {
        assert!(
            calls.contains(needle),
            "missing install of {needle}: {calls}"
        );
    }
    assert!(stdout.contains("found none"), "{stdout}");
    assert!(
        stdout.contains("installed: podman node pwsh pnpm monochromatic-lint"),
        "{stdout}"
    );
}

#[test]
fn gate_preparation_installs_each_tool_when_marker_names_another_release() {
    let tool_cases: [(&str, &str); 4] = [
        ("podman", "podman-static"),
        ("node", "node.tar.gz"),
        ("pnpm", "pnpm.tar.gz"),
        ("monochromatic-lint", "monochromatic-lint.tar.gz"),
    ];
    for (tool, needle) in tool_cases {
        let world = new_world(format!("gate-other-{tool}-").as_str());
        let mut releases: Vec<(String, String)> = wanted_releases(&world.pins);
        for (name, release) in &mut releases {
            if name == tool {
                *release = String::from("0.0.0-other");
            }
        }
        write_marker(&world, releases.as_slice());
        let script: String = gate_preparation_script_of(&world.pins);
        let (status, stdout, stderr) = run_script(&world, script.as_str());
        assert_eq!(status, 0, "{tool} stderr: {stderr}");
        let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
        let needle_text: String = match tool {
            "node" => world.pins.node.tarball_url.clone(),
            "pnpm" => world.pins.pnpm.tarball_url.clone(),
            "monochromatic-lint" => world.pins.lint.tarball_url.clone(),
            _ => String::from(needle),
        };
        assert!(
            calls.contains(needle_text.as_str()),
            "{tool} marker with another release must install: {calls}"
        );
        assert!(stdout.contains(tool), "{tool} installed recorded: {stdout}");
    }
}

#[test]
fn guest_root_build_uses_image_toolchain_or_installs_another_release() {
    let world = new_world("guest-root-marker-match-");
    let releases: Vec<(String, String)> = wanted_releases(&world.pins);
    write_marker(&world, releases.as_slice());
    let mut script_lines: Vec<String> = vec![String::from("set -eu")];
    script_lines.extend(guest_rust_toolchain_lines_of(world.pins.rust.as_str()));
    script_lines.push(String::from("echo \"HOMES=$RUSTUP_HOME:$CARGO_HOME\""));
    script_lines.push(String::from("rustc --version"));
    let (status, stdout, stderr) = run_script(&world, script_lines.join("\n").as_str());
    assert_eq!(status, 0, "stderr: {stderr}");
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    assert!(
        !calls.contains("rustup toolchain install"),
        "nothing installs: {calls}"
    );
    assert!(
        calls.contains(&format!(
            "CARGO_HOME={}/root/.cargo RUSTUP_HOME={}/opt/mvm-dev-tools/rustup",
            world.root.to_string_lossy(),
            world.root.to_string_lossy(),
        )),
        "the root build used the image toolchain and root Cargo home: {calls}"
    );
    assert!(stdout.contains("used from image: rust"), "{stdout}");
    assert!(stdout.contains("installed: none"), "{stdout}");

    let other_world = new_world("guest-root-other-release-");
    let mut other_releases: Vec<(String, String)> = wanted_releases(&other_world.pins);
    for (name, release) in &mut other_releases {
        if name == "rust" {
            *release = String::from("0.0.0-other");
        }
    }
    write_marker(&other_world, other_releases.as_slice());
    let mut other_lines: Vec<String> = vec![String::from("set -eu")];
    other_lines.extend(guest_rust_toolchain_lines_of(
        other_world.pins.rust.as_str(),
    ));
    other_lines.push(String::from("echo \"HOMES=$RUSTUP_HOME:$CARGO_HOME\""));
    let (other_status, other_stdout, other_stderr) =
        run_script(&other_world, other_lines.join("\n").as_str());
    assert_eq!(other_status, 0, "stderr: {other_stderr}");
    let other_calls: String = fs::read_to_string(other_world.calls.as_path()).expect("calls read");
    assert!(
        other_calls.contains("rustup toolchain install"),
        "another Rust release installs: {other_calls}"
    );
    assert!(
        other_stdout.contains(&format!(
            "HOMES={}/root/.rustup:{}/root/.cargo",
            other_world.root.to_string_lossy(),
            other_world.root.to_string_lossy(),
        )),
        "the mismatch kept the root account homes: {other_stdout}"
    );
    assert!(other_stdout.contains("installed: rust"), "{other_stdout}");
}

#[test]
fn marker_shell_function_rejects_damaged_markers() {
    let world = new_world("marker-damaged-");
    let marker = world.root.join("opt/mvm-dev-tools/manifest");
    let script: String = format!(
        "{}\nif dev_tools_has git {}; then echo yes; else echo no; fi\n{}\n",
        dev_tools_marker_lines_of().join("\n"),
        RENTED_GIT_RELEASE,
        dev_tools_log_line_of("TEST"),
    );
    for damaged in [
        String::from("not a marker\n"),
        String::from("digest=0123456789abcdef0123456789abcdef\ngit=\n"),
        String::from("digest=short\ngit=2.56.1\n"),
        format!(
            "digest=0123456789abcdef0123456789abcdef\ngit={RENTED_GIT_RELEASE}\ngit={RENTED_GIT_RELEASE}\n"
        ),
    ] {
        fs::write(marker.as_path(), damaged.as_str()).expect("damaged marker writes");
        let (status, stdout, stderr) = run_script(&world, script.as_str());
        assert_eq!(status, 0, "stderr: {stderr}");
        assert!(
            stdout.contains("no"),
            "damaged marker {damaged:?} was trusted: {stdout}"
        );
    }
    let good_releases: Vec<(String, String)> = wanted_releases(&world.pins);
    fs::write(
        marker.as_path(),
        marker_text(good_releases.as_slice()).as_str(),
    )
    .expect("good marker writes");
    let (status, stdout, stderr) = run_script(&world, script.as_str());
    assert_eq!(status, 0, "stderr: {stderr}");
    assert!(stdout.contains("yes"), "{stdout}");
}

#[test]
fn a_gate_call_fetches_another_toolchain_with_the_images_own_rustup() {
    let world = new_world("gate-call-image-rustup-");
    let mut releases: Vec<(String, String)> = wanted_releases(&world.pins);
    for (name, release) in &mut releases {
        if name == "rust" {
            *release = String::from("0.0.0-other");
        }
    }
    write_marker(&world, releases.as_slice());
    let script: String = gate_call_prepare_script_of(&world.pins, None);
    let (status, stdout, stderr) = run_script(&world, script.as_str());
    assert_eq!(status, 0, "stdout: {stdout}\nstderr: {stderr}");
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    assert!(
        !calls.contains("rustup-init"),
        "the installer was downloaded: {calls}"
    );
    assert!(
        calls.lines().any(|line| {
            return line.starts_with("rustup toolchain install ")
                && line.ends_with(
                    format!("RUSTUP_HOME={}/home/ubuntu/.rustup", world.root.display()).as_str(),
                );
        }),
        "the image's rustup fetches the locked toolchain into the account's home: {calls}"
    );
    for tool in ["rustup", "cargo", "rustc"] {
        assert!(
            world
                .root
                .join("home/ubuntu/.cargo/bin")
                .join(tool)
                .is_file(),
            "{tool}"
        );
    }
    assert!(stdout.contains("installed: rust"), "{stdout}");
}
