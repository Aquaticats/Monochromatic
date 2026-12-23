//! What:
//!  Runs the generated rented-machine shell scripts in a scratch root with a
//!  stand-in dev-tools marker and stand-in programs.
//! Why:
//!  The recorded fixtures lock the script text,
//!  while these controls show that the generated shell uses the image only when the marker names the wanted
//!  release and installs when it is absent,
//!  damaged or names another release.

use git_policy_cli_container_tests::remote_prepare_dev_tools::{
    dev_tools_log_line_of,
    dev_tools_marker_lines_of,
    guest_rust_toolchain_lines_of,
};
use git_policy_cli_container_tests::remote_prepare_downloaded_release_constants::{
    RENTED_GIT_LFS_RELEASE,
    RENTED_GIT_RELEASE,
    RENTED_OPENSSH_RELEASE,
};
use git_policy_cli_container_tests::remote_prepare_gate_prepare_script::gate_preparation_script_of;
use git_policy_cli_container_tests::remote_prepare_machine_constants::{
    NEXTEST_DOWNLOAD_URL,
    RENTED_PODMAN_RELEASE,
    RUSTUP_INIT_RELEASE,
};
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
use git_policy_cli_container_tests::remote_prepare_prepare_script::prepare_script_of;
use git_policy_cli_container_tests::remote_prepare_release_types::RentedMachinePins;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use tempfile::TempDir;

/// What:
///  `World` holds one disposable scratch root,
///  its stand-in programs and call log.
/// Why:
///  Every shell scenario runs against its own folder and records the programs it starts.
struct World {
    _scratch: TempDir,
    root: PathBuf,
    programs: PathBuf,
    calls: PathBuf,
    pins: RentedMachinePins,
}

/// What:
///  `wanted_releases` returns every tool marker line the scripts read and its wanted release.
/// Why:
///  A matching marker names every release;
///  a guard scenario changes one of these lines.
fn wanted_releases(pins: &RentedMachinePins) -> Vec<(String, String)> {
    return vec![
        (String::from("git"), String::from(RENTED_GIT_RELEASE)),
        (
            String::from("git-lfs"),
            String::from(RENTED_GIT_LFS_RELEASE),
        ),
        (
            String::from("openssh"),
            String::from(RENTED_OPENSSH_RELEASE),
        ),
        (String::from("pnpm"), pins.pnpm.release.clone()),
        (String::from("pants"), pins.pants.release.clone()),
        (String::from("node"), pins.node.release.clone()),
        (
            String::from("monochromatic-lint"),
            pins.lint.release.clone(),
        ),
        (String::from("cargo-nextest"), pins.nextest.clone()),
        (String::from("rust"), pins.rust.clone()),
        (
            String::from("rustup-init"),
            String::from(RUSTUP_INIT_RELEASE),
        ),
        (String::from("podman"), String::from(RENTED_PODMAN_RELEASE)),
    ];
}

/// What:
///  `marker_text` renders one intact marker file with the given release lines.
/// Why:
///  The shell validates the digest line and every key=value line before trusting it.
fn marker_text(releases: &[(String, String)]) -> String {
    let mut text: String = String::from("digest=0123456789abcdef0123456789abcdef\n");
    for (name, release) in releases {
        text.push_str(format!("{name}={release}\n").as_str());
    }
    text.push_str("packages=acl bc\n");
    return text;
}

/// What:
///  `write_program` writes an executable stand-in script.
/// Why:
///  The shell resolves each stand-in from its private search path or its literal prefix.
fn write_program(
    path: &Path,
    text: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("program parent is made");
    }
    fs::write(path, text).expect("program writes");
    let mut mode = fs::metadata(path).expect("program metadata").permissions();
    mode.set_mode(0o700);
    fs::set_permissions(path, mode).expect("program is executable");
}

/// What:
///  `log_program` returns a stand-in that logs its name and arguments and exits zero.
/// Why:
///  Each assertion reads the call log to see whether an installer or image tool ran.
fn log_program(
    name: &str,
    calls: &Path,
) -> String {
    return format!(
        "#!/bin/sh\nprintf '%s %s\\n' '{name}' \"$*\" >> '{}'\nexit 0\n",
        calls.to_string_lossy()
    );
}

