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

# The repository linter over this package. It fails on an error and prints warnings, because closures that a named
# function could replace are still warnings here.
adhoc_tool(
    name="lint.monochromatic-lint",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts",
        "package/git-policy/cli.e2e",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":lint.types",
        ":lint.clippy",
        ":lint.monochromatic-lint",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# task //package/git-policy/cli.e2e:format:rust
# The script is the one definition of both targets, so what this writes the check accepts.
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/git-policy/cli.e2e",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/git-policy/cli.e2e:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/git-policy/cli.e2e",
        "--check",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--offline"],
    execution_dependencies=[":sources", "//:gitignore", ":format.rust.check"],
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

# Run in a workspace so Podman sees the actual files compiled by Cargo.
run_shell_command(
    name="suite",
    command="exec target/debug/run_commit_suite \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    tags=["manual"],
)

# Keep the destination in the wrapper package so both consumers read the committed trace.
run_shell_command(
    name="mine",
    command="exec target/debug/mine_commit_shapes --repository ../../.. --output ../cli/e2e/commit-shape-trace.json \"$@\"",
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    tags=["manual"],
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["fs-path/core-rust", "git-policy/cli", "git-policy/cli.container-tests", "javascript-text/core-rust", "starting-and-watching-programs/core-rust", "waits-logs-and-checksums/core-rust"], for_own_checks=["test-harness/empty-home-rust"])
check_clippy()
check_rustfmt()
check_nextest()
check("check.lint.monochromatic-lint", "node package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts package/git-policy/cli.e2e", workdir="/")
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
