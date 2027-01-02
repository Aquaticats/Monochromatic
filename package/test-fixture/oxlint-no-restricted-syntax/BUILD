# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/test-fixture/oxlint-no-restricted-syntax:lint-fixture
adhoc_tool(
    name="lint-fixture",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "oxlint",
        "-c",
        ".oxlintrc.fixture.json",
        "src/invalid",
        "src/valid",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//package/oxlint-plugin/no-restricted-syntax:dist_final_node_after_build",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:dist_final_node_after_build",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
        "//:workspace_sources_package_test-fixture_oxlint-no-restricted-syntax",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/test-fixture/oxlint-no-restricted-syntax:lint-fixture-readonly
adhoc_tool(
    name="lint-fixture-readonly",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "oxlint",
        "--threads",
        "1",
        "-c",
        ".oxlintrc.readonly.fixture.json",
        "src/readonly-valid.ts",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//package/oxlint-plugin/no-restricted-syntax:dist_final_node_after_build",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:dist_final_node_after_build",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
        "//:workspace_sources_package_test-fixture_oxlint-no-restricted-syntax",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/test-fixture/oxlint-no-restricted-syntax:lint-fixture-readonly-invalid
adhoc_tool(
    name="lint-fixture-readonly-invalid",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "oxlint",
        "--threads",
        "1",
        "-c",
        ".oxlintrc.readonly.fixture.json",
        "src/readonly-invalid.ts",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//package/oxlint-plugin/no-restricted-syntax:dist_final_node_after_build",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:dist_final_node_after_build",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
        "//:workspace_sources_package_test-fixture_oxlint-no-restricted-syntax",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/test-fixture/oxlint-no-restricted-syntax:lint-fixture-readonly-provenance
adhoc_tool(
    name="lint-fixture-readonly-provenance",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "oxlint",
        "--threads",
        "1",
        "-c",
        ".oxlintrc.readonly.fixture.json",
        "src/readonly-result-provenance-invalid.ts",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//package/oxlint-plugin/no-restricted-syntax:dist_final_node_after_build",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:dist_final_node_after_build",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
        "//:workspace_sources_package_test-fixture_oxlint-no-restricted-syntax",
    ],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/test-fixture/oxlint-no-restricted-syntax:lint-fixture-readonly-catalog-free
adhoc_tool(
    name="lint-fixture-readonly-catalog-free",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "oxlint",
        "--threads",
        "1",
        "-c",
        ".oxlintrc.readonly.fixture.json",
        "src/readonly-catalog-free-invalid.ts",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        "//package/oxlint-plugin/no-restricted-syntax:dist_final_node_after_build",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:dist_final_node_after_build",
        "//:sandbox_deps_manifest",
        "//:sandbox_setup",
        "//:sandbox_root_inputs",
        "//:sandbox_tools",
        "//:workspace_sources_package_test-fixture_oxlint-no-restricted-syntax",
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
package_reads(for_own_checks=["caught-value/core", "ownership-marker/foreign-borrowed"])
check_repository_lint()
