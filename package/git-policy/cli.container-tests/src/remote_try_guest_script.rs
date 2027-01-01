//! The guest script one try call runs on the rented machine.

/// Import the quoting of one word for the machine's `sh`,
/// because the words of test names come from the caller.
use crate::guest_script_script_text::shell_quote;
/// Import the lines of the tests function that runs btrfs controls on the machine's folder.
use crate::remote_try_guest_script_btrfs::tests_function_lines_of;
/// Import the package checks a caller added for changed files.
use crate::remote_try_package_checks::{
    PackageCheck,
    WRAPPER_PACKAGE,
};
/// Import the step a caller asked for,
/// which decides whether the script runs the tests step with a btrfs folder.
use crate::remote_try_reds::TryStep;

/// The sidecar packages a whole try's own loop already runs Clippy over.
const SIDECAR_PACKAGES: &[&str] = &[
    "package/git-policy/cli.bench",
    "package/git-policy/cli.fuzz",
    "package/git-policy/cli.mutation",
];
/// The wrapper test package a try always fetches.
const CONTAINER_TESTS_PACKAGE: &str = "package/git-policy/cli.container-tests";
/// The end-to-end test package a try always fetches.
const E2E_PACKAGE: &str = "package/git-policy/cli.e2e";
/// The bytes a shell word may hold without quoting.
const SAFE_SHELL_WORD_BYTES: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-./:=,+@%";

/// Whether a step runs the wrapper's tests and so may run controls that need Btrfs.
fn runs_wrapper_tests(step: &TryStep) -> bool {
    return matches!(step, TryStep::Tests(_) | TryStep::Whole);
}

/// Whether a step checks the packages of changed files.
fn checks_changed_packages(step: &TryStep) -> bool {
    return matches!(step, TryStep::Compile | TryStep::Whole);
}

/// Whether one package is a sidecar a whole try's own loop checks.
fn is_sidecar_package(package: &str) -> bool {
    return SIDECAR_PACKAGES.contains(&package);
}

/// One shell word,
/// quoted only when it carries a byte a shell would read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellWordOf = (word: string) => /^[\w./:=,+@%-]+$/.test(word) ? word : shellQuote(word);
/// ```
fn shell_word_of(word: &str) -> String {
    if word.is_empty() {
        return shell_quote(word);
    }
    for byte in word.as_bytes() {
        if !SAFE_SHELL_WORD_BYTES.contains(byte) {
            return shell_quote(word);
        }
    }
    return word.to_owned();
}

/// One cargo argument list as shell words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cargoArgumentsLineOf = (args: string[]) => args.map(shellWordOf).join(' ');
/// ```
fn cargo_arguments_line_of(args: &[String]) -> String {
    // What: the quoted words found so far.
    // Why:  each Cargo argument stays one shell word.
    let mut words: Vec<String> = Vec::new();
    for argument in args {
        words.push(shell_word_of(argument.as_str()));
    }
    return words.join(" ");
}

/// The changed package checks one step runs,
/// each package once,
/// the wrapper left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function extraChecksOf(step: TryStep, checks: PackageCheck[]): PackageCheck[]
/// ```
fn extra_checks_of<'a>(
    step: &TryStep,
    checks: &'a [PackageCheck],
) -> Vec<&'a PackageCheck> {
    if !checks_changed_packages(step) {
        return Vec::new();
    }
    // What: the package names already kept.
    // Why:  a package is checked once even when two changed files name it.
    let mut seen: Vec<&str> = Vec::new();
    // What: the checks kept for this step.
    // Why:  the caller prints each package's line once.
    let mut kept: Vec<&'a PackageCheck> = Vec::new();
    for check in checks {
        if check.package == WRAPPER_PACKAGE || seen.contains(&check.package.as_str()) {
            continue;
        }
        seen.push(check.package.as_str());
        kept.push(check);
    }
    return kept;
}

/// The shell line that runs one package's format check and prints its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const formatLineOf = (pkg: string) => `cargo fmt --manifest-path ${pkg}/Cargo.toml -- --check ...`;
/// ```
fn package_format_line_of(package: &str) -> String {
    return format!(
        "cargo fmt --manifest-path {package}/Cargo.toml -- --check > /tmp/fmt.log 2>&1; s=$?; echo \"FMT $s {package}\"; clean /tmp/fmt.log | grep -aE '^Diff in' | cut -c1-200 | head -n 8"
    );
}

