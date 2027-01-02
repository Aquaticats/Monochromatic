# All consumers use the same regex crate and the same compiled template grammar.
files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

run_shell_command(
    name="release",
    command="exec node ../../crate-release/cli/bin/dispatch-release.ts --crate monochromatic-rewrite-template \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

run_shell_command(
    name="release.wait",
    command="exec node ../../crate-release/cli/bin/await-release.ts --crate monochromatic-rewrite-template \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--release"],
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
    args=["nextest", "run"],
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
    runnable="//:cargo",
    args=["check"],
    execution_dependencies=[":sources", "//:gitignore"],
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
    args=["clippy", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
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

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(for_own_checks=["test-harness/empty-home-rust"])
check_clippy()
check_rustfmt()
check_nextest()
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