/// What:
///  `write_image_tree` writes executable stand-ins for every tool the image holds.
/// Why:
///  A marker match links these files,
///  and their calls prove which tool and Rust homes were used.
fn write_image_tree(world: &World) {
    let image = world.root.join("opt/mvm-dev-tools");
    let tools: [&str; 16] = [
        "git/bin/git",
        "git-lfs/git-lfs",
        "openssh/sbin/sshd",
        "node/bin/node",
        "node/bin/npm",
        "node/bin/npx",
        "pnpm/pnpm",
        "pants/pants",
        "linter/monochromatic-lint",
        "cargo-nextest/cargo-nextest",
        "podman/podman-linux-amd64/usr/local/bin/podman",
        "rustup-cargo/bin/rustup",
        "rustup/toolchains/PLACEHOLDER/bin/cargo",
        "rustup/toolchains/PLACEHOLDER/bin/rustc",
        "rustup/toolchains/PLACEHOLDER/bin/cargo-clippy",
        "rustup/toolchains/PLACEHOLDER/bin/clippy-driver",
    ];
    for relative in tools {
        let path_relative: String = relative.replace(
            "PLACEHOLDER",
            format!("{}-x86_64-unknown-linux-gnu", world.pins.rust).as_str(),
        );
        let tool_name: String = Path::new(&path_relative)
            .file_name()
            .expect("tool name")
            .to_string_lossy()
            .into_owned();
        let text: String = format!(
            "#!/bin/sh\nprintf '%s %s CARGO_HOME=%s RUSTUP_HOME=%s\\n' '{tool_name}' \"$*\" \"${{CARGO_HOME}}\" \"${{RUSTUP_HOME}}\" >> '{}'\nexit 0\n",
            world.calls.to_string_lossy()
        );
        write_program(image.join(path_relative).as_path(), text.as_str());
    }
}

