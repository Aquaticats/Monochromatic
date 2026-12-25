# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/cargo-shadow/cli:build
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:build:debug
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build.debug",
    runnable="//:cargo",
    args=["build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:lint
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:lint:clippy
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:format:clippy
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

# task //package/cargo-shadow/cli:format:rust
# The script is the one definition of both targets, so what this writes the check accepts.
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/cargo-shadow/cli"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/cargo-shadow/cli", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# Run a named nextest selection. The test and test.push-check targets account for unavailable controls.
run_shell_command(
    name="test.filter",
    command="exec cargo nextest run --release --locked \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/cargo-shadow/cli:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:node",
    args=["bin/test-suite.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_SHADOW_TESTS_OWN_RUNTIME=1"],
    # 30 minutes: the release build and two degraded passes took 655 s here on 2026-12-19.
    timeout=1800,
    log_output=True,
)

# task //package/cargo-shadow/cli:test:push-check
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.push-check",
    runnable="//:node",
    args=["bin/test-suite.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":format.rust.check"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_SHADOW_PUSH_CHECK=1", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS"],
    # 30 minutes: the release build and two degraded passes took 655 s here on 2026-12-19.
    timeout=1800,
    log_output=True,
)

# task //package/cargo-shadow/cli:package
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="package",
    runnable="//:cargo",
    args=["package"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:publish:dry-run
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/cargo-shadow/cli:release
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release",
    command="exec node ../../crate-release/cli/bin/dispatch-release.ts --crate monochromatic-cargo-shadow \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/cargo-shadow/cli:release:wait
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release.wait",
    command="exec node ../../crate-release/cli/bin/await-release.ts --crate monochromatic-cargo-shadow --asset-template '{crate}-{version}-x86_64-unknown-linux-gnu.tar.gz' --asset-template '{crate}-{version}-aarch64-unknown-linux-gnu.tar.gz' --asset-template '{crate}-{version}-x86_64-unknown-linux-musl.tar.gz' --asset-template '{crate}-{version}-aarch64-unknown-linux-musl.tar.gz' --asset-template '{crate}-{version}-sha256sums.txt' \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/cargo-shadow/cli:publish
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/cargo-shadow/cli:test:prepare-archive
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.prepare-archive",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nimport { mkdirSync } from 'node:fs'\nmkdirSync('target/verification', { recursive: true })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:test:archive
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.archive",
    runnable="//:cargo",
    args=["nextest", "archive", "--release", "--locked", "--offline", "--all-targets", "--archive-file", "target/verification/cargo-shadow-tests.tar.zst"],
    execution_dependencies=[":sources", "//:gitignore", ":test.prepare-archive"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:test:replay
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.replay",
    runnable="//:cargo-nextest",
    args=["nextest", "run", "--archive-file", "target/verification/cargo-shadow-tests.tar.zst", "--workspace-remap", ".", "--no-fail-fast"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/cargo-shadow/cli:test:debug
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test.debug",
    runnable="//:cargo",
    args=["nextest", "run"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "doc/**", "src/**", "tests/**", "../../installing-a-user-unit/core-rust/Cargo.lock", "../../installing-a-user-unit/core-rust/Cargo.toml", "../../installing-a-user-unit/core-rust/LICENSES/**", "../../installing-a-user-unit/core-rust/README.md", "../../installing-a-user-unit/core-rust/src/**", "../../old-leftover-removal/core-rust/Cargo.lock", "../../old-leftover-removal/core-rust/Cargo.toml", "../../old-leftover-removal/core-rust/LICENSES/**", "../../old-leftover-removal/core-rust/README.md", "../../old-leftover-removal/core-rust/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../dependency-catalog/core-native/Cargo.lock", "../../dependency-catalog/core-native/Cargo.toml", "../../dependency-catalog/core-native/LICENSES/**", "../../dependency-catalog/core-native/README.md", "../../dependency-catalog/core-native/src/**", "../../dependency-catalog/core-native/tests/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
