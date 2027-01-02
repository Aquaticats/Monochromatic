# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/compose-from-slint/cli:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--locked", "--release"],
    execution_dependencies=[":sources", "//:gitignore", "//package/compose-from-slint/compose-support:sources"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/compose-from-slint/cli:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", "//package/compose-from-slint/compose-support:sources"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/compose-from-slint/cli:format:rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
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
    timeout=900,
    log_output=True,
)

# task //package/compose-from-slint/cli:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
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
    timeout=900,
    log_output=True,
)

# task //package/compose-from-slint/cli:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked"],
    execution_dependencies=[":sources", "//:gitignore", "//package/compose-from-slint/compose-support:sources"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "../../music-player/desktop-app/ui/**",
        "../../music-player/desktop-app/asset/icon.svg",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/compose-from-slint/cli:test:speed
# The speed test on the release build; test runs it too, and no release of this package runs it yet.
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.speed",
    runnable="//:cargo",
    args=["nextest", "run", "--release", "--locked", "--test", "how_fast_the_players_screens_are_written"],
    execution_dependencies=[":sources", "//:gitignore", "//package/compose-from-slint/compose-support:sources"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "../../music-player/desktop-app/ui/**",
        "../../music-player/desktop-app/asset/icon.svg",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(for_own_checks=["speed-comparison-in-turns/core-rust", "test-harness/empty-home-rust"], files_of=["music-player/desktop-app"])
check_clippy(needs=["//package/compose-from-slint/compose-support:sources"])
check_rustfmt()
check_nextest(needs=["//package/compose-from-slint/compose-support:sources"])
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