/// What:
///  `write_stand_ins` writes every external program and source tree the scripts can reach.
/// Why:
///  No scenario touches a real tool,
///  archive,
///  package manager or machine path.
fn write_stand_ins(world: &World) {
    let programs = world.programs.as_path();
    for name in [
        "git",
        "git-lfs",
        "pnpm",
        "pants",
        "node",
        "monochromatic-lint",
        "podman",
        "crun",
        "cargo",
        "rustc",
        "rustup",
        "sshd",
    ] {
        write_program(
            programs.join(name).as_path(),
            log_program(name, world.calls.as_path()).as_str(),
        );
    }
    let missing_packages_file: String = world
        .root
        .join("var/lib/dpkg/missing.packages")
        .to_string_lossy()
        .into_owned();
    write_program(
        programs.join("dpkg-query").as_path(),
        format!(
            "#!/bin/sh\nprintf 'dpkg-query %s\\n' \"$*\" >> '{calls}'\nif test -f '{missing}' && grep --fixed-strings --line-regexp --quiet -- \"$2\" '{missing}'; then printf 'un  %s\\n' \"$2\"; else printf 'ii  %s installed\\n' \"$2\"; fi\n",
            calls = world.calls.to_string_lossy(),
            missing = missing_packages_file,
        )
        .as_str(),
    );
    write_program(
        programs.join("apt-get").as_path(),
        log_program("apt-get", world.calls.as_path()).as_str(),
    );
    for name in [
        "chown",
        "systemctl",
        "timeout",
        "mountpoint",
        "mandb",
        "uname",
        "nproc",
    ] {
        let text: String = if name == "uname" {
            String::from("#!/bin/sh\nprintf '6.8.0-test\\n'\n")
        } else if name == "nproc" {
            String::from("#!/bin/sh\nprintf '4\\n'\n")
        } else {
            String::from("#!/bin/sh\nexit 0\n")
        };
        write_program(programs.join(name).as_path(), text.as_str());
    }
    write_program(
        programs.join("sha256sum").as_path(),
        String::from("#!/bin/sh\ncat > /dev/null\nexit 0\n").as_str(),
    );
    write_program(
        programs.join("curl").as_path(),
        format!(
            "#!/bin/sh\nprintf 'curl %s\\n' \"$*\" >> '{calls}'\nout=\nprev=\nfor arg in \"$@\"; do if test \"$prev\" = --output; then out=\"$arg\"; fi; prev=\"$arg\"; done\ncase \"$*\" in *rustup-init*) printf '%s\\n' '#!/bin/sh' 'exit 0' > \"$out\" ;; *) printf 'downloaded\\n' > \"$out\" ;; esac\nexit 0\n",
            calls = world.calls.to_string_lossy()
        )
        .as_str(),
    );
    write_program(
        programs.join("tar").as_path(),
        format!(
            "#!/bin/sh\nprintf 'tar %s\\n' \"$*\" >> '{calls}'\nfile=\ndir=\nprev=\nfor arg in \"$@\"; do if test \"$prev\" = --file; then file=\"$arg\"; fi; if test \"$prev\" = --directory; then dir=\"$arg\"; fi; prev=\"$arg\"; done\nif test -n \"$dir\"; then mkdir --parents \"$dir\"; fi\ncase \"$file\" in *pnpm*) if test -n \"$dir\"; then printf '#!/bin/sh\\nexit 0\\n' > \"$dir/pnpm\"; chmod 0755 \"$dir/pnpm\"; fi ;; *monochromatic-lint*) if test -n \"$dir\"; then printf '#!/bin/sh\\nexit 0\\n' > \"$dir/monochromatic-lint\"; chmod 0755 \"$dir/monochromatic-lint\"; fi ;; *podman-static*) mkdir --parents \"$dir/podman-linux-amd64/usr/local/bin\" \"$dir/podman-linux-amd64/etc/containers\"; printf '#!/bin/sh\\nexit 0\\n' > \"$dir/podman-linux-amd64/usr/local/bin/podman\"; for name in seccomp.json policy.json registries.conf storage.conf containers.conf; do printf '%s\\n' content > \"$dir/podman-linux-amd64/etc/containers/$name\"; done ;; esac\nexit 0\n",
            calls = world.calls.to_string_lossy()
        )
        .as_str(),
    );
    write_program(
        programs.join("make").as_path(),
        format!(
            "#!/bin/sh\nprintf 'make %s\\n' \"$*\" >> '{calls}'\nprefix=\nfor arg in \"$@\"; do case \"$arg\" in prefix=*) prefix=\"${{arg#prefix=}}\" ;; esac; done\ncase \" $* \" in *\" install \"*) if test -n \"$prefix\"; then mkdir --parents \"$prefix/bin\"; cp --force '{git}' \"$prefix/bin/git\"; chmod 0755 \"$prefix/bin/git\"; fi ;; esac\nexit 0\n",
            calls = world.calls.to_string_lossy(),
            git = programs.join("git").to_string_lossy()
        )
        .as_str(),
    );
    let openssh_dir = world
        .root
        .join(format!("root/openssh-{RENTED_OPENSSH_RELEASE}"));
    fs::create_dir_all(openssh_dir.as_path()).expect("openssh source dir");
    write_program(
        openssh_dir.join("configure").as_path(),
        format!(
            "#!/bin/sh\nprintf 'configure %s\\n' \"$*\" >> '{}'\nprefix=\nfor arg in \"$@\"; do case \"$arg\" in --prefix=*) prefix=\"${{arg#--prefix=}}\" ;; esac; done\nif test -n \"$prefix\"; then mkdir --parents \"$prefix/sbin\"; printf '#!/bin/sh\\nexit 0\\n' > \"$prefix/sbin/sshd\"; chmod 0755 \"$prefix/sbin/sshd\"; fi\nexit 0\n",
            world.calls.to_string_lossy()
        )
        .as_str(),
    );
    let git_dir = world.root.join(format!("root/git-{RENTED_GIT_RELEASE}"));
    fs::create_dir_all(git_dir.as_path()).expect("git source dir");
    let git_lfs_file = world
        .root
        .join(format!("root/git-lfs-{RENTED_GIT_LFS_RELEASE}/git-lfs"));
    write_program(git_lfs_file.as_path(), "#!/bin/sh\nexit 0\n");
}

