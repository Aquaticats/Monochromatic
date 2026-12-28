//! What:
//!  A disposable scratch root with stand-in programs and a dev-tools marker,
//!  in which a generated rented-machine script runs with its absolute paths moved below the root.
//! Why:
//!  The marker's controls and the step order's controls run the same generated scripts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class World { /* scratch root, stand-ins, call log */ }
//! ```

use git_policy_cli_container_tests::remote_prepare_downloaded_release_constants::{
    RENTED_GIT_LFS_RELEASE,
    RENTED_GIT_RELEASE,
    RENTED_OPENSSH_RELEASE,
};
use git_policy_cli_container_tests::remote_prepare_machine_constants::{
    RENTED_PODMAN_RELEASE,
    RUSTUP_INIT_RELEASE,
};
use git_policy_cli_container_tests::remote_prepare_machine_pins::repository_rented_machine_pins;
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
pub struct World {
    pub _scratch: TempDir,
    pub root: PathBuf,
    pub programs: PathBuf,
    pub calls: PathBuf,
    pub pins: RentedMachinePins,
}

/// What:
///  `wanted_releases` returns every tool marker line the scripts read and its wanted release.
/// Why:
///  A matching marker names every release;
///  a guard scenario changes one of these lines.
pub fn wanted_releases(pins: &RentedMachinePins) -> Vec<(String, String)> {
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
        (String::from("pwsh"), pins.pwsh.release.clone()),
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
pub fn marker_text(releases: &[(String, String)]) -> String {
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
pub fn write_program(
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
pub fn log_program(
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
pub fn write_image_tree(world: &World) {
    let image = world.root.join("opt/mvm-dev-tools");
    let tools: [&str; 17] = [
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
        "pwsh/pwsh",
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
pub fn write_stand_ins(world: &World) {
    let programs = world.programs.as_path();
    for name in [
        "git",
        "git-lfs",
        "pnpm",
        "pants",
        "pwsh",
        "node",
        "monochromatic-lint",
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
    write_program(
        programs.join("podman-shadow").as_path(),
        format!(
            "#!/bin/sh\nprintf 'podman %s\\n' \"$*\" >> '{calls}'\ncase \"$0\" in *podman-shadow) if test \"$1\" = --version; then printf 'podman-shadow 0.1.0-test\\n'; else printf 'podman version 6.2.1\\n'; fi ;; *) if test \"$1\" = --version; then printf 'podman version 6.2.1\\n'; fi ;; esac\nexit 0\n",
            calls = world.calls.to_string_lossy()
        )
        .as_str(),
    );
    std::os::unix::fs::symlink(programs.join("podman-shadow"), programs.join("podman"))
        .expect("podman link");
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
            "#!/bin/sh\nprintf 'curl %s\\n' \"$*\" >> '{calls}'\nout=\nprev=\nfor arg in \"$@\"; do if test \"$prev\" = --output; then out=\"$arg\"; fi; prev=\"$arg\"; done\ncase \"$*\" in *api.github.com/repos/Aquaticats/Monochromatic/git/matching-refs/tags/*) printf '[\\n  {{\"ref\": \"refs/tags/monochromatic-podman-shadow-v0.1.0-test\"}}\\n]\\n' > \"$out\" ;; *monochromatic-podman-shadow*sha256sums.txt*) printf '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  monochromatic-podman-shadow-0.1.0-test-x86_64-unknown-linux-gnu.tar.gz\\n' > \"$out\" ;; *monochromatic-podman-shadow*.tar.gz) printf 'downloaded\\n' > \"$out\" ;; *rustup-init*) printf '%s\\n' '#!/bin/sh' 'exit 0' > \"$out\" ;; *) printf 'downloaded\\n' > \"$out\" ;; esac\nexit 0\n",
            calls = world.calls.to_string_lossy()
        )
        .as_str(),
    );
    write_program(
        programs.join("tar").as_path(),
        format!(
            "#!/bin/sh\nprintf 'tar %s\\n' \"$*\" >> '{calls}'\nfile=\ndir=\nprev=\nfor arg in \"$@\"; do if test \"$prev\" = --file; then file=\"$arg\"; fi; if test \"$prev\" = --directory; then dir=\"$arg\"; fi; prev=\"$arg\"; done\nif test -n \"$dir\"; then mkdir --parents \"$dir\"; fi\ncase \"$file\" in *podman-shadow*.tar.gz) if test -n \"$dir\"; then mkdir --parents \"$dir/monochromatic-podman-shadow-0.1.0-test-x86_64-unknown-linux-gnu\"; printf '#!/bin/sh\\nexit 0\\n' > \"$dir/monochromatic-podman-shadow-0.1.0-test-x86_64-unknown-linux-gnu/podman-shadow\"; chmod 0755 \"$dir/monochromatic-podman-shadow-0.1.0-test-x86_64-unknown-linux-gnu/podman-shadow\"; fi ;; *pwsh.tar.gz) if test -n \"$dir\"; then printf '#!/bin/sh\\nexit 0\\n' > \"$dir/pwsh\"; chmod 0755 \"$dir/pwsh\"; fi ;; *pnpm*) if test -n \"$dir\"; then printf '#!/bin/sh\\nexit 0\\n' > \"$dir/pnpm\"; chmod 0755 \"$dir/pnpm\"; fi ;; *monochromatic-lint*) if test -n \"$dir\"; then printf '#!/bin/sh\\nexit 0\\n' > \"$dir/monochromatic-lint\"; chmod 0755 \"$dir/monochromatic-lint\"; fi ;; *podman-static*) mkdir --parents \"$dir/podman-linux-amd64/usr/local/bin\" \"$dir/podman-linux-amd64/etc/containers\"; printf '#!/bin/sh\\nexit 0\\n' > \"$dir/podman-linux-amd64/usr/local/bin/podman\"; for name in seccomp.json policy.json registries.conf storage.conf containers.conf; do printf '%s\\n' content > \"$dir/podman-linux-amd64/etc/containers/$name\"; done ;; esac\nexit 0\n",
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
pub fn new_world(prefix: &str) -> World {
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
        "opt/pwsh",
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
pub fn replace_path_token(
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
pub fn rewrite_paths(
    script: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let replacements: [(&str, String); 20] = [
        (
            "/opt/mvm-dev-tools",
            format!("{root_text}/opt/mvm-dev-tools"),
        ),
        ("/home/ubuntu", format!("{root_text}/home/ubuntu")),
        ("/opt/pwsh", format!("{root_text}/opt/pwsh")),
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
pub fn run_script(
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
pub fn write_marker(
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
