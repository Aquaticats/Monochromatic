# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/zfs/request-to-openzfs-kernel-device.fuzz:lock
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lock",
    runnable="//:cargo",
    args=["generate-lockfile", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device.fuzz:lock:members
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lock.members",
    runnable="//:cargo",
    args=["update", "--offline", "--workspace"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device.fuzz:list
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="list",
    runnable="//:cargo",
    args=["fuzz", "list", "--fuzz-dir", "."],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device.fuzz:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_lint.types_step_0",
    runnable="//:cargo",
    args=["check", "--all-targets", "--locked", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.types_step_1",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--locked", "--offline", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device.fuzz:buildAndLint:types
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:node",
    args=["bin/container.ts", "--build-only"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device.fuzz:build
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="build",
    runnable="//:node",
    args=["bin/container.ts", "--build-only"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device.fuzz:smoke
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="smoke",
    runnable="//:node",
    args=["bin/container.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "bin/**", "fuzz_targets/**", "package.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../request-to-openzfs-kernel-device/Cargo.lock", "../request-to-openzfs-kernel-device/Cargo.toml", "../request-to-openzfs-kernel-device/LICENSES/**", "../request-to-openzfs-kernel-device/PROVENANCE.md", "../request-to-openzfs-kernel-device/README.md", "../request-to-openzfs-kernel-device/build-gate-image.ts", "../request-to-openzfs-kernel-device/doc/**", "../request-to-openzfs-kernel-device/e2e/**", "../request-to-openzfs-kernel-device/gate-image-tag.ts", "../request-to-openzfs-kernel-device/gate.Containerfile", "../request-to-openzfs-kernel-device/pants-tasks.json", "../request-to-openzfs-kernel-device/src/**", "../request-to-openzfs-kernel-device/tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device.fuzz:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/zfs/request-to-openzfs-kernel-device.fuzz", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
