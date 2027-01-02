# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

rust_reads = [
    "Cargo.lock",
    "Cargo.toml",
    "LICENSES/**",
    "README.md",
    "src/**",
    "tests/**",
    "../../mvm/cli/src/**",
    "../../mvm/command-and-machine-rust/Cargo.lock",
    "../../mvm/command-and-machine-rust/Cargo.toml",
    "../../mvm/command-and-machine-rust/LICENSES/**",
    "../../mvm/command-and-machine-rust/README.md",
    "../../mvm/command-and-machine-rust/src/**",
    "../../test-harness/empty-home-rust/Cargo.lock",
    "../../test-harness/empty-home-rust/Cargo.toml",
    "../../test-harness/empty-home-rust/LICENSES/**",
    "../../test-harness/empty-home-rust/README.md",
    "../../test-harness/empty-home-rust/src/**",
    "../../time-growth-with-input-size/core-rust/Cargo.lock",
    "../../time-growth-with-input-size/core-rust/Cargo.toml",
    "../../time-growth-with-input-size/core-rust/LICENSES/**",
    "../../time-growth-with-input-size/core-rust/README.md",
    "../../time-growth-with-input-size/core-rust/src/**",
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

# task //package/run-commit/core-rust:lock:generate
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

# task //package/run-commit/core-rust:build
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

# task //package/run-commit/core-rust:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint",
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

# task //package/run-commit/core-rust:lint:types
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

# task //package/run-commit/core-rust:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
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

# task //package/run-commit/core-rust:buildAndLint:types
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

# task //package/run-commit/core-rust:format:rust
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

# task //package/run-commit/core-rust:format:rust:check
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

# task //package/run-commit/core-rust:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--success-output=final"],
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

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["javascript-text/core-rust", "mvm/command-and-machine-rust"], for_own_checks=["test-harness/empty-home-rust", "time-growth-with-input-size/core-rust"], files_of=["mvm/cli"])
check_clippy()
check_rustfmt()
check_nextest(sees=["RUSTUP_TOOLCHAIN"])
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