/// What:
///  `new_world` makes the scratch root,
///  stand-in programs and image files for one scenario.
/// Why:
///  Each scenario starts from an empty machine root with its own marker.
fn new_world(prefix: &str) -> World {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("dev-tools-marker-shell-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base");
    let scratch = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder");
    let root: PathBuf = scratch.path().join("rootfs");
    let programs: PathBuf = scratch.path().join("programs");
    let calls: PathBuf = scratch.path().join("calls.log");
    for relative in [
        "opt/mvm-dev-tools",
        "home/ubuntu",
        "root",
        "usr/bin",
        "usr/sbin",
        "usr/local/bin",
        "usr/local/sbin",
        "usr/local/lib",
        "usr/share",
        "etc",
        "bin",
        "proc/sys/kernel",
        "var/lib/dpkg",
    ] {
        fs::create_dir_all(root.join(relative).as_path()).expect("fixture root dir");
    }
    fs::write(root.join("proc/filesystems").as_path(), "nodev\tbtrfs\n").expect("filesystems file");
    fs::write(root.join("bin/bash").as_path(), "#!/bin/sh\nexit 0\n").expect("bash stand-in");
    write_program(root.join("bin/sh").as_path(), "#!/bin/sh\nexit 0\n");
    fs::write(calls.as_path(), "").expect("call log");
    fs::create_dir_all(programs.as_path()).expect("programs folder");
    let pins: RentedMachinePins = repository_rented_machine_pins().expect("repository pins");
    let world: World = World {
        _scratch: scratch,
        root,
        programs,
        calls,
        pins,
    };
    write_image_tree(&world);
    write_stand_ins(&world);
    write_program(
        world.root.join("usr/sbin/sshd").as_path(),
        log_program("sshd", world.calls.as_path()).as_str(),
    );
    return world;
}

/// What:
///  `replace_path_token` replaces a path only at a shell token boundary.
/// Why:
///  A source path inside the image tree,
///  such as its `usr/local` or `etc` child,
///  must not be mistaken for a machine path.
fn replace_path_token(
    text: &mut String,
    from: &str,
    placeholder: &str,
) {
    let mut result: String = String::with_capacity(text.len());
    let mut index: usize = 0;
    while index < text.len() {
        if text[index..].starts_with(from) {
            let at_boundary: bool = index == 0 || {
                let previous: char = text[..index].chars().next_back().expect("previous char");
                !previous.is_ascii_alphanumeric()
                    && !matches!(previous, '/' | '.' | '_' | '-' | '\u{1}')
            };
            if at_boundary {
                result.push_str(placeholder);
                index += from.len();
                continue;
            }
        }
        let current: char = text[index..].chars().next().expect("current char");
        result.push(current);
        index += current.len_utf8();
    }
    *text = result;
}

/// What:
///  `rewrite_paths` moves every absolute machine path in a generated script under the scratch root.
/// Why:
///  The generated shell runs unchanged except for the paths,
///  so no real machine folder is written.
fn rewrite_paths(
    script: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let replacements: [(&str, String); 19] = [
        (
            "/opt/mvm-dev-tools",
            format!("{root_text}/opt/mvm-dev-tools"),
        ),
        ("/home/ubuntu", format!("{root_text}/home/ubuntu")),
        ("/opt/git-lfs", format!("{root_text}/opt/git-lfs")),
        ("/opt/openssh", format!("{root_text}/opt/openssh")),
        ("/opt/git", format!("{root_text}/opt/git")),
        (
            "/opt/podman-static",
            format!("{root_text}/opt/podman-static"),
        ),
        (
            "/opt/btrfs-modules",
            format!("{root_text}/opt/btrfs-modules"),
        ),
        ("/usr/local", format!("{root_text}/usr/local")),
        ("/usr/share", format!("{root_text}/usr/share")),
        ("/usr/sbin", format!("{root_text}/usr/sbin")),
        ("/usr/bin", format!("{root_text}/usr/bin")),
        ("/usr/", format!("{root_text}/usr/")),
        ("/etc", format!("{root_text}/etc")),
        ("/proc/filesystems", format!("{root_text}/proc/filesystems")),
        (
            "/proc/sys/kernel/apparmor_restrict_unprivileged_userns",
            format!("{root_text}/proc/sys/kernel/apparmor_restrict_unprivileged_userns"),
        ),
        (
            "/var/lib/dpkg/lock-frontend",
            format!("{root_text}/var/lib/dpkg/lock-frontend"),
        ),
        ("/root", format!("{root_text}/root")),
        ("/bin/sh", format!("{root_text}/bin/sh")),
        ("/bin/bash", format!("{root_text}/bin/bash")),
    ];
    let mut text: String = script.to_owned();
    for (index, (from, _to)) in replacements.iter().enumerate() {
        replace_path_token(&mut text, from, format!("\u{1}{index}\u{1}").as_str());
    }
    for (index, (_from, to)) in replacements.iter().enumerate() {
        text = text.replace(format!("\u{1}{index}\u{1}").as_str(), to.as_str());
    }
    return text;
}

