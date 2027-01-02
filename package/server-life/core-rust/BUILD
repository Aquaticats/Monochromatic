# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

rust_reads = [
    "Cargo.lock",
    "Cargo.toml",
    "LICENSES/**",
    "README.md",
    "src/**",
    "tests/**",
    "../../../.gitignore",
    "../../../clippy.toml",
    "../../../oxlint.config.ts",
    "../../../rustfmt.toml",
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
    "../../connection-between-a-client-and-its-server/core-rust/Cargo.lock",
    "../../connection-between-a-client-and-its-server/core-rust/Cargo.toml",
    "../../connection-between-a-client-and-its-server/core-rust/LICENSES/**",
    "../../connection-between-a-client-and-its-server/core-rust/README.md",
    "../../connection-between-a-client-and-its-server/core-rust/src/**",
    "../../disposable-test-folders/core-rust/Cargo.lock",
    "../../disposable-test-folders/core-rust/Cargo.toml",
    "../../disposable-test-folders/core-rust/LICENSES/**",
    "../../disposable-test-folders/core-rust/README.md",
    "../../disposable-test-folders/core-rust/layout-allow-list/**",
    "../../disposable-test-folders/core-rust/src/**",
    "../../parallel-work-within-a-budget/core-rust/Cargo.lock",
    "../../parallel-work-within-a-budget/core-rust/Cargo.toml",
    "../../parallel-work-within-a-budget/core-rust/LICENSES/**",
    "../../parallel-work-within-a-budget/core-rust/README.md",
    "../../parallel-work-within-a-budget/core-rust/layout-allow-list/**",
    "../../parallel-work-within-a-budget/core-rust/src/**",
    "../../starting-and-watching-programs/core-rust/Cargo.lock",
    "../../starting-and-watching-programs/core-rust/Cargo.toml",
    "../../starting-and-watching-programs/core-rust/LICENSES/**",
    "../../starting-and-watching-programs/core-rust/README.md",
    "../../starting-and-watching-programs/core-rust/layout-allow-list/**",
    "../../starting-and-watching-programs/core-rust/src/**",
    "../../test-harness/empty-home-rust/Cargo.lock",
    "../../test-harness/empty-home-rust/Cargo.toml",
    "../../test-harness/empty-home-rust/LICENSES/**",
    "../../test-harness/empty-home-rust/README.md",
    "../../test-harness/empty-home-rust/src/**",
    "../../logger/core/src/**",
    "../../test-harness/core-expect/src/disk-work.ts",
    "../../test-harness/core/src/allowances-beside-the-once-rule.ts",
    "../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts",
    "../../test-harness/core/src/count-disk-work-in-a-trace.ts",
    "../../test-harness/core/src/count-disk-work-of-a-run.ts",
    "../../test-harness/core/src/disk-work-of-system-calls.data.ts",
    "../../test-harness/core/src/expect-disk-work-of-a-run.ts",
    "../../test-harness/core/src/read-one-line-of-strace.ts",
    "../../test-harness/core/src/scratch-root.ts",
]

# task //package/server-life/core-rust:lock:generate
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

# task //package/server-life/core-rust:build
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

# task //package/server-life/core-rust:lint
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

# task //package/server-life/core-rust:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:cargo",
    args=["check", "--locked", "--all-targets"],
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

# task //package/server-life/core-rust:lint:clippy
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

# task //package/server-life/core-rust:buildAndLint:types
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

# task //package/server-life/core-rust:format:rust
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

# task //package/server-life/core-rust:format:rust:check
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

# task //package/server-life/core-rust:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--offline", "--success-output=final"],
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
package_reads(packages=["connection-between-a-client-and-its-server/core-rust", "starting-and-watching-programs/core-rust"], for_own_checks=["disposable-test-folders/core-rust", "parallel-work-within-a-budget/core-rust", "test-harness/a-server-always-takes-connections-rust", "test-harness/empty-home-rust"], files_of=["logger/core", "test-harness/core", "test-harness/core-expect"])
check_clippy()
check_rustfmt()
check_nextest(sees=["RUSTUP_TOOLCHAIN"])
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
