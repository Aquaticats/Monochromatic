//! What:
//! Starts one bounded rootless container whose systemd user manager is its own,
//! copies the built podman-shadow and this test binary into it,
//! and runs the contained scenarios as the container's test user.
//! Why:
//! Rule MHX forbids any test from starting a service manager on this computer;
//! the container carries its own manager and leaves this account's units and folders alone.

/// Import the process-environment module.
use std::env;
/// Import the owned path type.
use std::path::PathBuf;
/// Import the child command,
/// its exit status and its standard streams.
use std::process::{
    Command,
    Output,
    Stdio,
};
/// Import the wall clock that names the container.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the standard-input writer of the script handed to `podman exec --interactive tee`.
use std::io::Write;

/// The image of the container with systemd as its first process,
/// for a processor of the x86-64-v4 level.
const IMAGE_FOR_LEVEL_FOUR: &str = "docker.io/cachyos/cachyos-v4:latest";
/// The same for a processor of the level below it.
const IMAGE_FOR_LEVEL_THREE: &str = "docker.io/cachyos/cachyos-v3:latest";
/// The folder inside the container that holds the binaries and scratch files.
const CONTAINER_FOLDER: &str = "/opt/podman-shadow-tests";
/// The mounted binary path inside the container.
const CONTAINER_BINARY: &str = "/opt/podman-shadow-tests/podman-shadow";
/// The test binary path inside the container.
const CONTAINER_TEST_BINARY: &str = "/opt/podman-shadow-tests/test-binary";
/// The fake real podman script inside the container.
/// It answers an empty store,
/// records every call,
/// and can hold the first podman call of a pass or slow one of its calls through marker files.
const FAKE_PODMAN: &str = r#"#!/bin/sh
printf '%s\n' "$*" >> /tmp/fake-podman-calls
if [ "$1" = "info" ]; then
  printf '%s|%s\n' "${PODMAN_SHADOW_TEST_CALLER_VAR:-absent}" "${HOME:-nohome}" >> /tmp/fake-podman-env
fi
if [ -e /tmp/podman-pause-mode ] && [ "$1" = "info" ]; then
  sleep 2 &
  printf '%s\n' "$!" > /tmp/fake-pause-pid
  wait
fi
if [ -e /tmp/podman-slow-pass ] && [ "$1" = "images" ]; then
  sleep 2
fi
case "$*" in
  info*) echo /nowhere ;;
  images*|ps*|'volume ls'*) echo '[]' ;;
  *) echo fake-podman "$*" ;;
esac
"#;

/// A started container that is stopped and removed when the value goes out of scope.
struct Container {
    /// The name this test gave the container.
    name: String,
}

/// Runs one podman command and waits for it.
fn podman(arguments: &[&str]) -> Output {
    return Command::new("podman")
        .args(arguments)
        .output()
        .expect("start podman");
}

/// What:
///  `image` names the newest CachyOS image the processor of this machine runs.
/// Why:
///  GitHub hands out machines of both levels,
///  and the first program of the image for the newer level ends with an illegal instruction on the older one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const image = (): string => hasEveryFeatureOfLevelFour() ? IMAGE_FOR_LEVEL_FOUR : IMAGE_FOR_LEVEL_THREE;
/// ```
fn image() -> &'static str {
    // The five groups of instructions that level four adds to level three.
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f")
            && std::arch::is_x86_feature_detected!("avx512bw")
            && std::arch::is_x86_feature_detected!("avx512cd")
            && std::arch::is_x86_feature_detected!("avx512dq")
            && std::arch::is_x86_feature_detected!("avx512vl")
        {
            return IMAGE_FOR_LEVEL_FOUR;
        }
    }
    return IMAGE_FOR_LEVEL_THREE;
}

