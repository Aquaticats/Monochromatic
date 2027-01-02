# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# Files outside this package that its tasks read: workspace dependencies and root configuration.
crate_release_shared_reads = [
    "LICENSES/**",
    "README.md",
    "bin/**",
    "package.json",
    "releasable-crates.json",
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
    "../../download-retry/core/LICENSES/**",
    "../../download-retry/core/README.md",
    "../../download-retry/core/package.json",
    "../../download-retry/core/src/**",
    "../../download-retry/core/tsconfig.json",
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
    "../../shell-argument/core/LICENSES/**",
    "../../shell-argument/core/README.md",
    "../../shell-argument/core/package.json",
    "../../shell-argument/core/src/**",
    "../../shell-argument/core/tsconfig.json",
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
    "../../../.github/actions/pants-setup/**",
    "../../../.github/workflows/**",
    "../../../.github/workflows/cargo-publish.yml",
]

# Files outside this package that its unit tests read.
crate_release_test_reads = [
    "../../../**/Cargo.lock",
    "../../../.github/actions/cargo-github-release-crate/**",
    "../../**/BUILD",
    "../../**/Cargo.toml",
]

# Keep the workflow choices and push paths in sync with releasable-crates.json.
adhoc_tool(
    name="write.workflow-crate-lists",
    runnable="//:node",
    args=["bin/write-workflow-crate-lists.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME"],
    log_output=True,
)

# task //package/crate-release/cli:lint
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":lint.types",
        ":lint.oxlint",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
        "//:workspace_sources_package_crate-release_cli",
        "//:external_inputs_package_crate-release_cli",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/crate-release/cli:lint:types
# Workspace: writes its TypeScript build info into the package cache folder in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:tsrs",
    args=["--build"],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//:workspace_sources_package_crate-release_cli",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=crate_release_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/crate-release/cli:lint:oxlint
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:oxlint",
    args=[],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//:workspace_sources_package_crate-release_cli",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=crate_release_shared_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/crate-release/cli:format:oxlint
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

# task //package/crate-release/cli:test:unit
# Workspace: package declares this task runs in the workspace
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=crate_release_shared_reads + crate_release_test_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/crate-release/cli:release
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release",
    command="exec node bin/dispatch-release.ts \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/crate-release/cli:release:wait
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release.wait",
    command="exec node bin/await-release.ts \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //package/crate-release/cli:release:run
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="release.run",
    runnable="//:node",
    args=["bin/release.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=crate_release_shared_reads,
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "FORBIDDEN_STRINGS_RULES",
        "GITHUB_OUTPUT",
        "GITHUB_REPOSITORY",
        "GITHUB_SHA",
        "PNPM_CONFIG_STORE_DIR",
        "SLINT_EMIT_DEBUG_INFO",
        "SLINT_ENABLE_EXPERIMENTAL_FEATURES",
    ],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/crate-release/cli:release:push
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="release.push",
    runnable="//:node",
    args=["bin/push-release.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=crate_release_shared_reads,
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "FORBIDDEN_STRINGS_RULES",
        "GITHUB_OUTPUT",
        "GITHUB_REPOSITORY",
        "GITHUB_SHA",
        "PNPM_CONFIG_STORE_DIR",
        "SLINT_EMIT_DEBUG_INFO",
        "SLINT_ENABLE_EXPERIMENTAL_FEATURES",
    ],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //package/crate-release/cli:release:wait:commit
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="release.wait.commit",
    command="exec node bin/wait-publish.ts \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["caught-value/core", "download-retry/core", "monorepo-task/core-exec", "shell-argument/core"], for_own_checks=["config/typescript", "terminal-recording/recorder", "test-harness/core"], files_of=["config/rolldown", "type-guard/core"], others=["//:files_Cargo_lock", "//:files_github_actions_cargo_github_release_crate", "//:files_github_actions_pants_setup", "//:files_github_workflows", "//:file_github_workflows_cargo_publish_yml", "//:files_package_BUILD", "//:files_package_Cargo_toml"])
check_types()
check_oxlint()
check_unit()
check_repository_lint()
