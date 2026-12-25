# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/system-monitor/app:build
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/system-monitor/app:lint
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/system-monitor/app:lint:types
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/system-monitor/app:buildAndLint:types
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/system-monitor/app:lint:clippy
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/system-monitor/app:format:rust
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

# task //package/system-monitor/app:format:rust:check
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

# task //package/system-monitor/app:test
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/system-monitor/app:test:wayland
# Workspace: Cargo reads and writes its target folder and records it in the checkout; the test starts the built program
# in the nested compositor (package/nested-wayland-session/cli)
adhoc_tool(
    name="test.wayland",
    runnable="//:cargo",
    args=["nextest", "run", "--test", "the_built_monitor_keeps_what_a_person_changed_when_its_window_is_closed", "--run-ignored", "ignored-only"],
    execution_dependencies=[":sources", "//:gitignore", "//package/nested-wayland-session/cli:build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "tests/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "ui/**", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/src/**", "../../mounted-volumes/core-rust/Cargo.lock", "../../mounted-volumes/core-rust/Cargo.toml", "../../mounted-volumes/core-rust/src/**", "../../zfs/request-to-openzfs-kernel-device/Cargo.lock", "../../zfs/request-to-openzfs-kernel-device/Cargo.toml", "../../zfs/request-to-openzfs-kernel-device/src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)
