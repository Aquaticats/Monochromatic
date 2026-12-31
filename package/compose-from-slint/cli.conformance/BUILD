# Pants task definitions for this package.

files(
    name="sources",
    sources=["**/*", "!dist/**", "!target/**", "!**/build/**", "!**/.gradle/**"],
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
