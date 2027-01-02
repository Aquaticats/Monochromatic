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
        "package/git-policy/cli.container-tests",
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

# task //package/git-policy/cli.container-tests:format:rust
# The script is the one definition of both targets, so what this writes the check accepts.
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/git-policy/cli.container-tests",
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

# task //package/git-policy/cli.container-tests:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/git-policy/cli.container-tests",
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
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":format.rust.check",
        "//package/git-policy/cli:native.build",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "../../git-policy/cli.e2e/Cargo.toml",
        "../../git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service/catalog.json",
        "../../git-policy/cli.fuzz/**",
        "../../mvm/cli/src/backend/gcloud/find-machine.ts",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# The wrapper's unit gate checks the live manifest, release job and both registries.
adhoc_tool(
    name="test.release-bins",
    runnable="//:cargo",
    args=[
        "nextest",
        "run",
        "--locked",
        "--offline",
        "--test",
        "the_release_lists_name_the_same_executables",
    ],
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

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["fs-path/core-rust", "git-policy/cli", "git-policy/rented-try", "javascript-text/core-rust", "mutation-test/cli-cargo-mutants", "starting-and-watching-programs/core-rust", "waits-logs-and-checksums/core-rust"], for_own_checks=["test-harness/empty-home-rust"], files_of=["git-policy/cli.e2e", "git-policy/cli.fuzz", "mvm/cli"])
check_clippy()
check_rustfmt()
check("check.lint.monochromatic-lint", "node package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts package/git-policy/cli.container-tests", workdir="/")
check("check.test", "cargo nextest run --locked --offline", needs=["//package/git-policy/cli:native.build"])
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
