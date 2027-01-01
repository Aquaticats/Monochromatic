# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# Files outside this package that its Cargo tasks read.
rust_reads = [
    "Cargo.lock",
    "Cargo.toml",
    "LICENSES/**",
    "README.md",
    "src/**",
    "tests/**",
    "../../machine-traces-in-text/core-rust/Cargo.lock",
    "../../machine-traces-in-text/core-rust/Cargo.toml",
    "../../machine-traces-in-text/core-rust/LICENSES/**",
    "../../machine-traces-in-text/core-rust/README.md",
    "../../machine-traces-in-text/core-rust/src/**",
    "../../quoting-a-word-for-every-shell/core-rust/Cargo.lock",
    "../../quoting-a-word-for-every-shell/core-rust/Cargo.toml",
    "../../quoting-a-word-for-every-shell/core-rust/LICENSES/**",
    "../../quoting-a-word-for-every-shell/core-rust/README.md",
    "../../quoting-a-word-for-every-shell/core-rust/src/**",
    "../../speed-comparison-in-turns/core-rust/Cargo.lock",
    "../../speed-comparison-in-turns/core-rust/Cargo.toml",
    "../../speed-comparison-in-turns/core-rust/LICENSES/**",
    "../../speed-comparison-in-turns/core-rust/README.md",
    "../../speed-comparison-in-turns/core-rust/src/**",
    "../../test-harness/empty-home-rust/Cargo.lock",
    "../../test-harness/empty-home-rust/Cargo.toml",
    "../../test-harness/empty-home-rust/LICENSES/**",
    "../../test-harness/empty-home-rust/README.md",
    "../../test-harness/empty-home-rust/src/**",
    "../cli/src/**",
    "../../../.gitignore",
    "../../../oxlint.config.ts",
    "../../../unit_test_exempt_packages.json",
    "../../../pnpm-lock.yaml",
    "../../../pnpm-workspace.yaml",
    "../../../.browserslistrc",
    "../../../browserslist-data.lock.json",
    "../../../chromapm.lock.json",
    "../../../chromapm.plan.jsonc",
    "../../../pants.toml",
    "../../config/oxlint/package.json",
    "../../config/oxlint/rolldown.node.config.ts",
    "../../config/oxlint/src/**",
    "../../config/oxlint/tsconfig.json",
    "../../oxlint-plugin/*/package.json",
    "../../oxlint-plugin/*/rolldown.node.config.ts",
    "../../oxlint-plugin/*/src/**",
    "../../oxlint-plugin/*/tsconfig.json",
]

# task //package/mvm/cli-rust:lock:generate
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="lock.generate",
    runnable="//:cargo",
    args=["generate-lockfile", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--locked", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_lint_step_0",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types", ":_lint_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:buildAndLint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:cargo",
    args=["build", "--locked", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="buildAndLint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:format:rust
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

# task //package/mvm/cli-rust:format:rust:check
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

# task //package/mvm/cli-rust:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--success-output=final", "--filterset", "not binary(/^how_fast_/)"],
    # The speed test runs with these until builds of this program are handed out and check its speed.
    execution_dependencies=[":sources", "//:gitignore", ":test.speed"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:test:speed
# Workspace: Cargo reads and writes its target folder and records it in the checkout
# This test measures what a user gets, so it is the only one compiled for release.
adhoc_tool(
    name="test.speed",
    runnable="//:cargo",
    args=["nextest", "run", "--release", "--locked", "--success-output=final", "--filterset", "binary(/^how_fast_/)"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"],
    timeout=900,
    log_output=True,
)
