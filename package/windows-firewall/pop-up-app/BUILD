# Pants task definitions for this package.
# The window is Windows only; the pure logic tests run on this Linux host.
# Windows checks run here only when the host has the MinGW GNU target toolchain, and the
# release executable is built in a container or on Windows (see README.md).

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/windows-firewall/pop-up-app:lock:generate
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

# task //package/windows-firewall/pop-up-app:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["check", "--locked", "--release", "--target", "x86_64-pc-windows-gnu"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../rule-core-rust/Cargo.lock", "../rule-core-rust/Cargo.toml", "../rule-core-rust/LICENSES/**", "../rule-core-rust/README.md", "../rule-core-rust/src/**", "../rule-core-rust/testdata/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

# task //package/windows-firewall/pop-up-app:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_lint_step_0",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--target", "x86_64-pc-windows-gnu", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../rule-core-rust/Cargo.lock", "../rule-core-rust/Cargo.toml", "../rule-core-rust/LICENSES/**", "../rule-core-rust/README.md", "../rule-core-rust/src/**", "../rule-core-rust/testdata/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../rule-core-rust/Cargo.lock", "../rule-core-rust/Cargo.toml", "../rule-core-rust/LICENSES/**", "../rule-core-rust/README.md", "../rule-core-rust/src/**", "../rule-core-rust/testdata/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

# task //package/windows-firewall/pop-up-app:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--target", "x86_64-pc-windows-gnu", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../rule-core-rust/Cargo.lock", "../rule-core-rust/Cargo.toml", "../rule-core-rust/LICENSES/**", "../rule-core-rust/README.md", "../rule-core-rust/src/**", "../rule-core-rust/testdata/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

# task //package/windows-firewall/pop-up-app:buildAndLint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:cargo",
    args=["check", "--locked", "--release", "--target", "x86_64-pc-windows-gnu"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../rule-core-rust/Cargo.lock", "../rule-core-rust/Cargo.toml", "../rule-core-rust/LICENSES/**", "../rule-core-rust/README.md", "../rule-core-rust/src/**", "../rule-core-rust/testdata/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--target", "x86_64-pc-windows-gnu", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../rule-core-rust/Cargo.lock", "../rule-core-rust/Cargo.toml", "../rule-core-rust/LICENSES/**", "../rule-core-rust/README.md", "../rule-core-rust/src/**", "../rule-core-rust/testdata/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../rule-core-rust/Cargo.lock", "../rule-core-rust/Cargo.toml", "../rule-core-rust/LICENSES/**", "../rule-core-rust/README.md", "../rule-core-rust/src/**", "../rule-core-rust/testdata/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

# task //package/windows-firewall/pop-up-app:test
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../rule-core-rust/Cargo.lock", "../rule-core-rust/Cargo.toml", "../rule-core-rust/LICENSES/**", "../rule-core-rust/README.md", "../rule-core-rust/src/**", "../rule-core-rust/testdata/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

# task //package/windows-firewall/pop-up-app:format:rust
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

# task //package/windows-firewall/pop-up-app:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/windows-firewall/pop-up-app", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
