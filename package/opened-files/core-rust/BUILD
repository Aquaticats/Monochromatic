# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/opened-files/core-rust:build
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/opened-files/core-rust:lint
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/opened-files/core-rust:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_lint.types_step_0",
    runnable="//:cargo",
    args=["check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.types_step_1",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.types_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/opened-files/core-rust:buildAndLint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:cargo",
    args=["build", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_0", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/opened-files/core-rust:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/opened-files/core-rust:format:rust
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

# task //package/opened-files/core-rust:format:rust:check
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

# task //package/opened-files/core-rust:test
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "src/**", "../../time-growth-with-input-size/core-rust/Cargo.lock", "../../time-growth-with-input-size/core-rust/Cargo.toml", "../../time-growth-with-input-size/core-rust/LICENSES/**", "../../time-growth-with-input-size/core-rust/README.md", "../../time-growth-with-input-size/core-rust/src/**", "../../speed-comparison-in-turns/core-rust/Cargo.lock", "../../speed-comparison-in-turns/core-rust/Cargo.toml", "../../speed-comparison-in-turns/core-rust/LICENSES/**", "../../speed-comparison-in-turns/core-rust/README.md", "../../speed-comparison-in-turns/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
