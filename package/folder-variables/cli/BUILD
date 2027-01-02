# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/folder-variables/cli:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "tests/**",
        "../../../.gitignore",
        "../../../pants.toml",
        "../../jsonc-edit/core-rust/Cargo.lock",
        "../../jsonc-edit/core-rust/Cargo.toml",
        "../../jsonc-edit/core-rust/LICENSES/**",
        "../../jsonc-edit/core-rust/README.md",
        "../../jsonc-edit/core-rust/src/**",
        "../../pattern-for-the-whole-text/core-rust/Cargo.lock",
        "../../pattern-for-the-whole-text/core-rust/Cargo.toml",
        "../../pattern-for-the-whole-text/core-rust/LICENSES/**",
        "../../pattern-for-the-whole-text/core-rust/README.md",
        "../../pattern-for-the-whole-text/core-rust/src/**",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.lock",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.toml",
        "../../putting-a-hook-into-every-shell/core-rust/LICENSES/**",
        "../../putting-a-hook-into-every-shell/core-rust/README.md",
        "../../putting-a-hook-into-every-shell/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/folder-variables/cli:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint",
    runnable="//:cargo",
    args=["check", "--all-targets"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "tests/**",
        "../../../.gitignore",
        "../../../pants.toml",
        "../../jsonc-edit/core-rust/Cargo.lock",
        "../../jsonc-edit/core-rust/Cargo.toml",
        "../../jsonc-edit/core-rust/LICENSES/**",
        "../../jsonc-edit/core-rust/README.md",
        "../../jsonc-edit/core-rust/src/**",
        "../../pattern-for-the-whole-text/core-rust/Cargo.lock",
        "../../pattern-for-the-whole-text/core-rust/Cargo.toml",
        "../../pattern-for-the-whole-text/core-rust/LICENSES/**",
        "../../pattern-for-the-whole-text/core-rust/README.md",
        "../../pattern-for-the-whole-text/core-rust/src/**",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.lock",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.toml",
        "../../putting-a-hook-into-every-shell/core-rust/LICENSES/**",
        "../../putting-a-hook-into-every-shell/core-rust/README.md",
        "../../putting-a-hook-into-every-shell/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/folder-variables/cli:lint.clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--release", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "tests/**",
        "../../../.gitignore",
        "../../../pants.toml",
        "../../jsonc-edit/core-rust/Cargo.lock",
        "../../jsonc-edit/core-rust/Cargo.toml",
        "../../jsonc-edit/core-rust/LICENSES/**",
        "../../jsonc-edit/core-rust/README.md",
        "../../jsonc-edit/core-rust/src/**",
        "../../pattern-for-the-whole-text/core-rust/Cargo.lock",
        "../../pattern-for-the-whole-text/core-rust/Cargo.toml",
        "../../pattern-for-the-whole-text/core-rust/LICENSES/**",
        "../../pattern-for-the-whole-text/core-rust/README.md",
        "../../pattern-for-the-whole-text/core-rust/src/**",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.lock",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.toml",
        "../../putting-a-hook-into-every-shell/core-rust/LICENSES/**",
        "../../putting-a-hook-into-every-shell/core-rust/README.md",
        "../../putting-a-hook-into-every-shell/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/folder-variables/cli:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "tests/**",
        "../../../.gitignore",
        "../../../pants.toml",
        "../../jsonc-edit/core-rust/Cargo.lock",
        "../../jsonc-edit/core-rust/Cargo.toml",
        "../../jsonc-edit/core-rust/LICENSES/**",
        "../../jsonc-edit/core-rust/README.md",
        "../../jsonc-edit/core-rust/src/**",
        "../../pattern-for-the-whole-text/core-rust/Cargo.lock",
        "../../pattern-for-the-whole-text/core-rust/Cargo.toml",
        "../../pattern-for-the-whole-text/core-rust/LICENSES/**",
        "../../pattern-for-the-whole-text/core-rust/README.md",
        "../../pattern-for-the-whole-text/core-rust/src/**",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.lock",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.toml",
        "../../putting-a-hook-into-every-shell/core-rust/LICENSES/**",
        "../../putting-a-hook-into-every-shell/core-rust/README.md",
        "../../putting-a-hook-into-every-shell/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/folder-variables/cli:test:speed
# Workspace: Cargo reads and writes its target folder and records it in the checkout
# The speed tests on the optimised program a user gets, for the builds that are handed out; test runs them too.
adhoc_tool(
    name="test.speed",
    runnable="//:cargo",
    args=[
        "nextest",
        "run",
        "--release",
        "--test",
        "how_long_a_cd_check_takes",
        "--test",
        "how_long_an_unchanged_prompt_check_takes",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "tests/**",
        "../../../.gitignore",
        "../../../pants.toml",
        "../../jsonc-edit/core-rust/Cargo.lock",
        "../../jsonc-edit/core-rust/Cargo.toml",
        "../../jsonc-edit/core-rust/LICENSES/**",
        "../../jsonc-edit/core-rust/README.md",
        "../../jsonc-edit/core-rust/src/**",
        "../../pattern-for-the-whole-text/core-rust/Cargo.lock",
        "../../pattern-for-the-whole-text/core-rust/Cargo.toml",
        "../../pattern-for-the-whole-text/core-rust/LICENSES/**",
        "../../pattern-for-the-whole-text/core-rust/README.md",
        "../../pattern-for-the-whole-text/core-rust/src/**",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.lock",
        "../../putting-a-hook-into-every-shell/core-rust/Cargo.toml",
        "../../putting-a-hook-into-every-shell/core-rust/LICENSES/**",
        "../../putting-a-hook-into-every-shell/core-rust/README.md",
        "../../putting-a-hook-into-every-shell/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/folder-variables/cli:format.rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
run_shell_command(
    name="format.rust",
    command="exec cargo fmt \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/folder-variables/cli:format.rust.check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/folder-variables/cli",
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

# task //package/folder-variables/cli:release
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release",
    command="exec node ../../crate-release/cli/bin/dispatch-release.ts --crate monochromatic-folder-variables \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/folder-variables/cli:release:wait
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release.wait",
    command="exec node ../../crate-release/cli/bin/await-release.ts --crate monochromatic-folder-variables --asset-template '{crate}-{version}-x86_64-unknown-linux-gnu.tar.gz' --asset-template '{crate}-{version}-aarch64-unknown-linux-gnu.tar.gz' --asset-template '{crate}-{version}-x86_64-unknown-linux-musl.tar.gz' --asset-template '{crate}-{version}-aarch64-unknown-linux-musl.tar.gz' --asset-template '{crate}-{version}-sha256sums.txt' \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["jsonc-edit/core-rust", "pattern-for-the-whole-text/core-rust", "putting-a-hook-into-every-shell/core-rust"], for_own_checks=["speed-comparison-in-turns/core-rust", "test-harness/empty-home-rust"])
check_clippy()
check_rustfmt()
check_nextest()
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