/// Runs one podman command and stops the test when it failed.
fn podman_ok(arguments: &[&str]) -> Output {
    let output: Output = podman(arguments);
    assert!(
        output.status.success(),
        "podman {} failed: {}{}",
        arguments.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    return output;
}

/// Writes one file inside the container through `tee` and standard input.
fn write_in_container(
    container: &Container,
    path: &str,
    text: &str,
) {
    let mut child = Command::new("podman")
        .args([
            "exec",
            "--interactive",
            container.name.as_str(),
            "tee",
            path,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("start tee in the container");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(text.as_bytes())
        .expect("write the file");
    let status = child.wait().expect("wait for tee");
    assert!(status.success(), "tee {path} failed");
}

/// The entry script that creates the container's test user and starts its system manager as first process.
fn entry_script() -> String {
    return [
        "mkdir -p /etc/systemd/user/dbus-broker.service.d /home/tester /run/user/1000 /opt/podman-shadow-tests",
        "printf '[Service]\\nType=notify\\nExecStart=\\nExecStart=/usr/bin/dbus-daemon --session --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only\\n' > /etc/systemd/user/dbus-broker.service.d/probe.conf",
        "printf 'tester:x:1000:1000::/home/tester:/bin/bash\\n' >> /etc/passwd",
        "printf 'tester:x:1000:\\n' >> /etc/group",
        "printf 'tester:!::0:::::\\n' >> /etc/shadow",
        "chown 1000:1000 /home/tester",
        "exec /usr/lib/systemd/systemd",
    ]
    .join("; ");
}

/// The setup script that starts the user manager of the container's test user and prepares its folders.
fn setup_script() -> String {
    return [
        "install -d -m 700 -o 1000 -g 1000 /run/user/1000",
        "runuser -u tester -- env HOME=/home/tester /usr/sbin/dbus-daemon --session --address=unix:path=/run/user/1000/bus --nofork --nopidfile --syslog-only --fork",
        "systemd-run --unit=user-manager-1000 --property=User=1000 --property=Group=1000 --property=Delegate=yes --property=DelegateSubgroup=init.scope --property=Slice=user-1000.slice --property=Environment=HOME=/home/tester --property=Environment=XDG_RUNTIME_DIR=/run/user/1000 --property=Environment=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus --property=Environment=PATH=/usr/local/bin:/usr/bin:/bin /usr/lib/systemd/systemd --user",
        "for i in $(seq 1 200); do [ -S /run/user/1000/systemd/private ] && break; sleep 0.05; done",
        "test -S /run/user/1000/systemd/private",
        "runuser -u tester -- env HOME=/home/tester XDG_RUNTIME_DIR=/run/user/1000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus systemctl --user --no-ask-password is-system-running --wait || true",
        "mkdir -p /opt/podman-shadow-tests/tmp",
        "chown -R 1000:1000 /opt/podman-shadow-tests /home/tester",
    ]
    .join("\n");
}

/// What:
/// `what_the_container_says` puts together what is known about a container that does not answer:
/// its state,
/// the answer of the last question to its system manager,
/// what its first process wrote,
/// and what the manager says when it starts once more with a terminal.
/// Why:
/// The container is removed when the test ends,
/// and on a machine of GitHub nobody can look at it afterwards.
/// A manager that ends at once writes its reason only to a terminal,
/// and with one it also starts the questions of a first boot,
/// so the test itself runs without.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whatTheContainerSays = (name: string, lastAnswer: string): string => [inspect(name), lastAnswer, logs(name), startWithATerminal()].join('\n');
/// ```
fn what_the_container_says(
    name: &str,
    last_answer: &Output,
) -> String {
    let both = |output: &Output| -> String {
        return format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    };
    let state: Output = podman(&["inspect", "--format", "{{json .State}}", name]);
    let logs: Output = podman(&["logs", "--tail", "60", name]);
    let mut words: Vec<&str> = vec![
        "run",
        "--rm",
        "--tty",
        "--timeout=10",
        "--systemd=always",
        "--cpus=1",
        "--memory=512m",
        "--pids-limit=256",
    ];
    words.extend(disk_weight_words());
    words.extend([
        "--http-proxy=false",
        "--network=none",
        "--security-opt",
        "label=disable",
        image(),
        "/usr/lib/systemd/systemd",
        "--log-target=console",
    ]);
    let with_a_terminal: Output = podman(&words);
    return format!(
        "state: {}\nlast answer: {}\nlog of the container:\n{}\nthe manager with a terminal:\n{}",
        both(&state).trim(),
        both(last_answer).trim(),
        both(&logs).trim(),
        both(&with_a_terminal).trim()
    );
}

/// What:
/// `disk_weight_words` is the option that gives a container the lowest disk weight,
/// or nothing on a machine that says it cannot set one.
/// Why:
/// Hosted runners and Namespace machines have no `io.weight`,
/// and `crun` starts no container that asks for it there.
/// Their jobs set `CONTAINER_LIMIT_DISK_WEIGHT=off`,
/// the switch of `package/container-limit/core`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const diskWeightWords = (): string[] => process.env.CONTAINER_LIMIT_DISK_WEIGHT === 'off' ? [] : ['--blkio-weight=10'];
/// ```
fn disk_weight_words() -> Vec<&'static str> {
    if std::env::var("CONTAINER_LIMIT_DISK_WEIGHT").as_deref() == Ok("off") {
        return Vec::new();
    }
    return vec!["--blkio-weight=10"];
}

/// Whether the first process of the container still runs.
fn is_running(name: &str) -> bool {
    let answer: Output = podman(&["inspect", "--format", "{{.State.Running}}", name]);
    return String::from_utf8_lossy(&answer.stdout).trim() == "true";
}

/// What:
/// `start_container` creates the container and waits for its system manager to answer.
/// It stops waiting when the container has ended.
/// Why:
/// A manager still starting cannot start the user manager of the test user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startContainer(name: string): Container { podmanRun(...); waitForSystemManager(); return { name }; }
/// ```
fn start_container(name: &str) -> Container {
    let entry: String = entry_script();
    let mut words: Vec<&str> = vec![
        "run",
        "--detach",
        "--name",
        name,
        "--systemd=always",
        "--cpus=2",
        "--memory=1g",
        "--pids-limit=512",
    ];
    words.extend(disk_weight_words());
    words.extend([
        "--http-proxy=false",
        "--network=none",
        "--security-opt",
        "label=disable",
        "--entrypoint",
        "/bin/sh",
        image(),
        "-c",
        entry.as_str(),
    ]);
    podman_ok(&words);
    let container: Container = Container {
        name: name.to_string(),
    };
    let mut tries: usize = 0;
    loop {
        let output: Output = podman(&["exec", name, "systemctl", "is-system-running"]);
        let state: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if state == "running" || state == "degraded" {
            return container;
        }
        tries += 1;
        assert!(
            tries < 300 && (!state.is_empty() || is_running(name)),
            "the container's system manager never came up\n{}",
            what_the_container_says(name, &output)
        );
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// Stops and removes the container of this test.
impl Drop for Container {
    fn drop(&mut self) {
        let _ = podman(&["stop", "--time", "10", self.name.as_str()]);
        let _ = podman(&["rm", "--force", self.name.as_str()]);
    }
}

/// What:
/// `run_the_scenarios_in_a_container` starts one container of this test,
/// copies the built binaries in,
/// and runs the contained test function as the test user.
/// Why:
/// This is the outer half of the one integration test,
/// so the package's own test task shows the automatic cleaning with a real user manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheScenariosInAContainer(): void { const container = startContainer(name); setup(container); copyBinaries(container); const status = podmanExecTest(container); assert(status === 0); }
/// ```
pub fn run_the_scenarios_in_a_container() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| return since.as_nanos())
        .unwrap_or(0);
    let name: String = format!(
        "podman-shadow-cleaning-tests-{}-{nanos}",
        std::process::id()
    );
    let container: Container = start_container(name.as_str());
    let setup: String = setup_script();
    podman_ok(&[
        "exec",
        container.name.as_str(),
        "bash",
        "-c",
        setup.as_str(),
    ]);
    let fake_path: &str = "/usr/bin/podman";
    write_in_container(&container, fake_path, FAKE_PODMAN);
    podman_ok(&["exec", container.name.as_str(), "chmod", "755", fake_path]);
    podman_ok(&[
        "exec",
        container.name.as_str(),
        "sh",
        "-c",
        "touch /tmp/fake-podman-calls && chown 1000:1000 /tmp/fake-podman-calls",
    ]);
    let test_binary: PathBuf = env::current_exe().expect("the test binary path");
    let shadow_binary: &str = env!("CARGO_BIN_EXE_podman-shadow");
    podman_ok(&[
        "cp",
        test_binary.to_str().expect("UTF-8 test binary path"),
        &format!("{}:{CONTAINER_TEST_BINARY}", container.name),
    ]);
    podman_ok(&[
        "cp",
        shadow_binary,
        &format!("{}:{CONTAINER_BINARY}", container.name),
    ]);
    podman_ok(&[
        "exec",
        container.name.as_str(),
        "chown",
        "-R",
        "1000:1000",
        CONTAINER_FOLDER,
    ]);
    let output: Output = podman(&[
        "exec",
        "--user",
        "1000",
        container.name.as_str(),
        "env",
        "HOME=/home/tester",
        "XDG_RUNTIME_DIR=/run/user/1000",
        "DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus",
        "PATH=/usr/local/bin:/usr/bin:/bin",
        "PODMAN_SHADOW_CONTAINED=1",
        "PODMAN_SHADOW_TEST_CALLER_VAR=only-the-caller",
        "PODMAN_SHADOW_BINARY=/opt/podman-shadow-tests/podman-shadow",
        "PODMAN_SHADOW_TEST_TMP=/opt/podman-shadow-tests/tmp",
        CONTAINER_TEST_BINARY,
        "automatic_cleaning_in_a_real_manager",
        "--exact",
        "--nocapture",
    ]);
    let text: String = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "the contained scenarios failed:\n{text}"
    );
}
