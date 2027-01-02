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
    runnable="//:tsrs",
    args=["--build"],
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

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads()
check_types()
check_repository_lint()