/// What:
///  `run_script` runs one rewritten script through sh with the stand-in programs first.
/// Why:
///  The returned status and streams expose any branch that failed or printed an unexpected line.
fn run_script(
    world: &World,
    script: &str,
) -> (i32, String, String) {
    let rewritten: String = rewrite_paths(script, world.root.as_path());
    let path_value: String = format!(
        "{}:{}",
        world.programs.to_string_lossy(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = Command::new("sh")
        .arg("-c")
        .arg(rewritten.as_str())
        .env("PATH", path_value)
        .env("HOME", world.root.join("home/ubuntu"))
        .output()
        .expect("sh starts");
    return (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
    );
}

/// What:
///  `write_marker` writes the intact marker under the scenario's image root.
/// Why:
///  The generated shell reads this marker at its configured absolute path.
fn write_marker(
    world: &World,
    releases: &[(String, String)],
) {
    let marker: PathBuf = world.root.join("opt/mvm-dev-tools/manifest");
    fs::write(marker.as_path(), marker_text(releases)).expect("marker writes");
    let man_page: PathBuf = world.root.join("usr/local/share/man/man1/git-merge.1");
    fs::create_dir_all(man_page.parent().expect("man page parent")).expect("man page folder");
    fs::write(man_page.as_path(), "git merge manual page\n").expect("image man page writes");
    let containers = [
        ("etc/containers/policy.json", "policy"),
        ("etc/containers/registries.conf", "registries"),
        ("etc/containers/storage.conf", "storage"),
        ("etc/containers/containers.conf", "containers"),
        ("usr/share/containers/seccomp.json", "seccomp"),
    ];
    for (relative, content) in containers {
        let path: PathBuf = world.root.join(relative);
        fs::create_dir_all(path.parent().expect("container config parent")).expect("config folder");
        fs::write(path.as_path(), content).expect("image container config writes");
    }
}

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
    assert!(!calls.contains("curl "), "no download ran: {calls}");
    assert!(!calls.contains("tar "), "no archive extract ran: {calls}");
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
            "used from image: packages git git-lfs pnpm pants openssh rust cargo-nextest"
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
        stdout.contains("used from image: git git-lfs pnpm pants openssh rust cargo-nextest"),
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
        stdout.contains("installed: git git-lfs pnpm pants openssh rust cargo-nextest"),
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
    assert!(!calls.contains("curl "), "no download ran: {calls}");
    assert!(!calls.contains("tar "), "no archive extract ran: {calls}");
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
            world.root.join("home/ubuntu/git-policy-cli-rented/pants"),
            image.join("pants"),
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
    assert!(stdout.contains("used from image: podman node pnpm pants monochromatic-lint"));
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
        world.pins.pants.tarball_url.as_str(),
    ] {
        assert!(
            calls.contains(needle),
            "missing install of {needle}: {calls}"
        );
    }
    assert!(stdout.contains("found none"), "{stdout}");
    assert!(
        stdout.contains("installed: podman node pnpm pants monochromatic-lint"),
        "{stdout}"
    );
}

#[test]
fn gate_preparation_installs_each_tool_when_marker_names_another_release() {
    let tool_cases: [(&str, &str); 5] = [
        ("podman", "podman-static"),
        ("node", "node.tar.gz"),
        ("pnpm", "pnpm.tar.gz"),
        ("pants", "pants."),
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
            "pants" => world.pins.pants.tarball_url.clone(),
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
