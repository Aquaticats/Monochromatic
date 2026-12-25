# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/file-manager/variant-gtk-sticky:build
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "monochromatic-lint.prerequisites.jsonc", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../app/Cargo.lock", "../app/Cargo.toml", "../app/LICENSES/**", "../app/README.md", "../app/monochromatic-lint.prerequisites.jsonc", "../app/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-gtk-sticky:build:debug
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "monochromatic-lint.prerequisites.jsonc", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../app/Cargo.lock", "../app/Cargo.toml", "../app/LICENSES/**", "../app/README.md", "../app/monochromatic-lint.prerequisites.jsonc", "../app/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-gtk-sticky:lint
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "monochromatic-lint.prerequisites.jsonc", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../app/Cargo.lock", "../app/Cargo.toml", "../app/LICENSES/**", "../app/README.md", "../app/monochromatic-lint.prerequisites.jsonc", "../app/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-gtk-sticky:lint:clippy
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "monochromatic-lint.prerequisites.jsonc", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../app/Cargo.lock", "../app/Cargo.toml", "../app/LICENSES/**", "../app/README.md", "../app/monochromatic-lint.prerequisites.jsonc", "../app/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-gtk-sticky:format:clippy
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

# task //package/file-manager/variant-gtk-sticky:test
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
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "monochromatic-lint.prerequisites.jsonc", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../app/Cargo.lock", "../app/Cargo.toml", "../app/LICENSES/**", "../app/README.md", "../app/monochromatic-lint.prerequisites.jsonc", "../app/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-gtk-sticky:test:wayland
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="_test.wayland_step_0",
    runnable="//:cargo",
    args=["build", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "monochromatic-lint.prerequisites.jsonc", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../app/Cargo.lock", "../app/Cargo.toml", "../app/LICENSES/**", "../app/README.md", "../app/monochromatic-lint.prerequisites.jsonc", "../app/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_test.wayland_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_test.wayland_step_0", "//package/nested-wayland-session/cli:build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_test.wayland_step_2",
    runnable="//:cargo",
    args=["nextest", "run", "--release", "--test", "wayland_boundary", "--run-ignored", "ignored-only"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.wayland_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "monochromatic-lint.prerequisites.jsonc", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../app/Cargo.lock", "../app/Cargo.toml", "../app/LICENSES/**", "../app/README.md", "../app/monochromatic-lint.prerequisites.jsonc", "../app/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="test.wayland",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_test.wayland_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "monochromatic-lint.prerequisites.jsonc", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../app/Cargo.lock", "../app/Cargo.toml", "../app/LICENSES/**", "../app/README.md", "../app/monochromatic-lint.prerequisites.jsonc", "../app/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-gtk-sticky:run
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="run",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\nif (process.env.WAYLAND_DISPLAY === undefined) throw new Error('monochromatic-file-manager-gtk-sticky run needs a Wayland session: WAYLAND_DISPLAY is unset')\nexecFileSync('cargo', ['build'], { stdio: 'inherit' })\nexecFileSync('./target/debug/monochromatic-file-manager-gtk-sticky', [], {\n  stdio: 'inherit',\n  env: { ...process.env, GDK_BACKEND: 'wayland' },\n})"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
    timeout=900,
    log_output=True,
)

# task //package/file-manager/variant-gtk-sticky:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/file-manager/variant-gtk-sticky", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
