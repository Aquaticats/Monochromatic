# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/browser-selector/desktop-app:build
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
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

# task //package/browser-selector/desktop-app:build:debug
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
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

# task //package/browser-selector/desktop-app:lint
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_lint_step_0",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:desktop-file-validate"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_1",
    runnable="//:desktop-file-validate",
    args=["share/applications/monochromatic.browser-selector.desktop"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_0"],
    workdir=".",
    runnable_dependencies=["//:desktop-file-validate"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_1"],
    workdir=".",
    runnable_dependencies=["//:desktop-file-validate"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

# task //package/browser-selector/desktop-app:test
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
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)

# task //package/browser-selector/desktop-app:test:wayland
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
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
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
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_test.wayland_step_2",
    runnable="//:cargo",
    args=["nextest", "run", "--release", "--test", "wayland_boundary", "--test", "picker_in_a_nested_wayland_session", "--run-ignored", "ignored-only"],
    execution_dependencies=[":sources", "//:gitignore", ":_test.wayland_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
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
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CURRENT_DESKTOP", "XDG_RUNTIME_DIR", "XDG_SESSION_TYPE"],
    timeout=900,
    log_output=True,
)

# task //package/browser-selector/desktop-app:test:link-timing
# Workspace: Cargo reads and writes its target folder and records it in the checkout; the test times links in a hidden
# KWin, which the machine has to have installed
adhoc_tool(
    name="test.link-timing",
    runnable="//:cargo",
    args=["nextest", "run", "--release", "--test", "link_to_window_in_a_hidden_kwin", "--run-ignored", "ignored-only", "--success-output", "immediate", "a_link_shows_its_window_within_the_budget"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

# task //package/browser-selector/desktop-app:measure:link-timing
# Workspace: as test:link-timing; it prints the same numbers and judges none
adhoc_tool(
    name="measure.link-timing",
    runnable="//:cargo",
    args=["nextest", "run", "--release", "--test", "link_to_window_in_a_hidden_kwin", "--run-ignored", "ignored-only", "--no-capture", "print_the_times_of_links"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

# task //package/browser-selector/desktop-app:install
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="install",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nimport { execFileSync } from 'node:child_process'\nimport { mkdirSync, rmSync } from 'node:fs'\nimport { homedir } from 'node:os'\nimport { dirname, isAbsolute, join } from 'node:path'\n\nconst home = homedir()\nconst configuredData = process.env.XDG_DATA_HOME ?? ''\nconst dataHome = isAbsolute(configuredData) ? configuredData : join(home, '.local', 'share')\nconst binaryName = 'monochromatic-browser-selector'\nconst serverName = 'monochromatic-browser-selector-server'\nconst desktopName = 'monochromatic.browser-selector.desktop'\nconst binaryPath = join(home, '.local', 'bin', binaryName)\n// The client starts the server program that stands beside its own file.\nconst serverPath = join(home, '.local', 'bin', serverName)\nconst desktopPath = join(dataHome, 'applications', desktopName)\n\nfunction refreshDesktopDatabase() {\n  execFileSync('update-desktop-database', [dirname(desktopPath)], { stdio: 'inherit' })\n}\n\nimport { chmodSync, copyFileSync, mkdtempSync, readFileSync, renameSync, writeFileSync } from 'node:fs'\n\nfunction installAtomically(destination: string, populate: (path: string) => void) {\n  mkdirSync(dirname(destination), { recursive: true })\n  const staging = mkdtempSync(join(dirname(destination), '.browser-selector-'))\n  const stagedFile = join(staging, 'file')\n  try {\n    populate(stagedFile)\n    renameSync(stagedFile, destination)\n  } finally {\n    rmSync(staging, { recursive: true, force: true })\n  }\n}\n\nconst metadata = JSON.parse(execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], { encoding: 'utf8' }))\nconst builtBinary = join(metadata.target_directory, 'release', binaryName)\nconst builtServer = join(metadata.target_directory, 'release', serverName)\nconst template = readFileSync(join('share', 'applications', desktopName), 'utf8')\n// Desktop entries first unescape the value, then parse quoted arguments and expand field codes.\nfunction desktopArgument(value: string) {\n  const escaped = value\n    .replaceAll('\\\\', '\\\\\\\\\\\\\\\\')\n    .replaceAll(String.fromCharCode(96), '\\\\\\\\' + String.fromCharCode(96))\n    .replaceAll('$', '\\\\\\\\$')\n    .replaceAll('\"', '\\\\\\\\\"')\n    .replaceAll('%', '%%')\n    .replaceAll('\\n', '\\\\n')\n    .replaceAll('\\r', '\\\\r')\n    .replaceAll('\\t', '\\\\t')\n  return '\"' + escaped + '\"'\n}\n\n// GIO checks the first executable before expanding field codes. The shell receives a fixed\n// script, with the binary and the incoming target supplied as individual arguments.\nconst launcher = '/bin/sh -c ' + desktopArgument('exec \"$@\"') + ' browser-selector ' + desktopArgument(binaryPath)\nconst desktopEntry = template.replace('Exec=' + binaryName, () => 'Exec=' + launcher)\n\n// The server first, so an installed client never stands without its server beside it; each file is replaced in one step.\nfor (const [built, installed] of [[builtServer, serverPath], [builtBinary, binaryPath]]) {\n  installAtomically(installed, path => {\n    copyFileSync(built, path)\n    chmodSync(path, 0o755)\n  })\n}\ninstallAtomically(desktopPath, path => writeFileSync(path, desktopEntry))\nrefreshDesktopDatabase()\n\n// Make the picker the default handler for every type its desktop entry declares, so a local .html file\n// goes to it and not to whichever other application declares text/html with a higher preference\n// (KDE opened Calibre for an .html file on 2026-12-02 while no default was set).\n// `gio mime` writes the [Default Applications] group of ~/.config/mimeapps.list, which KDE also reads.\nconst declaredTypes = (template.match(/^MimeType=(.*)$/m)?.[1] ?? '').split(';').filter(type => type !== '')\nfor (const type of declaredTypes) {\n  execFileSync('gio', ['mime', type, desktopName], { stdio: ['ignore', 'ignore', 'inherit'] })\n}"],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:gio", "//:update-desktop-database"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/browser-selector/desktop-app:uninstall
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="uninstall",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nimport { execFileSync } from 'node:child_process'\nimport { mkdirSync, rmSync } from 'node:fs'\nimport { homedir } from 'node:os'\nimport { dirname, isAbsolute, join } from 'node:path'\n\nconst home = homedir()\nconst configuredData = process.env.XDG_DATA_HOME ?? ''\nconst dataHome = isAbsolute(configuredData) ? configuredData : join(home, '.local', 'share')\nconst binaryName = 'monochromatic-browser-selector'\nconst serverName = 'monochromatic-browser-selector-server'\nconst desktopName = 'monochromatic.browser-selector.desktop'\nconst binaryPath = join(home, '.local', 'bin', binaryName)\nconst desktopPath = join(dataHome, 'applications', desktopName)\n\nfunction refreshDesktopDatabase() {\n  execFileSync('update-desktop-database', [dirname(desktopPath)], { stdio: 'inherit' })\n}\n\nimport { existsSync } from 'node:fs'\n\nrmSync(desktopPath, { force: true })\nif (existsSync(dirname(desktopPath))) {\n  refreshDesktopDatabase()\n}\nrmSync(binaryPath, { force: true })\nrmSync(join(home, '.local', 'bin', serverName), { force: true })"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:update-desktop-database"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES=", "DBUS_SESSION_BUS_ADDRESS", "USER", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/browser-selector/desktop-app:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../hidden-kwin-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../hidden-kwin-session/starting-a-program-in-a-test-rust/src/**", "../../nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml", "../../nested-wayland-session/starting-a-program-in-a-test-rust/src/**", "../shared-by-client-and-server/Cargo.toml", "../shared-by-client-and-server/src/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../parallel-work-within-a-budget/core-rust/Cargo.toml", "../../parallel-work-within-a-budget/core-rust/src/**", "Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "build.rs", "share/**", "src/**", "tests/**", "ui/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "SLINT_ENABLE_EXPERIMENTAL_FEATURES="],
    timeout=900,
    log_output=True,
)
