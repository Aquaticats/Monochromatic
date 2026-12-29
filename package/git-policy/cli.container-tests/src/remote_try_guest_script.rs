//! The guest script one try call runs on the rented machine.

/// Import the quoting of one word for the machine's `sh`,
/// because the words of test names come from the caller.
use crate::guest_script_script_text::shell_quote;
/// Import the lines of the tests function that runs btrfs controls on the machine's folder.
use crate::remote_try_guest_script_btrfs::tests_function_lines_of;
/// Import the step a caller asked for,
/// which decides whether the script runs the tests step with a btrfs folder.
use crate::remote_try_reds::TryStep;
/// Import the package checks a caller added for changed files.
use crate::remote_try_package_checks::PackageCheck;

/// Whether a step runs the wrapper's tests and so may run controls that need Btrfs.
fn runs_wrapper_tests(step: &TryStep) -> bool {
    return matches!(step, TryStep::Tests(_) | TryStep::Whole);
}

/// The fixed guest lines before the step case,
/// keeping the old scratch script's user,
/// ownership and Git setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = setupLinesOf(step);
/// ```
fn setup_lines(step: &TryStep) -> Vec<String> {
    let as_a_person: &str = if runs_wrapper_tests(step) {
        "as_a_person() { runuser -u ubuntu -- env --unset=GIT_CONFIG_GLOBAL --unset=GIT_CONFIG_NOSYSTEM --unset=GIT_LFS_SKIP_SMUDGE HOME=/home/ubuntu CARGO_HOME=/root/.cargo RUSTUP_HOME=/root/.rustup PATH=\"$PATH\" CLI_GIT_TEST_ROOT=\"${try_test_root:-/home/ubuntu/git-tests}\" CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1 CLI_GIT_OPENSSH_DIRECTORY=\"${CLI_GIT_OPENSSH_DIRECTORY:-/opt/openssh}\" bash -c 'cd /root/mvm-run-commit/repository/package/git-policy/cli && exec \"$@\"' person \"$@\"; }"
    } else {
        "as_a_person() { runuser -u ubuntu -- env --unset=GIT_CONFIG_GLOBAL --unset=GIT_CONFIG_NOSYSTEM --unset=GIT_LFS_SKIP_SMUDGE HOME=/home/ubuntu CARGO_HOME=/root/.cargo RUSTUP_HOME=/root/.rustup PATH=\"$PATH\" CLI_GIT_TEST_ROOT=/home/ubuntu/git-tests CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1 CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1 CLI_GIT_OPENSSH_DIRECTORY=\"${CLI_GIT_OPENSSH_DIRECTORY:-/opt/openssh}\" bash -c 'cd /root/mvm-run-commit/repository/package/git-policy/cli && exec \"$@\"' person \"$@\"; }"
    };
    let mut lines: Vec<String> = vec![
        String::from("set -u"),
        String::from("cd /root/mvm-run-commit/repository || exit 1"),
        String::from("P=package/git-policy"),
        String::from("echo \"COMMIT $(git rev-parse --short HEAD)\""),
        String::from(as_a_person),
        String::from(
            "clean() { sed 's/\\x1b\\[[0-9;]*m//g' \"$1\" | grep -av 'File system loop found'; }",
        ),
        String::from(
            "clippy() { as_a_person cargo clippy --locked --all-targets --features test-only-switches -- -D warnings > /tmp/c.log 2>&1; s=$?; echo \"CLIPPY $s\"; clean /tmp/c.log | grep -aE '^(error|warning)' -A9 | grep -avE '^(warning: build failed|--)' | head -n 140; }",
        ),
    ];
    if !runs_wrapper_tests(step) {
        lines.push(String::from(
            "tests() { b=$(date +%s); as_a_person cargo nextest run --locked --features test-only-switches --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final \"$@\" > /tmp/g.log 2>&1; s=$?; echo \"TESTS $s after $(( $(date +%s) - b )) s\"; clean /tmp/g.log; }",
        ));
    }
    lines.extend(vec![
        String::from(
            "container_tests() { b=$(date +%s); as_a_person cargo run --locked --offline --quiet --manifest-path ../cli.container-tests/Cargo.toml --bin build_fresh -- > /tmp/b.log 2>&1; s=$?; if [ $s -ne 0 ]; then echo \"TESTS 1 after $(( $(date +%s) - b )) s cli.container-tests\"; clean /tmp/b.log; return; fi; as_a_person bash -c 'cd ../cli.container-tests && exec cargo nextest run --locked --offline --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final \"$@\"' person \"$@\" > /tmp/g.log 2>&1; s=$?; echo \"TESTS $s after $(( $(date +%s) - b )) s cli.container-tests\"; clean /tmp/g.log; }",
        ),
        String::from(
            "others() { for c in cli.fuzz cli.bench cli.mutation; do (cd /root/mvm-run-commit/repository/$P/$c && cargo clippy --locked --all-targets -- -D warnings) > /tmp/l.log 2>&1; s=$?; echo \"CLIPPY $s $c\"; clean /tmp/l.log | grep -aE '^(error|warning)(\\[|:)' -A9 | head -n 60; done; (cd /root/mvm-run-commit/repository/$P/cli.fuzz && cargo nextest run --locked --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail) > /tmp/g.log 2>&1; s=$?; echo \"TESTS $s cli.fuzz\"; clean /tmp/g.log; }",
        ),
        String::from(
            "cargo fmt --manifest-path $P/cli/Cargo.toml -- --check > /tmp/fmt.log 2>&1; s=$?; echo \"FMT $s\"; clean /tmp/fmt.log | grep -aE '^Diff in' | cut -c1-200 | head -n 8",
        ),
        String::from(
            "F=\"cli cli.container-tests cli.e2e\"; case \"$1\" in whole|siblings) F=\"$F cli.fuzz cli.bench cli.mutation\" ;; esac; for c in $F; do cargo fetch --locked --manifest-path $P/$c/Cargo.toml > /tmp/fetch.log 2>&1; s=$?; echo \"FETCH $s $c\"; done",
        ),
    ]);
    if runs_wrapper_tests(step) {
        lines.extend(tests_function_lines_of());
    }
    return lines;
}

