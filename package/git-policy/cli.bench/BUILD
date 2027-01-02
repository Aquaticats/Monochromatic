# Each sidecar is a standalone Cargo workspace beside the Git wrapper.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# Both steps write Cargo.lock. Reading it in the execution dependencies makes Pants
# replay the seed copy after Cargo publishes its resolution, losing the new lock.
files(name="rust_lock_inputs", sources=["Cargo.toml", "src/**/*.rs", "tests/**/*.rs"])

# Seed with the Git wrapper versions before Cargo resolves this workspace.
adhoc_tool(
    name="lock.seed",
    runnable="//:cp",
    args=["../cli/Cargo.lock", "Cargo.lock"],
    execution_dependencies=[":rust_lock_inputs", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lock.subject",
    runnable="//:cargo",
    args=["update", "--workspace", "--offline"],
    execution_dependencies=[":rust_lock_inputs", "//:gitignore", ":lock.seed"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lock.members",
    runnable="//:cargo",
    args=["update", "--workspace", "--offline"],
    execution_dependencies=[":rust_lock_inputs", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--locked", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lint.types",
    runnable="//:cargo",
    args=["check", "--all-targets", "--locked", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="buildAndLint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":build", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--locked", "--offline", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types", ":lint.clippy"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="format.rust",
    runnable="//:cargo",
    args=["fmt"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="format.rust.check",
    runnable="//:cargo",
    args=["fmt", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# Forward nextest filters to a single package when running focused checks.
run_shell_command(
    name="test.selected",
    command="exec cargo nextest run --locked --offline \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# Forward the binary and fixture choices to the same program as the wrapper's native.perf task.
run_shell_command(
    name="measure",
    command="exec cargo run --locked --offline --quiet --bin measure_git -- \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["git-policy/cli", "javascript-text/core-rust", "starting-and-watching-programs/core-rust"], for_own_checks=["test-harness/empty-home-rust", "waits-logs-and-checksums/core-rust"])
check_clippy()
check_rustfmt()
check("check.test", "cargo nextest run --locked --offline")
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
