# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/file-manager/variant-qt:build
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bench/**", "build.rs", "monochromatic-lint.prerequisites.jsonc", "qml/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-qt:build:debug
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bench/**", "build.rs", "monochromatic-lint.prerequisites.jsonc", "qml/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-qt:lint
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bench/**", "build.rs", "monochromatic-lint.prerequisites.jsonc", "qml/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-qt:lint:clippy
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bench/**", "build.rs", "monochromatic-lint.prerequisites.jsonc", "qml/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-qt:format:clippy
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.clippy",
    runnable="//:cargo",
    args=["clippy", "--fix", "--allow-dirty", "--allow-staged", "--all-targets"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-qt:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/file-manager/variant-qt", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-qt:test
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bench/**", "build.rs", "monochromatic-lint.prerequisites.jsonc", "qml/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-qt:test:wayland
# Workspace: Cargo reads and writes its target folder and records it in the checkout; the test starts the built program
# in the nested compositor (package/nested-wayland-session/cli)
adhoc_tool(
    name="test.wayland",
    runnable="//:cargo",
    args=["nextest", "run", "--release", "--test", "the_built_qt_file_manager_opens_a_window_and_ends_when_it_is_closed", "--run-ignored", "ignored-only"],
    execution_dependencies=[":sources", "//:gitignore", "//package/nested-wayland-session/cli:build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bench/**", "build.rs", "monochromatic-lint.prerequisites.jsonc", "qml/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-qt:run
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="run",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\nconst waylandSession = process.env.WAYLAND_DISPLAY !== undefined || process.env.XDG_SESSION_TYPE === 'wayland'\nexecFileSync('cargo', ['build'], { stdio: 'inherit' })\nexecFileSync('./target/debug/monochromatic-file-manager-qt', [], {\n  stdio: 'inherit',\n  env: {\n    ...process.env,\n    ...(waylandSession ? { QT_QPA_PLATFORM: 'wayland' } : {}),\n  },\n})"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
    timeout=900,
    log_output=True,
)
