# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/terminal-recording/windows-desktop-video:lint
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types", ":lint.oxlint", "//:sandbox_deps_manifest", "//:sandbox_setup", "//:sandbox_root_inputs", "//:sandbox_tools_without_built_config_oxlint", "//:workspace_sources_package_terminal-recording_windows-desktop-video"],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/terminal-recording/windows-desktop-video:lint:types
# Workspace: writes its TypeScript build info into the package cache folder in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])"],
    execution_dependencies=[":sources", "//:gitignore", "//:workspace_sources_package_terminal-recording_windows-desktop-video"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "LICENSES/**","README.md","bin/**","package.json","src/**","tsconfig.json","../../agent-harness-shared/text-scan/**","../../async-time/core/**","../../caught-value/core/**","../../config/rolldown/**","../../config/typescript/**","../../const/core/**","../../container-limit/core/**","../../env-local-json/core/**","../../fs-path/core/**","../../hyperscript/core/**","../../logger/core/**","../../mvm/cli/**","../../mvm/guest-name/**","../../named-error/core/**","../../null-record/core/**","../../numeric-format/core/**","../../or-throw/core/**","../../repository-link/check/**","../../scratch/parent/**","../../shell-argument/core/**","../../terminal-recording/recorder/**","../../test-harness/core/**","../../test-harness/core-diagnostic/**","../../test-harness/core-expect/**","../../test-harness/core-matrix/**","../../test-harness/core-sandbox/**","../../type-guard/core/**","../../upstream-fork/p-limit/**","../../../.gitignore","../../../oxlint.config.ts","../../../unit_test_exempt_packages.json","../../../pnpm-lock.yaml","../../../pnpm-workspace.yaml","../../../.browserslistrc","../../../browserslist-data.lock.json","../../../chromapm.lock.json","../../../chromapm.plan.jsonc","../../../pants.toml"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/terminal-recording/windows-desktop-video:lint:oxlint
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', [])"],
    execution_dependencies=[":sources", "//:gitignore", "//:workspace_sources_package_terminal-recording_windows-desktop-video"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "LICENSES/**","README.md","bin/**","package.json","src/**","tsconfig.json","../../agent-harness-shared/text-scan/**","../../async-time/core/**","../../caught-value/core/**","../../config/rolldown/**","../../config/typescript/**","../../const/core/**","../../container-limit/core/**","../../env-local-json/core/**","../../fs-path/core/**","../../hyperscript/core/**","../../logger/core/**","../../mvm/cli/**","../../mvm/guest-name/**","../../named-error/core/**","../../null-record/core/**","../../numeric-format/core/**","../../or-throw/core/**","../../repository-link/check/**","../../scratch/parent/**","../../shell-argument/core/**","../../terminal-recording/recorder/**","../../test-harness/core/**","../../test-harness/core-diagnostic/**","../../test-harness/core-expect/**","../../test-harness/core-matrix/**","../../test-harness/core-sandbox/**","../../type-guard/core/**","../../upstream-fork/p-limit/**","../../../.gitignore","../../../oxlint.config.ts","../../../unit_test_exempt_packages.json","../../../pnpm-lock.yaml","../../../pnpm-workspace.yaml","../../../.browserslistrc","../../../browserslist-data.lock.json","../../../chromapm.lock.json","../../../chromapm.plan.jsonc","../../../pants.toml"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/terminal-recording/windows-desktop-video:format:oxlint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.oxlint",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', ['--fix'])"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/terminal-recording/windows-desktop-video:test:unit
# Workspace: package declares this task runs in the workspace
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])"],
    execution_dependencies=[":sources", "//:gitignore", ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "LICENSES/**","README.md","bin/**","package.json","src/**","tsconfig.json","../../agent-harness-shared/text-scan/**","../../async-time/core/**","../../caught-value/core/**","../../config/rolldown/**","../../config/typescript/**","../../const/core/**","../../container-limit/core/**","../../env-local-json/core/**","../../fs-path/core/**","../../hyperscript/core/**","../../logger/core/**","../../mvm/cli/**","../../mvm/guest-name/**","../../named-error/core/**","../../null-record/core/**","../../numeric-format/core/**","../../or-throw/core/**","../../repository-link/check/**","../../scratch/parent/**","../../shell-argument/core/**","../../terminal-recording/recorder/**","../../test-harness/core/**","../../test-harness/core-diagnostic/**","../../test-harness/core-expect/**","../../test-harness/core-matrix/**","../../test-harness/core-sandbox/**","../../type-guard/core/**","../../upstream-fork/p-limit/**","../../../.gitignore","../../../oxlint.config.ts","../../../unit_test_exempt_packages.json","../../../pnpm-lock.yaml","../../../pnpm-workspace.yaml","../../../.browserslistrc","../../../browserslist-data.lock.json","../../../chromapm.lock.json","../../../chromapm.plan.jsonc","../../../pants.toml"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
