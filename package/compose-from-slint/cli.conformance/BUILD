# Pants task definitions for this package.

files(
    name="sources",
    sources=["**/*", "!dist/**", "!target/**", "!**/build/**", "!**/.gradle/**"],
)

# task //package/compose-from-slint/cli.conformance:lint
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":lint.oxlint",
        ":lint.types",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
        "//:workspace_sources_package_compose-from-slint_cli.conformance",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/compose-from-slint/cli.conformance:lint:oxlint
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:oxlint",
    args=[],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//:workspace_sources_package_compose-from-slint_cli.conformance",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "LICENSES/**",
        "README.md",
        "examples/**",
        "package.json",
        "renderer/**",
        "shared/**",
        "src/**",
        "test-fixtures/**",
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
        "../../async-time/core/**",
        "../../caught-value/core/**",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../config/rolldown/**",
        "../../config/typescript/**",
        "../../const/core/**",
        "../../fs-path/core/**",
        "../../logger/core/**",
        "../../numeric-format/core/**",
        "../../or-throw/core/**",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../test-harness/core/**",
        "../../test-harness/core-diagnostic/**",
        "../../test-harness/core-expect/**",
        "../../test-harness/core-sandbox/**",
        "../../type-guard/core/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/compose-from-slint/cli.conformance:lint:types
# Workspace: writes its TypeScript build info into the package cache folder in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:tsrs",
    args=["--build"],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//:workspace_sources_package_compose-from-slint_cli.conformance",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "LICENSES/**",
        "README.md",
        "examples/**",
        "package.json",
        "renderer/**",
        "shared/**",
        "src/**",
        "test-fixtures/**",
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
        "../../async-time/core/**",
        "../../caught-value/core/**",
        "../../config/oxlint/src/**",
        "../../config/oxlint/package.json",
        "../../config/oxlint/tsconfig.json",
        "../../config/oxlint/rolldown.node.config.ts",
        "../../config/rolldown/**",
        "../../config/typescript/**",
        "../../const/core/**",
        "../../fs-path/core/**",
        "../../logger/core/**",
        "../../numeric-format/core/**",
        "../../or-throw/core/**",
        "../../oxlint-plugin/*/src/**",
        "../../oxlint-plugin/*/package.json",
        "../../oxlint-plugin/*/tsconfig.json",
        "../../oxlint-plugin/*/rolldown.node.config.ts",
        "../../test-harness/core/**",
        "../../test-harness/core-diagnostic/**",
        "../../test-harness/core-expect/**",
        "../../test-harness/core-sandbox/**",
        "../../type-guard/core/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/compose-from-slint/cli.conformance:test:unit
# Workspace: runs the bench through Node, which starts the Gradle renderer and the Slint viewer from the checkout
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import(\"node:fs\");\nconst { join, resolve } = await import(\"node:path\");\nconst { execFileSync } = await import(\"node:child_process\");\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start);\n  while (!existsSync(join(current, \"pants.toml\"))) {\n    const parent = resolve(current, \"..\");\n    if (parent === current) { return resolve(start); }\n    current = parent;\n  }\n  return current;\n};\nconst monorepoRoot = findMonorepoRoot(process.cwd());\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath);\n  const built = join(packageRoot, \"dist\", \"final\", \"node\", entryName + \".mjs\");\n  const source = join(packageRoot, \"src\", entryName + \".ts\");\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null;\n  if (entry === null) { throw new Error(\"missing built or source entry: \" + packagePath + \"/\" + entryName); }\n  execFileSync(\"node\", [entry, ...entryArgs], { stdio: \"inherit\" });\n};\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode(\"package/monorepo-task/core-exec\", \"ensure-oxlint-config\", []);\n};\n\nrunWorkspaceNode(\"package/monorepo-task/core-exec\", \"root-unit-test-discovery\", []);",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//:workspace_sources_package_compose-from-slint_cli.conformance",
        "//package/compose-from-slint/cli:build",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "JAVA_HOME",
        "ANDROID_HOME",
        "ANDROID_SDK_ROOT",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
    ],
    timeout=1200,
    log_output=True,
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(for_own_checks=["config/typescript", "test-harness/core"], files_of=["config/rolldown", "type-guard/core"])
check_types()
check_oxlint()
check_unit(needs=["//package/compose-from-slint/cli:build"], sees=["JAVA_HOME", "ANDROID_HOME", "ANDROID_SDK_ROOT", "DBUS_SESSION_BUS_ADDRESS"])
check_repository_lint()
