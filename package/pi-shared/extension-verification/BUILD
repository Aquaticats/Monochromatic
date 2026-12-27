# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])
files(name="build_outputs", sources=["dist/**"])

# Files outside this package that its tasks read: workspace dependencies and root configuration.
extension_shared_reads = [
    "LICENSES/**",
    "README.md",
    "doc/**",
    "lint-boundaries.md",
    "package.json",
    "rolldown.node.config.ts",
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
    "../../async-time/core/LICENSES/**",
    "../../async-time/core/README.md",
    "../../async-time/core/package.json",
    "../../async-time/core/rolldown.browser.config.ts",
    "../../async-time/core/src/**",
    "../../async-time/core/tsconfig.json",
    "../../caught-value/core/LICENSES/**",
    "../../caught-value/core/README.md",
    "../../caught-value/core/package.json",
    "../../caught-value/core/rolldown.browser.config.ts",
    "../../caught-value/core/src/**",
    "../../caught-value/core/tsconfig.json",
    "../../config/rolldown/LICENSES/**",
    "../../config/rolldown/README.md",
    "../../config/rolldown/doc/**",
    "../../config/rolldown/package.json",
    "../../config/rolldown/rolldown.node.config.ts",
    "../../config/rolldown/src/**",
    "../../config/rolldown/tsconfig.json",
    "../../config/typescript/LICENSES/**",
    "../../config/typescript/README.md",
    "../../config/typescript/astro.example.tsconfig.json",
    "../../config/typescript/dom.example.tsconfig.json",
    "../../config/typescript/example.tsconfig.json",
    "../../config/typescript/package.json",
    "../../config/typescript/src/**",
    "../../config/typescript/tsconfig.astro.json",
    "../../config/typescript/tsconfig.dom.json",
    "../../config/typescript/tsconfig.json",
    "../../config/typescript/tsconfig.options.json",
    "../../const/core/LICENSES/**",
    "../../const/core/README.md",
    "../../const/core/package.json",
    "../../const/core/rolldown.browser.config.ts",
    "../../const/core/src/**",
    "../../const/core/tsconfig.json",
    "../../fs-path/core/CHANGELOG.md",
    "../../fs-path/core/DECISIONS.md",
    "../../fs-path/core/LICENSES/**",
    "../../fs-path/core/README.md",
    "../../fs-path/core/package.json",
    "../../fs-path/core/rolldown.browser.config.ts",
    "../../fs-path/core/rolldown.node.config.ts",
    "../../fs-path/core/src/**",
    "../../fs-path/core/tsconfig.json",
    "../../logger/core/CHANGELOG.md",
    "../../logger/core/DECISIONS.md",
    "../../logger/core/LICENSES/**",
    "../../logger/core/README.md",
    "../../logger/core/bulletproofing.plan.md",
    "../../logger/core/doc/**",
    "../../logger/core/package.json",
    "../../logger/core/rolldown.browser.config.ts",
    "../../logger/core/rolldown.node.config.ts",
    "../../logger/core/src/**",
    "../../logger/core/tsconfig.json",
    "../../numeric-format/core/LICENSES/**",
    "../../numeric-format/core/README.md",
    "../../numeric-format/core/package.json",
    "../../numeric-format/core/rolldown.browser.config.ts",
    "../../numeric-format/core/src/**",
    "../../numeric-format/core/tsconfig.json",
    "../../or-throw/core/LICENSES/**",
    "../../or-throw/core/README.md",
    "../../or-throw/core/package.json",
    "../../or-throw/core/rolldown.browser.config.ts",
    "../../or-throw/core/src/**",
    "../../or-throw/core/tsconfig.json",
    "../../test-harness/core/ARCHITECTURE.plan.md",
    "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md",
    "../../test-harness/core/LICENSES/**",
    "../../test-harness/core/PROBLEM-inline-error-logging.md",
    "../../test-harness/core/README.md",
    "../../test-harness/core/architecture.svg",
    "../../test-harness/core/package.json",
    "../../test-harness/core/rolldown.browser.config.ts",
    "../../test-harness/core/rolldown.client.config.ts",
    "../../test-harness/core/rolldown.node.config.ts",
    "../../test-harness/core/src/**",
    "../../test-harness/core/tsconfig.json",
    "../../test-harness/core-diagnostic/LICENSES/**",
    "../../test-harness/core-diagnostic/README.md",
    "../../test-harness/core-diagnostic/package.json",
    "../../test-harness/core-diagnostic/rolldown.browser.config.ts",
    "../../test-harness/core-diagnostic/rolldown.node.config.ts",
    "../../test-harness/core-diagnostic/src/**",
    "../../test-harness/core-diagnostic/tsconfig.json",
    "../../test-harness/core-expect/LICENSES/**",
    "../../test-harness/core-expect/README.md",
    "../../test-harness/core-expect/package.json",
    "../../test-harness/core-expect/rolldown.browser.config.ts",
    "../../test-harness/core-expect/src/**",
    "../../test-harness/core-expect/tsconfig.json",
    "../../test-harness/core-sandbox/LICENSES/**",
    "../../test-harness/core-sandbox/README.md",
    "../../test-harness/core-sandbox/package.json",
    "../../test-harness/core-sandbox/rolldown.browser.config.ts",
    "../../test-harness/core-sandbox/src/**",
    "../../test-harness/core-sandbox/tsconfig.json",
    "../../type-guard/core/LICENSES/**",
    "../../type-guard/core/README.md",
    "../../type-guard/core/package.json",
    "../../type-guard/core/rolldown.browser.config.ts",
    "../../type-guard/core/src/**",
    "../../type-guard/core/tsconfig.json",
]