/// The step case lines,
/// matching the scratch script's four steps.
fn step_lines() -> Vec<String> {
    return vec![
        String::from(
            "case \"$1\" in compile) clippy ;; siblings) back; others ;; tests) shift; tests \"$@\" ;; container-tests) shift; container_tests \"$@\" ;; whole) tests; clippy; container_tests; back; for c in cli.container-tests cli.e2e; do pants --no-pantsd export-codegen //$P/$c:lint.types > /tmp/l.log 2>&1; s=$?; echo \"TYPES $s $c\"; done; others ;; esac",
        ),
        String::from("echo \"END 0\""),
    ];
}

/// Build the whole guest script for one step and its test words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = guest_script_of(step);
/// ```
pub fn guest_script_of(step: &TryStep) -> String {
    return guest_script_with_packages_of(step, &[]);
}

/// Build the whole guest script for one step with checks of changed packages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = guestScriptWithPackagesOf(step, checks);
/// ```
pub fn guest_script_with_packages_of(
    step: &TryStep,
    _package_checks: &[PackageCheck],
) -> String {
    let mut lines: Vec<String> = Vec::new();
    let step_words: Vec<String> = match step {
        TryStep::Compile => vec![String::from("compile")],
        TryStep::Siblings => vec![String::from("siblings")],
        TryStep::Whole => vec![String::from("whole")],
        TryStep::ContainerTests(filters) => {
            let mut words: Vec<String> = vec![String::from("container-tests")];
            words.extend(filters.iter().cloned());
            words
        }
        TryStep::Tests(filters) => {
            let mut words: Vec<String> = vec![String::from("tests")];
            words.extend(filters.iter().cloned());
            words
        }
    };
    let quoted: Vec<String> = step_words
        .iter()
        .map(|word| return shell_quote(word.as_str()))
        .collect();
    lines.push(format!("set -- {}", quoted.join(" ")));
    lines.extend(setup_lines(step));
    lines.extend(vec![
        String::from("if ! id ubuntu > /dev/null 2>&1; then useradd --create-home ubuntu; fi"),
        String::from(
            "back() { chown -R root:root /root/mvm-run-commit /root/.cargo /root/.rustup 2>/dev/null; for d in \"${CARGO_BUILD_BUILD_DIR:-}\" \"${CARGO_TARGET_DIR:-}\"; do if [ -n \"$d\" ] && [ -d \"$d\" ]; then chown -R root:root \"$d\"; fi; done; }",
        ),
        String::from("trap back EXIT"),
        String::from(
            "for d in \"${CARGO_BUILD_BUILD_DIR:-}\" \"${CARGO_TARGET_DIR:-}\"; do if [ -n \"$d\" ]; then mkdir -p \"$d\"; chown -R ubuntu:ubuntu \"$d\"; fi; done",
        ),
        String::from("chmod a+rx /root"),
        String::from(
            "chown -R ubuntu:ubuntu /root/mvm-run-commit /root/.cargo /root/.rustup 2>/dev/null || true",
        ),
        String::from("mkdir -p /home/ubuntu/git-tests"),
        String::from("chown ubuntu:ubuntu /home/ubuntu/git-tests"),
        String::from("NEW_GIT=$(command -v git)"),
        String::from(
            "if [ \"$NEW_GIT\" != \"/usr/bin/git\" ]; then dpkg-divert --local --rename --add /usr/bin/git > /dev/null 2>&1 || true; ln -f \"$NEW_GIT\" /usr/bin/git 2> /dev/null || ln -sf \"$NEW_GIT\" /usr/bin/git; fi",
        ),
    ]);
    lines.extend(step_lines());
    return lines.join("\n");
}
