# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/codex-plugin/bash-limit:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--release", "--jobs", "1"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/codex-plugin/bash-limit:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--jobs", "1", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/codex-plugin/bash-limit:buildAndLint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:cargo",
    args=["build", "--release", "--jobs", "1"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--jobs", "1", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/codex-plugin/bash-limit:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_lint_step_0",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--jobs", "1", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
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
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/codex-plugin/bash-limit:format:rust:check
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

# task //package/codex-plugin/bash-limit:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md", "../../logger/core/src/**", "../../test-harness/core-expect/src/disk-work.ts", "../../test-harness/core/src/allowances-beside-the-once-rule.ts", "../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts", "../../test-harness/core/src/count-disk-work-in-a-trace.ts", "../../test-harness/core/src/count-disk-work-of-a-run.ts", "../../test-harness/core/src/disk-work-of-system-calls.data.ts", "../../test-harness/core/src/expect-disk-work-of-a-run.ts", "../../test-harness/core/src/read-one-line-of-strace.ts", "../../test-harness/core/src/scratch-root.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/codex-plugin/bash-limit:test:host
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.host",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--release", "--test", "native_host", "--run-ignored", "only", "--success-output", "final"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:codex"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

# task //package/codex-plugin/bash-limit:docs:render
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_docs.render_step_0",
    runnable="//:mkdir",
    args=["--parents", "target/doc-review"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:pandoc"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_docs.render_step_1",
    runnable="//:pandoc",
    args=["--from=commonmark", "--to=html", "--output=target/doc-review/limiter.html", "README.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../AGENTS.md", "../../../.agents/skills/testing-practices/SKILL.md"],
    execution_dependencies=[":sources", "//:gitignore", ":_docs.render_step_0"],
    workdir=".",
    runnable_dependencies=["//:pandoc"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_docs.render_step_2",
    runnable="//:pandoc",
    args=["--from=commonmark", "--to=html", "--output=target/doc-review/budget.html", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md"],
    execution_dependencies=[":sources", "//:gitignore", ":_docs.render_step_1"],
    workdir=".",
    runnable_dependencies=["//:pandoc"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="docs.render",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_docs.render_step_2"],
    workdir=".",
    runnable_dependencies=["//:pandoc"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

# task //package/codex-plugin/bash-limit:docs:render:background
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_docs.render.background_step_0",
    runnable="//:mkdir",
    args=["--parents", "target/doc-review"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:pandoc"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_docs.render.background_step_1",
    runnable="//:pandoc",
    args=["--from=commonmark", "--to=html", "--output=target/doc-review/background.html", "../../../doc/troubleshooting/codex-background-commands.md"],
    execution_dependencies=[":sources", "//:gitignore", ":_docs.render.background_step_0"],
    workdir=".",
    runnable_dependencies=["//:pandoc"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="docs.render.background",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_docs.render.background_step_1"],
    workdir=".",
    runnable_dependencies=["//:pandoc"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "package.json", "src/**", "systemd/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../../.agents/skills/testing-practices/SKILL.md", "../../../AGENTS.md", "../../../doc/decision/codex-shell-worker-limits.md", "../../../doc/handover/pi-auto-mode-current-frontier.md", "../../../doc/planning/codex-shell-worker-budget.md", "../../../doc/troubleshooting/codex-background-commands.md", "../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md", "../../../doc/troubleshooting/codex-shell-worker-limits.md"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    log_output=True,
)
