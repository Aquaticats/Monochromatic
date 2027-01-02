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
    "../../connection-between-a-client-and-its-server/core-rust/Cargo.lock",
    "../../connection-between-a-client-and-its-server/core-rust/Cargo.toml",
    "../../connection-between-a-client-and-its-server/core-rust/LICENSES/**",
    "../../connection-between-a-client-and-its-server/core-rust/README.md",
    "../../connection-between-a-client-and-its-server/core-rust/src/**",
    "../../mvm/dev-tools-recipe/src/**",
    "../../mvm/dev-tools-recipe/package.json",
    "../../test-harness/empty-home-rust/Cargo.lock",
    "../../test-harness/empty-home-rust/Cargo.toml",
    "../../test-harness/empty-home-rust/LICENSES/**",
    "../../test-harness/empty-home-rust/README.md",
    "../../test-harness/empty-home-rust/src/**",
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

# task //package/machine-image-recipe/core-rust:lock:generate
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

# task //package/machine-image-recipe/core-rust:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--locked", "--offline", "--release"],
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

# task //package/machine-image-recipe/core-rust:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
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
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/machine-image-recipe/core-rust:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:cargo",
    args=["check", "--all-targets", "--locked", "--offline"],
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

# task //package/machine-image-recipe/core-rust:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--locked", "--offline", "--", "-D", "warnings"],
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

# task //package/machine-image-recipe/core-rust:lint:monochromatic-lint
# The repository linter over this package.
adhoc_tool(
    name="lint.monochromatic-lint",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts",
        "package/machine-image-recipe/core-rust",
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

# task //package/machine-image-recipe/core-rust:buildAndLint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="buildAndLint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":build", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/machine-image-recipe/core-rust:format:rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/machine-image-recipe/core-rust",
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

# task //package/machine-image-recipe/core-rust:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/machine-image-recipe/core-rust",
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

# task //package/machine-image-recipe/core-rust:test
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

# Forward nextest filters to a single package when running focused checks.
run_shell_command(
    name="test.selected",
    command="exec cargo nextest run --locked --offline \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)
