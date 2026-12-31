# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/test-fixture/oxlint-tsdoc:lint
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":lint.types",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/test-fixture/oxlint-tsdoc:lint:types
# Workspace: writes its TypeScript build info into the package cache folder in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "LICENSES/**",
        "README.md",
        "package.json",
        "src/**",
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
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/test-fixture/oxlint-tsdoc:lint-fixture
adhoc_tool(
    name="lint-fixture",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "oxlint",
        "-c",
        ".oxlintrc.fixture.json",
        "src/",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//package/oxlint-plugin/tsdoc:dist_final_node_after_build",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
