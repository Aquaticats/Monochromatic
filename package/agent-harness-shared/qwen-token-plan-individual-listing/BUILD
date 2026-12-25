# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**", "!src/generated/**"])
# The build writes the generated source too, which "sources" leaves out: without it here, check:generated never found
# the file in its sandbox.
files(name="build_outputs", sources=["dist/**", "src/generated/**"])

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:build
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_build_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_build_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_build_step_0", ":build.js"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="build",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_build_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:build:generate
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.generate",
    runnable="//:node",
    args=["src/generate-pi-owned-facts.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:check:generated
adhoc_tool(
    name="check.generated",
    runnable="//:node",
    args=["../../monorepo-task/pants-build/src/sandbox-setup.ts", "--", "node", "src/generate-pi-owned-facts.ts", "--check"],
    execution_dependencies=[":sources", "//:gitignore", ":build_outputs", "//:sandbox_deps_manifest", "//:sandbox_setup", "//:sandbox_root_inputs", "//:sandbox_tools", "//:workspace_sources_package_agent-harness-shared_qwen-token-plan-individual-listing"],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:build:js
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_build.js_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_build.js_step_1",
    runnable="//:node",
    args=["src/generate-pi-owned-facts.ts", "--check"],
    execution_dependencies=[":sources", "//:gitignore", ":_build.js_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_build.js_step_2",
    runnable="//:rolldown",
    args=["--configLoader", "native", "--config", "rolldown.node.config.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_build.js_step_1", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="build.js",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_build.js_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:build:js:node
# Workspace: writes build outputs into the checkout where people and later tasks read them
adhoc_tool(
    name="build.js.node",
    runnable="//:rolldown",
    args=["--configLoader", "native", "--config", "rolldown.node.config.ts"],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../../.browserslistrc", "../../../.gitignore", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../oxlint.config.ts", "../../../pants.toml", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../unit_test_exempt_packages.json", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/oxlint/package.json", "../../config/oxlint/rolldown.node.config.ts", "../../config/oxlint/src/**", "../../config/oxlint/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../env-local-json/core/LICENSES/**", "../../env-local-json/core/README.md", "../../env-local-json/core/package.json", "../../env-local-json/core/rolldown.node.config.ts", "../../env-local-json/core/src/**", "../../env-local-json/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../null-record/core/LICENSES/**", "../../null-record/core/README.md", "../../null-record/core/package.json", "../../null-record/core/rolldown.browser.config.ts", "../../null-record/core/src/**", "../../null-record/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/tsconfig.json", "../../repository-link/check/LICENSES/**", "../../repository-link/check/README.md", "../../repository-link/check/package.json", "../../repository-link/check/rolldown.node.config.ts", "../../repository-link/check/src/**", "../../repository-link/check/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-matrix/DECISION.synchronous-canonical-home-in-pnpm-store-mount.md", "../../test-harness/core-matrix/LICENSES/**", "../../test-harness/core-matrix/README.md", "../../test-harness/core-matrix/package.json", "../../test-harness/core-matrix/rolldown.node.config.ts", "../../test-harness/core-matrix/src/**", "../../test-harness/core-matrix/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "LICENSES/**", "README.md", "lint-boundaries.md", "package.json", "rolldown.node.config.ts", "src/**", "tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:watch:build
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
    workspace_invalidation_sources=["../../../.browserslistrc", "../../../.gitignore", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../oxlint.config.ts", "../../../pants.toml", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../unit_test_exempt_packages.json", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/oxlint/package.json", "../../config/oxlint/rolldown.node.config.ts", "../../config/oxlint/src/**", "../../config/oxlint/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../env-local-json/core/LICENSES/**", "../../env-local-json/core/README.md", "../../env-local-json/core/package.json", "../../env-local-json/core/rolldown.node.config.ts", "../../env-local-json/core/src/**", "../../env-local-json/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../null-record/core/LICENSES/**", "../../null-record/core/README.md", "../../null-record/core/package.json", "../../null-record/core/rolldown.browser.config.ts", "../../null-record/core/src/**", "../../null-record/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/tsconfig.json", "../../repository-link/check/LICENSES/**", "../../repository-link/check/README.md", "../../repository-link/check/package.json", "../../repository-link/check/rolldown.node.config.ts", "../../repository-link/check/src/**", "../../repository-link/check/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-matrix/DECISION.synchronous-canonical-home-in-pnpm-store-mount.md", "../../test-harness/core-matrix/LICENSES/**", "../../test-harness/core-matrix/README.md", "../../test-harness/core-matrix/package.json", "../../test-harness/core-matrix/rolldown.node.config.ts", "../../test-harness/core-matrix/src/**", "../../test-harness/core-matrix/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "LICENSES/**", "README.md", "lint-boundaries.md", "package.json", "rolldown.node.config.ts", "src/**", "tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:watch:build:js
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_watch.build.js_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

adhoc_tool(
    name="_watch.build.js_step_1",
    runnable="//:node",
    args=["src/generate-pi-owned-facts.ts", "--check"],
    execution_dependencies=[":sources", "//:gitignore", ":_watch.build.js_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_watch.build.js_step_2",
    runnable="//:rolldown",
    args=["--watch", "--configLoader", "native", "--config", "rolldown.node.config.ts"],
    execution_dependencies=[":sources", "//:gitignore", ":_watch.build.js_step_1", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

adhoc_tool(
    name="watch.build.js",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_watch.build.js_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:watch:build:js:node
# Workspace: writes build outputs into the checkout where people and later tasks read them
adhoc_tool(
    name="watch.build.js.node",
    runnable="//:rolldown",
    args=["--watch", "--configLoader", "native", "--config", "rolldown.node.config.ts"],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../../.browserslistrc", "../../../.gitignore", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../oxlint.config.ts", "../../../pants.toml", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../unit_test_exempt_packages.json", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/oxlint/package.json", "../../config/oxlint/rolldown.node.config.ts", "../../config/oxlint/src/**", "../../config/oxlint/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../env-local-json/core/LICENSES/**", "../../env-local-json/core/README.md", "../../env-local-json/core/package.json", "../../env-local-json/core/rolldown.node.config.ts", "../../env-local-json/core/src/**", "../../env-local-json/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../null-record/core/LICENSES/**", "../../null-record/core/README.md", "../../null-record/core/package.json", "../../null-record/core/rolldown.browser.config.ts", "../../null-record/core/src/**", "../../null-record/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/tsconfig.json", "../../repository-link/check/LICENSES/**", "../../repository-link/check/README.md", "../../repository-link/check/package.json", "../../repository-link/check/rolldown.node.config.ts", "../../repository-link/check/src/**", "../../repository-link/check/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-matrix/DECISION.synchronous-canonical-home-in-pnpm-store-mount.md", "../../test-harness/core-matrix/LICENSES/**", "../../test-harness/core-matrix/README.md", "../../test-harness/core-matrix/package.json", "../../test-harness/core-matrix/rolldown.node.config.ts", "../../test-harness/core-matrix/src/**", "../../test-harness/core-matrix/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "LICENSES/**", "README.md", "lint-boundaries.md", "package.json", "rolldown.node.config.ts", "src/**", "tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:lint
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types", ":lint.oxlint", ":build_outputs", "//:sandbox_deps_manifest", "//:sandbox_setup", "//:sandbox_root_inputs", "//:sandbox_tools_without_built_config_oxlint", "//:workspace_sources_package_agent-harness-shared_qwen-token-plan-individual-listing"],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:lint:types
adhoc_tool(
    name="_lint.types_step_0",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])"],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate", ":build_outputs", "//:workspace_sources_package_agent-harness-shared_qwen-token-plan-individual-listing"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../../.browserslistrc", "../../../.gitignore", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../oxlint.config.ts", "../../../pants.toml", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../unit_test_exempt_packages.json", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/oxlint/package.json", "../../config/oxlint/rolldown.node.config.ts", "../../config/oxlint/src/**", "../../config/oxlint/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../env-local-json/core/LICENSES/**", "../../env-local-json/core/README.md", "../../env-local-json/core/package.json", "../../env-local-json/core/rolldown.node.config.ts", "../../env-local-json/core/src/**", "../../env-local-json/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../null-record/core/LICENSES/**", "../../null-record/core/README.md", "../../null-record/core/package.json", "../../null-record/core/rolldown.browser.config.ts", "../../null-record/core/src/**", "../../null-record/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/tsconfig.json", "../../repository-link/check/LICENSES/**", "../../repository-link/check/README.md", "../../repository-link/check/package.json", "../../repository-link/check/rolldown.node.config.ts", "../../repository-link/check/src/**", "../../repository-link/check/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-matrix/DECISION.synchronous-canonical-home-in-pnpm-store-mount.md", "../../test-harness/core-matrix/LICENSES/**", "../../test-harness/core-matrix/README.md", "../../test-harness/core-matrix/package.json", "../../test-harness/core-matrix/rolldown.node.config.ts", "../../test-harness/core-matrix/src/**", "../../test-harness/core-matrix/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "LICENSES/**", "README.md", "lint-boundaries.md", "package.json", "rolldown.node.config.ts", "src/**", "tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint.types_step_0", ":build_outputs", "//:sandbox_deps_manifest", "//:sandbox_setup", "//:sandbox_root_inputs", "//:sandbox_tools_without_built_config_oxlint", "//:workspace_sources_package_agent-harness-shared_qwen-token-plan-individual-listing"],
    workdir=".",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:buildAndLint:types
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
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
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_0", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="buildAndLint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:lint:types:check
# Workspace: writes its TypeScript build info into the package cache folder in the checkout
adhoc_tool(
    name="lint.types.check",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])"],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate", ":build_outputs", "//:workspace_sources_package_agent-harness-shared_qwen-token-plan-individual-listing"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../../.browserslistrc", "../../../.gitignore", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../oxlint.config.ts", "../../../pants.toml", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../unit_test_exempt_packages.json", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/oxlint/package.json", "../../config/oxlint/rolldown.node.config.ts", "../../config/oxlint/src/**", "../../config/oxlint/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../env-local-json/core/LICENSES/**", "../../env-local-json/core/README.md", "../../env-local-json/core/package.json", "../../env-local-json/core/rolldown.node.config.ts", "../../env-local-json/core/src/**", "../../env-local-json/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../null-record/core/LICENSES/**", "../../null-record/core/README.md", "../../null-record/core/package.json", "../../null-record/core/rolldown.browser.config.ts", "../../null-record/core/src/**", "../../null-record/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/tsconfig.json", "../../repository-link/check/LICENSES/**", "../../repository-link/check/README.md", "../../repository-link/check/package.json", "../../repository-link/check/rolldown.node.config.ts", "../../repository-link/check/src/**", "../../repository-link/check/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-matrix/DECISION.synchronous-canonical-home-in-pnpm-store-mount.md", "../../test-harness/core-matrix/LICENSES/**", "../../test-harness/core-matrix/README.md", "../../test-harness/core-matrix/package.json", "../../test-harness/core-matrix/rolldown.node.config.ts", "../../test-harness/core-matrix/src/**", "../../test-harness/core-matrix/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "LICENSES/**", "README.md", "lint-boundaries.md", "package.json", "rolldown.node.config.ts", "src/**", "tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:lint:oxlint
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', [])"],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate", ":build_outputs", "//:workspace_sources_package_agent-harness-shared_qwen-token-plan-individual-listing"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../../.browserslistrc", "../../../.gitignore", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../oxlint.config.ts", "../../../pants.toml", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../unit_test_exempt_packages.json", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/oxlint/package.json", "../../config/oxlint/rolldown.node.config.ts", "../../config/oxlint/src/**", "../../config/oxlint/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../env-local-json/core/LICENSES/**", "../../env-local-json/core/README.md", "../../env-local-json/core/package.json", "../../env-local-json/core/rolldown.node.config.ts", "../../env-local-json/core/src/**", "../../env-local-json/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../null-record/core/LICENSES/**", "../../null-record/core/README.md", "../../null-record/core/package.json", "../../null-record/core/rolldown.browser.config.ts", "../../null-record/core/src/**", "../../null-record/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/tsconfig.json", "../../repository-link/check/LICENSES/**", "../../repository-link/check/README.md", "../../repository-link/check/package.json", "../../repository-link/check/rolldown.node.config.ts", "../../repository-link/check/src/**", "../../repository-link/check/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-matrix/DECISION.synchronous-canonical-home-in-pnpm-store-mount.md", "../../test-harness/core-matrix/LICENSES/**", "../../test-harness/core-matrix/README.md", "../../test-harness/core-matrix/package.json", "../../test-harness/core-matrix/rolldown.node.config.ts", "../../test-harness/core-matrix/src/**", "../../test-harness/core-matrix/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "LICENSES/**", "README.md", "lint-boundaries.md", "package.json", "rolldown.node.config.ts", "src/**", "tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:format:oxlint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.oxlint",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nensureOxlintConfig()\nrunWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', ['--fix'])"],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:test:unit
# Workspace: builds the shared Oxlint config into the checkout
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])"],
    execution_dependencies=[":sources", "//:gitignore", ":build_outputs", "//:workspace_sources_package_agent-harness-shared_qwen-token-plan-individual-listing"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["../../../.browserslistrc", "../../../.gitignore", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../oxlint.config.ts", "../../../pants.toml", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../unit_test_exempt_packages.json", "../../async-time/core/LICENSES/**", "../../async-time/core/README.md", "../../async-time/core/package.json", "../../async-time/core/rolldown.browser.config.ts", "../../async-time/core/src/**", "../../async-time/core/tsconfig.json", "../../cachyos-image/core/LICENSES/**", "../../cachyos-image/core/README.md", "../../cachyos-image/core/package.json", "../../cachyos-image/core/src/**", "../../cachyos-image/core/tsconfig.json", "../../caught-value/core/LICENSES/**", "../../caught-value/core/README.md", "../../caught-value/core/package.json", "../../caught-value/core/rolldown.browser.config.ts", "../../caught-value/core/src/**", "../../caught-value/core/tsconfig.json", "../../config/oxlint/package.json", "../../config/oxlint/rolldown.node.config.ts", "../../config/oxlint/src/**", "../../config/oxlint/tsconfig.json", "../../config/rolldown/LICENSES/**", "../../config/rolldown/README.md", "../../config/rolldown/doc/**", "../../config/rolldown/package.json", "../../config/rolldown/rolldown.node.config.ts", "../../config/rolldown/src/**", "../../config/rolldown/tsconfig.json", "../../config/typescript/LICENSES/**", "../../config/typescript/README.md", "../../config/typescript/astro.example.tsconfig.json", "../../config/typescript/dom.example.tsconfig.json", "../../config/typescript/example.tsconfig.json", "../../config/typescript/package.json", "../../config/typescript/src/**", "../../config/typescript/tsconfig.astro.json", "../../config/typescript/tsconfig.dom.json", "../../config/typescript/tsconfig.json", "../../config/typescript/tsconfig.options.json", "../../const/core/LICENSES/**", "../../const/core/README.md", "../../const/core/package.json", "../../const/core/rolldown.browser.config.ts", "../../const/core/src/**", "../../const/core/tsconfig.json", "../../container-limit/core/DECISION.sync-cgroup-reads.md", "../../container-limit/core/LICENSES/**", "../../container-limit/core/README.md", "../../container-limit/core/package.json", "../../container-limit/core/src/**", "../../container-limit/core/tsconfig.json", "../../env-local-json/core/LICENSES/**", "../../env-local-json/core/README.md", "../../env-local-json/core/package.json", "../../env-local-json/core/rolldown.node.config.ts", "../../env-local-json/core/src/**", "../../env-local-json/core/tsconfig.json", "../../fs-path/core/CHANGELOG.md", "../../fs-path/core/DECISIONS.md", "../../fs-path/core/LICENSES/**", "../../fs-path/core/README.md", "../../fs-path/core/package.json", "../../fs-path/core/rolldown.browser.config.ts", "../../fs-path/core/rolldown.node.config.ts", "../../fs-path/core/src/**", "../../fs-path/core/tsconfig.json", "../../logger/core/CHANGELOG.md", "../../logger/core/DECISIONS.md", "../../logger/core/LICENSES/**", "../../logger/core/README.md", "../../logger/core/bulletproofing.plan.md", "../../logger/core/doc/**", "../../logger/core/package.json", "../../logger/core/rolldown.browser.config.ts", "../../logger/core/rolldown.node.config.ts", "../../logger/core/src/**", "../../logger/core/tsconfig.json", "../../null-record/core/LICENSES/**", "../../null-record/core/README.md", "../../null-record/core/package.json", "../../null-record/core/rolldown.browser.config.ts", "../../null-record/core/src/**", "../../null-record/core/tsconfig.json", "../../numeric-format/core/LICENSES/**", "../../numeric-format/core/README.md", "../../numeric-format/core/package.json", "../../numeric-format/core/rolldown.browser.config.ts", "../../numeric-format/core/src/**", "../../numeric-format/core/tsconfig.json", "../../or-throw/core/LICENSES/**", "../../or-throw/core/README.md", "../../or-throw/core/package.json", "../../or-throw/core/rolldown.browser.config.ts", "../../or-throw/core/src/**", "../../or-throw/core/tsconfig.json", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/tsconfig.json", "../../repository-link/check/LICENSES/**", "../../repository-link/check/README.md", "../../repository-link/check/package.json", "../../repository-link/check/rolldown.node.config.ts", "../../repository-link/check/src/**", "../../repository-link/check/tsconfig.json", "../../shell-argument/core/LICENSES/**", "../../shell-argument/core/README.md", "../../shell-argument/core/package.json", "../../shell-argument/core/src/**", "../../shell-argument/core/tsconfig.json", "../../test-harness/core-diagnostic/LICENSES/**", "../../test-harness/core-diagnostic/README.md", "../../test-harness/core-diagnostic/package.json", "../../test-harness/core-diagnostic/rolldown.browser.config.ts", "../../test-harness/core-diagnostic/rolldown.node.config.ts", "../../test-harness/core-diagnostic/src/**", "../../test-harness/core-diagnostic/tsconfig.json", "../../test-harness/core-expect/LICENSES/**", "../../test-harness/core-expect/README.md", "../../test-harness/core-expect/package.json", "../../test-harness/core-expect/rolldown.browser.config.ts", "../../test-harness/core-expect/src/**", "../../test-harness/core-expect/tsconfig.json", "../../test-harness/core-matrix/DECISION.synchronous-canonical-home-in-pnpm-store-mount.md", "../../test-harness/core-matrix/LICENSES/**", "../../test-harness/core-matrix/README.md", "../../test-harness/core-matrix/package.json", "../../test-harness/core-matrix/rolldown.node.config.ts", "../../test-harness/core-matrix/src/**", "../../test-harness/core-matrix/tsconfig.json", "../../test-harness/core-sandbox/LICENSES/**", "../../test-harness/core-sandbox/README.md", "../../test-harness/core-sandbox/package.json", "../../test-harness/core-sandbox/rolldown.browser.config.ts", "../../test-harness/core-sandbox/src/**", "../../test-harness/core-sandbox/tsconfig.json", "../../test-harness/core/ARCHITECTURE.plan.md", "../../test-harness/core/DECISION.sync-scratch-root-and-native-then.md", "../../test-harness/core/LICENSES/**", "../../test-harness/core/PROBLEM-inline-error-logging.md", "../../test-harness/core/README.md", "../../test-harness/core/architecture.svg", "../../test-harness/core/package.json", "../../test-harness/core/rolldown.browser.config.ts", "../../test-harness/core/rolldown.client.config.ts", "../../test-harness/core/rolldown.node.config.ts", "../../test-harness/core/src/**", "../../test-harness/core/tsconfig.json", "../../type-guard/core/LICENSES/**", "../../type-guard/core/README.md", "../../type-guard/core/package.json", "../../type-guard/core/rolldown.browser.config.ts", "../../type-guard/core/src/**", "../../type-guard/core/tsconfig.json", "LICENSES/**", "README.md", "lint-boundaries.md", "package.json", "rolldown.node.config.ts", "src/**", "tsconfig.json"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:buildAndTest
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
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
    args=["--input-type=module-typescript", "-e", "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])"],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndTest_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="buildAndTest",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndTest_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/agent-harness-shared/qwen-token-plan-individual-listing:refresh-snapshot
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="refresh-snapshot",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { writeFileSync } = await import('node:fs')\nconst { readEnvLocalJson } = await import('@monochromatic-dev/env-local-json-core/ts')\nconst {\n  fetchQwenTokenPlanIndividualListing,\n  qwenTokenPlanIndividualFacts,\n  qwenTokenPlanIndividualListingSnapshot,\n  QWEN_TOKEN_PLAN_INDIVIDUAL_CREDENTIAL_NAME,\n} = await import('./dist/final/node/index.mjs')\n// Base URLs stay per harness (`doc/planning/qwen-token-plan-individual-provider.md`\n// section \"Settled decisions\"); this task fetches the DSH-side host, which serves\n// byte-identical bodies to the pi-side host from the same NLB.\nconst LISTING_BASE_URL = 'https://token-plan.maas.qwencloudapi.com/compatible-mode/v1'\n// models.dev serves its v2 file-schema dump at this route (verified against\n// `packages/web/src/server.ts` in the models.dev repository, 2026-11-11).\nconst MODELS_DEV_V2_URL = 'https://models.dev/experimental/v2.0/api.json'\nconst MODELS_DEV_PROVIDER_ID = 'alibaba-token-plan'\nconst { values: storeValues } = await readEnvLocalJson({\n  keys: [QWEN_TOKEN_PLAN_INDIVIDUAL_CREDENTIAL_NAME],\n  env: process.env,\n})\nconst resolvedEnvironment = {\n  ...process.env,\n  ...storeValues,\n}\nconst apiKey = resolvedEnvironment[QWEN_TOKEN_PLAN_INDIVIDUAL_CREDENTIAL_NAME]\nif (apiKey === undefined || apiKey.length === 0) {\n  throw new Error(`refresh-snapshot needs ${QWEN_TOKEN_PLAN_INDIVIDUAL_CREDENTIAL_NAME} in the environment or the encrypted env store`)\n}\nconst listing = await fetchQwenTokenPlanIndividualListing({ baseUrl: LISTING_BASE_URL, apiKey })\nconst factsById = new Map(qwenTokenPlanIndividualFacts.map(function toEntry(row) { return [row.id, row] }))\nconst liveIds = new Set(listing.map(function toId(entry) { return entry.id }))\nconst servedIds = new Set(qwenTokenPlanIndividualListingSnapshot.entries.map(function toId(entry) { return entry.id }))\nconsole.log(`live listing entries: ${listing.length}`)\nconsole.log(`served snapshot entries: ${qwenTokenPlanIndividualListingSnapshot.entries.length}`)\nfor (const entry of listing) {\n  if (!servedIds.has(entry.id)) { console.log(`drift: new model ${entry.id}${factsById.has(entry.id) ? '' : ' (no facts row)'}`) }\n}\nfor (const entry of qwenTokenPlanIndividualListingSnapshot.entries) {\n  if (!liveIds.has(entry.id)) { console.log(`drift: retired model ${entry.id}`) }\n}\nfor (const row of qwenTokenPlanIndividualFacts) {\n  if (!liveIds.has(row.id)) { console.log(`drift: facts row ${row.id} has no live listing entry`) }\n}\ntry {\n  const modelsDevResponse = await fetch(MODELS_DEV_V2_URL, { signal: AbortSignal.timeout(60_000) })\n  if (!modelsDevResponse.ok) {\n    console.log(`drift: models.dev slice unavailable (HTTP ${modelsDevResponse.status})`)\n  } else {\n    const modelsDevBody = await modelsDevResponse.json()\n    const slice = modelsDevBody?.[MODELS_DEV_PROVIDER_ID]?.models\n    if (slice === undefined || slice === null) {\n      console.log(`drift: models.dev slice carries no ${MODELS_DEV_PROVIDER_ID} provider`)\n    } else {\n      for (const row of qwenTokenPlanIndividualFacts) {\n        // Media rows never serve and carry no chat facts, so their placeholder\n        // fields say nothing worth comparing against models.dev's generation\n        // modalities.\n        if (row.kind !== 'chat') {\n          continue\n        }\n        const theirs = slice[row.id]\n        if (theirs === undefined || theirs === null) {\n          console.log(`drift: facts row ${row.id} absent from the models.dev slice`)\n          continue\n        }\n        const limit = theirs.limit ?? {}\n        const modalities = theirs.modalities ?? {}\n        const reasoning = theirs.capabilities?.reasoning ?? {}\n        const theirEfforts = Array.isArray(reasoning.effort) ? [...reasoning.effort].sort() : []\n        const ourEfforts = row.efforts === undefined ? [] : Object.values(row.efforts).filter(function isSpelling(value) { return value !== null && value !== undefined }).sort()\n        const theirImageInput = Array.isArray(modalities.input) && modalities.input.some(function isImage(kind) { return typeof kind === 'string' && kind.startsWith('image') })\n        const ourImageInput = row.input.includes('image')\n        const checks = [\n          ['name', row.name, theirs.name],\n          ['contextWindow', row.contextWindow, limit.context],\n          ['maxTokens', row.maxTokens, limit.output],\n          ['imageInput', ourImageInput, theirImageInput],\n          ['efforts', ourEfforts.join(','), theirEfforts.join(',')],\n        ]\n        for (const [field, ours, theirsField] of checks) {\n          if (ours !== undefined && theirsField !== undefined && String(ours) !== String(theirsField)) {\n            console.log(`drift: changed facts ${row.id} ${field} facts=${String(ours)} models.dev=${String(theirsField)}`)\n          }\n        }\n      }\n    }\n  }\n}\ncatch (error) {\n  console.log('drift: models.dev slice fetch failed', error)\n}\nconst iso = new Date().toISOString()\nconst fetchedAt = `${iso.slice(0, iso.indexOf('.'))}Z`\n// Backslash built from its char code so this TOML string needs no escapes.\nconst BACKSLASH = String.fromCharCode(92)\nconst quoteText = function quoteText(value) {\n  return `'${value.replaceAll(BACKSLASH, BACKSLASH + BACKSLASH).replaceAll(\"'\", BACKSLASH + \"'\")}'`\n}\nconst numberText = function numberText(value) {\n  if (!Number.isInteger(value)) return String(value)\n  const digits = String(Math.abs(value))\n  if (digits.length < 4) return String(value)\n  const grouped = digits.replace(/\\B(?=(\\d{3})+(?!\\d))/g, '_')\n  return value < 0 ? `-${grouped}` : grouped\n}\nconst entryText = listing.map(function toRow(entry) {\n  const createdLine = entry.created === undefined ? '' : `\\n      created: ${numberText(entry.created)},`\n  return `    {\\n      id: ${quoteText(entry.id)},${createdLine}\\n    },`\n}).join('\\n')\nconst snapshotText = `/**\n Checked-in Qwen Token Plan individual listing snapshot: the listing\n membership served while the bounded fetch cannot reach the endpoint. @module\n */\n\nimport type { QwenTokenPlanListingEntry, } from './listing.ts';\n\n//region Public API\n\n/**\n Listing membership snapshot fetched from GET\n \\`${LISTING_BASE_URL}/models\\` at\n ${fetchedAt}: every id the endpoint returned then, in endpoint\n order, with the \\`created\\` stamp each entry carried. Facts come from\n \\`qwenTokenPlanIndividualFacts\\`, so this snapshot pins membership only.\n Regenerate it with the \\`refresh-snapshot\\` Pants target, which prints the drift\n the rewrite would change.\n */\nexport const qwenTokenPlanIndividualListingSnapshot: {\n  readonly fetchedAt: string;\n  readonly entries: readonly QwenTokenPlanListingEntry[];\n} = {\n  fetchedAt: '${fetchedAt}',\n  entries: [\n${entryText}\n  ],\n};\n\n//endregion Public API\n`\nwriteFileSync(new URL('./src/snapshot.ts', import.meta.url), snapshotText)\nconsole.log(`wrote src/snapshot.ts (fetchedAt ${fetchedAt}, ${listing.length} entries)`)\nconsole.log('review the drift lines above, then run lint:types and test:unit before committing')"],
    execution_dependencies=[":sources", "//:gitignore", "//package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate", ":build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "FORBIDDEN_STRINGS_RULES", "PNPM_CONFIG_STORE_DIR", "SLINT_EMIT_DEBUG_INFO", "SLINT_ENABLE_EXPERIMENTAL_FEATURES"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)
