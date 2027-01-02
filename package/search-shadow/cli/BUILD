# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/search-shadow/cli:image
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="image",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst { createHash } = await import('node:crypto')\nconst { copyFileSync, mkdtempSync, readFileSync, rmSync } = await import('node:fs')\nconst { tmpdir } = await import('node:os')\nconst { join } = await import('node:path')\n\nconst IMAGE = 'localhost/monochromatic/search-shadow-test:latest'\nconst packageDirectory = process.cwd()\n// The release binary lives in cargo's target directory, which may be relocated, so ask cargo where.\nconst targetDirectory = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--no-deps'], { encoding: 'utf8' })).target_directory\nconst binaryPath = join(targetDirectory, 'release', 'search-shadow')\n// Podman's service runs outside this run's mount namespace and cannot see the worktree, so the binary and Containerfile are copied into one temporary context.\nconst context = mkdtempSync(join(tmpdir(), 'search-shadow-context-'))\ncopyFileSync(binaryPath, join(context, 'search-shadow'))\ncopyFileSync(join(packageDirectory, 'Containerfile'), join(context, 'Containerfile'))\n// CACHYOS_IMAGE is the CachyOS image this host's CPU level supports (docker.io/cachyos/cachyos-v4, -v3 or plain), resolved by the\n// repository's cachyos-image command; it throws on a host that is not x86-64, because this image has no Alpine variant.\nconst baseImageArgument = execFileSync('node', [join(packageDirectory, '..', '..', 'test-harness', 'core-matrix', 'src', 'bin', 'cachyos-image.ts'), '--image-name', 'search-shadow-test', '--build-argument'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()\n// The release binary's digest is a build argument so the shared image builder rebuilds whenever the binary it copies into the image changes.\nconst binaryDigest = createHash('sha256').update(readFileSync(binaryPath)).digest('hex')\nconst buildArguments = ['--build-arg', baseImageArgument, '--build-arg', `SEARCH_SHADOW_BINARY_SHA256=${binaryDigest}`]\n// The build takes the same memory and CPUs as the container the image serves (podman build has no weight or process option).\nconst { imageBuildLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2 }\n// The shared image builder mounts a pacman wrapper that tries another mirror when one lacks a file, and skips the build when its inputs are unchanged.\nconst helper = join(packageDirectory, '..', '..', 'test-harness', 'core-matrix', 'src', 'bin', 'container-image-build-if-inputs-changed.ts')\ntry {\n  execFileSync('node', [helper, '--image', IMAGE, '--containerfile', join(context, 'Containerfile'), '--context', context, ...imageBuildLimitArguments(containerBound).map((flag) => '--bounding-flag=' + flag), '--', ...buildArguments], { stdio: 'inherit', cwd: packageDirectory })\n} finally {\n  rmSync(context, { recursive: true, force: true })\n}"
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "USER",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
    ],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:build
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:build:debug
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:lint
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:lint:types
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint.types_step_1",
    runnable="//:tsrs",
    args=["--build"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:buildAndLint:types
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_buildAndLint.types_step_0",
        ":lint.types",
    ],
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:lint:types:tooling
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types.tooling",
    runnable="//:tsrs",
    args=["--build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:lint:oxlint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:oxlint",
    args=[],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:format:oxlint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.oxlint",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-fix-until-stable', [])",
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

# task //package/search-shadow/cli:lint:clippy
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:format:clippy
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

# task //package/search-shadow/cli:format:rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
run_shell_command(
    name="format.rust",
    command="exec cargo fmt \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/search-shadow/cli:test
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../logger/core/src/**",
        "../../test-harness/core-expect/src/disk-work.ts",
        "../../test-harness/core/src/allowances-beside-the-once-rule.ts",
        "../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts",
        "../../test-harness/core/src/count-disk-work-in-a-trace.ts",
        "../../test-harness/core/src/count-disk-work-of-a-run.ts",
        "../../test-harness/core/src/disk-work-of-system-calls.data.ts",
        "../../test-harness/core/src/expect-disk-work-of-a-run.ts",
        "../../test-harness/core/src/read-one-line-of-strace.ts",
        "../../test-harness/core/src/scratch-root.ts",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:package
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:publish:dry-run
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/search-shadow/cli:publish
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
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "XDG_RUNTIME_DIR"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/search-shadow/cli:test:container
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.container",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { spawnSync } = await import('node:child_process')\nconst { basename } = await import('node:path')\n\nconst IMAGE = 'localhost/monochromatic/search-shadow-test:latest'\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR).\nconst { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)\nconst containerBound = { memory: '2g', cpus: 2, pidsLimit: 256 }\n\n// Runs one shell snippet in a fresh container with no network, bounded memory, CPU, processes and disk weight.\n// Podman's service runs outside this run's mount namespace, so a process cwd inside the worktree would be invisible:\n// it starts from / instead, where every script path is inside the container image.\nconst runRaw = (script) => spawnSync('podman', ['run', '--rm', '--pull=never', '--network=none', ...containerLimitArguments(containerBound), IMAGE, 'sh', '-c', script], { encoding: 'utf8', cwd: '/' })\n// Every container starts empty, so each check links the shadows into /shadow-bin first.\nconst inContainer = (script) => runRaw(`search-shadow link /shadow-bin > /dev/null; ${script}`)\n// A mounted check needs the container's own namespace to mount a small file system; nothing else changes its bounds.\nconst runMounted = (script) => spawnSync('podman', ['run', '--rm', '--pull=never', '--network=none', '--cap-add=SYS_ADMIN', '--security-opt=seccomp=unconfined', ...containerLimitArguments(containerBound), IMAGE, 'sh', '-c', script], { encoding: 'utf8', cwd: '/' })\nconst inMounted = (script) => runMounted(`search-shadow link /shadow-bin > /dev/null; ${script}`)\n\nconst failures = []\nconst check = (label, ok, detail) => {\n  console.log(`${ok ? 'PASS' : 'FAIL'} ${label}`)\n  if (!ok) { failures.push(`${label}: ${detail}`) }\n}\n\n// Every name the crate shadows except fdfind (the Debian name of fd) must be linked, because its real tool is installed here.\nconst expectLinked = ['rg', 'grep', 'egrep', 'fgrep', 'ugrep', 'ug', 'ag', 'ack', 'find', 'fd', 'bfs', 'tree', 'du', 'ncdu', 'tokei', 'cloc']\nconst linkRun = runRaw('search-shadow link /shadow-bin')\nconst linkedNames = linkRun.stdout.split('\\n').filter((line) => line.startsWith('linked ')).map((line) => basename(line.split(' ')[1]))\nfor (const name of expectLinked) {\n  check(`link: ${name} is linked`, linkedNames.includes(name), `linked: ${linkedNames.join(',')} skipped: ${linkRun.stdout}`)\n}\ncheck('link: fdfind (absent) is skipped', !linkedNames.includes('fdfind'), linkRun.stdout)\n\n// Each shadow must run the right real tool with its arguments untouched. A lone --version is the one announced case: the\n// shadow's stdout must equal the real tool's stdout, its stderr must be the real tool's stderr followed by exactly one last\n// line naming the shadow, the tool and the real path, and the exit code must equal the real tool's.\nconst same = 'real=$(command -v NAME); PATH=/shadow-bin:$PATH NAME --version > /tmp/shadow.out 2> /tmp/shadow.err; shadow_code=$?; \"$real\" --version > /tmp/real.out 2> /tmp/real.err; real_code=$?; test \"$shadow_code\" = \"$real_code\" && cmp /tmp/shadow.out /tmp/real.out && head --lines=-1 /tmp/shadow.err | cmp - /tmp/real.err && tail --lines=1 /tmp/shadow.err | grep --extended-regexp --quiet \"^search-shadow [0-9][^ ]*, shadowing NAME at $real$\"'\nfor (const name of linkedNames) {\n  const result = inContainer(same.replaceAll('NAME', name))\n  check(`passthrough: ${name} --version is the real tool's plus the one announcement line`, result.status === 0, result.stdout + result.stderr)\n}\n\n// Both tools wait for input from a FIFO that stays open. find starts cat on the inherited input.\n// A tool has arrived once its command line and its executable both match. The calling shadow can\n// already have the right command line. Look up the expected file before putting the shadow on PATH.\n// Use the three seconds of polling in tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs.\n// Space process listings further apart than the Rust test's direct reads of /proc.\nconst observationSeconds = 3\nconst pollSeconds = 0.05\nconst observations = Math.ceil(observationSeconds / pollSeconds)\nconst checkPriority = ({ name, command, expected, setup = 'true' }) => {\n  // All four words of the input object come from the fixed commands in this task.\n  // On every exit the container tears down the blocked command. Never wait for an unidentified PID.\n  const probe = inContainer(`\n    real=$(command -v ${name}) || exit 1\n    ${setup} || exit 1\n    mkfifo /input || exit 1\n    exec 3<>/input\n    PATH=/shadow-bin:$PATH ${command} <&3 >/dev/null &\n    launcher=$!\n    count=0\n    while [ \"$count\" -lt ${observations} ]; do\n      if p=$(pgrep --newest --full --exact \"${expected}\") && [ \"/proc/$p/exe\" -ef \"$real\" ]; then\n        ionice -p \"$p\" || exit 1\n        read -r comm < \"/proc/$p/comm\" || exit 1\n        echo \"comm: $comm\"\n        exit 0\n      fi\n      kill -0 \"$launcher\" 2>/dev/null || break\n      count=$((count + 1))\n      sleep ${pollSeconds}\n    done\n    echo \"Could not find the shadowed ${name} running $real with command line ${expected}\" >&2\n    exit 1\n  `)\n  const detail = probe.stdout + probe.stderr\n  check(`priority: a shadowed ${name} runs at best-effort level 7`,\n    probe.status === 0 && probe.stdout.includes('best-effort: prio 7'), detail)\n  // The kernel can also name the process after the descriptor used to start it.\n  const processName = /^comm: (.+)$/m.exec(probe.stdout)?.[1]\n  check(`name: a shadowed ${name} runs the real executable with the expected command line`,\n    probe.status === 0 && processName !== undefined, detail)\n  if (processName !== undefined) {\n    console.log(`note: this kernel named the shadowed ${name} ${processName}`)\n  }\n}\ncheckPriority({ name: 'grep', command: 'grep foo', expected: 'grep foo' })\ncheckPriority({\n  name: 'find',\n  setup: 'mkdir /files && touch /files/f',\n  command: 'find /files -type f -exec cat \";\"',\n  expected: 'find /files -type f -exec cat ;',\n})\n\n// Refusals at a repository root: rg -r, rg --hidden, grep -r, find; and the tools that are only throttled are never refused.\nconst atRoot = (command) => inContainer(`mkdir -p /repo/.git /repo/package && cd /repo && PATH=/shadow-bin:$PATH ${command}`)\ncheck('refusal: rg -rl', atRoot('rg -rl x package').status === 2, 'expected exit 2')\ncheck('refusal: rg --hidden with no path', atRoot('rg --hidden x').status === 2, 'expected exit 2')\ncheck('refusal: grep -rn with no path', atRoot('grep -rn x').status === 2, 'expected exit 2')\ncheck('refusal: egrep -r with no path', atRoot('egrep -r x').status === 2, 'expected exit 2')\ncheck('refusal: find . without a depth limit', atRoot('find . -name x').status === 2, 'expected exit 2')\ncheck('refusal: bfs without a depth limit', atRoot('bfs . -name x').status === 2, 'expected exit 2')\ncheck('allowed: grep -rn in a subdirectory', atRoot('grep -rn x package').status === 1, 'expected exit 1 (no match)')\ncheck('allowed: find with -maxdepth 2', atRoot('find . -maxdepth 2 -name x').status === 0, 'expected exit 0')\ncheck('allowed: tree, du and ag are only throttled', ['tree .', 'du -s .', 'ag -r x'].every((command) => atRoot(command).status !== 2), 'a throttle-only tool was refused')\n\n// A summarized du total of a small mounted file system answers from statvfs, a folder holding that root adds the\n// walked remainder, a plain folder keeps the real du output, and an unlinked open file shows the two counts differ.\nconst duMountScript = `\n  set -eu\n  mkdir -p /small-parent/inside /fakebin\n  mount -t tmpfs -o size=4m tmpfs /small-parent/inside\n  echo \"own file\" > /small-parent/own.txt\n  dd if=/dev/zero of=/small-parent/inside/file bs=1M count=1 status=none\n  echo '#!/bin/sh' > /fakebin/du\n  echo 'echo WALKED' >> /fakebin/du\n  echo 'exit 99' >> /fakebin/du\n  chmod +x /fakebin/du\n  PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s -B1 /small-parent/inside > /root-answer.txt 2> /root-notice.txt\n  if grep --quiet WALKED /root-answer.txt /root-notice.txt; then echo ROOT_RAN_REAL_DU; exit 1; fi\n  used=$(df -B1 --output=used /small-parent/inside | tail -n 1 | tr -d ' ')\n  answer=$(cut -f1 /root-answer.txt)\n  test \"$answer\" = \"$used\"\n  grep --quiet 'came from the file system' /root-notice.txt\n  grep --quiet 'statvfs' /root-notice.txt\n  grep --quiet 'not from a walk' /root-notice.txt\n  echo \"ROOT_OK used=$used answer=$answer\"\n  PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s -B1 /small-parent > /parent-answer.txt 2> /parent-notice.txt\n  if grep --quiet WALKED /parent-answer.txt /parent-notice.txt; then echo PARENT_RAN_REAL_DU; exit 1; fi\n  walk=$(/usr/bin/du -sx -B1 /small-parent | cut -f1)\n  parent_used=$(df -B1 --output=used /small-parent/inside | tail -n 1 | tr -d ' ')\n  parent_answer=$(cut -f1 /parent-answer.txt)\n  expected=$((walk + parent_used))\n  test \"$parent_answer\" = \"$expected\"\n  grep --quiet '/small-parent/inside' /parent-notice.txt\n  grep --quiet 'not from a walk' /parent-notice.txt\n  echo \"PARENT_OK walk=$walk filesystem=$parent_used answer=$parent_answer expected=$expected\"\n  mkdir -p /plain\n  echo plain > /plain/f.txt\n  PATH=/shadow-bin:/usr/bin:/bin du -sh /plain > /shadow-plain.txt 2> /shadow-plain.err\n  /usr/bin/du -sh /plain > /real-plain.txt 2> /real-plain.err\n  cmp /shadow-plain.txt /real-plain.txt\n  test ! -s /shadow-plain.err\n  echo PLAIN_OK\n  if PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s --apparent-size -B1 /small-parent/inside > /unsupported.txt 2> /unsupported.err; then echo UNSUPPORTED_SUCCEEDED; exit 1; fi\n  grep --quiet WALKED /unsupported.txt\n  test ! -s /unsupported.err\n  echo UNSUPPORTED_OK\n  exec 9> /small-parent/inside/held\n  dd if=/dev/zero of=/small-parent/inside/held bs=1M count=1 status=none\n  rm /small-parent/inside/held\n  walk_after=$(/usr/bin/du -s -B1 /small-parent/inside | cut -f1)\n  used_after=$(df -B1 --output=used /small-parent/inside | tail -n 1 | tr -d ' ')\n  PATH=/shadow-bin:/usr/bin:/bin du -s -B1 /small-parent/inside > /held-answer.txt 2> /held-notice.txt\n  held_answer=$(cut -f1 /held-answer.txt)\n  test \"$held_answer\" = \"$used_after\"\n  test \"$used_after\" -gt \"$walk_after\"\n  exec 9>&-\n  echo \"DIFFERENCE_OK walk=$walk_after filesystem=$used_after shadow=$held_answer\"\n`\nconst mounted = inMounted(duMountScript)\nconst mountedDetail = mounted.stdout + mounted.stderr\nfor (const marker of ['ROOT_OK', 'PARENT_OK', 'PLAIN_OK', 'UNSUPPORTED_OK', 'DIFFERENCE_OK']) {\n  check(`du total in a mounted file system: ${marker}`, mounted.status === 0 && mounted.stdout.includes(marker), mountedDetail)\n}\n\nif (failures.length > 0) {\n  console.error(`\\n${failures.length} container checks failed:\\n${failures.join('\\n')}`)\n  process.exit(1)\n}",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":image"],
    workdir=".",
    runnable_dependencies=["//:podman", "//:rg"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "Containerfile",
        "LICENSES/**",
        "README.md",
        "doc/**",
        "src/**",
        "tests/**",
        "tsconfig.json",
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
        "../../../.github/workflows/cargo-publish.yml",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.lock",
        "../../no-shadow-starts-a-shadow/core-rust/Cargo.toml",
        "../../no-shadow-starts-a-shadow/core-rust/LICENSES/**",
        "../../no-shadow-starts-a-shadow/core-rust/README.md",
        "../../no-shadow-starts-a-shadow/core-rust/src/**",
    ],
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "USER",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
    ],
    timeout=900,
    log_output=True,
)

# task //package/search-shadow/cli:release
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release",
    command="exec node ../../crate-release/cli/bin/dispatch-release.ts --crate monochromatic-search-shadow \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/search-shadow/cli:release:wait
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release.wait",
    command="exec node ../../crate-release/cli/bin/await-release.ts --crate monochromatic-search-shadow --asset-template '{crate}-{version}-x86_64-unknown-linux-gnu.tar.gz' --asset-template '{crate}-{version}-aarch64-unknown-linux-gnu.tar.gz' --asset-template '{crate}-{version}-x86_64-unknown-linux-musl.tar.gz' --asset-template '{crate}-{version}-aarch64-unknown-linux-musl.tar.gz' --asset-template '{crate}-{version}-sha256sums.txt' \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/search-shadow/cli:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/search-shadow/cli",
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

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["no-shadow-starts-a-shadow/core-rust"], for_own_checks=["config/typescript", "terminal-recording/recorder", "test-harness/empty-home-rust"], files_of=["logger/core", "test-harness/core", "test-harness/core-expect"], others=["//:file_github_workflows_cargo_publish_yml"])
check_types()
check_oxlint()
check_clippy()
check_rustfmt()
check_nextest()
check_script("check.test.container", r"""
const { spawnSync } = await import('node:child_process')
const { basename } = await import('node:path')

const IMAGE = 'localhost/monochromatic/search-shadow-test:latest'
// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR).
const { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href)
const containerBound = { memory: '2g', cpus: 2, pidsLimit: 256 }

// Runs one shell snippet in a fresh container with no network, bounded memory, CPU, processes and disk weight.
// Podman's service runs outside this run's mount namespace, so a process cwd inside the worktree would be invisible:
// it starts from / instead, where every script path is inside the container image.
const runRaw = (script) => spawnSync('podman', ['run', '--rm', '--pull=never', '--network=none', ...containerLimitArguments(containerBound), IMAGE, 'sh', '-c', script], { encoding: 'utf8', cwd: '/' })
// Every container starts empty, so each check links the shadows into /shadow-bin first.
const inContainer = (script) => runRaw(`search-shadow link /shadow-bin > /dev/null; ${script}`)
// A mounted check needs the container's own namespace to mount a small file system; nothing else changes its bounds.
const runMounted = (script) => spawnSync('podman', ['run', '--rm', '--pull=never', '--network=none', '--cap-add=SYS_ADMIN', '--security-opt=seccomp=unconfined', ...containerLimitArguments(containerBound), IMAGE, 'sh', '-c', script], { encoding: 'utf8', cwd: '/' })
const inMounted = (script) => runMounted(`search-shadow link /shadow-bin > /dev/null; ${script}`)

const failures = []
const check = (label, ok, detail) => {
  console.log(`${ok ? 'PASS' : 'FAIL'} ${label}`)
  if (!ok) { failures.push(`${label}: ${detail}`) }
}

// Every name the crate shadows except fdfind (the Debian name of fd) must be linked, because its real tool is installed here.
const expectLinked = ['rg', 'grep', 'egrep', 'fgrep', 'ugrep', 'ug', 'ag', 'ack', 'find', 'fd', 'bfs', 'tree', 'du', 'ncdu', 'tokei', 'cloc']
const linkRun = runRaw('search-shadow link /shadow-bin')
const linkedNames = linkRun.stdout.split('\n').filter((line) => line.startsWith('linked ')).map((line) => basename(line.split(' ')[1]))
for (const name of expectLinked) {
  check(`link: ${name} is linked`, linkedNames.includes(name), `linked: ${linkedNames.join(',')} skipped: ${linkRun.stdout}`)
}
check('link: fdfind (absent) is skipped', !linkedNames.includes('fdfind'), linkRun.stdout)

// Each shadow must run the right real tool with its arguments untouched. A lone --version is the one announced case: the
// shadow's stdout must equal the real tool's stdout, its stderr must be the real tool's stderr followed by exactly one last
// line naming the shadow, the tool and the real path, and the exit code must equal the real tool's.
const same = 'real=$(command -v NAME); PATH=/shadow-bin:$PATH NAME --version > /tmp/shadow.out 2> /tmp/shadow.err; shadow_code=$?; "$real" --version > /tmp/real.out 2> /tmp/real.err; real_code=$?; test "$shadow_code" = "$real_code" && cmp /tmp/shadow.out /tmp/real.out && head --lines=-1 /tmp/shadow.err | cmp - /tmp/real.err && tail --lines=1 /tmp/shadow.err | grep --extended-regexp --quiet "^search-shadow [0-9][^ ]*, shadowing NAME at $real$"'
for (const name of linkedNames) {
  const result = inContainer(same.replaceAll('NAME', name))
  check(`passthrough: ${name} --version is the real tool's plus the one announcement line`, result.status === 0, result.stdout + result.stderr)
}

// Both tools wait for input from a FIFO that stays open. find starts cat on the inherited input.
// A tool has arrived once its command line and its executable both match. The calling shadow can
// already have the right command line. Look up the expected file before putting the shadow on PATH.
// Use the three seconds of polling in tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs.
// Space process listings further apart than the Rust test's direct reads of /proc.
const observationSeconds = 3
const pollSeconds = 0.05
const observations = Math.ceil(observationSeconds / pollSeconds)
const checkPriority = ({ name, command, expected, setup = 'true' }) => {
  // All four words of the input object come from the fixed commands in this task.
  // On every exit the container tears down the blocked command. Never wait for an unidentified PID.
  const probe = inContainer(`
    real=$(command -v ${name}) || exit 1
    ${setup} || exit 1
    mkfifo /input || exit 1
    exec 3<>/input
    PATH=/shadow-bin:$PATH ${command} <&3 >/dev/null &
    launcher=$!
    count=0
    while [ "$count" -lt ${observations} ]; do
      if p=$(pgrep --newest --full --exact "${expected}") && [ "/proc/$p/exe" -ef "$real" ]; then
        ionice -p "$p" || exit 1
        read -r comm < "/proc/$p/comm" || exit 1
        echo "comm: $comm"
        exit 0
      fi
      kill -0 "$launcher" 2>/dev/null || break
      count=$((count + 1))
      sleep ${pollSeconds}
    done
    echo "Could not find the shadowed ${name} running $real with command line ${expected}" >&2
    exit 1
  `)
  const detail = probe.stdout + probe.stderr
  check(`priority: a shadowed ${name} runs at best-effort level 7`,
    probe.status === 0 && probe.stdout.includes('best-effort: prio 7'), detail)
  // The kernel can also name the process after the descriptor used to start it.
  const processName = /^comm: (.+)$/m.exec(probe.stdout)?.[1]
  check(`name: a shadowed ${name} runs the real executable with the expected command line`,
    probe.status === 0 && processName !== undefined, detail)
  if (processName !== undefined) {
    console.log(`note: this kernel named the shadowed ${name} ${processName}`)
  }
}
checkPriority({ name: 'grep', command: 'grep foo', expected: 'grep foo' })
checkPriority({
  name: 'find',
  setup: 'mkdir /files && touch /files/f',
  command: 'find /files -type f -exec cat ";"',
  expected: 'find /files -type f -exec cat ;',
})

// Refusals at a repository root: rg -r, rg --hidden, grep -r, find; and the tools that are only throttled are never refused.
const atRoot = (command) => inContainer(`mkdir -p /repo/.git /repo/package && cd /repo && PATH=/shadow-bin:$PATH ${command}`)
check('refusal: rg -rl', atRoot('rg -rl x package').status === 2, 'expected exit 2')
check('refusal: rg --hidden with no path', atRoot('rg --hidden x').status === 2, 'expected exit 2')
check('refusal: grep -rn with no path', atRoot('grep -rn x').status === 2, 'expected exit 2')
check('refusal: egrep -r with no path', atRoot('egrep -r x').status === 2, 'expected exit 2')
check('refusal: find . without a depth limit', atRoot('find . -name x').status === 2, 'expected exit 2')
check('refusal: bfs without a depth limit', atRoot('bfs . -name x').status === 2, 'expected exit 2')
check('allowed: grep -rn in a subdirectory', atRoot('grep -rn x package').status === 1, 'expected exit 1 (no match)')
check('allowed: find with -maxdepth 2', atRoot('find . -maxdepth 2 -name x').status === 0, 'expected exit 0')
check('allowed: tree, du and ag are only throttled', ['tree .', 'du -s .', 'ag -r x'].every((command) => atRoot(command).status !== 2), 'a throttle-only tool was refused')

// A summarized du total of a small mounted file system answers from statvfs, a folder holding that root adds the
// walked remainder, a plain folder keeps the real du output, and an unlinked open file shows the two counts differ.
const duMountScript = `
  set -eu
  mkdir -p /small-parent/inside /fakebin
  mount -t tmpfs -o size=4m tmpfs /small-parent/inside
  echo "own file" > /small-parent/own.txt
  dd if=/dev/zero of=/small-parent/inside/file bs=1M count=1 status=none
  echo '#!/bin/sh' > /fakebin/du
  echo 'echo WALKED' >> /fakebin/du
  echo 'exit 99' >> /fakebin/du
  chmod +x /fakebin/du
  PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s -B1 /small-parent/inside > /root-answer.txt 2> /root-notice.txt
  if grep --quiet WALKED /root-answer.txt /root-notice.txt; then echo ROOT_RAN_REAL_DU; exit 1; fi
  used=$(df -B1 --output=used /small-parent/inside | tail -n 1 | tr -d ' ')
  answer=$(cut -f1 /root-answer.txt)
  test "$answer" = "$used"
  grep --quiet 'came from the file system' /root-notice.txt
  grep --quiet 'statvfs' /root-notice.txt
  grep --quiet 'not from a walk' /root-notice.txt
  echo "ROOT_OK used=$used answer=$answer"
  PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s -B1 /small-parent > /parent-answer.txt 2> /parent-notice.txt
  if grep --quiet WALKED /parent-answer.txt /parent-notice.txt; then echo PARENT_RAN_REAL_DU; exit 1; fi
  walk=$(/usr/bin/du -sx -B1 /small-parent | cut -f1)
  parent_used=$(df -B1 --output=used /small-parent/inside | tail -n 1 | tr -d ' ')
  parent_answer=$(cut -f1 /parent-answer.txt)
  expected=$((walk + parent_used))
  test "$parent_answer" = "$expected"
  grep --quiet '/small-parent/inside' /parent-notice.txt
  grep --quiet 'not from a walk' /parent-notice.txt
  echo "PARENT_OK walk=$walk filesystem=$parent_used answer=$parent_answer expected=$expected"
  mkdir -p /plain
  echo plain > /plain/f.txt
  PATH=/shadow-bin:/usr/bin:/bin du -sh /plain > /shadow-plain.txt 2> /shadow-plain.err
  /usr/bin/du -sh /plain > /real-plain.txt 2> /real-plain.err
  cmp /shadow-plain.txt /real-plain.txt
  test ! -s /shadow-plain.err
  echo PLAIN_OK
  if PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s --apparent-size -B1 /small-parent/inside > /unsupported.txt 2> /unsupported.err; then echo UNSUPPORTED_SUCCEEDED; exit 1; fi
  grep --quiet WALKED /unsupported.txt
  test ! -s /unsupported.err
  echo UNSUPPORTED_OK
  exec 9> /small-parent/inside/held
  dd if=/dev/zero of=/small-parent/inside/held bs=1M count=1 status=none
  rm /small-parent/inside/held
  walk_after=$(/usr/bin/du -s -B1 /small-parent/inside | cut -f1)
  used_after=$(df -B1 --output=used /small-parent/inside | tail -n 1 | tr -d ' ')
  PATH=/shadow-bin:/usr/bin:/bin du -s -B1 /small-parent/inside > /held-answer.txt 2> /held-notice.txt
  held_answer=$(cut -f1 /held-answer.txt)
  test "$held_answer" = "$used_after"
  test "$used_after" -gt "$walk_after"
  exec 9>&-
  echo "DIFFERENCE_OK walk=$walk_after filesystem=$used_after shadow=$held_answer"
`
const mounted = inMounted(duMountScript)
const mountedDetail = mounted.stdout + mounted.stderr
for (const marker of ['ROOT_OK', 'PARENT_OK', 'PLAIN_OK', 'UNSUPPORTED_OK', 'DIFFERENCE_OK']) {
  check(`du total in a mounted file system: ${marker}`, mounted.status === 0 && mounted.stdout.includes(marker), mountedDetail)
}

if (failures.length > 0) {
  console.error(`\n${failures.length} container checks failed:\n${failures.join('\n')}`)
  process.exit(1)
}
""", needs=[":image"], sees=["DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"], at_night=True)
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