/// The shell lines that run one package's Clippy commands and print its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clippyLinesOf = (check: PackageCheck) => [...check.clippyCommands.map(run), `echo "CLIPPY $s ${check.package}"`];
/// ```
fn package_clippy_lines_of(check: &PackageCheck) -> Vec<String> {
    // What: the lines of this package's Clippy check.
    // Why:  its commands share one status line naming the package.
    let mut lines: Vec<String> = vec![String::from("s=0")];
    for args in &check.clippy_commands {
        // What: the cargo command line run inside the package folder as the machine's account.
        // Why:  the build files stay owned by that account.
        let script: String = format!(
            "cd /root/mvm-run-commit/repository/{} && exec \"$@\"",
            check.package
        );
        lines.push(format!(
            "as_a_person bash -c {} person cargo {} > /tmp/l.log 2>&1; c=$?; if [ $c -ne 0 ] && [ $s -eq 0 ]; then s=$c; fi; clean /tmp/l.log | grep -aE '^(error|warning)(\\[|:)' -A9 | head -n 60",
            shell_quote(script.as_str()),
            cargo_arguments_line_of(args.as_slice())
        ));
    }
    lines.push(format!("echo \"CLIPPY $s {}\"", check.package));
    return lines;
}

/// The shell line that fetches the changed packages the base fetch loop did not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function extraFetchLineOf(step: TryStep, checks: PackageCheck[]): string | undefined
/// ```
fn extra_fetch_line_of(
    step: &TryStep,
    checks: &[&PackageCheck],
) -> Option<String> {
    // What: the packages the base fetch loop already names.
    // Why:  a package fetched twice need not be fetched again.
    let mut fetched: Vec<String> = vec![
        String::from(WRAPPER_PACKAGE),
        String::from(CONTAINER_TESTS_PACKAGE),
        String::from(E2E_PACKAGE),
    ];
    if matches!(step, TryStep::Siblings | TryStep::Whole) {
        for sidecar in SIDECAR_PACKAGES {
            fetched.push(String::from(*sidecar));
        }
    }
    // What: the changed packages the base loop does not fetch.
    // Why:  each changed package's locked dependencies are read before its check.
    let mut missing: Vec<String> = Vec::new();
    for check in checks {
        if !fetched.contains(&check.package) && !missing.contains(&check.package) {
            missing.push(check.package.clone());
        }
    }
    if missing.is_empty() {
        return None;
    }
    // What: the named packages as shell words.
    // Why:  the loop reads each folder as one word.
    let mut words: Vec<String> = Vec::new();
    for package in &missing {
        words.push(shell_word_of(package.as_str()));
    }
    return Some(format!(
        "for d in {}; do cargo fetch --locked --manifest-path \"$d/Cargo.toml\" > /tmp/fetch.log 2>&1; s=$?; echo \"FETCH $s $d\"; done",
        words.join(" ")
    ));
}

/// The shell function that runs the changed package checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedChecksLinesOf(step: TryStep, checks: PackageCheck[]): string[]
/// ```
fn changed_checks_lines_of(
    step: &TryStep,
    checks: &[&PackageCheck],
) -> Vec<String> {
    // What: the lines of the `changed_checks` shell function.
    // Why:  `compile` and `whole` call it once after the wrapper Clippy run.
    let mut lines: Vec<String> = vec![String::from("changed_checks() {")];
    for check in checks {
        lines.push(format!(
            "  {}",
            package_format_line_of(check.package.as_str())
        ));
    }
    for clippy_check in checks {
        if matches!(step, TryStep::Whole) && is_sidecar_package(clippy_check.package.as_str()) {
            continue;
        }
        for line in package_clippy_lines_of(clippy_check) {
            lines.push(format!("  {line}"));
        }
    }
    lines.push(String::from("}"));
    return lines;
}

