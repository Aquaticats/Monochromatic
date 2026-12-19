# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/pnpm-shadow/cli:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pnpm-shadow/cli:build:debug
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build.debug",
    runnable="//:cargo",
    args=["build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pnpm-shadow/cli:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint",
    runnable="//:cargo",
    args=["check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pnpm-shadow/cli:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--release", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pnpm-shadow/cli:format:clippy
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.clippy",
    runnable="//:cargo",
    args=["clippy", "--fix", "--allow-dirty", "--allow-staged"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pnpm-shadow/cli:format:rust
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

# task //package/pnpm-shadow/cli:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pnpm-shadow/cli:package
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="package",
    runnable="//:cargo",
    args=["package"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pnpm-shadow/cli:publish:dry-run
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="publish.dry-run",
    runnable="//:cargo",
    args=["publish", "--dry-run"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/pnpm-shadow/cli:publish
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="publish",
    runnable="//:cargo",
    args=["publish"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/pnpm-shadow/cli:release
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="release",
    runnable="//:node",
    args=["../../crate-release/cli/bin/dispatch-release.ts", "--crate", "monochromatic-pnpm-shadow"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/pnpm-shadow/cli:release:wait
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="release.wait",
    runnable="//:node",
    args=["../../crate-release/cli/bin/await-release.ts", "--crate", "monochromatic-pnpm-shadow", "--asset-template", "{crate}-{version}-x86_64-unknown-linux-gnu.tar.gz", "--asset-template", "{crate}-{version}-aarch64-unknown-linux-gnu.tar.gz", "--asset-template", "{crate}-{version}-x86_64-unknown-linux-musl.tar.gz", "--asset-template", "{crate}-{version}-aarch64-unknown-linux-musl.tar.gz", "--asset-template", "{crate}-{version}-sha256sums.txt"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../catalog-specifier/core-rust/Cargo.lock", "../../catalog-specifier/core-rust/Cargo.toml", "../../catalog-specifier/core-rust/LICENSES/**", "../../catalog-specifier/core-rust/README.md", "../../catalog-specifier/core-rust/fixtures/**", "../../catalog-specifier/core-rust/src/**", "../../jsonc-edit/core-rust/Cargo.lock", "../../jsonc-edit/core-rust/Cargo.toml", "../../jsonc-edit/core-rust/LICENSES/**", "../../jsonc-edit/core-rust/README.md", "../../jsonc-edit/core-rust/fixtures/**", "../../jsonc-edit/core-rust/package.json", "../../jsonc-edit/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)
