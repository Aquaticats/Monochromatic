# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/music-player/sound-output-recovery:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--release", "--all-features"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/sound-output-recovery:build:debug
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build.debug",
    runnable="//:cargo",
    args=["build", "--all-features"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/sound-output-recovery:build:default
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build.default",
    runnable="//:cargo",
    args=["build", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/sound-output-recovery:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint",
    runnable="//:cargo",
    args=["check", "--all-features"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/sound-output-recovery:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=[
        "clippy",
        "--release",
        "--all-features",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/sound-output-recovery:format:clippy
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.clippy",
    runnable="//:cargo",
    args=[
        "clippy",
        "--fix",
        "--allow-dirty",
        "--allow-staged",
        "--all-features",
        "--all-targets",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/sound-output-recovery:format:rust
# The script is the one definition of both targets, so what this writes the check accepts.
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/music-player/sound-output-recovery",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/sound-output-recovery:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/music-player/sound-output-recovery",
        "--check",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/sound-output-recovery:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--all-features"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "src/**",
        "../../../.gitignore",
        "../../../oxlint.config.ts",
        "../../../unit_test_exempt_packages.json",
        "../../../pnpm-lock.yaml",
        "../../../pnpm-workspace.yaml",
        "../../../.browserslistrc",
        "../../../browserslist-data.lock.json",
        "../../../chromapm.lock.json",
        "../../../chromapm.plan.jsonc",
        "../../../pants.toml",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads()
check_clippy("--all-features")
check_rustfmt()
check_nextest("--all-features")
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
