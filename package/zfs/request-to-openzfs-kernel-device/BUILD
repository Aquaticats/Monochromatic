# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/zfs/request-to-openzfs-kernel-device:build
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:build:debug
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:lint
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_lint.types_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types.crate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.types_step_1",
    runnable="//:tsrs",
    args=["--noEmit", "--project", "tsconfig.json"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:buildAndLint:types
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:lint:types:crate
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_lint.types.crate_step_0",
    runnable="//:cargo",
    args=["check"],
    execution_dependencies=[":sources", "//:gitignore", ":format.rust.check"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.types.crate_step_1",
    runnable="//:cargo",
    args=["clippy", "--release", "--all-targets", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.types.crate_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint.types.crate",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.types.crate_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:lint:types:tooling
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types.tooling",
    runnable="//:tsrs",
    args=["--noEmit", "--project", "tsconfig.json"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--release", "--all-targets", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:oxlint:paths
# Workspace: Cargo reads and writes its target folder and records it in the checkout
run_shell_command(
    name="oxlint.paths",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoicGF0aHMiLCJ2YXJpYWRpYyI6dHJ1ZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IGZpbGVzID0gSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9wYXRoc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuaWYgKGZpbGVzLmxlbmd0aCA9PT0gMCkgeyB0aHJvdyBuZXcgRXJyb3IoJ294bGludDpwYXRocyByZXF1aXJlcyBhdCBsZWFzdCBvbmUgZmlsZScpIH1cbmVuc3VyZU94bGludENvbmZpZygpXG5ydW5Xb3Jrc3BhY2VOb2RlKCdwYWNrYWdlL21vbm9yZXBvLXRhc2svY29yZS1leGVjJywgJ294bGludC13cmFwcGVyJywgZmlsZXMpIl0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/zfs/request-to-openzfs-kernel-device:format:clippy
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

# task //package/zfs/request-to-openzfs-kernel-device:lock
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:lock:members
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:package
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:test
# Workspace: package declares this task runs in the workspace
adhoc_tool(
    name="_test_step_0",
    runnable="//:cargo",
    args=["nextest", "run", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_test_step_0", ":test.tooling"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="test",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_test_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:test:unit
# Workspace: the check runs host programs against stand-ins and writes its fixture under target
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=["e2e/prepare-the-ubuntu-guest.check.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:test:tooling
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_test.tooling_step_0",
    runnable="//:node",
    args=["e2e/removing-only-the-guests-own-pool.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_dependency_build.gate-image"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_1",
    runnable="//:node",
    args=["e2e/the-zfs-worktree-add-and-snapshot-logs.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_0"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_2",
    runnable="//:node",
    args=["e2e/load-the-built-module-step.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_1"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_3",
    runnable="//:node",
    args=["e2e/load-the-template-module-step.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_2"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_4",
    runnable="//:node",
    args=["e2e/guest-backend.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_3"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_5",
    runnable="//:node",
    args=["e2e/create-the-machine-step.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_4"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_6",
    runnable="//:node",
    args=["e2e/guest-ownership-after-create.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_5"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_7",
    runnable="//:node",
    args=["e2e/what-a-failed-create-leaves.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_6"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_8",
    runnable="//:node",
    args=["e2e/the-home-a-check-writes-under.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_7"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_9",
    runnable="//:node",
    args=["e2e/the-gate-image-serves-an-offline-check.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_10"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_test.tooling_step_10",
    runnable="//:node",
    args=["e2e/the-zfs-add-tests-build.check.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.tooling_step_8"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="test.tooling",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_dependency_build.gate-image", ":_test.tooling_step_9"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MVM_BACKEND", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:test:guest-ownership
# Workspace: package declares this task runs in the workspace
adhoc_tool(
    name="test.guest-ownership",
    runnable="//:node",
    args=["e2e/guest-ownership-after-create.check.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:test:debug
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:release
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release",
    command="exec node ../../crate-release/cli/bin/dispatch-release.ts --crate monochromatic-zfs-request-to-openzfs-kernel-device \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/zfs/request-to-openzfs-kernel-device:release:wait
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release.wait",
    command="exec node ../../crate-release/cli/bin/await-release.ts --crate monochromatic-zfs-request-to-openzfs-kernel-device \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/zfs/request-to-openzfs-kernel-device:build:gate-image
# Workspace: package declares this task runs in the workspace
run_shell_command(
    name="build.gate-image",
    command="exec node build-gate-image.ts \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

adhoc_tool(
    name="_dependency_build.gate-image",
    runnable="//:node",
    args=["build-gate-image.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    log_output=True,
    timeout=900,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    workdir=".",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "PROVENANCE.md", "README.md", "build-gate-image.ts", "doc/**", "e2e/**", "gate-image-tag.ts", "gate.Containerfile", "pants-tasks.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
    tags=["manual"],
)

# task //package/zfs/request-to-openzfs-kernel-device:e2e
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="e2e",
    command="exec node e2e/run-fixture.ts \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/zfs/request-to-openzfs-kernel-device:format:rust
# The script is the one definition of both targets, so what this writes the check accepts.
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/zfs/request-to-openzfs-kernel-device"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/zfs/request-to-openzfs-kernel-device:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/zfs/request-to-openzfs-kernel-device", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
