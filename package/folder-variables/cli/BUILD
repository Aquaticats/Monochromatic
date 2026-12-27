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
    args=["nextest", "run", "--release"],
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