/// The fixed guest lines before the step case,
/// keeping the old scratch script's user,
/// ownership and Git setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = setupLinesOf(step, checks);
/// ```
fn setup_lines(
    step: &TryStep,
    checks: &[&PackageCheck],
) -> Vec<String> {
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
            "mkdir -p /opt/lfs-3.7.1 && curl -fsSL -o /opt/lfs-3.7.1/t.tgz https://github.com/git-lfs/git-lfs/releases/download/v3.7.1/git-lfs-linux-amd64-v3.7.1.tar.gz && echo '1c0b6ee5200ca708c5cebebb18fdeb0e1c98f1af5c1a9cba205a4c0ab5a5ec08  /opt/lfs-3.7.1/t.tgz' | sha256sum -c - && tar -xzf /opt/lfs-3.7.1/t.tgz -C /opt/lfs-3.7.1 --strip-components=1 && /opt/lfs-3.7.1/git-lfs version && export PATH=/opt/lfs-3.7.1:$PATH",
        ),
        String::from(
            r#"lg_probe() { as_a_person cargo nextest run --locked --offline --features test-only-switches --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail --failure-output final -E 'test(lg_probe_3_7_1_login_refusal_typed_and_service)' > /tmp/g.log 2>&1; s=$?; echo "PROBE $s"; clean /tmp/g.log; }"#,
        ),
        String::from(
            r#"clippy() { s=0; as_a_person cargo clippy --locked --offline --all-targets -- -D warnings > /tmp/c.log 2>&1; c=$?; if [ $c -ne 0 ]; then s=$c; fi; clean /tmp/c.log | grep -aE '^(error|warning)' -A9 | grep -avE '^(warning: build failed|--)' | head -n 140; as_a_person cargo clippy --locked --offline --tests --features test-only-switches -- -D warnings > /tmp/c2.log 2>&1; c=$?; if [ $c -ne 0 ]; then s=$c; fi; clean /tmp/c2.log | grep -aE '^(error|warning)' -A9 | grep -avE '^(warning: build failed|--)' | head -n 140; if [ $s -eq 0 ]; then echo "CLIPPY $s"; else echo "CLIPPY $s $P/cli"; fi; }"#,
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
            "others() { for c in cli.fuzz cli.bench cli.mutation; do (cd /root/mvm-run-commit/repository/$P/$c && cargo clippy --all-targets --locked --offline -- -D warnings) > /tmp/l.log 2>&1; s=$?; echo \"CLIPPY $s $c\"; clean /tmp/l.log | grep -aE '^(error|warning)(\\[|:)' -A9 | head -n 60; done; (cd /root/mvm-run-commit/repository/$P/cli.fuzz && cargo nextest run --locked --no-fail-fast --no-tests=fail --status-level fail --final-status-level fail) > /tmp/g.log 2>&1; s=$?; echo \"TESTS $s cli.fuzz\"; clean /tmp/g.log; }",
        ),
        String::from(
            r#"cargo fmt --manifest-path $P/cli/Cargo.toml -- --check > /tmp/fmt.log 2>&1; s=$?; if [ $s -eq 0 ]; then echo "FMT $s"; else echo "FMT $s $P/cli"; fi; clean /tmp/fmt.log | grep -aE '^Diff in' | cut -c1-200 | head -n 8"#,
        ),
        String::from(
            "F=\"cli cli.container-tests cli.e2e\"; case \"$1\" in whole|siblings) F=\"$F cli.fuzz cli.bench cli.mutation\" ;; esac; for c in $F; do cargo fetch --locked --manifest-path $P/$c/Cargo.toml > /tmp/fetch.log 2>&1; s=$?; echo \"FETCH $s $c\"; done",
        ),
    ]);
    if let Some(fetch_line) = extra_fetch_line_of(step, checks) {
        lines.push(fetch_line);
    }
    if !checks.is_empty() {
        lines.extend(changed_checks_lines_of(step, checks));
    }
    if runs_wrapper_tests(step) {
        lines.extend(tests_function_lines_of());
    }
    return lines;
}

/// The step case lines,
/// matching the scratch script's four steps.
fn step_lines(include_changed_checks: bool) -> Vec<String> {
    // What: the changed package calls when the step runs them.
    // Why:  a wrapper-only try names no such function.
    let changed_calls: &str = if include_changed_checks {
        "; changed_checks"
    } else {
        ""
    };
    return vec![
        format!(
            "case \"$1\" in compile) lg_probe; clippy{changed_calls} ;; siblings) back; others ;; tests) shift; tests \"$@\" ;; container-tests) shift; container_tests \"$@\" ;; whole) tests; clippy{changed_calls}; container_tests; back; for c in cli.container-tests cli.e2e; do pants --no-pantsd export-codegen //$P/$c:lint.types > /tmp/l.log 2>&1; s=$?; echo \"TYPES $s $c\"; done; others ;; esac"
        ),
        String::from("echo \"END 0\""),
    ];
}

/// Build the whole guest script for one step and its test words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = guestScriptOf(step);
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
    package_checks: &[PackageCheck],
) -> String {
    let extra_checks: Vec<&PackageCheck> = extra_checks_of(step, package_checks);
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
    let mut quoted: Vec<String> = Vec::new();
    for word in &step_words {
        quoted.push(shell_quote(word.as_str()));
    }
    lines.push(format!("set -- {}", quoted.join(" ")));
    lines.extend(setup_lines(step, extra_checks.as_slice()));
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
    lines.extend(step_lines(!extra_checks.is_empty()));
    return lines.join("\n");
}
