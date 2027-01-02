# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/putting-a-hook-into-every-shell/core-rust:build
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
        "../../time-growth-with-input-size/core-rust/Cargo.toml",
        "../../time-growth-with-input-size/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/putting-a-hook-into-every-shell/core-rust:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint",
    runnable="//:cargo",
    args=["check"],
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
        "../../time-growth-with-input-size/core-rust/Cargo.toml",
        "../../time-growth-with-input-size/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/putting-a-hook-into-every-shell/core-rust:lint.clippy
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
        "../../time-growth-with-input-size/core-rust/Cargo.toml",
        "../../time-growth-with-input-size/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/putting-a-hook-into-every-shell/core-rust:lint.clippy.windows
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy.windows",
    runnable="//:cargo",
    args=[
        "clippy",
        "--locked",
        "--all-targets",
        "--target",
        "x86_64-pc-windows-msvc",
        "--",
        "--deny",
        "warnings",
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
        "../../time-growth-with-input-size/core-rust/Cargo.toml",
        "../../time-growth-with-input-size/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/putting-a-hook-into-every-shell/core-rust:test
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
        "../../time-growth-with-input-size/core-rust/Cargo.toml",
        "../../time-growth-with-input-size/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/putting-a-hook-into-every-shell/core-rust:format.rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
run_shell_command(
    name="format.rust",
    command="exec cargo fmt \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/putting-a-hook-into-every-shell/core-rust:format.rust.check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/putting-a-hook-into-every-shell/core-rust",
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

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(for_own_checks=["test-harness/empty-home-rust", "time-growth-with-input-size/core-rust"])
check_clippy()
check_rustfmt()
check_nextest()
check("check.lint.clippy.windows", "cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- --deny warnings")
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
