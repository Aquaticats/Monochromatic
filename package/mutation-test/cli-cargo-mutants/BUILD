# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/mutation-test/cli-cargo-mutants:lint
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types", ":lint.oxlint", ":lint.clippy", "//:sandbox_deps_manifest", "//:sandbox_setup", "//:sandbox_root_inputs", "//:sandbox_tools", "//:workspace_sources_package_mutation-test_cli-cargo-mutants", "//:external_inputs_package_mutation-test_cli-cargo-mutants"],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mutation-test/cli-cargo-mutants:lint:types
# Workspace: writes its TypeScript build info into the package cache folder in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])"],
    execution_dependencies=[":sources", "//:gitignore", "//:workspace_sources_package_mutation-test_cli-cargo-mutants"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["LICENSES/**", "README.md", "bin/**", "package.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../ownership-marker/foreign-borrowed/LICENSES/**", "../../ownership-marker/foreign-borrowed/README.md", "../../ownership-marker/foreign-borrowed/package.json", "../../ownership-marker/foreign-borrowed/src/**", "../../ownership-marker/foreign-borrowed/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "../../forbidden-strings/core/.cargo/mutants.toml", "../../forbidden-strings/core/bin/build-test-image.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mutation-test/cli-cargo-mutants:lint:oxlint
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', [])"],
    execution_dependencies=[":sources", "//:gitignore", "//:workspace_sources_package_mutation-test_cli-cargo-mutants"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["LICENSES/**", "README.md", "bin/**", "package.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../ownership-marker/foreign-borrowed/LICENSES/**", "../../ownership-marker/foreign-borrowed/README.md", "../../ownership-marker/foreign-borrowed/package.json", "../../ownership-marker/foreign-borrowed/src/**", "../../ownership-marker/foreign-borrowed/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "../../forbidden-strings/core/.cargo/mutants.toml", "../../forbidden-strings/core/bin/build-test-image.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mutation-test/cli-cargo-mutants:format:oxlint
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

# task //package/mutation-test/cli-cargo-mutants:test:unit
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])"],
    execution_dependencies=[":sources", "//:gitignore", "//:workspace_sources_package_mutation-test_cli-cargo-mutants"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["LICENSES/**", "README.md", "bin/**", "package.json", "src/**", "tsconfig.json", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../ownership-marker/foreign-borrowed/LICENSES/**", "../../ownership-marker/foreign-borrowed/README.md", "../../ownership-marker/foreign-borrowed/package.json", "../../ownership-marker/foreign-borrowed/src/**", "../../ownership-marker/foreign-borrowed/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "../../forbidden-strings/core/.cargo/mutants.toml", "../../forbidden-strings/core/bin/build-test-image.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "MONOCHROMATIC_TEST_CASE_TASKS=30", "MONOCHROMATIC_TEST_FILE_TASKS=46"],
    timeout=900,
    log_output=True,
)

# task //package/mutation-test/cli-cargo-mutants:campaign:parallel
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="campaign.parallel",
    command="exec node bin/mutation-parallel.ts \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/mutation-test/cli-cargo-mutants:campaign:gate-slot
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="campaign.gate-slot",
    command="exec node bin/gate-slot.ts \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# Both steps write Cargo.lock. Reading it in the execution dependencies makes Pants
# replay the seed copy after Cargo publishes its resolution, losing the new lock.
files(name="rust_lock_inputs", sources=["Cargo.toml", "src/**/*.rs", "tests/**/*.rs"])

# Seed with the Git wrapper versions before Cargo resolves this workspace.
adhoc_tool(
    name="rust.lock.seed",
    runnable="//:cp",
    args=["../../git-policy/cli/Cargo.lock", "Cargo.lock"],
    execution_dependencies=[":rust_lock_inputs", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="rust.lock.subject",
    runnable="//:cargo",
    args=["update", "--workspace", "--offline"],
    execution_dependencies=[":rust_lock_inputs", "//:gitignore", ":rust.lock.seed"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="rust.lock",
    runnable="//:cargo",
    args=["update", "--workspace", "--offline"],
    execution_dependencies=[":rust_lock_inputs", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="rust.build",
    runnable="//:cargo",
    args=["build", "--locked", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="rust.lint.types",
    runnable="//:cargo",
    args=["check", "--all-targets", "--locked", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="rust.lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--locked", "--offline", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="rust.lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":rust.lint.types", ":rust.lint.clippy"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="rust.format.rust",
    runnable="//:cargo",
    args=["fmt"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="rust.test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# Forward nextest filters to a single package when running focused checks.
run_shell_command(
    name="rust.test.selected",
    command="exec cargo nextest run --locked --offline \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/mutation-test/cli-cargo-mutants:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "asset/**", "fixtures/**", "src/**", "tests/**", "../../starting-and-watching-programs/core-rust/Cargo.toml", "../../starting-and-watching-programs/core-rust/src/**", "../../../clippy.toml"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mutation-test/cli-cargo-mutants:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=["package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts", "package/mutation-test/cli-cargo-mutants", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
