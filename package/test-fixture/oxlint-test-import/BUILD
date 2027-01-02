# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/test-fixture/oxlint-test-import:lint-fixture
adhoc_tool(
    name="lint-fixture",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "oxlint",
        "-c",
        ".oxlintrc.fixture.json",
        "case/",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//package/oxlint-plugin/test-import:dist_final_node_after_build",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
        "//:workspace_sources_package_test-fixture_oxlint-test-import",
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
package_reads(for_own_checks=["test-harness/core"])
check_repository_lint()