# Files outside this package that its unit tests read.
extension_test_reads = [
    "../../pi-plugin/*/src/verify-extension.ts",
    "../../search-fetch/pi-plugin/src/verify-extension.ts",
]

# task //package/pi-shared/extension-verification:build
# Workspace: writes build outputs into the checkout where people and later tasks read them
adhoc_tool(
    name="build",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":build.js"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:build:js
# Workspace: writes build outputs into the checkout where people and later tasks read them
adhoc_tool(
    name="build.js",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":build.js.node"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:build:js:node
# Workspace: writes build outputs into the checkout where people and later tasks read them
adhoc_tool(
    name="build.js.node",
    runnable="//:rolldown",
    args=["--configLoader", "native", "--config", "rolldown.node.config.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:watch:build
# Workspace: writes build outputs into the checkout where people and later tasks read them
adhoc_tool(
    name="watch.build",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":watch.build.js"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

# task //package/pi-shared/extension-verification:watch:build:js
# Workspace: writes build outputs into the checkout where people and later tasks read them
adhoc_tool(
    name="watch.build.js",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":watch.build.js.node"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

# task //package/pi-shared/extension-verification:watch:build:js:node
# Workspace: writes build outputs into the checkout where people and later tasks read them
adhoc_tool(
    name="watch.build.js.node",
    runnable="//:rolldown",
    args=["--watch", "--configLoader", "native", "--config", "rolldown.node.config.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

# task //package/pi-shared/extension-verification:lint
adhoc_tool(
    name="_lint_step_0",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":build.js.node",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_1",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', [])",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_lint_step_0",
        ":build.js.node",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_lint_step_1",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools_without_built_config_oxlint",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:lint:types
# Workspace: writes its TypeScript build info into the package cache folder in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":build_outputs",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:buildAndLint:types
# Workspace: runs after a build task whose outputs it reads in the checkout
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_buildAndLint.types_step_0",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="buildAndLint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_buildAndLint.types_step_1",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:lint:oxlint
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', [])",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":build.js.node",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:format:oxlint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.oxlint",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', ['--fix'])",
    ],
    execution_dependencies=[":sources", "//:gitignore", ":build.js.node"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:format:dprint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.dprint",
    runnable="//:dprint",
    args=["fmt", "."],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:test:unit
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":build",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads + extension_test_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/pi-shared/extension-verification:buildAndTest
# Workspace: runs after a build task whose outputs it reads in the checkout
adhoc_tool(
    name="_buildAndTest_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndTest_step_1",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_buildAndTest_step_0",
        ":build",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="buildAndTest",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_buildAndTest_step_1",
        "//:workspace_sources_package_pi-shared_extension-verification",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=extension_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)
