# Pants task definitions for the repository root.

experimental_workspace_environment(name="workspace")

files(name="gitignore", sources=[".gitignore"])

files(name="sandbox_deps_manifest", sources=["sandbox-deps.json"])

files(
    name="sandbox_setup",
    sources=[
        "package/monorepo-task/pants-build/src/sandbox-setup.ts",
        "package/monorepo-task/pants-build/src/sandbox.ts",
        "package/monorepo-task/pants-build/src/find-the-checkout-a-sandbox-was-made-from.ts",
        "package/monorepo-task/pants-build/src/compare-what-two-pnpm-lockfiles-hold-for-a-package.ts",
        "package/monorepo-task/pants-build/src/the-packages-a-checkouts-own-install-uses.ts",
    ],
)

files(
    name="sandbox_root_inputs",
    sources=[
        ".gitignore",
        "oxlint.config.ts",
        "speed_test_entries.json",
        "unit_test_exempt_packages.json",
        "pnpm-lock.yaml",
        "pnpm-workspace.yaml",
        ".browserslistrc",
        "browserslist-data.lock.json",
        "chromapm.lock.json",
        "chromapm.plan.jsonc",
        "pants.toml",
        # What a `link:` override of pnpm-workspace.yaml loads out of the checkout: no lockfile entry changes with these
        # files, so a step is cached by them only as inputs.
        "package/pnpm-override/*/package.json",
        "package/pnpm-override/*/*.cjs",
        "package/pnpm-override/*/*.cts",
        "package/pnpm-override/*/lib/**",
    ],
)

files(
    name="sandbox_tools",
    sources=[
        "package/monorepo-task/core-exec/src/**",
        "package/monorepo-task/core-exec/package.json",
        "package/config/oxlint/src/**",
        "package/config/oxlint/package.json",
        "package/config/oxlint/tsconfig.json",
        "package/config/oxlint/rolldown.node.config.ts",
        "package/oxlint-plugin/**",
    ],
)
# No list here holds a file that a build step writes: `pants_ignore` of pants.toml hides every `dist` folder, and a line
# that starts with `!` leaves out what a generator writes elsewhere.
# doc/decision/pants-takes-no-file-that-a-build-writes.md
files(
    name="workspace_sources_package_advisor_claude-code-mcp",
    sources=[
        "package/advisor/reviewer-prompt/**",
        "package/agent-harness-shared/usage-projection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/jsonc-edit/core-ts/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_advisor_core",
    sources=[
        "package/advisor/evidence-size/**",
        "package/advisor/reviewer-prompt/**",
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/model-selection/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_advisor_evidence-size",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/model-selection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_advisor_reviewer-prompt",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_agent-spawn",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_agent-harness-shared_config-file",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_agent-harness-shared_current-time-context",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_model-selection",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_neuralwatt-listing",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_qwen-token-plan-individual-listing",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_session-discovery",
    sources=[
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_shell-command-analyzer",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_terminal-title",
    sources=[
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_text-scan",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_truncate",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_agent-harness-shared_usage-projection",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_android-exempt-unused_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_array-at_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_async-iter_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_async-time_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_backup-path_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_async-prompt_cli",
    sources=[
        "package/reading-a-shells-screen/core-rust/**",
        "package/rewrite-template/core-rust/**",
        "package/speed-comparison-in-turns/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_audio-file-facts_core-rust",
    sources=[
        "package/speed-comparison-in-turns/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_audio-decode_aac",
    sources=[
        "package/speed-comparison-in-turns/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_before-enter_cli",
    sources=[
        "package/desktop-notification/core-rust/**",
        "package/jsonc-edit/core-rust/**",
        "package/reading-a-shells-screen/core-rust/**",
        "package/rewrite-template/core-rust/**",
        "package/speed-comparison-in-turns/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_browserslist_core-rust",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/speed-comparison-in-turns/core-rust/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_cargo-build-folder-copy_core-rust",
    sources=[
        "package/disposable-test-folders/core-rust/**",
        "package/parallel-work-within-a-budget/core-rust/**",
        "package/quoting-a-word-for-every-shell/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_quoting-a-word-for-every-shell_core-rust",
    sources=[
        "package/starting-and-watching-programs/core-rust/**",
        "package/test-harness/empty-home-rust/**",
    ],
)

files(
    name="workspace_sources_package_cargo-shadow_cli",
    sources=[
        "package/cargo-build-folder-copy/core-rust/**",
        "package/dependency-catalog/core-native/**",
        "package/installing-a-user-unit/core-rust/**",
        "package/no-shadow-starts-a-shadow/core-rust/**",
        "package/old-leftover-removal/core-rust/**",
        "package/parallel-work-within-a-budget/core-rust/**",
        "package/quoting-a-word-for-every-shell/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_catalog-specifier_core-rust",
    sources=["package/jsonc-edit/core-rust/**"],
)

files(
    name="workspace_sources_package_caught-value_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_third-party-notices_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/third-party-notices/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_chromapm_cli",
    sources=["package/jsonc-edit/core-rust/**"],
)

files(
    name="workspace_sources_package_cachyos-image_core",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_claude-code-plugin_bash-output-filter",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_claude-spawn",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_correction-reminder",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_guardrail",
    sources=[
        "package/computer-load/core/**",
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/git-executable/core/**",
        "package/hyperscript/core/**",
        "package/logger/core/**",
        "package/mvm/cli/**",
        "package/mvm/dev-tools-recipe/**",
        "package/mvm/machine-traces/**",
        "package/mvm/guest-name/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-plugin/guardrail/**",
        "package/pi-shared/extension-verification/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_hooks-answered-by-one-service",
    sources=[
        "package/computer-load/core/**",
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/git-executable/core/**",
        "package/hyperscript/core/**",
        "package/installing-a-user-unit/core-ts/**",
        "package/logger/core/**",
        "package/mvm/cli/**",
        "package/mvm/guest-name/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-plugin/guardrail/**",
        "package/pi-shared/extension-verification/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "package/claude-code-plugin/bash-output-filter/**",
        "package/claude-code-plugin/guardrail/**",
        # Their builds write these.
        "!package/claude-code-plugin/bash-output-filter/bundle/**",
        "!package/claude-code-plugin/guardrail/bundle/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_hook-type",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_prompt-time",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_session-start-housekeeping",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_session-transcript",
    sources=[
        "package/agent-harness-shared/usage-projection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_source",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/desktop-notification/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "package/computer-load/core/**",
        "package/agent-harness-shared/config-file/**",
        "package/fs-path/tool-folders/**",
        "package/hyperscript/core/**",
        "package/mvm/cli/**",
        "package/mvm/guest-name/**",
        "package/named-error/core/**",
        "package/pi-shared/extension-verification/**",
        "package/scratch/parent/**",
        "package/pi-plugin/guardrail/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_statusline",
    sources=[
        "package/agent-harness-shared/usage-projection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_stop-reminder",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/desktop-notification/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-code-plugin_terminal-title",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/current-time-context/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/claude-code-plugin/hook-type/**",
        "package/claude-code-plugin/session-transcript/**",
        "package/claude-code-plugin/source/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/find-many-included-strings/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_claude-cpu-cap_daemon",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/desktop-notification/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_cloudflare-worker_rand",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/r2-bucket-worker-support/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_config_flatpak-r2-worker",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/r2-bucket-worker-support/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_config_r2-bucket-worker-support",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/r2-bucket-worker-support/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_config_lfs-r2-worker",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/r2-bucket-worker-support/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_config_opensnitch-ebpf-module-rebuild",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_config_oxlint",
    sources=[
        "package/agent-harness-shared/usage-projection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/kwin/key-helper/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/oxlint-plugin/no-restricted-syntax/**",
        "package/oxlint-plugin/prefer-readonly-parameter-type/**",
        "package/oxlint-plugin/shared/**",
        "package/oxlint-plugin/stylistic/**",
        "package/oxlint-plugin/test-import/**",
        "package/oxlint-plugin/test-support/**",
        "package/oxlint-plugin/tsdoc/**",
        "package/pi-plugin/statusline/**",
        "package/pi-shared/extension-verification/**",
        "package/shell-argument/core/**",
        "package/test-fixture/effect-subject-toml-edit/**",
        "package/test-fixture/oxlint-no-restricted-syntax/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
        "!package/kwin/key-helper/key-helper-service",
        "!package/kwin/key-helper/kwin-script/contents/code/main.js",
    ],
)

files(
    name="workspace_sources_package_config_pnpr",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_config_rolldown",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_config_sudo-request-notice",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/desktop-notification/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "!package/desktop-notification/core/dist/**",
    ],
)

files(
    name="workspace_sources_package_config_tofu",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "package/wg/core-allowedips/**",
    ],
)

files(
    name="workspace_sources_package_config_typescript",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_computer-load_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/computer-load/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_const_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_container-limit_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_cpu-temperature_cli",
    sources=["package/speed-comparison-in-turns/core-rust/**"],
)

files(
    name="workspace_sources_package_find-many-included-strings_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_gradle_switch-library-sites",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_gradle_write-library-checksums",
    sources=[
        "package/gradle/switch-library-sites/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_test-container_core",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/download-retry/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_crate-release_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/download-retry/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_css_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/css/core-edit/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_css_core-edit",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_css_core-edit.bench",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/css/cli/**",
        "package/css/core-edit/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_css_core-edit.conformance",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/css/core-edit/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_css_core-edit.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/css/core-edit/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_dependency-catalog_cli-cube",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/dependency-catalog/core-pnpm/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_dependency-catalog_cli-tighten",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/dependency-catalog/core-pnpm/**",
        "package/dependency-catalog/core-rust/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_dependency-catalog_cli-tighten.matrix",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_dependency-catalog_core-pnpm",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_dependency-catalog_core-rust",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_dependent-version-bump-check_core-rust",
    sources=["package/jsonc-edit/core-rust/**"],
)

files(
    name="workspace_sources_package_deps-update_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_desktop-notification_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_dom_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_done_app",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/hyperscript/core/**",
        "package/llm/llm-type/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_doodle-widget_app",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/hyperscript/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_download-retry_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/download-retry/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_advisor_dsh-plugin",
    sources=[
        "package/advisor/core/**",
        "package/advisor/evidence-size/**",
        "package/advisor/reviewer-prompt/**",
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/model-selection/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_dsh-plugin_neuralwatt",
    sources=[
        "package/agent-harness-shared/neuralwatt-listing/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "!package/agent-harness-shared/neuralwatt-listing/src/generated/**",
    ],
)
files(
    name="workspace_sources_package_dsh-plugin_qwen-token-plan-individual",
    sources=[
        "package/agent-harness-shared/qwen-token-plan-individual-listing/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "!package/agent-harness-shared/qwen-token-plan-individual-listing/src/generated/**",
    ],
)
files(
    name="workspace_sources_package_env-local-json_core",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_environment_checkout-folders-on-search-path",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/environment/checkout-folders-on-search-path/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_figma_kiwi",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_figma_to-penpot",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/figma/kiwi/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/zip-writer/core/**",
    ],
)

files(
    name="workspace_sources_package_file-enforcer_cli",
    sources=[
        "package/async-time/core/**",
        "package/browserslist/core-rust/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/dependency-catalog/core-native/**",
        "package/desktop-notification/core-rust/**",
        "package/file-enforcer/core-rust/**",
        "package/fs-path/core/**",
        "package/jsonc-edit/core-rust/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/xml-edit/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_file-enforcer_core-rust",
    sources=[
        "package/desktop-notification/core-rust/**",
        "package/jsonc-edit/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_firewall_ivpn-ipv6-rule-repair",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_fix-packages-after-copying-a-folder_core-rust",
    sources=[
        "package/cargo-build-folder-copy/core-rust/**",
        "package/disposable-test-folders/core-rust/**",
        "package/parallel-work-within-a-budget/core-rust/**",
        "package/quoting-a-word-for-every-shell/core-rust/**",
        "package/starting-and-watching-programs/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_forbidden-strings_cli",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/forbidden-strings/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_forbidden-strings_cli.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/forbidden-strings/cli/**",
        "package/forbidden-strings/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_forbidden-strings_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_forbidden-strings_core.bench",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/forbidden-strings/cli/**",
        "package/forbidden-strings/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_forbidden-strings_core.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/forbidden-strings/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_fs-id_c-library",
    sources=["package/fs-id/core-rust/**", "package/mounted-volumes/core-rust/**"],
)

files(
    name="workspace_sources_package_fs-id_cli",
    sources=["package/fs-id/core-rust/**", "package/mounted-volumes/core-rust/**"],
)

files(
    name="workspace_sources_package_fs-id_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_fs-path_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_fs-path_tool-folders",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_function-arity_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_fuzz_coverage-gate",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_fy_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_fy_cli-rust",
    sources=["package/fs-id/core-rust/**", "package/mounted-volumes/core-rust/**", "package/speed-comparison-in-turns/core-rust/**"],
)

files(
    name="workspace_sources_package_github-actions-step_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/github-actions-step/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_github-actions-step_test-fixture",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/github-actions-step/test-fixture/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_garage-file-sync_linux-client",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/desktop-notification/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_git-clone-size_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/scratch/parent/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_git-executable_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_git-policy_cli",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/cargo-build-folder-copy/core-rust/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/dependent-version-bump-check/core-rust/**",
        "package/disposable-test-folders/core-rust/**",
        "package/git-policy-test-fixtures/core-rust/**",
        "package/fix-packages-after-copying-a-folder/core-rust/**",
        "package/forbidden-strings/cli/**",
        "package/forbidden-strings/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders-rust/**",
        "package/jsonc-edit/core-rust/**",
        "package/linter/monochromatic-lint/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/parallel-work-within-a-budget/core-rust/**",
        "package/quoting-a-word-for-every-shell/core-rust/**",
        "package/server-life/core-rust/**",
        "package/shell-argument/core/**",
        "package/starting-and-watching-programs/core-rust/**",
        "package/test-container/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "package/waits-logs-and-checksums/core-rust/**",
        "package/zfs/request-to-openzfs-kernel-device/**",
    ],
)

files(
    name="workspace_sources_package_git-policy-test-fixtures_core-rust",
    sources=[
        "package/disposable-test-folders/core-rust/**",
        "package/test-harness/empty-home-rust/**",
    ],
)

files(
    name="workspace_sources_package_git-policy_cli.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/cargo-build-folder-copy/core-rust/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/dependent-version-bump-check/core-rust/**",
        "package/disposable-test-folders/core-rust/**",
        "package/fix-packages-after-copying-a-folder/core-rust/**",
        "package/forbidden-strings/cli/**",
        "package/forbidden-strings/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders-rust/**",
        "package/git-policy/cli/**",
        "package/jsonc-edit/core-rust/**",
        "package/linter/monochromatic-lint/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/parallel-work-within-a-budget/core-rust/**",
        "package/quoting-a-word-for-every-shell/core-rust/**",
        "package/server-life/core-rust/**",
        "package/shell-argument/core/**",
        "package/starting-and-watching-programs/core-rust/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "package/waits-logs-and-checksums/core-rust/**",
        "package/zfs/request-to-openzfs-kernel-device/**",
    ],
)

files(
    name="workspace_sources_package_hardware-error_watch",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/desktop-notification/c-library/Cargo.lock",
        "package/desktop-notification/c-library/Cargo.toml",
        "package/desktop-notification/c-library/examples/**",
        "package/desktop-notification/c-library/src/**",
        "package/desktop-notification/core-rust/Cargo.lock",
        "package/desktop-notification/core-rust/Cargo.toml",
        "package/desktop-notification/core-rust/src/**",
        "package/desktop-notification/core/LICENSES/**",
        "package/desktop-notification/core/README.md",
        "package/desktop-notification/core/bin/**",
        "package/desktop-notification/core/package.json",
        "package/desktop-notification/core/rolldown.node.config.ts",
        "package/desktop-notification/core/src/**",
        "package/desktop-notification/core/tsconfig.json",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_hyperscript_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_i18n-compose_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_imitated-storage_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/imitated-storage/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_installing-a-user-unit_core-ts",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_intellij-plugin_islands-black",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/zip-writer/core/**",
    ],
)

files(
    name="workspace_sources_package_jsonc-edit_core-rust.bench",
    sources=["package/jsonc-edit/core-rust/**"],
)

files(
    name="workspace_sources_package_jsonc-edit_core-rust.fuzz",
    sources=["package/jsonc-edit/core-rust/**"],
)

files(
    name="workspace_sources_package_jsonc-edit_core-ts",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_jsonc-edit_core-ts.bench",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/jsonc-edit/core-ts/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_jsonc-edit_core-ts.conformance",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/jsonc-edit/core-rust/**",
        "package/jsonc-edit/core-ts/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_jsonc-edit_core-ts.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/jsonc-edit/core-ts/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_kv-store_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_kv-store_memoize",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/kv-store/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_kwin_key-helper",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_linter_monochromatic-lint",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders-rust/**",
        "package/jsonc-edit/core-rust/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-container/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_linter_monochromatic-lint.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders-rust/**",
        "package/jsonc-edit/core-rust.fuzz/**",
        "package/jsonc-edit/core-rust/**",
        "package/linter/monochromatic-lint/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-container/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_llm_image-diff",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/llm/llm-type/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_llm_llm-type",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_llm_token-count",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_logger_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_logger_core.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_mcp_mvm",
    sources=[
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/hyperscript/core/**",
        "package/logger/core/**",
        "package/mcp/stdio/**",
        "package/mvm/cli/**",
        "package/mvm/dev-tools-recipe/**",
        "package/mvm/machine-traces/**",
        "package/mvm/guest-name/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_mcp_stdio",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_monorepo-task_core-exec",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/desktop-notification/core/**",
        "package/download-retry/core/**",
        "package/environment/checkout-folders-on-search-path/**",
        "package/fs-path/core/**",
        "package/github-actions-step/core/**",
        "package/github-actions-step/test-fixture/**",
        "package/installing-a-user-unit/core-ts/**",
        "package/pants-task-invocation/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_monorepo-task_pants-build",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_music-player_desktop-app",
    sources=[
        "package/audio-decode/core-rust/**",
        "package/audio-decode/aac/**",
        "package/audio-decode/mp3/**",
        "package/common-folder/core-rust/**",
        "package/disk-stored-names/core-rust/**",
        "package/debounced-folder-watch/core-rust/**",
        "package/opened-files/core-rust/**",
        "package/drive-answer/core-rust/**",
        "package/file-read-ahead/core-rust/**",
        "package/sound-engine/core-rust/**",
        "package/music-player/folder-rail/**",
        "package/music-player/license-notice-blocks/**",
        "package/music-player/paired-text/**",
        "package/music-player/play-queue/**",
        "package/music-player/play-session/**",
        "package/music-player/row-templates/**",
        "package/music-player/theme-roles/**",
        "package/music-player/search-core/**",
        "package/music-player/truepeak-core/**",
    ],
)

files(
    name="workspace_sources_package_music-player_desktop-e2e",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/imitated-storage/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_music-player_readme-gallery",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/imitated-storage/core/**",
        "package/logger/core/**",
        "package/music-player/desktop-e2e/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_compose-from-slint_cli.conformance",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_music-player_truepeak-core.bench",
    sources=["package/music-player/truepeak-core/**"],
)

files(
    name="workspace_sources_package_mutation-test_cli",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_mutation-test_cli-cargo-mutants",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_mutation-test_cli-unused-export",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/mutation-test/cli/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_mutation-test_cli.fixture",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_mvm_cli",
    sources=[
        "package/computer-load/core/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/desktop-notification/c-library/**",
        "package/desktop-notification/core-rust/**",
        # The folders one by one: the whole package would take in `dist`, which a build step of these tasks writes.
        "package/desktop-notification/core/*",
        "package/desktop-notification/core/bin/**",
        "package/desktop-notification/core/src/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/hyperscript/core/**",
        "package/logger/core/**",
        "package/mvm/guest-name/**",
        "package/mvm/dev-tools-recipe/**",
        "package/mvm/machine-traces/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_mvm_cli-rust",
    sources=["package/speed-comparison-in-turns/core-rust/**"],
)

files(
    name="workspace_sources_package_mvm_guest-name",
    sources=[
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_mvm_machine-traces",
    sources=[
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_mvm_dev-tools-recipe",
    sources=[
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/mvm/machine-traces/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_named-error_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_nearest-vectors_core-rust",
    sources=["package/speed-comparison-in-turns/core-rust/**"],
)

files(
    name="workspace_sources_package_nested-wayland-session_cli",
    sources=["package/speed-comparison-in-turns/core-rust/**"],
)

files(
    name="workspace_sources_package_no-shadow-starts-a-shadow_core-rust",
    sources=["package/test-harness/empty-home-rust/**"],
)

files(
    name="workspace_sources_package_null-record_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_numeric-format_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_observable_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_open-code-review-issue_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/scratch/parent/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pants-task-invocation_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/pants-task-invocation/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_or-throw_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_ownership-marker_foreign-borrowed",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_oxlint-plugin_no-restricted-syntax",
    sources=[
        "package/agent-harness-shared/usage-projection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/oxlint-plugin/prefer-readonly-parameter-type/**",
        "package/oxlint-plugin/shared/**",
        "package/oxlint-plugin/test-support/**",
        "package/pi-plugin/statusline/**",
        "package/pi-shared/extension-verification/**",
        "package/test-fixture/effect-subject-toml-edit/**",
        "package/test-fixture/oxlint-no-restricted-syntax/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_oxlint-plugin_prefer-readonly-parameter-type",
    sources=[
        "package/agent-harness-shared/usage-projection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/oxlint-plugin/shared/**",
        "package/oxlint-plugin/test-support/**",
        "package/pi-plugin/statusline/**",
        "package/pi-shared/extension-verification/**",
        "package/test-fixture/effect-subject-toml-edit/**",
        "package/test-fixture/oxlint-no-restricted-syntax/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_oxlint-plugin_shared",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_oxlint-plugin_stylistic",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/oxlint-plugin/shared/**",
        "package/oxlint-plugin/test-support/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_oxlint-plugin_test-import",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/oxlint-plugin/test-support/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_oxlint-plugin_test-support",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_oxlint-plugin_tsdoc",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/oxlint-plugin/shared/**",
        "package/oxlint-plugin/test-support/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_page-weight_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_parallel-work-within-a-budget_core-rust",
    sources=["package/disposable-test-folders/core-rust/**"],
)

files(
    name="workspace_sources_package_advisor_pi-plugin",
    sources=[
        "package/advisor/core/**",
        "package/advisor/evidence-size/**",
        "package/advisor/reviewer-prompt/**",
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/model-selection/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-plugin/rate-limit-fallback/**",
        "package/pi-shared/extension-verification/**",
        "package/pi-shared/model-pool/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "!package/pi-plugin/rate-limit-fallback/src/pi-fallback-limits.generated.ts",
        "!package/pi-plugin/rate-limit-fallback/src/pi-fallback-limits.generated.ts.*.partial",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_agent-settled-notification",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/desktop-notification/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_ask-user-question",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/scratch/parent/**",
        "package/terminal-exec/cli/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_bash-poke",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/scratch/parent/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_current-time-context",
    sources=[
        "package/agent-harness-shared/current-time-context/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_goal",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/model-selection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/pi-shared/model-review/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_guardrail",
    sources=[
        "package/computer-load/core/**",
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/git-executable/core/**",
        "package/hyperscript/core/**",
        "package/logger/core/**",
        "package/mvm/cli/**",
        "package/mvm/dev-tools-recipe/**",
        "package/mvm/machine-traces/**",
        "package/mvm/guest-name/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_model-retirement",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_neuralwatt",
    sources=[
        "package/agent-harness-shared/neuralwatt-listing/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/pi-shared/model-pool/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "!package/agent-harness-shared/neuralwatt-listing/src/generated/**",
    ],
)
files(
    name="workspace_sources_package_pi-plugin_openai-fast",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_openference",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/pi-shared/model-pool/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_qwen-token-plan-individual",
    sources=[
        "package/agent-harness-shared/qwen-token-plan-individual-listing/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "!package/agent-harness-shared/qwen-token-plan-individual-listing/src/generated/**",
    ],
)
files(
    name="workspace_sources_package_pi-plugin_rate-limit-fallback",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/pi-shared/extension-verification/**",
        "package/pi-shared/model-pool/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_refresh-before-load",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_spawn",
    sources=[
        "package/agent-harness-shared/agent-spawn/**",
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/session-discovery/**",
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_statusline",
    sources=[
        "package/agent-harness-shared/usage-projection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_terminal-title",
    sources=[
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/agent-harness-shared/terminal-title/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-plugin_thinking-default",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/model-selection/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-shared_extension-verification",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-shared_model-pool",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-shared_model-review",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pi-shared_subagent-driver",
    sources=[
        "package/agent-harness-shared/shell-command-analyzer/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/desktop-notification/core/package.json",
        "package/desktop-notification/core/src/**",
        "package/env-local-json/core/**",
        "package/environment/checkout-folders-on-search-path/**",
        "package/fs-path/core/**",
        "package/installing-a-user-unit/core-ts/**",
        "package/git-executable/core/**",
        "package/logger/core/**",
        "package/mvm/cli/package.json",
        "package/mvm/cli/src/libvirt-session-policy/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/model-pool/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pipe_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_plasma_systemtray-two-rows",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pnpm-override_shim-katex",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pnpm-override_shim-node-domexception",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pnpm-override_shim-proper-lockfile",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pnpm-override_shim-readable-stream",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pnpm-override_shim-ungap-structured-clone",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pnpm-override_stub-silent",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pnpm-override_stub-throwing",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_pnpm-shadow_cli",
    sources=[
        "package/catalog-specifier/core-rust/**",
        "package/jsonc-edit/core-rust/**",
        "package/no-shadow-starts-a-shadow/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_repository-link_check",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_repository-move_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_rgffplay_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_rss_app",
    sources=[
        "package/async-iter/core/**",
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/hyperscript/core/**",
        "package/kv-store/core/**",
        "package/kv-store/memoize/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_scratch_parent",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_search-fetch_cli",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/truncate/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/search-fetch/core/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_search-fetch_core",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/truncate/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_search-fetch_mcp",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/truncate/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/mcp/stdio/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/search-fetch/core/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_search-fetch_pi-plugin",
    sources=[
        "package/agent-harness-shared/config-file/**",
        "package/agent-harness-shared/truncate/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/pi-shared/extension-verification/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/search-fetch/core/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_search-shadow_cli",
    sources=["package/no-shadow-starts-a-shadow/core-rust/**"],
)

files(
    name="workspace_sources_package_shell-argument_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_ssg_aquati.cat",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/hyperscript/core/**",
        "package/i18n-compose/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/repository-link/check/**",
        "package/shell-argument/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_podman-shadow_cli",
    sources=[
        "package/disposable-test-folders/core-rust/**",
        "package/installing-a-user-unit/core-rust/**",
        "package/old-leftover-removal/core-rust/**",
        "package/parallel-work-within-a-budget/core-rust/**",
        "package/speed-comparison-in-turns/core-rust/**",
        "package/starting-and-watching-programs/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_server-life_core-rust",
    sources=[
        "package/disposable-test-folders/core-rust/**",
        "package/parallel-work-within-a-budget/core-rust/**",
        "package/starting-and-watching-programs/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_starting-and-watching-programs_core-rust",
    sources=[
        "package/disposable-test-folders/core-rust/**",
        "package/parallel-work-within-a-budget/core-rust/**",
    ],
)

files(
    name="workspace_sources_package_syllable-break-demo_app",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/hyperscript/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_terminal-recording_player-page",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_terminal-recording_readme-images",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/shell-argument/core/**",
        "package/terminal-recording/player-page/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_terminal-recording_windows-desktop-video",
    sources=[
        "package/agent-harness-shared/text-scan/**",
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/env-local-json/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/hyperscript/core/**",
        "package/logger/core/**",
        "package/mvm/cli/**",
        "package/mvm/dev-tools-recipe/**",
        "package/mvm/machine-traces/**",
        "package/mvm/guest-name/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/repository-link/check/**",
        "package/scratch/parent/**",
        "package/shell-argument/core/**",
        "package/terminal-recording/recorder/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "package/upstream-fork/p-limit/**",
    ],
)

files(
    name="workspace_sources_package_terminal-exec_cli",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_test-fixture_css-importing",
    sources=["package/test-fixture/css-imported/**"],
)

files(
    name="workspace_sources_package_test-fixture_css-importing-filepath",
    sources=["package/test-fixture/css-imported-no-exports/**"],
)

files(
    name="workspace_sources_package_test-fixture_data-sequence",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_test-fixture_effect-subject-toml-edit",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_test-fixture_oxlint-no-restricted-syntax",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_test-fixture_oxlint-test-import",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_test-harness_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_test-harness_core-diagnostic",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_test-harness_core-expect",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_test-harness_core-matrix",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/shell-argument/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_test-harness_core-sandbox",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_terminal-recording_recorder",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_throws_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_toml-edit_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_toml-edit_core.conformance",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_toml-edit_core.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-fixture/toml-edit/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/toml-edit/core/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_type-guard_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)
files(
    name="workspace_sources_package_typeface_aquaticat",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_conf",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_conf.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/named-error/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/upstream-fork/conf/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_deepmerge-ts.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_make-asynchronous",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_make-asynchronous.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/upstream-fork/make-asynchronous/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_matcher",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_matcher.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/upstream-fork/matcher/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_p-limit",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_p-limit.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/upstream-fork/p-limit/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_p-map",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_p-map.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/null-record/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/upstream-fork/p-map/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_p-memoize",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_p-memoize.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/upstream-fork/p-memoize/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_pify",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_pify.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/upstream-fork/pify/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_quick-lru",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_upstream-fork_quick-lru.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fuzz/coverage-gate/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/upstream-fork/quick-lru/**",
    ],
)

files(
    name="workspace_sources_package_reading-a-shells-screen_core-rust",
    sources=["package/reading-a-shells-screen/core-rust/**"],
)

files(
    name="workspace_sources_package_waiting-in-tests_core-rust",
    sources=["package/waiting-in-tests/core-rust/**"],
)

files(
    name="workspace_sources_package_waits-logs-and-checksums_core-rust",
    sources=[
        "package/disposable-test-folders/core-rust/**",
        "package/fix-packages-after-copying-a-folder/core-rust/**",
        "package/git-policy-test-fixtures/core-rust/**",
        "package/javascript-text/core-rust/**",
        "package/jsonc-edit/core-rust/**",
        "package/parallel-work-within-a-budget/core-rust/**",
        "package/quoting-a-word-for-every-shell/core-rust/**",
        "package/starting-and-watching-programs/core-rust/**",
        "package/test-harness/empty-home-rust/**",
    ],
)

files(
    name="workspace_sources_package_wc_app",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/hyperscript/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_wg_cli-allowedips",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/wg/core-allowedips/**",
    ],
)

files(
    name="workspace_sources_package_wg_cli-quicker",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/fs-path/tool-folders/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/scratch/parent/**",
        "package/speed-comparison-in-turns/core-rust/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
        "package/wg/core-allowedips/**",
    ],
)

files(
    name="workspace_sources_package_wg_core-allowedips",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="workspace_sources_package_xml-edit_core-rust.fuzz",
    sources=["package/xml-edit/core-rust/**"],
)

files(
    name="workspace_sources_package_zfs_request-to-openzfs-kernel-device.fuzz",
    sources=[
        "package/async-time/core/**",
        "package/cachyos-image/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/container-limit/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/mutation-test/cli-cargo-mutants/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/shell-argument/core/**",
        "package/test-container/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-matrix/**",
        "package/test-harness/core-sandbox/**",
        "package/test-harness/core/**",
        "package/type-guard/core/**",
        "package/zfs/request-to-openzfs-kernel-device/**",
    ],
)

files(
    name="workspace_sources_package_zip-writer_core",
    sources=[
        "package/async-time/core/**",
        "package/caught-value/core/**",
        "package/config/rolldown/**",
        "package/config/typescript/**",
        "package/const/core/**",
        "package/fs-path/core/**",
        "package/logger/core/**",
        "package/numeric-format/core/**",
        "package/or-throw/core/**",
        "package/ownership-marker/foreign-borrowed/**",
        "package/test-harness/core/**",
        "package/test-harness/core-diagnostic/**",
        "package/test-harness/core-expect/**",
        "package/test-harness/core-sandbox/**",
        "package/type-guard/core/**",
    ],
)

files(
    name="external_inputs_package_before-enter_cli",
    sources=[
        "package/logger/core/src/**",
        "package/test-harness/core-expect/src/disk-work.ts",
        "package/test-harness/core/src/allowances-beside-the-once-rule.ts",
        "package/test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts",
        "package/test-harness/core/src/count-disk-work-in-a-trace.ts",
        "package/test-harness/core/src/count-disk-work-of-a-run.ts",
        "package/test-harness/core/src/disk-work-of-system-calls.data.ts",
        "package/test-harness/core/src/expect-disk-work-of-a-run.ts",
        "package/test-harness/core/src/read-one-line-of-strace.ts",
        "package/test-harness/core/src/scratch-root.ts",
    ],
)

files(
    name="external_inputs_package_chromapm_cli",
    sources=[".github/workflows/cargo-publish.yml"],
)

files(
    name="external_inputs_package_claude-code-plugin_hooks-answered-by-one-service",
    sources=["package/desktop-notification/core/src/bin/post-notification.ts"],
)

files(
    name="external_inputs_package_claude-code-plugin_source",
    sources=[
        ".claude-plugin/marketplace.json",
        "doc/troubleshooting/claude-code-opus-5-premature-turn-end.md",
        "package/claude-code-plugin/bash-output-filter/.claude-plugin/plugin.json",
        "package/claude-code-plugin/claude-spawn/.claude-plugin/plugin.json",
        "package/claude-code-plugin/claude-spawn/README.md",
        "package/claude-code-plugin/claude-spawn/bundle/node/cli.mjs",
        "package/claude-code-plugin/correction-reminder/.claude-plugin/plugin.json",
        "package/claude-code-plugin/guardrail/.claude-plugin/plugin.json",
        "package/claude-code-plugin/prompt-time/.claude-plugin/plugin.json",
        "package/claude-code-plugin/research-agent/.claude-plugin/plugin.json",
        "package/claude-code-plugin/session-start-housekeeping/.claude-plugin/plugin.json",
        "package/claude-code-plugin/stop-reminder/.claude-plugin/plugin.json",
        "package/claude-code-plugin/stop-reminder/README.md",
        "package/claude-code-plugin/terminal-title/.claude-plugin/plugin.json",
    ],
)

files(
    name="external_inputs_package_codex-plugin_bash-limit",
    sources=[
        ".agents/skills/testing-practices/SKILL.md",
        "AGENTS.md",
        "doc/decision/codex-shell-worker-limits.md",
        "doc/handover/pi-auto-mode-current-frontier.md",
        "doc/planning/codex-shell-worker-budget.md",
        "doc/troubleshooting/codex-background-commands.md",
        "doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md",
        "doc/troubleshooting/codex-shell-worker-limits.md",
        "package/logger/core/src/**",
        "package/test-harness/core-expect/src/disk-work.ts",
        "package/test-harness/core/src/allowances-beside-the-once-rule.ts",
        "package/test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts",
        "package/test-harness/core/src/count-disk-work-in-a-trace.ts",
        "package/test-harness/core/src/count-disk-work-of-a-run.ts",
        "package/test-harness/core/src/disk-work-of-system-calls.data.ts",
        "package/test-harness/core/src/expect-disk-work-of-a-run.ts",
        "package/test-harness/core/src/read-one-line-of-strace.ts",
        "package/test-harness/core/src/scratch-root.ts",
    ],
)

files(name="external_inputs_package_config_oxlint", sources=["package/test-fixture/**"])

files(
    name="external_inputs_package_config_pnpr",
    sources=[
        ".github/workflows/pnpr-publish.yml",
        "package/*/*/package.json",
        "package/claude-code-plugin/hook-type/**",
        "package/mvm/cli/doc/what-the-mvm-command-runs.md",
        "package/test-fixture/**",
    ],
)

files(
    name="external_inputs_package_container-limit_core",
    sources=[
        ".github/workflows/ide-release.yml",
        ".github/workflows/music-player-release.yml",
        ".github/workflows/pnpr-publish.yml",
        ".github/workflows/push-checks.yml",
        ".github/workflows/site-publish.yml",
    ],
)

files(
    name="external_inputs_package_crate-release_cli",
    sources=[
        "**/Cargo.lock",
        ".github/actions/cargo-github-release-crate/**",
        ".github/actions/pants-setup/**",
        ".github/workflows/**",
        ".github/workflows/cargo-publish.yml",
        "package/**/BUILD",
        "package/**/Cargo.toml",
    ],
)

files(
    name="external_inputs_package_css_cli",
    sources=[
        "package/test-fixture/css-imported-no-exports/**",
        "package/test-fixture/css-imported/**",
        "package/test-fixture/css-importing-filepath/**",
        "package/test-fixture/css-importing/**",
    ],
)

files(
    name="external_inputs_package_dependency-catalog_cli-tighten.matrix",
    sources=["package/dependency-catalog/cli-tighten/**"],
)

files(
    name="external_inputs_package_dependency-catalog_core-native",
    sources=[
        "file-enforcer.config.jsonc",
        "package/**/Cargo.toml",
        "rust-catalog.toml",
    ],
)

files(
    name="external_inputs_package_file-enforcer_core-rust",
    sources=["package/*/*/package.json"],
)

files(
    name="external_inputs_package_forbidden-strings_cli",
    sources=[".github/**", ".github/workflows/push-checks.yml"],
)

files(
    name="external_inputs_package_fs-id_cli",
    sources=[
        "package/logger/core/src/**",
        "package/test-harness/core-expect/src/disk-work.ts",
        "package/test-harness/core/src/allowances-beside-the-once-rule.ts",
        "package/test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts",
        "package/test-harness/core/src/count-disk-work-in-a-trace.ts",
        "package/test-harness/core/src/count-disk-work-of-a-run.ts",
        "package/test-harness/core/src/disk-work-of-system-calls.data.ts",
        "package/test-harness/core/src/expect-disk-work-of-a-run.ts",
        "package/test-harness/core/src/read-one-line-of-strace.ts",
        "package/test-harness/core/src/scratch-root.ts",
    ],
)

files(
    name="external_inputs_package_git-executable_core",
    sources=["package/*/*/package.json"],
)

files(
    name="external_inputs_package_git-policy_cli",
    sources=[
        ".github/workflows/cargo-publish.yml",
        ".github/workflows/monochromatic-lint.config.jsonc",
        ".github/workflows/push-checks.yml",
        "package/chromapm/cli/tests/what_other_programs_read/**",
        "package/test-fixture/toml-edit/**",
    ],
)

files(
    name="external_inputs_package_git-policy_cli.container-tests",
    sources=["package/chromapm/cli/tests/what_other_programs_read/**"],
)

files(
    name="external_inputs_package_git-policy_rented-try",
    sources=[
        "package/fix-packages-after-copying-a-folder/core-rust/**",
        "package/git-policy/cli.container-tests/**",
        "package/git-policy/cli.fuzz/**",
        "package/git-policy/cli/**",
    ],
)

files(name="external_inputs_package_ide_app", sources=["rustfmt.toml"])

files(
    name="external_inputs_package_linter_monochromatic-lint",
    sources=[
        ".github/actions/**",
        ".github/actions/**/action.yml/*.sh",
        ".github/workflows/**",
        ".github/workflows/*.yml",
        ".github/workflows/*.yml/*.cmd",
        ".github/workflows/*.yml/*.fish",
        ".github/workflows/*.yml/*.ps1",
        ".github/workflows/*.yml/*.sh",
        ".github/workflows/music-player-release.yml",
    ],
)

files(
    name="external_inputs_package_machine-traces-in-text_core-rust",
    sources=[
        "package/mvm/cli/src/branch-scan*.ts",
        "package/mvm/cli/src/listing-states.ts",
    ],
)

files(
    name="external_inputs_package_monorepo-task_core-exec",
    sources=[
        ".cargo/config.toml",
        ".editorconfig",
        ".eslintignore",
        ".github/actions/*/action.yml",
        ".github/workflows/*.yml",
        ".idea/AndroidProjectSystem.xml",
        ".idea/codeStyles/codeStyleConfig.xml",
        ".idea/compiler.xml",
        ".idea/cssdialects.xml",
        ".idea/deviceManager.xml",
        ".idea/dprintProjectConfig.xml",
        ".idea/encodings.xml",
        ".idea/externalDependencies.xml",
        ".idea/fileColors.xml",
        ".idea/gradle.xml",
        ".idea/inspectionProfiles/profiles_settings.xml",
        ".idea/inspectionProfiles/Project_Default.xml",
        ".idea/j2kLlmSettings.xml",
        ".idea/jsLibraryMappings.xml",
        ".idea/jsLinters/eslint.xml",
        ".idea/jsonCatalog.xml",
        ".idea/jsonSchemas.xml",
        ".idea/kotlinc.xml",
        ".idea/markdown.xml",
        ".idea/misc.xml",
        ".idea/opentofu_settings.xml",
        ".idea/OxcSettings.xml",
        ".idea/OxfmtSettings.xml",
        ".idea/reason.xml",
        ".idea/scopes/Bench.xml",
        ".idea/vcs.xml",
        ".lfsconfig",
        ".pnpmfile.mjs",
        ".pnpmfile.policies.json",
        "AGENTS.md",
        "BUILD",
        "bunfig.toml",
        "clippy.toml",
        "doc/audit/regex-necessity/build-mirror.mjs",
        "doc/audit/regex-necessity/pattern-analysis.mjs",
        "doc/audit/regex-necessity/pipeline.mjs",
        "doc/audit/regex-necessity/reconcile.mjs",
        "doc/howto/deprecate-package.md",
        "dprint.json",
        "duplicate-prose.config.jsonc",
        "final-message-ledger.md",
        "forbidden-strings.append.txt",
        "green",
        "LICENSE",
        "monochromatic-git-policy-cli.config.jsonc",
        "monochromatic-lint.config.jsonc",
        "monochromatic.code-workspace",
        "node.config.json",
        "package-paused/README.md",
        "package.json",
        "package/**/*.browser.test.ts",
        "package/**/*.e2e.test.ts",
        "package/**/Cargo.toml",
        "package/async-prompt/cli/BUILD",
        "package/async-prompt/cli/src/lib.rs",
        "package/audio-decode/core-rust/Cargo.lock",
        "package/audio-decode/aac/Cargo.lock",
        "package/audio-decode/mp3/Cargo.lock",
        "package/audio-decode/core-rust/Cargo.toml",
        "package/audio-decode/aac/Cargo.toml",
        "package/audio-decode/mp3/Cargo.toml",
        "package/audio-decode/core-rust/src/*",
        "package/audio-decode/aac/src/*",
        "package/audio-decode/mp3/src/*",
        "package/audio-file-facts/core-rust/Cargo.lock",
        "package/audio-file-facts/core-rust/Cargo.toml",
        "package/audio-file-facts/core-rust/src/*",
        "package/before-enter/cli/BUILD",
        "package/browser-selector/desktop-app/Cargo.lock",
        "package/browser-selector/desktop-app/Cargo.toml",
        "package/browserslist/core-rust/BUILD",
        "package/cargo-shadow/cli/BUILD",
        "package/catalog-specifier/core-rust/BUILD",
        "package/chromapm/cli/BUILD",
        "package/chromapm/cli/Cargo.toml",
        "package/chromapm/cli/README.md",
        "package/chromapm/cli/src/constants.rs",
        "package/claude-code-plugin/guardrail/BUILD",
        "package/common-folder/core-rust/Cargo.toml",
        "package/compose-from-slint/cli/src/main.rs",
        "package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintPath.kt",
        "package/config/dprint/index.json",
        "package/config/pnpr/BUILD",
        "package/crate-release/cli/releasable-crates.json",
        "package/crate-release/cli/src/**",
        "package/dash-layout/core-rust/BUILD",
        "package/dash-layout/core-rust/Cargo.toml",
        "package/debounced-folder-watch/core-rust/Cargo.toml",
        "package/dependency-catalog/core-native/BUILD",
        "package/desktop-notification/c-library/Cargo.lock",
        "package/desktop-notification/c-library/Cargo.toml",
        "package/desktop-notification/core-rust/BUILD",
        "package/desktop-notification/core-rust/Cargo.toml",
        "package/desktop-notification/core-rust/src/*",
        "package/desktop-notification/core-rust/src/linux/bus_errors.rs",
        "package/desktop-notification/core-rust/src/linux/channel_file.rs",
        "package/desktop-notification/core-rust/src/linux/channel_folders.rs",
        "package/desktop-notification/core-rust/src/linux/config_lock.rs",
        "package/desktop-notification/core-rust/src/linux/creating_a_channel.rs",
        "package/desktop-notification/core-rust/src/linux/dbus_step_bound.rs",
        "package/desktop-notification/core-rust/src/linux/files_written_whole.rs",
        "package/desktop-notification/core-rust/src/linux/freedesktop.rs",
        "package/desktop-notification/core-rust/src/linux/hints_of_a_notify_call.rs",
        "package/desktop-notification/core-rust/src/linux/mod.rs",
        "package/desktop-notification/core-rust/src/linux/notification_calls.rs",
        "package/desktop-notification/core-rust/src/linux/poster.rs",
        "package/desktop-notification/core-rust/src/linux/private_bus.rs",
        "package/desktop-notification/core-rust/src/linux/progress_calls.rs",
        "package/desktop-notification/core-rust/src/linux/progress_messages.rs",
        "package/desktop-notification/core-rust/src/linux/progress.rs",
        "package/desktop-notification/core-rust/src/linux/recorded_call.rs",
        "package/desktop-notification/core-rust/src/linux/recording_desktop.rs",
        "package/desktop-notification/core-rust/src/linux/recording_server.rs",
        "package/desktop-notification/core-rust/src/linux/signal_listener.rs",
        "package/desktop-notification/core-rust/src/linux/switching_a_pop_up_off.rs",
        "package/desktop-notification/core-rust/src/linux/what_the_server_can_do.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/body_clicks.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/joining_no_longer_than.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/mod.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/notice.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/notification_error.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/notifier_thread.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/one_warning.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/press.rs",
        "package/desktop-notification/core-rust/src/what_every_system_shares/progress_view.rs",
        "package/disk-stored-names/core-rust/Cargo.toml",
        "package/disposable-test-folders/core-rust/Cargo.toml",
        "package/drive-answer/core-rust/Cargo.toml",
        "package/drive-unmount-notice/core-rust/Cargo.toml",
        "package/duplicate-prose/cli/BUILD",
        "package/env-local-json/core/BUILD",
        "package/file-enforcer/cli/BUILD",
        "package/file-enforcer/core-rust/BUILD",
        "package/file-read-ahead/core-rust/Cargo.toml",
        "package/file-read-ahead/core-rust/src/*",
        "package/forbidden-strings/cli/BUILD",
        "package/forbidden-strings/core/BUILD",
        "package/fs-id/core-rust/Cargo.toml",
        "package/fs-path/tool-folders-rust/Cargo.toml",
        "package/fs-id/core/bin/*",
        "package/fs-id/core/package.json",
        "package/fs-id/core/src/errors.ts",
        "package/fs-id/core/src/host-evidence.ts",
        "package/fs-id/core/src/identity-text.ts",
        "package/fs-id/core/src/index.ts",
        "package/fs-id/core/src/resolve-fs-id.ts",
        "package/fs-id/core/src/rust-library.ts",
        "package/fs-id/core/src/types.ts",
        "package/git-policy/cli/BUILD",
        "package/git-policy/cli/src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/git_version.rs",
        "package/ide/app/bin/container-bounds-for-ci-runner.ts",
        "package/ide/app/bin/container-bounds.ts",
        "package/ide/app/BUILD",
        "package/ide/app/Cargo.toml",
        "package/ide/app/monochromatic-lint.prerequisites.jsonc",
        "package/jsonc-edit/core-rust/BUILD",
        "package/jsonc-edit/core-rust/Cargo.toml",
        "package/jsonc-edit/core-rust/src/lib.rs",
        "package/linter/monochromatic-lint-closure/Cargo.toml",
        "package/linter/monochromatic-lint-closure/rust-toolchain.toml",
        "package/linter/monochromatic-lint/BUILD",
        "package/logger/core.fuzz/BUILD",
        "package/media-controls/core-rust/Cargo.toml",
        "package/monorepo-task/pants-build/BUILD",
        "package/monorepo-task/pants-build/src/a-test-task-builds-what-its-tests-read.unit.test.ts",
        "package/monorepo-task/pants-build/src/generate.ts",
        "package/monorepo-task/pants-build/src/sandbox.ts",
        "package/mounted-volumes/core-rust/BUILD",
        "package/mounted-volumes/core-rust/Cargo.toml",
        "package/music-player/android-app/app/build.gradle.kts",
        "package/music-player/android-app/app/src/androidTest/kotlin/dev/monochromatic/musicplayer/NativeBridgeTest.kt",
        "package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt",
        "package/music-player/android-app/bin/*",
        "package/music-player/android-app/BUILD",
        "package/music-player/android-app/rust/build.rs",
        "package/music-player/android-app/rust/Cargo.lock",
        "package/music-player/android-app/rust/Cargo.toml",
        "package/music-player/android-app/rust/src/*",
        "package/music-player/android-app/uniffi-bindgen/Cargo.lock",
        "package/music-player/desktop-app/asset/icon.svg",
        "package/music-player/desktop-app/bin/assemble-macos-bundle.ts",
        "package/music-player/desktop-app/bin/build-flatpak-from-the-commit.ts",
        "package/music-player/desktop-app/bin/release-version-fields.ts",
        "package/music-player/desktop-app/Cargo.toml",
        "package/music-player/desktop-app/flatpak/dev.monochromatic.musicplayer.yml",
        "package/music-player/desktop-app/macos/Info.plist",
        "package/music-player/desktop-app/src/main.rs",
        "package/music-player/desktop-app/ui/app_window.slint",
        "package/music-player/desktop-app/windows/*",
        "package/music-player/desktop-e2e/src/cli.ts",
        "package/music-player/desktop-e2e/src/wide-playback-modes.ts",
        "package/music-player/folder-rail/Cargo.lock",
        "package/music-player/folder-rail/Cargo.toml",
        "package/music-player/folder-rail/src/**",
        "package/music-player/folder-rail/tests/*",
        "package/music-player/license-notice-blocks/Cargo.lock",
        "package/music-player/license-notice-blocks/Cargo.toml",
        "package/music-player/license-notice-blocks/src/**",
        "package/music-player/license-notice-blocks/tests/*",
        "package/music-player/license-notice-blocks/uniffi.toml",
        "package/music-player/play-queue/Cargo.lock",
        "package/music-player/play-queue/Cargo.toml",
        "package/music-player/play-queue/src/**",
        "package/music-player/play-queue/tests/*",
        "package/music-player/play-queue/uniffi.toml",
        "package/music-player/play-session/Cargo.lock",
        "package/music-player/play-session/Cargo.toml",
        "package/music-player/play-session/src/**",
        "package/music-player/play-session/tests/*",
        "package/music-player/play-session/uniffi.toml",
        "package/music-player/paired-text/Cargo.toml",
        "package/music-player/paired-text/src/**",
        "package/music-player/row-templates/Cargo.toml",
        "package/music-player/row-templates/Cargo.lock",
        "package/music-player/row-templates/src/**",
        "package/music-player/theme-roles/Cargo.toml",
        "package/music-player/search-core/Cargo.lock",
        "package/music-player/search-core/Cargo.toml",
        "package/music-player/search-core/src/display_path_tests.rs",
        "package/music-player/search-core/src/display_path.rs",
        "package/music-player/search-core/src/ffi_tests.rs",
        "package/music-player/search-core/src/ffi.rs",
        "package/music-player/search-core/src/folder_index_tests.rs",
        "package/music-player/search-core/src/folder_index.rs",
        "package/music-player/search-core/src/folder_rail_tests.rs",
        "package/music-player/search-core/src/folder_rail.rs",
        "package/music-player/search-core/src/lib.rs",
        "package/music-player/search-core/src/non_spacing_mark_tests.rs",
        "package/music-player/search-core/src/non_spacing_mark.rs",
        "package/music-player/search-core/src/pagination.rs",
        "package/music-player/search-core/src/root_order_collator_data/mod.rs",
        "package/music-player/search-core/src/search_index_batch.rs",
        "package/music-player/search-core/src/search_index_parts_answers_test_support.rs",
        "package/music-player/search-core/src/search_index_parts_answers_tests.rs",
        "package/music-player/search-core/src/search_index_parts_answers.rs",
        "package/music-player/search-core/src/search_index_parts_creation.rs",
        "package/music-player/search-core/src/search_index_parts_installation_tests.rs",
        "package/music-player/search-core/src/search_index_parts_installation.rs",
        "package/music-player/search-core/src/search_index_parts_measurement_tests.rs",
        "package/music-player/search-core/src/search_index_parts_merging_tests.rs",
        "package/music-player/search-core/src/search_index_parts_merging.rs",
        "package/music-player/search-core/src/search_index_parts_parallel_scan.rs",
        "package/music-player/search-core/src/search_index_parts_path_prefix_tests.rs",
        "package/music-player/search-core/src/search_index_parts_path_prefix.rs",
        "package/music-player/search-core/src/search_index_parts_replacement_tests.rs",
        "package/music-player/search-core/src/search_index_parts_replacement.rs",
        "package/music-player/search-core/src/search_index_parts_snapshot_reads_tests.rs",
        "package/music-player/search-core/src/search_index_parts_snapshot_reads.rs",
        "package/music-player/search-core/src/search_index_parts_tests.rs",
        "package/music-player/search-core/src/search_index_parts.rs",
        "package/music-player/search-core/src/search_index_query_scan.rs",
        "package/music-player/search-core/src/search_index_query.rs",
        "package/music-player/search-core/src/search_index_rank.rs",
        "package/music-player/search-core/src/search_index_records.rs",
        "package/music-player/search-core/src/search_index_storage.rs",
        "package/music-player/search-core/src/search_index_tests.rs",
        "package/music-player/search-core/src/search_index_text.rs",
        "package/music-player/search-core/src/search_index_tie_order.rs",
        "package/music-player/search-core/src/search_index_top.rs",
        "package/music-player/search-core/src/search_index_view.rs",
        "package/music-player/search-core/src/search_index.rs",
        "package/music-player/search-core/src/search_matcher_tests.rs",
        "package/music-player/search-core/src/search_matcher.rs",
        "package/music-player/search-core/src/search_results_oracle.rs",
        "package/music-player/search-core/src/search_results_order_tests.rs",
        "package/music-player/search-core/src/search_results_tests.rs",
        "package/music-player/search-core/src/search_results.rs",
        "package/music-player/search-core/src/track_entries.rs",
        "package/music-player/search-core/src/track.rs",
        "package/music-player/search-core/tests/*",
        "package/music-player/sound-output-recovery/Cargo.toml",
        "package/music-player/sound-output-recovery/src/*",
        "package/music-player/truepeak-core/build.rs",
        "package/music-player/truepeak-core/Cargo.toml",
        "package/music-player/truepeak-core/src/**",
        "package/music-player/truepeak-core/tests/*",
        "package/mvm/cli/BUILD",
        "package/mvm/cli/README.md",
        "package/nested-wayland-session/cli/BUILD",
        "package/nested-wayland-session/cli/Cargo.toml",
        "package/nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml",
        "package/opened-files/core-rust/Cargo.toml",
        "package/parallel-work-within-a-budget/core-rust/Cargo.toml",
        "package/pi-plugin/bash-poke/BUILD",
        "package/pi-plugin/bash-poke/README.md",
        "package/pi-shared/subagent-driver/src/a-batch-entry-whose-session-of-names-no-run-folder-is-refused-in-one-line.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-batch-started-after-a-merge-builds-the-driver-first.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-batch-started-in-turn.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-briefs-file-becomes-prompts-and-batches.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-claim-and-a-count-of-a-held-files-failed-starts.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-claude-transcript-read-as-the-answers-it-holds.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-cpu-quota-too-small-for-pi-to-start.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-failed-start-leaves-its-log-while-a-batchs-other-unit-runs.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-file-is-replaced-only-when-its-writer-is-gone.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-killed-runs-conversation-is-continued-by-the-next-start.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-landing-selects-the-branch-named-exactly-by-its-find-text.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-missing-runs-folder-reads-as-an-empty-one.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-note-and-its-delivery.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-note-whose-rename-fails-leaves-no-dotted-file.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-pass-of-the-resume-loop.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-podman-command-that-reaches-containers-of-others.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-podman-hand-over-answers-version-with-no-search-path.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-reading-a-minute-of-a-four-kibibyte-write-and-sync.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-refresh-answers-current-from-its-record-without-git-or-walking.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-refresh-rebuilds-only-the-pi-plugins-whose-inputs-changed.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-resume-of-one-ended-round.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-resumed-session-works-in-the-folder-of-its-run.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-review-brief-names-the-whole-range.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-run-refuses-a-shell-command-that-writes-into-the-main-checkout.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-run-refuses-an-edit-of-the-main-checkout.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-scope-starts-inside-the-runs-unit-against-a-real-manager.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-session-file-this-run-may-rewrite.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-shell-command-a-tool-starts-finds-its-input-at-its-end.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-shell-value-for-every-special-character-is-what-bash-exports.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-shell-value-is-what-the-shell-exports-or-a-stop.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-socket-bound-under-the-temporary-folder-of-a-run-fits-its-path.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-stand-in-pi-keeps-a-fresh-session-only-in-the-folder-its-starter-names.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-start-above-the-task-time-limit-is-refused-unless-the-flag-is-given.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-start-that-ended-without-a-run.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-throwaway-git-folder-leaves-no-commit-service.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-wait-and-a-hold-end-at-their-bound-and-leave-no-process.unit.test.ts",
        "package/pi-shared/subagent-driver/src/a-watch-state-read-that-fails-once-is-tried-again.unit.test.ts",
        "package/pi-shared/subagent-driver/src/age-identity-paths.unit.test.ts",
        "package/pi-shared/subagent-driver/src/an-add-watched-while-it-runs.unit.test.ts",
        "package/pi-shared/subagent-driver/src/an-agent-container-ends-when-its-run-ends.unit.test.ts",
        "package/pnpm-shadow/cli/BUILD",
        "package/podman-shadow/cli/BUILD",
        "package/putting-a-hook-into-every-shell/core-rust/src/lib.rs",
        "package/rewrite-template/core-rust/BUILD",
        "package/search-shadow/cli/BUILD",
        "package/shell-argument/core/src/character-set.ts",
        "package/show-in-file-manager/core-rust/Cargo.toml",
        "package/sound-engine/core-rust/Cargo.toml",
        "package/sound-engine/core-rust/src/*",
        "package/speed-comparison-in-turns/core-rust/Cargo.toml",
        "package/speed-comparison-in-turns/core-rust/src/*",
        "package/speed-comparison-in-turns/core-rust/tests/*",
        "package/starting-and-watching-programs/core-rust/Cargo.toml",
        "package/system-monitor/app/BUILD",
        "package/system-monitor/app/Cargo.toml",
        "package/system-monitor/core-rust/BUILD",
        "package/system-monitor/core-rust/Cargo.toml",
        "package/terminal-exec/cli/README.md",
        "package/terminal-recording/recorder/src/replay-discovery.unit.test.ts",
        "package/terminal-recording/windows-desktop-video/src/index.ts",
        "package/time-growth-with-input-size/core-rust/Cargo.toml",
        "package/time-growth-with-input-size/core-rust/src/*",
        "package/time-growth-with-input-size/core-rust/tests/*",
        "package/toml-edit/core.fuzz/BUILD",
        "package/toml-edit/core/BUILD",
        "package/toml-edit/core/package.json",
        "package/trash-and-put-back/core-rust/Cargo.toml",
        "package/upstream-fork/p-map/BUILD",
        "package/waiting-in-tests/core-rust/Cargo.toml",
        "package/waiting-in-tests/core-rust/src/*",
        "package/wg/cli-quicker/src/start-notice-terminal.unit.test.ts",
        "package/windows-firewall/command-app/Cargo.toml",
        "package/windows-firewall/command-app/src/**",
        "package/windows-firewall/pop-up-app/Cargo.toml",
        "package/windows-firewall/pop-up-app/src/**",
        "package/windows-firewall/rule-core-rust/Cargo.toml",
        "package/windows-firewall/rule-core-rust/src/**",
        "package/windows-firewall/service-app/Cargo.toml",
        "package/windows-firewall/service-app/src/**",
        "package/windows-firewall/service-messages-rust/Cargo.toml",
        "package/windows-firewall/service-messages-rust/src/*",
        "package/windows-firewall/windows-access-rust/Cargo.toml",
        "package/windows-firewall/windows-access-rust/src/*",
        "package/xml-edit/core-rust/BUILD",
        "package/zfs/request-to-openzfs-kernel-device/BUILD",
        "package/zfs/request-to-openzfs-kernel-device/Cargo.toml",
        "playwright.browser.config.ts",
        "playwright.Dockerfile",
        "playwright.e2e.config.ts",
        "playwright/active-package-discovery.ts",
        "playwright/harness-routes.json",
        "playwright/test-harness.html",
        "rust-catalog.toml",
        "rustfmt.toml",
        "sandbox-deps.json",
        "SECURITY.md",
        "slopo.ignore.txt",
        "socket.json",
        "triage-run-15.out",
    ],
)

files(
    name="external_inputs_package_monorepo-task_pants-build",
    sources=[
        ".github/**",
        "BUILD",
        "package/*/*/BUILD",
        "package/*/*/package.json",
        "package/*/*/rolldown.*.config.ts",
        "package/*/*/tsconfig.*.json",
        "package/test-fixture/**",
    ],
)

files(
    name="external_inputs_package_music-player_android-app",
    sources=[
        "package/music-player/desktop-app/fixture/tone.wav",
    ],
)

files(
    name="external_inputs_package_music-player_desktop-app",
    sources=[
        ".github/workflows/music-player-release.yml",
        "package/music-player/android-app/app/src/test/resources/theme-roles-vector.txt",
        "package/third-party-notices/core/src/about-config.ts",
        "package/third-party-notices/core/src/android-section.ts",
        "package/third-party-notices/core/src/cargo-runner.ts",
        "package/third-party-notices/core/src/commands.ts",
        "package/third-party-notices/core/src/format.ts",
        "package/third-party-notices/core/src/generate.ts",
        "package/third-party-notices/core/src/index.ts",
        "package/third-party-notices/core/src/notice-sections.ts",
        "package/third-party-notices/core/src/slint-license.ts",
        "package/third-party-notices/core/src/types.ts",
    ],
)

files(
    name="external_inputs_package_music-player_theme-roles",
    sources=["package/music-player/android-app/app/src/test/resources/theme-roles-vector.txt"],
)

files(
    name="external_inputs_package_music-player_readme-gallery",
    sources=["monochromatic-lint.config.jsonc"],
)

files(
    name="external_inputs_package_mutation-test_cli",
    sources=["package/mutation-test/cli.fixture/**"],
)

files(
    name="external_inputs_package_mutation-test_cli-cargo-mutants",
    sources=[
        "package/forbidden-strings/core/.cargo/mutants.toml",
        "package/forbidden-strings/core/bin/build-test-image.ts",
    ],
)

files(
    name="external_inputs_package_mvm_cli",
    sources=[
        "doc/troubleshooting/libvirt-undefine-leaves-an-active-domain-running.md",
        "package/cargo-shadow/cli/Cargo.lock",
        "package/cargo-shadow/cli/Cargo.lock",
        "package/cargo-shadow/cli/Cargo.toml",
        "package/gradle/switch-library-sites/switch-library-sites.gradle.kts",
        "package/monorepo-task/core-exec/src/processor-allowance.ts",
        "package/mvm/cli-rust/src/answering_commands/backend_refusal.rs",
        "package/mvm/cli-rust/tests/refusal_answering.rs",
        "package/zfs/request-to-openzfs-kernel-device/e2e/prepare-the-ubuntu-guest-install.ts",
    ],
)
files(
    name="external_inputs_package_mvm_dev-tools-recipe",
    sources=[
        "BUILD",
        "package/*/*/BUILD",
        "package/cargo-shadow/cli/Cargo.lock",
        "package/cargo-shadow/cli/Cargo.toml",
        "package/cargo-shadow/cli/a/Cargo.toml",
        "package/git-policy/rented-try/src/remote_prepare_downloaded_release_constants.rs",
        "package/git-policy/rented-try/src/remote_prepare_machine_constants.rs",
        "package/zfs/request-to-openzfs-kernel-device/e2e/prepare-the-ubuntu-guest-install.ts",
    ],
)

files(
    name="external_inputs_package_mvm_command-and-machine-rust",
    sources=[
        "package/mvm/cli/src/**/*.ts",
    ],
)

files(
    name="external_inputs_package_mvm_cli-rust",
    sources=[
        "package/mvm/cli/src/backend/beam-failure.ts",
        "package/mvm/cli/src/backend/beam/stream-beam-command.ts",
        "package/mvm/cli/src/backend/beam/fixture.beam-cli-stand-in.ts",
        "package/mvm/cli/src/backend/disk-size-providers.ts",
        "package/mvm/cli/src/backend/machine-kind.ts",
        "package/mvm/cli/src/backend/memory-for-a-rented-machine.ts",
        "package/mvm/cli/src/backend/rental-kind.ts",
        "package/mvm/cli/src/backend/which-providers-meet-a-need.ts",
        "package/mvm/cli/src/cli.ts",
        "package/mvm/cli/src/backend/run-commit/commit-checkout.ts",
        "package/mvm/cli/src/backend/run-commit/read-what-the-command-left.ts",
        "package/mvm/cli/src/backend/run-commit/run-commit-results.ts",
        "package/mvm/cli/src/fixture.fake-virsh.ts",
        "package/mvm/cli/src/fixture.fake-podman.ts",
        "package/mvm/cli/src/backend/hosts/fixture.ssh-stand-in.ts",
        "package/mvm/cli/src/backend/computer-mark.ts",
        "package/mvm/cli/src/backend/machine-name-rules.ts",
        "package/mvm/cli/src/backend/process-owner.ts",
        "package/mvm/cli/src/backend/provider-record-construction.ts",
        "package/mvm/cli/src/backend/provider-record-io.ts",
        "package/mvm/cli/src/backend/provider-record-types.ts",
        "package/mvm/cli/src/backend/provider-records.ts",
        "package/mvm/cli/src/backend/rental-kind.ts",
        "package/mvm/cli/src/backend/size-request.ts",
        "package/mvm/cli/src/backend/memory-for-a-rented-machine.ts",
        "package/mvm/cli/src/config.ts",
        "package/mvm/cli/src/libvirt-session-policy/unit.ts",
        "package/mvm/cli/src/user-cache-home.ts",
    ],
)

files(
    name="external_inputs_package_run-commit_core-rust",
    sources=[
        "package/mvm/dev-tools-recipe/src/**/*.ts",
        "package/mvm/machine-traces/src/**",
        "package/linter/kotlin/**",
        "package/linter/kotlin/gradlew",
        "package/music-player/android-app/**",
        "package/music-player/android-app/BUILD",
        "package/mvm/cli/src/**/*.ts",
    ],
)

files(
    name="external_inputs_package_nested-wayland-session_cli", sources=["rustfmt.toml"]
)

files(
    name="external_inputs_package_oxlint-plugin_prefer-readonly-parameter-type",
    sources=["package/test-fixture/oxlint-no-restricted-syntax/tsconfig.json"],
)

files(
    name="external_inputs_package_oxlint-plugin_test-support",
    sources=["package/test-fixture/oxlint-tsdoc/**"],
)

files(
    name="external_inputs_package_pi-shared_extension-verification",
    sources=[
        "package/pi-plugin/*/src/verify-extension.ts",
        "package/search-fetch/pi-plugin/src/verify-extension.ts",
    ],
)

files(
    name="external_inputs_package_pi-shared_model-review",
    sources=[
        "package/pi-plugin/goal/src/review-attempts.ts",
        "package/pi-plugin/goal/src/review-runner.ts",
    ],
)

files(
    name="external_inputs_package_pi-shared_subagent-driver",
    sources=[
        "package/git-policy/cli/README.md",
        "package/git-policy/cli/src/**",
        "package/test-fixture/oxlint-test-import/case/standard/package.json",
        "package/waits-logs-and-checksums/core-rust/src/**",
    ],
)

files(
    name="external_inputs_package_pnpm-override_stub-throwing",
    sources=[".pnpmfile.policies.json", "doc/dependency-blocklist.md"],
)

files(
    name="external_inputs_package_repository-link_check",
    sources=[
        "package/git-policy/cli/src/repository_link_check/repository_link_shared_table.json"
    ],
)

files(
    name="external_inputs_package_search-shadow_cli",
    sources=[
        ".github/workflows/cargo-publish.yml",
        "package/logger/core/src/**",
        "package/test-harness/core-expect/src/disk-work.ts",
        "package/test-harness/core/src/allowances-beside-the-once-rule.ts",
        "package/test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts",
        "package/test-harness/core/src/count-disk-work-in-a-trace.ts",
        "package/test-harness/core/src/count-disk-work-of-a-run.ts",
        "package/test-harness/core/src/disk-work-of-system-calls.data.ts",
        "package/test-harness/core/src/expect-disk-work-of-a-run.ts",
        "package/test-harness/core/src/read-one-line-of-strace.ts",
        "package/test-harness/core/src/scratch-root.ts",
    ],
)

files(
    name="external_inputs_package_ssg_aquati.cat",
    sources=[
        ".github/actions/repo-tools-setup/**",
        ".github/actions/pants-setup/**",
        ".github/workflows/site-publish.yml",
    ],
)

files(
    name="external_inputs_package_terminal-recording_recorder",
    sources=[
        "package/test-harness/core-matrix/src/bin/cachyos-image.ts",
        "package/test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts",
    ],
)

files(
    name="external_inputs_package_test-container_core",
    sources=[
        "package/git-policy/cli/e2e/concurrent-commits.Containerfile",
        "package/git-policy/cli/native-test-base.Containerfile",
        "package/linter/monochromatic-lint.fuzz/bin/*.ts",
    ],
)

files(
    name="external_inputs_package_test-harness_a-server-always-takes-connections-rust",
    sources=[
        "package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/index.mjs",
        "package/claude-code-plugin/hooks-answered-by-one-service/src/worker-pool-types.ts",
        "package/claude-code-plugin/source/src/runtime/handler-runtime.ts",
    ],
)

files(
    name="external_inputs_package_test-harness_core-matrix",
    sources=[".github/actions/repo-tools-setup/action.yml"],
)

files(
    name="external_inputs_package_toml-edit_core",
    sources=["package/test-fixture/toml-edit/src/**"],
)

files(
    name="external_inputs_package_toml-edit_core.fuzz",
    sources=[".github/workflows/push-checks.yml", "package/test-fixture/toml-edit/**"],
)

files(
    name="external_inputs_package_wg_cli-quicker",
    sources=[
        "chromapm.lock.json",
        "chromapm.plan.jsonc",
        "package/agent-harness-shared/neuralwatt-listing/src/constants.ts",
        "package/chromapm/cli/src/toolchain/**",
        "package/file-enforcer/core-rust/src/**",
        "package/search-fetch/core/src/deepseek-client.ts",
        "package/wg/cli-quicker-exempt/src/**",
    ],
)

system_binary(name="adb", binary_name="adb", fingerprint_args=["--version"])
system_binary(name="age", binary_name="age", fingerprint_args=["--version"])
system_binary(
    name="age-keygen", binary_name="age-keygen", fingerprint_args=["--version"]
)
system_binary(
    name="agent-browser", binary_name="agent-browser", fingerprint_args=["--version"]
)
system_binary(name="avifdec", binary_name="avifdec", fingerprint_args=["--version"])
system_binary(name="avifenc", binary_name="avifenc", fingerprint_args=["--version"])
system_binary(name="bash", binary_name="bash", fingerprint_args=["--version"])
system_binary(name="bun", binary_name="bun", fingerprint_args=["--version"])
system_binary(name="busctl", binary_name="busctl", fingerprint_args=["--version"])
system_binary(name="caddy", binary_name="caddy", fingerprint_args=["--version"])
system_binary(name="cargo", binary_name="cargo", fingerprint_args=["--version"])
system_binary(
    name="cargo-nextest", binary_name="cargo-nextest", fingerprint_args=["--version"]
)
system_binary(
    name="cargo-shadow", binary_name="cargo-shadow", fingerprint_args=["--version"]
)
system_binary(name="changeset", binary_name="changeset", fingerprint_args=["--version"])
system_binary(name="claude", binary_name="claude", fingerprint_args=["--version"])
system_binary(name="codex", binary_name="codex", fingerprint_args=["--version"])
system_binary(name="cosign", binary_name="cosign", fingerprint_args=["--version"])
system_binary(name="cp", binary_name="cp", fingerprint_args=["--version"])
system_binary(
    name="dbus-daemon", binary_name="dbus-daemon", fingerprint_args=["--version"]
)
system_binary(
    name="desktop-file-validate",
    binary_name="desktop-file-validate",
    fingerprint_args=["--version"],
)
system_binary(name="dprint", binary_name="dprint", fingerprint_args=["--version"])
system_binary(name="echo", binary_name="echo", fingerprint_args=["--version"])
system_binary(name="emulator", binary_name="emulator", fingerprint_args=["--version"])
system_binary(name="fc-match", binary_name="fc-match", fingerprint_args=["--version"])
system_binary(name="ffmpeg", binary_name="ffmpeg", fingerprint_args=["-version"])
system_binary(name="ffplay", binary_name="ffplay", fingerprint_args=["-version"])
system_binary(
    name="file-enforcer", binary_name="file-enforcer", fingerprint_args=["--version"]
)
system_binary(name="findmnt", binary_name="findmnt", fingerprint_args=["--version"])
system_binary(name="flatpak", binary_name="flatpak", fingerprint_args=["--version"])
system_binary(name="flock", binary_name="flock", fingerprint_args=["--version"])
system_binary(name="gh", binary_name="gh", fingerprint_args=["--version"])
system_binary(name="gio", binary_name="gio", fingerprint_args=["--version"])
system_binary(name="git", binary_name="git", fingerprint_args=["--version"])
system_binary(name="hyperfine", binary_name="hyperfine", fingerprint_args=["--version"])
system_binary(name="ip", binary_name="ip", fingerprint_args=["-Version"])
system_binary(name="ip6tables", binary_name="ip6tables", fingerprint_args=["--version"])
system_binary(name="iptables", binary_name="iptables", fingerprint_args=["--version"])
system_binary(name="kstart", binary_name="kstart", fingerprint_args=["--version"])
system_binary(
    name="kwriteconfig6", binary_name="kwriteconfig6", fingerprint_args=["--version"]
)
system_binary(
    name="llama-server", binary_name="llama-server", fingerprint_args=["--version"]
)
system_binary(name="loginctl", binary_name="loginctl", fingerprint_args=["--version"])
system_binary(name="magick", binary_name="magick", fingerprint_args=["--version"])
system_binary(name="mkdir", binary_name="mkdir", fingerprint_args=["--version"])
# Pants fingerprints a system_binary with no PATH, and the wrapper runs real Git for --version, so probe its management help instead.
system_binary(
    name="monochromatic-git-policy-cli",
    binary_name="monochromatic-git-policy-cli",
    fingerprint_args=["monochromatic-git-policy-cli", "--help"],
)
system_binary(
    name="monochromatic-lint",
    binary_name="monochromatic-lint",
    fingerprint_args=["--version"],
)
system_binary(
    name="mutation-test", binary_name="mutation-test", fingerprint_args=["--version"]
)
system_binary(name="mvm", binary_name="mvm", fingerprint_args=["--version"])
system_binary(name="nice", binary_name="nice", fingerprint_args=["--version"])
system_binary(name="node", binary_name="node", fingerprint_args=["--version"])
system_binary(name="odytty", binary_name="odytty", fingerprint_args=["--version"])
system_binary(name="oxlint", binary_name="oxlint", fingerprint_args=["--version"])
system_binary(name="pagefind", binary_name="pagefind", fingerprint_args=["--version"])
system_binary(name="pandoc", binary_name="pandoc", fingerprint_args=["--version"])
system_binary(name="pants", binary_name="pants", fingerprint_args=["--version"])
system_binary(name="pi", binary_name="pi", fingerprint_args=["--version"])
system_binary(name="pnpm", binary_name="pnpm", fingerprint_args=["--version"])
# podman --version and not podman version: that one sets up a user namespace before it answers,
# and fails where Pants starts it, because it finds no newuidmap without a PATH.
# --version can make Podman delete the note of its pause process, but only with XDG_RUNTIME_DIR,
# and Pants hands a fingerprint command neither that nor HOME nor PATH (measured with 2.34.0 on 2026-12-27).
system_binary(name="podman", binary_name="podman", fingerprint_args=["--version"])
system_binary(name="ps", binary_name="ps", fingerprint_args=["--version"])
system_binary(name="python3", binary_name="python3", fingerprint_args=["--version"])
system_binary(name="qdbus6", binary_name="qdbus6", fingerprint_args=["--version"])
system_binary(name="qemu-img", binary_name="qemu-img", fingerprint_args=["--version"])
system_binary(name="rcodesign", binary_name="rcodesign", fingerprint_args=["--version"])
system_binary(name="rg", binary_name="rg", fingerprint_args=["--version"])
system_binary(name="rm", binary_name="rm", fingerprint_args=["--version"])
system_binary(name="rolldown", binary_name="rolldown", fingerprint_args=["--version"])
system_binary(name="rsync", binary_name="rsync", fingerprint_args=["--version"])
system_binary(name="rustc", binary_name="rustc", fingerprint_args=["--version"])
system_binary(name="rustfmt", binary_name="rustfmt", fingerprint_args=["--version"])
system_binary(name="setpriv", binary_name="setpriv", fingerprint_args=["--version"])
system_binary(name="sh", binary_name="sh", fingerprint_args=["-c", "true"])
system_binary(
    name="slint-viewer", binary_name="slint-viewer", fingerprint_args=["--version"]
)
system_binary(name="slopo", binary_name="slopo", fingerprint_args=["--version"])
system_binary(name="sops", binary_name="sops", fingerprint_args=["--version"])
system_binary(
    name="ssimulacra2_rs", binary_name="ssimulacra2_rs", fingerprint_args=["--version"]
)
system_binary(name="strace", binary_name="strace", fingerprint_args=["--version"])
system_binary(name="sudo", binary_name="sudo", fingerprint_args=["--version"])
system_binary(name="sync", binary_name="sync", fingerprint_args=["--version"])
system_binary(name="systemctl", binary_name="systemctl", fingerprint_args=["--version"])
system_binary(
    name="systemd-analyze",
    binary_name="systemd-analyze",
    fingerprint_args=["--version"],
)
system_binary(
    name="systemd-run", binary_name="systemd-run", fingerprint_args=["--version"]
)
system_binary(name="tofu", binary_name="tofu", fingerprint_args=["--version"])
system_binary(name="tsrs", binary_name="tsrs", fingerprint_args=["--version"])
system_binary(name="unshare", binary_name="unshare", fingerprint_args=["--version"])
system_binary(
    name="update-desktop-database",
    binary_name="update-desktop-database",
    fingerprint_args=["--version"],
)
system_binary(name="uv", binary_name="uv", fingerprint_args=["--version"])
system_binary(name="virsh", binary_name="virsh", fingerprint_args=["--version"])
system_binary(name="wl-copy", binary_name="wl-copy", fingerprint_args=["--version"])
system_binary(name="wl-paste", binary_name="wl-paste", fingerprint_args=["--version"])
system_binary(name="wrangler", binary_name="wrangler", fingerprint_args=["--version"])
system_binary(
    name="xdg-user-dir", binary_name="xdg-user-dir", fingerprint_args=["--version"]
)
system_binary(name="ydotool", binary_name="ydotool", fingerprint_args=["--version"])

# task //:try
# Workspace: runs host programs or toolchains from the workspace
run_shell_command(
    name="try",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoidGFzayIsInZhcmlhZGljIjpmYWxzZSwicmVxdWlyZWQiOnRydWV9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBzcGF3blN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbmNvbnN0IHJlcXVlc3RlZCA9IHByb2Nlc3MuZW52LnVzYWdlX3Rhc2sgPz8gSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpLmF0KDApID8/ICcnXG5jb25zdCB0b1RhcmdldCA9IChuYW1lKSA9PiB7XG4gIGlmICghbmFtZS5zdGFydHNXaXRoKCcvLycpKSB7IHJldHVybiAnLy86JyArIG5hbWUucmVwbGFjZUFsbCgnOicsICcuJykgfVxuICBjb25zdCBjb2xvbiA9IG5hbWUuaW5kZXhPZignOicsIDIpXG4gIGlmIChjb2xvbiA9PT0gLTEpIHsgcmV0dXJuIG5hbWUgfVxuICByZXR1cm4gbmFtZS5zbGljZSgwLCBjb2xvbikgKyAnOicgKyBuYW1lLnNsaWNlKGNvbG9uICsgMSkucmVwbGFjZUFsbCgnOicsICcuJylcbn1cbnNwYXduU3luYygncGFudHMnLCBbJy0tbm8tcGFudHNkJywgJ2V4cG9ydC1jb2RlZ2VuJywgdG9UYXJnZXQocmVxdWVzdGVkKV0sIHsgc3RkaW86ICdpbmhlcml0JyB9KSJd \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:slopo:index
# Workspace: root task runs in the checkout
adhoc_tool(
    name="slopo.index",
    runnable="//:slopo",
    args=["index"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:slopo:embed
# Workspace: root task runs in the checkout
adhoc_tool(
    name="slopo.embed",
    runnable="//:slopo",
    args=["embed"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:slopo:analyze
# Workspace: root task runs in the checkout
adhoc_tool(
    name="slopo.analyze",
    runnable="//:slopo",
    args=["analyze"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:chromapm:install
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="chromapm.install",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWydpbnN0YWxsJ10pIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //:chromapm:list
# Workspace: root task runs in the checkout
run_shell_command(
    name="chromapm.list",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWydsaXN0J10pIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:update
# Workspace: root task runs in the checkout
run_shell_command(
    name="chromapm.update",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWyd1cGRhdGUnXSkiXQ== \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:outdated
# Workspace: root task runs in the checkout
run_shell_command(
    name="chromapm.outdated",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWydvdXRkYXRlZCddKSJd \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:lock:check
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
run_shell_command(
    name="chromapm.lock.check",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWydpbnN0YWxsJywgJy0tbG9ja2ZpbGUtb25seScsICctLWZyb3plbi1sb2NrZmlsZSddKSJd \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:rust-toolchain-file
# Workspace: root task runs in the checkout
adhoc_tool(
    name="chromapm.rust-toolchain-file",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'rust-toolchain-file-cli', [])",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:chromapm:playwright-dockerfile-bun-pin
# Workspace: root task runs in the checkout
adhoc_tool(
    name="chromapm.playwright-dockerfile-bun-pin",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'playwright-dockerfile-bun-pin-cli', [])",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:chromapm:playwright-dockerfile-image-pin
# Workspace: root task runs in the checkout
adhoc_tool(
    name="chromapm.playwright-dockerfile-image-pin",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'playwright-dockerfile-image-pin-cli', [])",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:chromapm:install:global
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="chromapm.install.global",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWydpbnN0YWxsJywgJy0tZ2xvYmFsJ10pIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //:chromapm:list:global
# Workspace: root task runs in the checkout
run_shell_command(
    name="chromapm.list.global",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWydsaXN0JywgJy0tZ2xvYmFsJ10pIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:update:global
# Workspace: root task runs in the checkout
run_shell_command(
    name="chromapm.update.global",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWyd1cGRhdGUnLCAnLS1nbG9iYWwnXSkiXQ== \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:outdated:global
# Workspace: root task runs in the checkout
run_shell_command(
    name="chromapm.outdated.global",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IHJ1bkNocm9tYXBtID0gKHZlcmJBcmdzKSA9PiB7XG4gIHRyeSB7XG4gICAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdjaHJvbWFwbScsIFsuLi52ZXJiQXJncywgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSlcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICAvLyBUaGUgcHJvZ3JhbSBwcmludGVkIHdoeSBpdCBmYWlsZWQ7IG9ubHkgYSBmYWlsdXJlIG9mIHRoZSBydW5uZXIgaXRzZWxmIGhhcyBubyBzdGF0dXMgdG8gcGFzcyBvbi5cbiAgICBpZiAodHlwZW9mIGVycm9yLnN0YXR1cyAhPT0gJ251bWJlcicpIHsgdGhyb3cgZXJyb3IgfVxuICAgIHByb2Nlc3MuZXhpdChlcnJvci5zdGF0dXMpXG4gIH1cbn1cblxucnVuQ2hyb21hcG0oWydvdXRkYXRlZCcsICctLWdsb2JhbCddKSJd \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:update:daily
# Workspace: root task runs in the checkout
run_shell_command(
    name="chromapm.update.daily",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmV4ZWNGaWxlU3luYygnbm9kZScsIFtqb2luKG1vbm9yZXBvUm9vdCwgJ3BhY2thZ2UnLCAnbW9ub3JlcG8tdGFzaycsICdjb3JlLWV4ZWMnLCAnc3JjJywgJ2RhaWx5LXVwZGF0ZS50cycpLCAuLi5KU09OLnBhcnNlKHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyBwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gJ1tdJyldLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSkiXQ== \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:update:daily:status
# Workspace: root task runs in the checkout
run_shell_command(
    name="chromapm.update.daily.status",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmV4ZWNGaWxlU3luYygnbm9kZScsIFtqb2luKG1vbm9yZXBvUm9vdCwgJ3BhY2thZ2UnLCAnbW9ub3JlcG8tdGFzaycsICdjb3JlLWV4ZWMnLCAnc3JjJywgJ2RhaWx5LXVwZGF0ZS1zdGF0dXMudHMnKSwgLi4uSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gcHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/ICdbXScpXSwgeyBzdGRpbzogJ2luaGVyaXQnIH0pIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:chromapm:timer:install
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="chromapm.timer.install",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmV4ZWNGaWxlU3luYygnbm9kZScsIFtqb2luKG1vbm9yZXBvUm9vdCwgJ3BhY2thZ2UnLCAnbW9ub3JlcG8tdGFzaycsICdjb3JlLWV4ZWMnLCAnc3JjJywgJ2RhaWx5LXVwZGF0ZS10aW1lci1pbnN0YWxsLnRzJyksIC4uLkpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKV0sIHsgc3RkaW86ICdpbmhlcml0JyB9KSJd \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //:build
# Workspace: root task runs in the checkout
adhoc_tool(
    name="build",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        "//:gitignore",
        "//package/advisor/claude-code-mcp:build",
        "//package/advisor/core:build",
        "//package/advisor/evidence-size:build",
        "//package/advisor/reviewer-prompt:build",
        "//package/agent-harness-shared/current-time-context:build",
        "//package/agent-harness-shared/model-selection:build",
        "//package/agent-harness-shared/neuralwatt-listing:build",
        "//package/agent-harness-shared/qwen-token-plan-individual-listing:build",
        "//package/agent-harness-shared/session-discovery:build",
        "//package/agent-harness-shared/shell-command-analyzer:build",
        "//package/agent-harness-shared/terminal-title:build",
        "//package/agent-harness-shared/text-scan:build",
        "//package/agent-harness-shared/truncate:build",
        "//package/agent-harness-shared/usage-projection:build",
        "//package/android-exempt-unused/cli:build",
        "//package/array-at/core:build",
        "//package/async-iter/core:build",
        "//package/async-time/core:build",
        "//package/audio-decode/aac:build",
        "//package/audio-decode/mp3:build",
        "//package/audio-file-facts/core-rust:build",
        "//package/backup-path/cli:build",
        "//package/async-prompt/cli:build",
        "//package/before-enter/cli:build",
        "//package/browser-selector/desktop-app:build",
        "//package/browser-selector/shared-by-client-and-server:build",
        "//package/connection-between-a-client-and-its-server/core-rust:build",
        "//package/browserslist/core-rust:build",
        "//package/cargo-build-folder-copy/core-rust:build",
        "//package/git-policy-test-fixtures/core-rust:build",
        "//package/quoting-a-word-for-every-shell/core-rust:build",
        "//package/waits-logs-and-checksums/core-rust:build",
        "//package/cargo-shadow/cli:build",
        "//package/catalog-specifier/core-rust:build",
        "//package/caught-value/core:build",
        "//package/third-party-notices/core:build",
        "//package/chromapm/cli:build",
        "//package/claude-code-plugin/bash-output-filter:build",
        "//package/claude-code-plugin/claude-spawn:build",
        "//package/claude-code-plugin/correction-reminder:build",
        "//package/claude-code-plugin/guardrail:build",
        "//package/claude-code-plugin/hooks-answered-by-one-service:build",
        "//package/claude-code-plugin/prompt-time:build",
        "//package/claude-code-plugin/session-start-housekeeping:build",
        "//package/claude-code-plugin/session-transcript:build",
        "//package/claude-code-plugin/statusline:build",
        "//package/claude-code-plugin/stop-reminder:build",
        "//package/claude-code-plugin/terminal-title:build",
        "//package/claude-cpu-cap/daemon:build",
        "//package/cloudflare-worker/rand:build",
        "//package/codex-plugin/bash-limit:build",
        "//package/config/flatpak-r2-worker:build",
        "//package/config/lfs-r2-worker:build",
        "//package/config/opensnitch-ebpf-module-rebuild:build",
        "//package/config/oxlint:build",
        "//package/config/pnpr:build",
        "//package/config/rolldown:build",
        "//package/config/sudo-request-notice:build",
        "//package/const/core:build",
        "//package/cpu-temperature/cli:build",
        "//package/css/cli:build",
        "//package/css/core-edit:build",
        "//package/dependency-catalog/cli-cube:build",
        "//package/dependency-catalog/core-native:build",
        "//package/dependency-catalog/core-pnpm:build",
        "//package/dependency-catalog/core-rust:build",
        "//package/dependent-version-bump-check/core-rust:build",
        "//package/desktop-notification/c-library:build",
        "//package/desktop-notification/core:build",
        "//package/disposable-test-folders/core-rust:build",
        "//package/drive-answer/core-rust:build",
        "//package/drive-unmount-notice/core-rust:build",
        "//package/dom/core:build",
        "//package/done/app:build",
        "//package/doodle-widget/app:build",
        "//package/advisor/dsh-plugin:build",
        "//package/common-folder/core-rust:build",
        "//package/disk-stored-names/core-rust:build",
        "//package/opened-files/core-rust:build",
        "//package/dsh-plugin/neuralwatt:build",
        "//package/dsh-plugin/qwen-token-plan-individual:build",
        "//package/duplicate-prose/cli:build",
        "//package/env-local-json/core:build",
        "//package/figma/kiwi:build",
        "//package/figma/to-penpot:build",
        "//package/file-enforcer/cli:build",
        "//package/file-enforcer/core-rust:build",
        "//package/debounced-folder-watch/core-rust:build",
        "//package/file-read-ahead/core-rust:build",
        "//package/sound-engine/core-rust:build",
        "//package/find-many-included-strings/core:build",
        "//package/firewall/ivpn-ipv6-rule-repair:build",
        "//package/fix-packages-after-copying-a-folder/core-rust:build",
        "//package/folder-variables/cli:build",
        "//package/forbidden-strings/cli:build",
        "//package/forbidden-strings/cli.fuzz:build",
        "//package/forbidden-strings/core:build",
        "//package/forbidden-strings/core.bench:build",
        "//package/forbidden-strings/core.fuzz:build",
        "//package/fs-id/c-library:build",
        "//package/fs-id/cli:build",
        "//package/fs-id/core:build",
        "//package/fs-id/core-rust:build",
        "//package/fs-path/core:build",
        "//package/fs-path/tool-folders-rust:build",
        "//package/function-arity/core:build",
        "//package/fuzz/coverage-gate:build",
        "//package/fy/cli:build",
        "//package/fy/cli-rust:build",
        "//package/git-clone-size/cli:build",
        "//package/git-executable/core:build",
        "//package/git-policy/cli:build",
        "//package/git-policy/cli.fuzz:build",
        "//package/hidden-kwin-session/starting-a-program-in-a-test-rust:build",
        "//package/hyperscript/core:build",
        "//package/i18n-compose/core:build",
        "//package/ide/app:build",
        "//package/installing-a-user-unit/core-rust:build",
        "//package/installing-a-user-unit/core-ts:build",
        "//package/intellij-plugin/islands-black:build",
        "//package/jsonc-edit/core-rust:build",
        "//package/jsonc-edit/core-rust.bench:build",
        "//package/jsonc-edit/core-rust.fuzz:build",
        "//package/jsonc-edit/core-ts:build",
        "//package/kv-store/core:build",
        "//package/kv-store/memoize:build",
        "//package/kwin/key-helper:build",
        "//package/linter/kotlin:build",
        "//package/linter/monochromatic-lint:build",
        "//package/linter/monochromatic-lint-closure:build",
        "//package/linter/monochromatic-lint.fuzz:build",
        "//package/llm/image-diff:build",
        "//package/llm/llm-type:build",
        "//package/llm/token-count:build",
        "//package/logger/core:build",
        "//package/mcp/mvm:build",
        "//package/mcp/stdio:build",
        "//package/monorepo-task/core-exec:build",
        "//package/monorepo-task/pants-build:build",
        "//package/mounted-volumes/core-rust:build",
        "//package/music-player/android-app:build",
        "//package/music-player/android-app/uniffi-bindgen:build",
        "//package/music-player/design:build",
        "//package/music-player/desktop-app:build",
        "//package/music-player/folder-rail:build",
        "//package/music-player/license-notice-blocks:build",
        "//package/music-player/paired-text:build",
        "//package/music-player/play-queue:build",
        "//package/music-player/play-session:build",
        "//package/music-player/row-templates:build",
        "//package/music-player/theme-roles:build",
        "//package/music-player/search-core:build",
        "//package/music-player/truepeak-core:build",
        "//package/music-player/truepeak-core.bench:build",
        "//package/mutation-test/cli:build",
        "//package/mutation-test/cli-unused-export:build",
        "//package/mvm/cli-rust:build",
        "//package/mvm/cli:build",
        "//package/named-error/core:build",
        "//package/nearest-vectors/core-rust:build",
        "//package/nested-wayland-session/cli:build",
        "//package/no-shadow-starts-a-shadow/core-rust:build",
        "//package/nested-wayland-session/starting-a-program-in-a-test-rust:build",
        "//package/null-record/core:build",
        "//package/numeric-format/core:build",
        "//package/observable/core:build",
        "//package/old-leftover-removal/core-rust:build",
        "//package/open-code-review-issue/cli:build",
        "//package/or-throw/core:build",
        "//package/oxlint-plugin/no-restricted-syntax:build",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:build",
        "//package/oxlint-plugin/shared:build",
        "//package/oxlint-plugin/stylistic:build",
        "//package/oxlint-plugin/test-import:build",
        "//package/oxlint-plugin/test-support:build",
        "//package/oxlint-plugin/tsdoc:build",
        "//package/page-weight/cli:build",
        "//package/parallel-work-within-a-budget/core-rust:build",
        "//package/pattern-for-the-whole-text/core-rust:build",
        "//package/advisor/pi-plugin:build",
        "//package/pi-plugin/agent-settled-notification:build",
        "//package/pi-plugin/ask-user-question:build",
        "//package/pi-plugin/bash-poke:build",
        "//package/pi-plugin/current-time-context:build",
        "//package/pi-plugin/goal:build",
        "//package/pi-plugin/guardrail:build",
        "//package/pi-plugin/model-retirement:build",
        "//package/pi-plugin/neuralwatt:build",
        "//package/pi-plugin/openai-fast:build",
        "//package/pi-plugin/openference:build",
        "//package/computer-load/core:build",
        "//package/pi-plugin/qwen-token-plan-individual:build",
        "//package/pi-plugin/rate-limit-fallback:build",
        "//package/pi-plugin/spawn:build",
        "//package/pi-plugin/statusline:build",
        "//package/pi-plugin/terminal-title:build",
        "//package/pi-plugin/thinking-default:build",
        "//package/pi-shared/extension-verification:build",
        "//package/pi-shared/model-pool:build",
        "//package/pi-shared/model-review:build",
        "//package/pi-shared/subagent-driver:build",
        "//package/pipe/core:build",
        "//package/plasma/systemtray-two-rows:build",
        "//package/pnpm-shadow/cli:build",
        "//package/podman-shadow/cli:build",
        "//package/putting-a-hook-into-every-shell/core-rust:build",
        "//package/reading-a-shells-screen/core-rust:build",
        "//package/repository-link/check:build",
        "//package/repository-move/cli:build",
        "//package/rgffplay/cli:build",
        "//package/rss/app:build",
        "//package/mvm/guest-name:build",
        "//package/mvm/dev-tools-recipe:build",
        "//package/mvm/machine-traces:build",
        "//package/agent-harness-shared/config-file:build",
        "//package/scratch/parent:build",
        "//package/search-fetch/cli:build",
        "//package/search-fetch/core:build",
        "//package/search-fetch/mcp:build",
        "//package/search-fetch/pi-plugin:build",
        "//package/search-shadow/cli:build",
        "//package/rewrite-template/core-rust:build",
        "//package/speed-comparison-in-turns/core-rust:build",
        "//package/ssg/aquati.cat:build",
        "//package/server-life/core-rust:build",
        "//package/starting-and-watching-programs/core-rust:build",
        "//package/syllable-break-demo/app:build",
        "//package/system-monitor/app:build",
        "//package/system-monitor/core-rust:build",
        "//package/terminal-recording/bash-command-colors:build",
        "//package/terminal-recording/player-page:build",
        "//package/terminal-exec/cli:build",
        "//package/test-harness/core:build",
        "//package/test-harness/core-diagnostic:build",
        "//package/test-harness/core-expect:build",
        "//package/test-harness/core-matrix:build",
        "//package/test-harness/core-sandbox:build",
        "//package/throws/core:build",
        "//package/toml-edit/core:build",
        "//package/type-guard/core:build",
        "//package/typeface/aquaticat:build",
        "//package/upstream-fork/conf:build",
        "//package/upstream-fork/make-asynchronous:build",
        "//package/upstream-fork/matcher:build",
        "//package/upstream-fork/p-limit:build",
        "//package/upstream-fork/p-map:build",
        "//package/upstream-fork/p-memoize:build",
        "//package/upstream-fork/pify:build",
        "//package/upstream-fork/quick-lru:build",
        "//package/terminal-recording/recorder:build",
        "//package/wc/app:build",
        "//package/windows-firewall/command-app:build",
        "//package/windows-firewall/pop-up-app:build",
        "//package/windows-firewall/rule-core-rust:build",
        "//package/windows-firewall/service-app:build",
        "//package/windows-firewall/service-messages-rust:build",
        "//package/windows-firewall/windows-access-rust:build",
        "//package/wg/cli-allowedips:build",
        "//package/wg/cli-quicker:build",
        "//package/wg/cli-quicker-exempt:build",
        "//package/wg/core-allowedips:build",
        "//package/xml-edit/core-rust:build",
        "//package/xml-edit/core-rust.fuzz:build",
        "//package/waiting-in-tests/core-rust:build",
        "//package/zfs/request-to-openzfs-kernel-device:build",
        "//package/zfs/request-to-openzfs-kernel-device.fuzz:build",
        "//package/zip-writer/core:build",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:watch:build
# Workspace: root task runs in the checkout
adhoc_tool(
    name="watch.build",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        "//:gitignore",
        "//package/advisor/claude-code-mcp:watch.build",
        "//package/advisor/core:watch.build",
        "//package/advisor/evidence-size:watch.build",
        "//package/advisor/reviewer-prompt:watch.build",
        "//package/agent-harness-shared/current-time-context:watch.build",
        "//package/agent-harness-shared/model-selection:watch.build",
        "//package/agent-harness-shared/neuralwatt-listing:watch.build",
        "//package/agent-harness-shared/qwen-token-plan-individual-listing:watch.build",
        "//package/agent-harness-shared/session-discovery:watch.build",
        "//package/agent-harness-shared/shell-command-analyzer:watch.build",
        "//package/agent-harness-shared/terminal-title:watch.build",
        "//package/agent-harness-shared/text-scan:watch.build",
        "//package/agent-harness-shared/truncate:watch.build",
        "//package/agent-harness-shared/usage-projection:watch.build",
        "//package/android-exempt-unused/cli:watch.build",
        "//package/array-at/core:watch.build",
        "//package/async-iter/core:watch.build",
        "//package/async-time/core:watch.build",
        "//package/backup-path/cli:watch.build",
        "//package/caught-value/core:watch.build",
        "//package/third-party-notices/core:watch.build",
        "//package/claude-code-plugin/bash-output-filter:watch.build",
        "//package/claude-code-plugin/claude-spawn:watch.build",
        "//package/claude-code-plugin/correction-reminder:watch.build",
        "//package/claude-code-plugin/guardrail:watch.build",
        "//package/claude-code-plugin/hooks-answered-by-one-service:watch.build",
        "//package/claude-code-plugin/prompt-time:watch.build",
        "//package/claude-code-plugin/session-start-housekeeping:watch.build",
        "//package/claude-code-plugin/session-transcript:watch.build",
        "//package/claude-code-plugin/statusline:watch.build",
        "//package/claude-code-plugin/stop-reminder:watch.build",
        "//package/claude-code-plugin/terminal-title:watch.build",
        "//package/cloudflare-worker/rand:watch.build",
        "//package/config/flatpak-r2-worker:watch.build",
        "//package/config/lfs-r2-worker:watch.build",
        "//package/config/oxlint:watch.build",
        "//package/config/rolldown:watch.build",
        "//package/const/core:watch.build",
        "//package/css/cli:watch.build",
        "//package/css/core-edit:watch.build",
        "//package/dependency-catalog/cli-cube:watch.build",
        "//package/dependency-catalog/core-pnpm:watch.build",
        "//package/dependency-catalog/core-rust:watch.build",
        "//package/desktop-notification/core:watch.build",
        "//package/dom/core:watch.build",
        "//package/done/app:watch.build",
        "//package/advisor/dsh-plugin:watch.build",
        "//package/dsh-plugin/neuralwatt:watch.build",
        "//package/dsh-plugin/qwen-token-plan-individual:watch.build",
        "//package/env-local-json/core:watch.build",
        "//package/figma/kiwi:watch.build",
        "//package/figma/to-penpot:watch.build",
        "//package/find-many-included-strings/core:watch.build",
        "//package/fs-id/core:watch.build",
        "//package/fs-path/core:watch.build",
        "//package/installing-a-user-unit/core-ts:watch.build",
        "//package/function-arity/core:watch.build",
        "//package/fuzz/coverage-gate:watch.build",
        "//package/fy/cli:watch.build",
        "//package/git-clone-size/cli:watch.build",
        "//package/git-executable/core:watch.build",
        "//package/i18n-compose/core:watch.build",
        "//package/jsonc-edit/core-ts:watch.build",
        "//package/kv-store/core:watch.build",
        "//package/kv-store/memoize:watch.build",
        "//package/kwin/key-helper:watch.build",
        "//package/llm/image-diff:watch.build",
        "//package/llm/llm-type:watch.build",
        "//package/llm/token-count:watch.build",
        "//package/logger/core:watch.build",
        "//package/mcp/mvm:watch.build",
        "//package/mcp/stdio:watch.build",
        "//package/monorepo-task/core-exec:watch.build",
        "//package/mutation-test/cli:watch.build",
        "//package/mutation-test/cli-unused-export:watch.build",
        "//package/mvm/cli:watch.build",
        "//package/named-error/core:watch.build",
        "//package/null-record/core:watch.build",
        "//package/numeric-format/core:watch.build",
        "//package/observable/core:watch.build",
        "//package/open-code-review-issue/cli:watch.build",
        "//package/or-throw/core:watch.build",
        "//package/oxlint-plugin/no-restricted-syntax:watch.build",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:watch.build",
        "//package/oxlint-plugin/shared:watch.build",
        "//package/oxlint-plugin/stylistic:watch.build",
        "//package/oxlint-plugin/test-import:watch.build",
        "//package/oxlint-plugin/test-support:watch.build",
        "//package/oxlint-plugin/tsdoc:watch.build",
        "//package/page-weight/cli:watch.build",
        "//package/advisor/pi-plugin:watch.build",
        "//package/pi-plugin/agent-settled-notification:watch.build",
        "//package/pi-plugin/ask-user-question:watch.build",
        "//package/pi-plugin/bash-poke:watch.build",
        "//package/pi-plugin/current-time-context:watch.build",
        "//package/pi-plugin/goal:watch.build",
        "//package/pi-plugin/guardrail:watch.build",
        "//package/pi-plugin/model-retirement:watch.build",
        "//package/pi-plugin/neuralwatt:watch.build",
        "//package/pi-plugin/openference:watch.build",
        "//package/computer-load/core:watch.build",
        "//package/pi-plugin/qwen-token-plan-individual:watch.build",
        "//package/pi-plugin/rate-limit-fallback:watch.build",
        "//package/pi-plugin/spawn:watch.build",
        "//package/pi-plugin/statusline:watch.build",
        "//package/pi-plugin/terminal-title:watch.build",
        "//package/pi-plugin/thinking-default:watch.build",
        "//package/pi-shared/extension-verification:watch.build",
        "//package/pi-shared/model-pool:watch.build",
        "//package/pi-shared/model-review:watch.build",
        "//package/pi-shared/subagent-driver:watch.build",
        "//package/pipe/core:watch.build",
        "//package/repository-link/check:watch.build",
        "//package/repository-move/cli:watch.build",
        "//package/rgffplay/cli:watch.build",
        "//package/rss/app:watch.build",
        "//package/mvm/guest-name:watch.build",
        "//package/mvm/dev-tools-recipe:watch.build",
        "//package/mvm/machine-traces:watch.build",
        "//package/agent-harness-shared/config-file:watch.build",
        "//package/scratch/parent:watch.build",
        "//package/search-fetch/cli:watch.build",
        "//package/search-fetch/core:watch.build",
        "//package/search-fetch/mcp:watch.build",
        "//package/search-fetch/pi-plugin:watch.build",
        "//package/terminal-exec/cli:watch.build",
        "//package/test-harness/core:watch.build",
        "//package/test-harness/core-diagnostic:watch.build",
        "//package/test-harness/core-expect:watch.build",
        "//package/test-harness/core-matrix:watch.build",
        "//package/test-harness/core-sandbox:watch.build",
        "//package/throws/core:watch.build",
        "//package/toml-edit/core:watch.build",
        "//package/type-guard/core:watch.build",
        "//package/upstream-fork/conf:watch.build",
        "//package/upstream-fork/make-asynchronous:watch.build",
        "//package/upstream-fork/matcher:watch.build",
        "//package/upstream-fork/p-limit:watch.build",
        "//package/upstream-fork/p-map:watch.build",
        "//package/upstream-fork/p-memoize:watch.build",
        "//package/upstream-fork/pify:watch.build",
        "//package/upstream-fork/quick-lru:watch.build",
        "//package/terminal-recording/recorder:watch.build",
        "//package/wc/app:watch.build",
        "//package/wg/cli-allowedips:watch.build",
        "//package/wg/cli-quicker:watch.build",
        "//package/wg/core-allowedips:watch.build",
        "//package/zip-writer/core:watch.build",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

# task //:test
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="_test_step_0",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])",
    ],
    execution_dependencies=[
        "//:gitignore",
        "//package/advisor/claude-code-mcp:test.unit",
        "//package/advisor/core:test.unit",
        "//package/advisor/dsh-plugin:test.unit",
        "//package/advisor/evidence-size:test.unit",
        "//package/advisor/pi-plugin:test.unit",
        "//package/advisor/reviewer-prompt:test.unit",
        "//package/agent-harness-shared/config-file:test.unit",
        "//package/agent-harness-shared/current-time-context:test.unit",
        "//package/agent-harness-shared/model-selection:test.unit",
        "//package/agent-harness-shared/neuralwatt-listing:test.unit",
        "//package/agent-harness-shared/qwen-token-plan-individual-listing:test.unit",
        "//package/agent-harness-shared/session-discovery:test.unit",
        "//package/agent-harness-shared/shell-command-analyzer:test.unit",
        "//package/agent-harness-shared/terminal-title:test.unit",
        "//package/agent-harness-shared/text-scan:test.unit",
        "//package/agent-harness-shared/truncate:test.unit",
        "//package/agent-harness-shared/usage-projection:test.unit",
        "//package/android-exempt-unused/cli:test.unit",
        "//package/array-at/core:test.unit",
        "//package/async-iter/core:test.unit",
        "//package/async-time/core:test.unit",
        "//package/backup-path/cli:test.unit",
        "//package/cachyos-image/core:test.unit",
        "//package/caught-value/core:test.unit",
        "//package/third-party-notices/core:test.unit",
        "//package/claude-code-plugin/bash-output-filter:test.unit",
        "//package/claude-code-plugin/claude-spawn:test.unit",
        "//package/claude-code-plugin/correction-reminder:test.unit",
        "//package/claude-code-plugin/guardrail:test.unit",
        "//package/claude-code-plugin/hooks-answered-by-one-service:test.unit",
        "//package/claude-code-plugin/prompt-time:test.unit",
        "//package/claude-code-plugin/session-start-housekeeping:test.unit",
        "//package/claude-code-plugin/session-transcript:test.unit",
        "//package/claude-code-plugin/source:test.unit",
        "//package/claude-code-plugin/statusline:test.unit",
        "//package/claude-code-plugin/stop-reminder:test.unit",
        "//package/claude-code-plugin/terminal-title:test.unit",
        "//package/claude-cpu-cap/daemon:test.unit",
        "//package/cloudflare-worker/rand:test.unit",
        "//package/config/flatpak-r2-worker:test.unit",
        "//package/config/r2-bucket-worker-support:test.unit",
        "//package/config/lfs-r2-worker:test.unit",
        "//package/config/opensnitch-ebpf-module-rebuild:test.unit",
        "//package/config/oxlint:test.unit",
        "//package/config/pnpr:test.unit",
        "//package/config/sudo-request-notice:test.unit",
        "//package/container-limit/core:test.unit",
        "//package/crate-release/cli:test.unit",
        "//package/css/cli:test.unit",
        "//package/css/core-edit.conformance:test.unit",
        "//package/css/core-edit.fuzz:test.unit",
        "//package/css/core-edit:test.unit",
        "//package/dependency-catalog/cli-cube:test.unit",
        "//package/dependency-catalog/cli-tighten.matrix:test.unit",
        "//package/dependency-catalog/cli-tighten:test.unit",
        "//package/dependency-catalog/core-pnpm:test.unit",
        "//package/dependency-catalog/core-rust:test.unit",
        "//package/deps-update/cli:test.unit",
        "//package/desktop-notification/core:test.unit",
        "//package/dom/core:test.unit",
        "//package/done/app:test.unit",
        "//package/doodle-widget/app:test.unit",
        "//package/download-retry/core:test.unit",
        "//package/dsh-plugin/neuralwatt:test.unit",
        "//package/dsh-plugin/qwen-token-plan-individual:test.unit",
        "//package/env-local-json/core:test.unit",
        "//package/environment/checkout-folders-on-search-path:test.unit",
        "//package/figma/kiwi:test.unit",
        "//package/figma/to-penpot:test.unit",
        "//package/find-many-included-strings/core:test.unit",
        "//package/firewall/ivpn-ipv6-rule-repair:test.unit",
        "//package/fs-id/core:test.unit",
        "//package/fs-path/core:test.unit",
        "//package/fs-path/tool-folders:test.unit",
        "//package/function-arity/core:test.unit",
        "//package/fuzz/coverage-gate:test.unit",
        "//package/fy/cli:test.unit",
        "//package/garage-file-sync/linux-client:test.unit",
        "//package/git-clone-size/cli:test.unit",
        "//package/git-executable/core:test.unit",
        "//package/git-policy/cli:test.unit",
        "//package/hardware-error/watch:test.unit",
        "//package/hyperscript/core:test.unit",
        "//package/i18n-compose/core:test.unit",
        "//package/imitated-storage/core:test.unit",
        "//package/installing-a-user-unit/core-ts:test.unit",
        "//package/jsonc-edit/core-ts.bench:test.unit",
        "//package/jsonc-edit/core-ts.conformance:test.unit",
        "//package/jsonc-edit/core-ts.fuzz:test.unit",
        "//package/jsonc-edit/core-ts:test.unit",
        "//package/kv-store/core:test.unit",
        "//package/kv-store/memoize:test.unit",
        "//package/kwin/key-helper:test.unit",
        "//package/llm/image-diff:test.unit",
        "//package/llm/token-count:test.unit",
        "//package/logger/core.fuzz:test.unit",
        "//package/logger/core:test.unit",
        "//package/mcp/mvm:test.unit",
        "//package/mcp/stdio:test.unit",
        "//package/monorepo-task/pants-build:test.unit",
        "//package/music-player/android-app:test.unit",
        "//package/music-player/design:test.unit",
        "//package/music-player/desktop-e2e:test.unit",
        "//package/music-player/readme-gallery:test.unit",
        "//package/music-player/truepeak-core.bench:test.unit",
        "//package/mutation-test/cli-cargo-mutants:test.unit",
        "//package/mutation-test/cli-unused-export:test.unit",
        "//package/mutation-test/cli.fixture:test.unit",
        "//package/mutation-test/cli:test.unit",
        "//package/mvm/cli:test.unit",
        "//package/mvm/guest-name:test.unit",
        "//package/mvm/dev-tools-recipe:test.unit",
        "//package/mvm/machine-traces:test.unit",
        "//package/named-error/core:test.unit",
        "//package/null-record/core:test.unit",
        "//package/observable/core:test.unit",
        "//package/open-code-review-issue/cli:test.unit",
        "//package/or-throw/core:test.unit",
        "//package/ownership-marker/foreign-borrowed:test.unit",
        "//package/oxlint-plugin/no-restricted-syntax:test.unit",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:test.unit",
        "//package/oxlint-plugin/shared:test.unit",
        "//package/oxlint-plugin/stylistic:test.unit",
        "//package/oxlint-plugin/test-import:test.unit",
        "//package/oxlint-plugin/test-support:test.unit",
        "//package/oxlint-plugin/tsdoc:test.unit",
        "//package/page-weight/cli:test.unit",
        "//package/pi-plugin/agent-settled-notification:test.unit",
        "//package/pi-plugin/ask-user-question:test.unit",
        "//package/pi-plugin/bash-poke:test.unit",
        "//package/pi-plugin/current-time-context:test.unit",
        "//package/pi-plugin/goal:test.unit",
        "//package/pi-plugin/guardrail:test.unit",
        "//package/pi-plugin/model-retirement:test.unit",
        "//package/pi-plugin/neuralwatt:test.unit",
        "//package/pi-plugin/openai-fast:test.unit",
        "//package/pi-plugin/openference:test.unit",
        "//package/computer-load/core:test.unit",
        "//package/pi-plugin/qwen-token-plan-individual:test.unit",
        "//package/pi-plugin/rate-limit-fallback:test.unit",
        "//package/pi-plugin/refresh-before-load:test.unit",
        "//package/pi-plugin/spawn:test.unit",
        "//package/pi-plugin/statusline:test.unit",
        "//package/pi-plugin/terminal-title:test.unit",
        "//package/pi-plugin/thinking-default:test.unit",
        "//package/pi-shared/extension-verification:test.unit",
        "//package/pi-shared/model-pool:test.unit",
        "//package/pi-shared/model-review:test.unit",
        "//package/pi-shared/subagent-driver:test.unit",
        "//package/pipe/core:test.unit",
        "//package/plasma/systemtray-two-rows:test.unit",
        "//package/pnpm-override/shim-katex:test.unit",
        "//package/pnpm-override/shim-node-domexception:test.unit",
        "//package/pnpm-override/shim-proper-lockfile:test.unit",
        "//package/pnpm-override/shim-readable-stream:test.unit",
        "//package/pnpm-override/shim-ungap-structured-clone:test.unit",
        "//package/pnpm-override/stub-silent:test.unit",
        "//package/pnpm-override/stub-throwing:test.unit",
        "//package/repository-link/check:test.unit",
        "//package/repository-move/cli:test.unit",
        "//package/rgffplay/cli:test.unit",
        "//package/rss/app:test.unit",
        "//package/scratch/parent:test.unit",
        "//package/search-fetch/cli:test.unit",
        "//package/search-fetch/core:test.unit",
        "//package/search-fetch/mcp:test.unit",
        "//package/search-fetch/pi-plugin:test.unit",
        "//package/shell-argument/core:test.unit",
        "//package/ssg/aquati.cat:test.unit",
        "//package/syllable-break-demo/app:test.unit",
        "//package/terminal-exec/cli:test.unit",
        "//package/terminal-recording/player-page:test.unit",
        "//package/terminal-recording/readme-images:test.unit",
        "//package/terminal-recording/recorder:test.unit",
        "//package/terminal-recording/windows-desktop-video:test.unit",
        "//package/test-fixture/data-sequence:test.unit",
        "//package/test-fixture/effect-subject-toml-edit:test.unit",
        "//package/test-harness/core-diagnostic:test.unit",
        "//package/test-harness/core-expect:test.unit",
        "//package/test-harness/core-sandbox:test.unit",
        "//package/test-harness/core:test.unit",
        "//package/throws/core:test.unit",
        "//package/toml-edit/core.conformance:test.unit",
        "//package/toml-edit/core.fuzz:test.unit",
        "//package/toml-edit/core:test.unit",
        "//package/type-guard/core:test.unit",
        "//package/typeface/aquaticat:test.unit",
        "//package/upstream-fork/conf.fuzz:test.unit",
        "//package/upstream-fork/conf:test.unit",
        "//package/upstream-fork/deepmerge-ts.fuzz:test.unit",
        "//package/upstream-fork/make-asynchronous.fuzz:test.unit",
        "//package/upstream-fork/make-asynchronous:test.unit",
        "//package/upstream-fork/matcher.fuzz:test.unit",
        "//package/upstream-fork/matcher:test.unit",
        "//package/upstream-fork/p-limit.fuzz:test.unit",
        "//package/upstream-fork/p-limit:test.unit",
        "//package/upstream-fork/p-map.fuzz:test.unit",
        "//package/upstream-fork/p-map:test.unit",
        "//package/upstream-fork/p-memoize.fuzz:test.unit",
        "//package/upstream-fork/p-memoize:test.unit",
        "//package/upstream-fork/pify.fuzz:test.unit",
        "//package/upstream-fork/pify:test.unit",
        "//package/upstream-fork/quick-lru.fuzz:test.unit",
        "//package/upstream-fork/quick-lru:test.unit",
        "//package/wc/app:test.unit",
        "//package/wg/cli-allowedips:test.unit",
        "//package/wg/cli-quicker-exempt:test.unit",
        "//package/wg/cli-quicker:test.unit",
        "//package/wg/core-allowedips:test.unit",
        "//package/zip-writer/core:test.unit",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_test_step_1",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\n\nconst { execFileSync } = await import('node:child_process')\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR).\nconst { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), 'package/container-limit/core/src/index.ts')).href)\n// The shared pnpm store, mounted read-only at the path this checkout's node_modules links name, so `npx playwright`\n// resolves the workspace's own Playwright instead of nothing (package/test-harness/core-matrix/src/pnpm-store-mount.ts).\nconst { pnpmStoreMountArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), 'package/test-harness/core-matrix/src/pnpm-store-mount.ts')).href)\n// One rule ties the worker count to the bound: a worker of the browser suites needs at most one CPU and about half a\n// GiB, so the bound is one CPU per worker and one GiB per worker plus one GiB for the browsers' own fixed cost.\n// The worker-count study below ran on the heaviest shape this suite has had, every OPFS test file on a persistent\n// context, whole suite, three projects, peak of a one-second sample of `podman stats`, host load average 55 to 68 on\n// 8 CPUs:\n//\n//   workers  bound     peak memory  peak CPU  peak processes  wall time  2026-11-08\n//   2        4g/4cpu   1,936 MiB    250%      680             31.6 s     23:22:20-05:00\n//   4        4g/4cpu   2,807 MiB    286%      1,129           33.4 s     23:22:52-05:00\n//   8        8g/8cpu   4,174 MiB    546%      1,863           21.8 s     23:23:22-05:00, 3 firefox tests lost their browser\n//\n// The merged tree at this bound, one OPFS test file on a persistent context, 2026-11-08T23:42:11-05:00 at load\n// average 42: 3,052 MiB, 328% CPU, 1,248 processes, 19.5 s, exit 0, which is 60% of the memory cap and 82% of the CPU\n// quota. 8 workers bought 12 s of wall time, another 1.4 GiB and three firefox crashes, so the bound and the worker\n// count both stop at four. Playwright's own default is half the host's 32 logical CPUs, because a CFS quota does not\n// change what `os.cpus().length` reports, so without this argument the run used 16 workers: at the earlier 2g/2cpu\n// bound that was killed at its memory cap after 16 minutes once, and failed 53 of 84 tests in firefox and webkit on\n// 30 s timeouts and page crashes another time (both runs in doc/handover/container-limits-everywhere.md, section The\n// shared pnpm store inside a container). 2048 processes is what `podman run --help` prints as the default, made\n// explicit (browsers start many threads, and threads count).\nconst browserSuiteWorkerCount = 4\nconst playwrightBound = { memory: `${browserSuiteWorkerCount + 1}g`, cpus: browserSuiteWorkerCount, pidsLimit: 2048 }\nconst runPlaywright = (config, extraFlags = []) => {\n  execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), 'package', 'monorepo-task', 'core-exec', 'src', 'playwright-image.ts')], { stdio: 'inherit' })\n  const args = []\n  // A caller that names its own worker count keeps it; the bound stays the one above, so it takes fewer workers, never more.\n  const workerArguments = args.some((argument) => argument === '--workers' || argument.startsWith('--workers=') || argument === '-j' || argument.startsWith('-j')) ? [] : [`--workers=${browserSuiteWorkerCount}`]\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(playwrightBound), '--security-opt', 'label=disable', '-v', `${process.cwd()}:/work`, ...pnpmStoreMountArguments(), '-w', '/work', 'monochromatic-playwright', 'npx', 'playwright', 'test', '--config', config, ...extraFlags, ...workerArguments, ...args], { stdio: 'inherit' })\n}\n\nrunPlaywright('playwright.browser.config.ts')",
    ],
    execution_dependencies=["//:gitignore", ":_test_step_0"],
    log_output=True,
    timeout=900,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    workdir=".",
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
)

adhoc_tool(
    name="_test_step_2",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\n\nconst { execFileSync } = await import('node:child_process')\n// The lowest disk weight and the podman bound options come from package/container-limit/core (repository rule HXR).\nconst { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), 'package/container-limit/core/src/index.ts')).href)\n// The shared pnpm store, mounted read-only at the path this checkout's node_modules links name, so `npx playwright`\n// resolves the workspace's own Playwright instead of nothing (package/test-harness/core-matrix/src/pnpm-store-mount.ts).\nconst { pnpmStoreMountArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), 'package/test-harness/core-matrix/src/pnpm-store-mount.ts')).href)\n// One rule ties the worker count to the bound: a worker of the browser suites needs at most one CPU and about half a\n// GiB, so the bound is one CPU per worker and one GiB per worker plus one GiB for the browsers' own fixed cost.\n// The worker-count study below ran on the heaviest shape this suite has had, every OPFS test file on a persistent\n// context, whole suite, three projects, peak of a one-second sample of `podman stats`, host load average 55 to 68 on\n// 8 CPUs:\n//\n//   workers  bound     peak memory  peak CPU  peak processes  wall time  2026-11-08\n//   2        4g/4cpu   1,936 MiB    250%      680             31.6 s     23:22:20-05:00\n//   4        4g/4cpu   2,807 MiB    286%      1,129           33.4 s     23:22:52-05:00\n//   8        8g/8cpu   4,174 MiB    546%      1,863           21.8 s     23:23:22-05:00, 3 firefox tests lost their browser\n//\n// The merged tree at this bound, one OPFS test file on a persistent context, 2026-11-08T23:42:11-05:00 at load\n// average 42: 3,052 MiB, 328% CPU, 1,248 processes, 19.5 s, exit 0, which is 60% of the memory cap and 82% of the CPU\n// quota. 8 workers bought 12 s of wall time, another 1.4 GiB and three firefox crashes, so the bound and the worker\n// count both stop at four. Playwright's own default is half the host's 32 logical CPUs, because a CFS quota does not\n// change what `os.cpus().length` reports, so without this argument the run used 16 workers: at the earlier 2g/2cpu\n// bound that was killed at its memory cap after 16 minutes once, and failed 53 of 84 tests in firefox and webkit on\n// 30 s timeouts and page crashes another time (both runs in doc/handover/container-limits-everywhere.md, section The\n// shared pnpm store inside a container). 2048 processes is what `podman run --help` prints as the default, made\n// explicit (browsers start many threads, and threads count).\nconst browserSuiteWorkerCount = 4\nconst playwrightBound = { memory: `${browserSuiteWorkerCount + 1}g`, cpus: browserSuiteWorkerCount, pidsLimit: 2048 }\nconst runPlaywright = (config, extraFlags = []) => {\n  execFileSync('node', [process.getBuiltinModule('node:path').resolve(process.cwd(), 'package', 'monorepo-task', 'core-exec', 'src', 'playwright-image.ts')], { stdio: 'inherit' })\n  const args = []\n  // A caller that names its own worker count keeps it; the bound stays the one above, so it takes fewer workers, never more.\n  const workerArguments = args.some((argument) => argument === '--workers' || argument.startsWith('--workers=') || argument === '-j' || argument.startsWith('-j')) ? [] : [`--workers=${browserSuiteWorkerCount}`]\n  execFileSync('podman', ['run', '--rm', ...containerLimitArguments(playwrightBound), '--security-opt', 'label=disable', '-v', `${process.cwd()}:/work`, ...pnpmStoreMountArguments(), '-w', '/work', 'monochromatic-playwright', 'npx', 'playwright', 'test', '--config', config, ...extraFlags, ...workerArguments, ...args], { stdio: 'inherit' })\n}\n\nrunPlaywright('playwright.e2e.config.ts')",
    ],
    execution_dependencies=["//:gitignore", ":_test_step_1"],
    log_output=True,
    timeout=900,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    workdir=".",
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
    tags=["manual"],
)

adhoc_tool(
    name="_test_step_3",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_test_step_2", ":test.packages"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

run_shell_command(
    name="test",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcbmNvbnN0IHsgc3Bhd25TeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBhcmdzID0gSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gJ1tdJylcbmNvbnN0IHJlc3VsdCA9IGFyZ3MubGVuZ3RoID09PSAwXG4gID8gc3Bhd25TeW5jKCdwYW50cycsIFsnLS1uby1wYW50c2QnLCAnZXhwb3J0LWNvZGVnZW4nLCAnLy86X3Rlc3Rfc3RlcF8zJ10sIHsgc3RkaW86ICdpbmhlcml0JyB9KVxuICA6IHNwYXduU3luYyhwcm9jZXNzLmV4ZWNQYXRoLCBbJ3BhY2thZ2UvbW9ub3JlcG8tdGFzay9jb3JlLWV4ZWMvc3JjL3Jvb3QtdW5pdC10ZXN0LWRpc2NvdmVyeS50cycsIC4uLmFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbmlmIChyZXN1bHQuZXJyb3IpIHRocm93IHJlc3VsdC5lcnJvclxucHJvY2Vzcy5leGl0Q29kZSA9IHJlc3VsdC5zdGF0dXMgPz8gMVxuIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:test:packages
# Workspace: root task runs in the checkout
adhoc_tool(
    name="test.packages",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        "//:gitignore",
        "//package/async-prompt/cli:test",
        "//package/audio-decode/aac:test",
        "//package/audio-decode/mp3:test",
        "//package/audio-file-facts/core-rust:test",
        "//package/before-enter/cli:test",
        "//package/browser-selector/desktop-app:test",
        "//package/browser-selector/shared-by-client-and-server:test",
        "//package/connection-between-a-client-and-its-server/core-rust:test",
        "//package/browserslist/core-rust:test",
        "//package/cargo-build-folder-copy/core-rust:test",
        "//package/git-policy-test-fixtures/core-rust:test",
        "//package/quoting-a-word-for-every-shell/core-rust:test",
        "//package/waits-logs-and-checksums/core-rust:test",
        "//package/cargo-shadow/cli:test",
        "//package/catalog-specifier/core-rust:test",
        "//package/chromapm/cli:test",
        "//package/codex-plugin/bash-limit:test",
        "//package/common-folder/core-rust:test",
        "//package/disk-stored-names/core-rust:test",
        "//package/opened-files/core-rust:test",
        "//package/config/rolldown:test",
        "//package/config/tofu:test",
        "//package/config/typescript:test",
        "//package/const/core:test",
        "//package/cpu-temperature/cli:test",
        "//package/dependency-catalog/core-native:test",
        "//package/dependent-version-bump-check/core-rust:test",
        "//package/desktop-notification/c-library:test",
        "//package/disposable-test-folders/core-rust:test",
        "//package/drive-answer/core-rust:test",
        "//package/drive-unmount-notice/core-rust:test",
        "//package/duplicate-prose/cli:test",
        "//package/file-enforcer/cli:test",
        "//package/file-enforcer/core-rust:test",
        "//package/debounced-folder-watch/core-rust:test",
        "//package/file-read-ahead/core-rust:test",
        "//package/sound-engine/core-rust:test",
        "//package/fix-packages-after-copying-a-folder/core-rust:test",
        "//package/folder-variables/cli:test",
        "//package/forbidden-strings/cli:test",
        "//package/forbidden-strings/cli.fuzz:test",
        "//package/forbidden-strings/core:test",
        "//package/forbidden-strings/core.bench:test",
        "//package/forbidden-strings/core.fuzz:test",
        "//package/fs-id/c-library:test",
        "//package/fs-id/cli:test",
        "//package/fs-id/core-rust:test",
        "//package/fs-path/tool-folders-rust:test",
        "//package/fy/cli-rust:test",
        "//package/git-policy/cli.fuzz:test",
        "//package/hidden-kwin-session/starting-a-program-in-a-test-rust:test",
        "//package/ide/app:_dependency_test",
        "//package/installing-a-user-unit/core-rust:test",
        "//package/intellij-plugin/islands-black:test",
        "//package/jsonc-edit/core-rust:test",
        "//package/jsonc-edit/core-rust.fuzz:test",
        "//package/linter/kotlin:test",
        "//package/linter/monochromatic-lint:test",
        "//package/linter/monochromatic-lint-closure:test",
        "//package/linter/monochromatic-lint.fuzz:test",
        "//package/llm/llm-type:test",
        "//package/monorepo-task/core-exec:test",
        "//package/mounted-volumes/core-rust:test",
        "//package/music-player/desktop-app:_dependency_test",
        "//package/music-player/folder-rail:test",
        "//package/music-player/license-notice-blocks:test",
        "//package/music-player/paired-text:test",
        "//package/music-player/play-queue:test",
        "//package/music-player/play-session:test",
        "//package/music-player/row-templates:test",
        "//package/music-player/theme-roles:test",
        "//package/music-player/search-core:test",
        "//package/music-player/truepeak-core:test",
        "//package/music-player/truepeak-core.bench:test",
        "//package/mvm/cli-rust:test",
        "//package/nearest-vectors/core-rust:test",
        "//package/nested-wayland-session/cli:test",
        "//package/no-shadow-starts-a-shadow/core-rust:test",
        "//package/nested-wayland-session/starting-a-program-in-a-test-rust:test",
        "//package/numeric-format/core:test",
        "//package/old-leftover-removal/core-rust:test",
        "//package/parallel-work-within-a-budget/core-rust:test",
        "//package/pattern-for-the-whole-text/core-rust:test",
        "//package/pnpm-shadow/cli:test",
        "//package/podman-shadow/cli:test",
        "//package/putting-a-hook-into-every-shell/core-rust:test",
        "//package/reading-a-shells-screen/core-rust:test",
        "//package/search-shadow/cli:test",
        "//package/rewrite-template/core-rust:test",
        "//package/speed-comparison-in-turns/core-rust:test",
        "//package/server-life/core-rust:test",
        "//package/starting-and-watching-programs/core-rust:test",
        "//package/system-monitor/app:test",
        "//package/terminal-recording/bash-command-colors:test",
        "//package/system-monitor/core-rust:test",
        "//package/test-harness/core-matrix:test",
        "//package/waiting-in-tests/core-rust:test",
        "//package/xml-edit/core-rust:test",
        "//package/xml-edit/core-rust.fuzz:test",
        "//package/zfs/request-to-openzfs-kernel-device:test",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "FANOUT_TASK=test"],
    timeout=900,
    log_output=True,
)

# task //:test:unit
# Workspace: root task runs in the checkout
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'root-unit-test-discovery', [])",
    ],
    execution_dependencies=[
        "//:gitignore",
        "//package/advisor/claude-code-mcp:test.unit",
        "//package/advisor/core:test.unit",
        "//package/advisor/dsh-plugin:test.unit",
        "//package/advisor/evidence-size:test.unit",
        "//package/advisor/pi-plugin:test.unit",
        "//package/advisor/reviewer-prompt:test.unit",
        "//package/agent-harness-shared/config-file:test.unit",
        "//package/agent-harness-shared/current-time-context:test.unit",
        "//package/agent-harness-shared/model-selection:test.unit",
        "//package/agent-harness-shared/neuralwatt-listing:test.unit",
        "//package/agent-harness-shared/qwen-token-plan-individual-listing:test.unit",
        "//package/agent-harness-shared/session-discovery:test.unit",
        "//package/agent-harness-shared/shell-command-analyzer:test.unit",
        "//package/agent-harness-shared/terminal-title:test.unit",
        "//package/agent-harness-shared/text-scan:test.unit",
        "//package/agent-harness-shared/truncate:test.unit",
        "//package/agent-harness-shared/usage-projection:test.unit",
        "//package/android-exempt-unused/cli:test.unit",
        "//package/array-at/core:test.unit",
        "//package/async-iter/core:test.unit",
        "//package/async-time/core:test.unit",
        "//package/backup-path/cli:test.unit",
        "//package/cachyos-image/core:test.unit",
        "//package/caught-value/core:test.unit",
        "//package/third-party-notices/core:test.unit",
        "//package/claude-code-plugin/bash-output-filter:test.unit",
        "//package/claude-code-plugin/claude-spawn:test.unit",
        "//package/claude-code-plugin/correction-reminder:test.unit",
        "//package/claude-code-plugin/guardrail:test.unit",
        "//package/claude-code-plugin/hooks-answered-by-one-service:test.unit",
        "//package/claude-code-plugin/prompt-time:test.unit",
        "//package/claude-code-plugin/session-start-housekeeping:test.unit",
        "//package/claude-code-plugin/session-transcript:test.unit",
        "//package/claude-code-plugin/source:test.unit",
        "//package/claude-code-plugin/statusline:test.unit",
        "//package/claude-code-plugin/stop-reminder:test.unit",
        "//package/claude-code-plugin/terminal-title:test.unit",
        "//package/claude-cpu-cap/daemon:test.unit",
        "//package/cloudflare-worker/rand:test.unit",
        "//package/config/flatpak-r2-worker:test.unit",
        "//package/config/r2-bucket-worker-support:test.unit",
        "//package/config/lfs-r2-worker:test.unit",
        "//package/config/opensnitch-ebpf-module-rebuild:test.unit",
        "//package/config/oxlint:test.unit",
        "//package/config/pnpr:test.unit",
        "//package/config/sudo-request-notice:test.unit",
        "//package/container-limit/core:test.unit",
        "//package/crate-release/cli:test.unit",
        "//package/css/cli:test.unit",
        "//package/css/core-edit.conformance:test.unit",
        "//package/css/core-edit.fuzz:test.unit",
        "//package/css/core-edit:test.unit",
        "//package/dependency-catalog/cli-cube:test.unit",
        "//package/dependency-catalog/cli-tighten.matrix:test.unit",
        "//package/dependency-catalog/cli-tighten:test.unit",
        "//package/dependency-catalog/core-pnpm:test.unit",
        "//package/dependency-catalog/core-rust:test.unit",
        "//package/deps-update/cli:test.unit",
        "//package/desktop-notification/core:test.unit",
        "//package/dom/core:test.unit",
        "//package/done/app:test.unit",
        "//package/doodle-widget/app:test.unit",
        "//package/download-retry/core:test.unit",
        "//package/dsh-plugin/neuralwatt:test.unit",
        "//package/dsh-plugin/qwen-token-plan-individual:test.unit",
        "//package/env-local-json/core:test.unit",
        "//package/environment/checkout-folders-on-search-path:test.unit",
        "//package/figma/kiwi:test.unit",
        "//package/figma/to-penpot:test.unit",
        "//package/find-many-included-strings/core:test.unit",
        "//package/firewall/ivpn-ipv6-rule-repair:test.unit",
        "//package/fs-id/core:test.unit",
        "//package/fs-path/core:test.unit",
        "//package/fs-path/tool-folders:test.unit",
        "//package/function-arity/core:test.unit",
        "//package/fuzz/coverage-gate:test.unit",
        "//package/fy/cli:test.unit",
        "//package/garage-file-sync/linux-client:test.unit",
        "//package/git-clone-size/cli:test.unit",
        "//package/git-executable/core:test.unit",
        "//package/git-policy/cli:test.unit",
        "//package/hardware-error/watch:test.unit",
        "//package/hyperscript/core:test.unit",
        "//package/i18n-compose/core:test.unit",
        "//package/imitated-storage/core:test.unit",
        "//package/installing-a-user-unit/core-ts:test.unit",
        "//package/jsonc-edit/core-ts.bench:test.unit",
        "//package/jsonc-edit/core-ts.conformance:test.unit",
        "//package/jsonc-edit/core-ts.fuzz:test.unit",
        "//package/jsonc-edit/core-ts:test.unit",
        "//package/kv-store/core:test.unit",
        "//package/kv-store/memoize:test.unit",
        "//package/kwin/key-helper:test.unit",
        "//package/llm/image-diff:test.unit",
        "//package/llm/token-count:test.unit",
        "//package/logger/core.fuzz:test.unit",
        "//package/logger/core:test.unit",
        "//package/mcp/mvm:test.unit",
        "//package/mcp/stdio:test.unit",
        "//package/monorepo-task/pants-build:test.unit",
        "//package/music-player/android-app:test.unit",
        "//package/music-player/design:test.unit",
        "//package/music-player/desktop-e2e:test.unit",
        "//package/music-player/readme-gallery:test.unit",
        "//package/music-player/truepeak-core.bench:test.unit",
        "//package/mutation-test/cli-cargo-mutants:test.unit",
        "//package/mutation-test/cli-unused-export:test.unit",
        "//package/mutation-test/cli.fixture:test.unit",
        "//package/mutation-test/cli:test.unit",
        "//package/mvm/cli:test.unit",
        "//package/mvm/guest-name:test.unit",
        "//package/mvm/dev-tools-recipe:test.unit",
        "//package/mvm/machine-traces:test.unit",
        "//package/named-error/core:test.unit",
        "//package/null-record/core:test.unit",
        "//package/observable/core:test.unit",
        "//package/open-code-review-issue/cli:test.unit",
        "//package/or-throw/core:test.unit",
        "//package/ownership-marker/foreign-borrowed:test.unit",
        "//package/oxlint-plugin/no-restricted-syntax:test.unit",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:test.unit",
        "//package/oxlint-plugin/shared:test.unit",
        "//package/oxlint-plugin/stylistic:test.unit",
        "//package/oxlint-plugin/test-import:test.unit",
        "//package/oxlint-plugin/test-support:test.unit",
        "//package/oxlint-plugin/tsdoc:test.unit",
        "//package/page-weight/cli:test.unit",
        "//package/pi-plugin/agent-settled-notification:test.unit",
        "//package/pi-plugin/ask-user-question:test.unit",
        "//package/pi-plugin/bash-poke:test.unit",
        "//package/pi-plugin/current-time-context:test.unit",
        "//package/pi-plugin/goal:test.unit",
        "//package/pi-plugin/guardrail:test.unit",
        "//package/pi-plugin/model-retirement:test.unit",
        "//package/pi-plugin/neuralwatt:test.unit",
        "//package/pi-plugin/openai-fast:test.unit",
        "//package/pi-plugin/openference:test.unit",
        "//package/computer-load/core:test.unit",
        "//package/pi-plugin/qwen-token-plan-individual:test.unit",
        "//package/pi-plugin/rate-limit-fallback:test.unit",
        "//package/pi-plugin/refresh-before-load:test.unit",
        "//package/pi-plugin/spawn:test.unit",
        "//package/pi-plugin/statusline:test.unit",
        "//package/pi-plugin/terminal-title:test.unit",
        "//package/pi-plugin/thinking-default:test.unit",
        "//package/pi-shared/extension-verification:test.unit",
        "//package/pi-shared/model-pool:test.unit",
        "//package/pi-shared/model-review:test.unit",
        "//package/pi-shared/subagent-driver:test.unit",
        "//package/pipe/core:test.unit",
        "//package/plasma/systemtray-two-rows:test.unit",
        "//package/pnpm-override/shim-katex:test.unit",
        "//package/pnpm-override/shim-node-domexception:test.unit",
        "//package/pnpm-override/shim-proper-lockfile:test.unit",
        "//package/pnpm-override/shim-readable-stream:test.unit",
        "//package/pnpm-override/shim-ungap-structured-clone:test.unit",
        "//package/pnpm-override/stub-silent:test.unit",
        "//package/pnpm-override/stub-throwing:test.unit",
        "//package/repository-link/check:test.unit",
        "//package/repository-move/cli:test.unit",
        "//package/rgffplay/cli:test.unit",
        "//package/rss/app:test.unit",
        "//package/scratch/parent:test.unit",
        "//package/search-fetch/cli:test.unit",
        "//package/search-fetch/core:test.unit",
        "//package/search-fetch/mcp:test.unit",
        "//package/search-fetch/pi-plugin:test.unit",
        "//package/shell-argument/core:test.unit",
        "//package/ssg/aquati.cat:test.unit",
        "//package/syllable-break-demo/app:test.unit",
        "//package/terminal-exec/cli:test.unit",
        "//package/terminal-recording/player-page:test.unit",
        "//package/terminal-recording/readme-images:test.unit",
        "//package/terminal-recording/recorder:test.unit",
        "//package/test-fixture/data-sequence:test.unit",
        "//package/test-fixture/effect-subject-toml-edit:test.unit",
        "//package/test-harness/core-diagnostic:test.unit",
        "//package/test-harness/core-expect:test.unit",
        "//package/test-harness/core-sandbox:test.unit",
        "//package/test-harness/core:test.unit",
        "//package/throws/core:test.unit",
        "//package/toml-edit/core.conformance:test.unit",
        "//package/toml-edit/core.fuzz:test.unit",
        "//package/toml-edit/core:test.unit",
        "//package/type-guard/core:test.unit",
        "//package/typeface/aquaticat:test.unit",
        "//package/upstream-fork/conf.fuzz:test.unit",
        "//package/upstream-fork/conf:test.unit",
        "//package/upstream-fork/deepmerge-ts.fuzz:test.unit",
        "//package/upstream-fork/make-asynchronous.fuzz:test.unit",
        "//package/upstream-fork/make-asynchronous:test.unit",
        "//package/upstream-fork/matcher.fuzz:test.unit",
        "//package/upstream-fork/matcher:test.unit",
        "//package/upstream-fork/p-limit.fuzz:test.unit",
        "//package/upstream-fork/p-limit:test.unit",
        "//package/upstream-fork/p-map.fuzz:test.unit",
        "//package/upstream-fork/p-map:test.unit",
        "//package/upstream-fork/p-memoize.fuzz:test.unit",
        "//package/upstream-fork/p-memoize:test.unit",
        "//package/upstream-fork/pify.fuzz:test.unit",
        "//package/upstream-fork/pify:test.unit",
        "//package/upstream-fork/quick-lru.fuzz:test.unit",
        "//package/upstream-fork/quick-lru:test.unit",
        "//package/wc/app:test.unit",
        "//package/wg/cli-allowedips:test.unit",
        "//package/wg/cli-quicker-exempt:test.unit",
        "//package/wg/cli-quicker:test.unit",
        "//package/wg/core-allowedips:test.unit",
        "//package/zip-writer/core:test.unit",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:test:browser
# Workspace: root task runs in the checkout
run_shell_command(
    name="test.browser",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBleGVjRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbi8vIFRoZSBsb3dlc3QgZGlzayB3ZWlnaHQgYW5kIHRoZSBwb2RtYW4gYm91bmQgb3B0aW9ucyBjb21lIGZyb20gcGFja2FnZS9jb250YWluZXItbGltaXQvY29yZSAocmVwb3NpdG9yeSBydWxlIEhYUikuXG5jb25zdCB7IGNvbnRhaW5lckxpbWl0QXJndW1lbnRzIH0gPSBhd2FpdCBpbXBvcnQocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnVybCcpLnBhdGhUb0ZpbGVVUkwocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlL2NvbnRhaW5lci1saW1pdC9jb3JlL3NyYy9pbmRleC50cycpKS5ocmVmKVxuLy8gVGhlIHNoYXJlZCBwbnBtIHN0b3JlLCBtb3VudGVkIHJlYWQtb25seSBhdCB0aGUgcGF0aCB0aGlzIGNoZWNrb3V0J3Mgbm9kZV9tb2R1bGVzIGxpbmtzIG5hbWUsIHNvIGBucHggcGxheXdyaWdodGBcbi8vIHJlc29sdmVzIHRoZSB3b3Jrc3BhY2UncyBvd24gUGxheXdyaWdodCBpbnN0ZWFkIG9mIG5vdGhpbmcgKHBhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzKS5cbmNvbnN0IHsgcG5wbVN0b3JlTW91bnRBcmd1bWVudHMgfSA9IGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6cGF0aCcpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJ3BhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzJykpLmhyZWYpXG4vLyBPbmUgcnVsZSB0aWVzIHRoZSB3b3JrZXIgY291bnQgdG8gdGhlIGJvdW5kOiBhIHdvcmtlciBvZiB0aGUgYnJvd3NlciBzdWl0ZXMgbmVlZHMgYXQgbW9zdCBvbmUgQ1BVIGFuZCBhYm91dCBoYWxmIGFcbi8vIEdpQiwgc28gdGhlIGJvdW5kIGlzIG9uZSBDUFUgcGVyIHdvcmtlciBhbmQgb25lIEdpQiBwZXIgd29ya2VyIHBsdXMgb25lIEdpQiBmb3IgdGhlIGJyb3dzZXJzJyBvd24gZml4ZWQgY29zdC5cbi8vIFRoZSB3b3JrZXItY291bnQgc3R1ZHkgYmVsb3cgcmFuIG9uIHRoZSBoZWF2aWVzdCBzaGFwZSB0aGlzIHN1aXRlIGhhcyBoYWQsIGV2ZXJ5IE9QRlMgdGVzdCBmaWxlIG9uIGEgcGVyc2lzdGVudFxuLy8gY29udGV4dCwgd2hvbGUgc3VpdGUsIHRocmVlIHByb2plY3RzLCBwZWFrIG9mIGEgb25lLXNlY29uZCBzYW1wbGUgb2YgYHBvZG1hbiBzdGF0c2AsIGhvc3QgbG9hZCBhdmVyYWdlIDU1IHRvIDY4IG9uXG4vLyA4IENQVXM6XG4vL1xuLy8gICB3b3JrZXJzICBib3VuZCAgICAgcGVhayBtZW1vcnkgIHBlYWsgQ1BVICBwZWFrIHByb2Nlc3NlcyAgd2FsbCB0aW1lICAyMDI2LTExLTA4XG4vLyAgIDIgICAgICAgIDRnLzRjcHUgICAxLDkzNiBNaUIgICAgMjUwJSAgICAgIDY4MCAgICAgICAgICAgICAzMS42IHMgICAgIDIzOjIyOjIwLTA1OjAwXG4vLyAgIDQgICAgICAgIDRnLzRjcHUgICAyLDgwNyBNaUIgICAgMjg2JSAgICAgIDEsMTI5ICAgICAgICAgICAzMy40IHMgICAgIDIzOjIyOjUyLTA1OjAwXG4vLyAgIDggICAgICAgIDhnLzhjcHUgICA0LDE3NCBNaUIgICAgNTQ2JSAgICAgIDEsODYzICAgICAgICAgICAyMS44IHMgICAgIDIzOjIzOjIyLTA1OjAwLCAzIGZpcmVmb3ggdGVzdHMgbG9zdCB0aGVpciBicm93c2VyXG4vL1xuLy8gVGhlIG1lcmdlZCB0cmVlIGF0IHRoaXMgYm91bmQsIG9uZSBPUEZTIHRlc3QgZmlsZSBvbiBhIHBlcnNpc3RlbnQgY29udGV4dCwgMjAyNi0xMS0wOFQyMzo0MjoxMS0wNTowMCBhdCBsb2FkXG4vLyBhdmVyYWdlIDQyOiAzLDA1MiBNaUIsIDMyOCUgQ1BVLCAxLDI0OCBwcm9jZXNzZXMsIDE5LjUgcywgZXhpdCAwLCB3aGljaCBpcyA2MCUgb2YgdGhlIG1lbW9yeSBjYXAgYW5kIDgyJSBvZiB0aGUgQ1BVXG4vLyBxdW90YS4gOCB3b3JrZXJzIGJvdWdodCAxMiBzIG9mIHdhbGwgdGltZSwgYW5vdGhlciAxLjQgR2lCIGFuZCB0aHJlZSBmaXJlZm94IGNyYXNoZXMsIHNvIHRoZSBib3VuZCBhbmQgdGhlIHdvcmtlclxuLy8gY291bnQgYm90aCBzdG9wIGF0IGZvdXIuIFBsYXl3cmlnaHQncyBvd24gZGVmYXVsdCBpcyBoYWxmIHRoZSBob3N0J3MgMzIgbG9naWNhbCBDUFVzLCBiZWNhdXNlIGEgQ0ZTIHF1b3RhIGRvZXMgbm90XG4vLyBjaGFuZ2Ugd2hhdCBgb3MuY3B1cygpLmxlbmd0aGAgcmVwb3J0cywgc28gd2l0aG91dCB0aGlzIGFyZ3VtZW50IHRoZSBydW4gdXNlZCAxNiB3b3JrZXJzOiBhdCB0aGUgZWFybGllciAyZy8yY3B1XG4vLyBib3VuZCB0aGF0IHdhcyBraWxsZWQgYXQgaXRzIG1lbW9yeSBjYXAgYWZ0ZXIgMTYgbWludXRlcyBvbmNlLCBhbmQgZmFpbGVkIDUzIG9mIDg0IHRlc3RzIGluIGZpcmVmb3ggYW5kIHdlYmtpdCBvblxuLy8gMzAgcyB0aW1lb3V0cyBhbmQgcGFnZSBjcmFzaGVzIGFub3RoZXIgdGltZSAoYm90aCBydW5zIGluIGRvYy9oYW5kb3Zlci9jb250YWluZXItbGltaXRzLWV2ZXJ5d2hlcmUubWQsIHNlY3Rpb24gVGhlXG4vLyBzaGFyZWQgcG5wbSBzdG9yZSBpbnNpZGUgYSBjb250YWluZXIpLiAyMDQ4IHByb2Nlc3NlcyBpcyB3aGF0IGBwb2RtYW4gcnVuIC0taGVscGAgcHJpbnRzIGFzIHRoZSBkZWZhdWx0LCBtYWRlXG4vLyBleHBsaWNpdCAoYnJvd3NlcnMgc3RhcnQgbWFueSB0aHJlYWRzLCBhbmQgdGhyZWFkcyBjb3VudCkuXG5jb25zdCBicm93c2VyU3VpdGVXb3JrZXJDb3VudCA9IDRcbmNvbnN0IHBsYXl3cmlnaHRCb3VuZCA9IHsgbWVtb3J5OiBgJHticm93c2VyU3VpdGVXb3JrZXJDb3VudCArIDF9Z2AsIGNwdXM6IGJyb3dzZXJTdWl0ZVdvcmtlckNvdW50LCBwaWRzTGltaXQ6IDIwNDggfVxuY29uc3QgcnVuUGxheXdyaWdodCA9IChjb25maWcsIGV4dHJhRmxhZ3MgPSBbXSkgPT4ge1xuICBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwbGF5d3JpZ2h0LWltYWdlLnRzJyldLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuICAvLyBBIGNhbGxlciB0aGF0IG5hbWVzIGl0cyBvd24gd29ya2VyIGNvdW50IGtlZXBzIGl0OyB0aGUgYm91bmQgc3RheXMgdGhlIG9uZSBhYm92ZSwgc28gaXQgdGFrZXMgZmV3ZXIgd29ya2VycywgbmV2ZXIgbW9yZS5cbiAgY29uc3Qgd29ya2VyQXJndW1lbnRzID0gYXJncy5zb21lKChhcmd1bWVudCkgPT4gYXJndW1lbnQgPT09ICctLXdvcmtlcnMnIHx8IGFyZ3VtZW50LnN0YXJ0c1dpdGgoJy0td29ya2Vycz0nKSB8fCBhcmd1bWVudCA9PT0gJy1qJyB8fCBhcmd1bWVudC5zdGFydHNXaXRoKCctaicpKSA/IFtdIDogW2AtLXdvcmtlcnM9JHticm93c2VyU3VpdGVXb3JrZXJDb3VudH1gXVxuICBleGVjRmlsZVN5bmMoJ3BvZG1hbicsIFsncnVuJywgJy0tcm0nLCAuLi5jb250YWluZXJMaW1pdEFyZ3VtZW50cyhwbGF5d3JpZ2h0Qm91bmQpLCAnLS1zZWN1cml0eS1vcHQnLCAnbGFiZWw9ZGlzYWJsZScsICctdicsIGAke3Byb2Nlc3MuY3dkKCl9Oi93b3JrYCwgLi4ucG5wbVN0b3JlTW91bnRBcmd1bWVudHMoKSwgJy13JywgJy93b3JrJywgJ21vbm9jaHJvbWF0aWMtcGxheXdyaWdodCcsICducHgnLCAncGxheXdyaWdodCcsICd0ZXN0JywgJy0tY29uZmlnJywgY29uZmlnLCAuLi5leHRyYUZsYWdzLCAuLi53b3JrZXJBcmd1bWVudHMsIC4uLmFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cblxucnVuUGxheXdyaWdodCgncGxheXdyaWdodC5icm93c2VyLmNvbmZpZy50cycpIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:test:e2e
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="test.e2e",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBleGVjRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbi8vIFRoZSBsb3dlc3QgZGlzayB3ZWlnaHQgYW5kIHRoZSBwb2RtYW4gYm91bmQgb3B0aW9ucyBjb21lIGZyb20gcGFja2FnZS9jb250YWluZXItbGltaXQvY29yZSAocmVwb3NpdG9yeSBydWxlIEhYUikuXG5jb25zdCB7IGNvbnRhaW5lckxpbWl0QXJndW1lbnRzIH0gPSBhd2FpdCBpbXBvcnQocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnVybCcpLnBhdGhUb0ZpbGVVUkwocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlL2NvbnRhaW5lci1saW1pdC9jb3JlL3NyYy9pbmRleC50cycpKS5ocmVmKVxuLy8gVGhlIHNoYXJlZCBwbnBtIHN0b3JlLCBtb3VudGVkIHJlYWQtb25seSBhdCB0aGUgcGF0aCB0aGlzIGNoZWNrb3V0J3Mgbm9kZV9tb2R1bGVzIGxpbmtzIG5hbWUsIHNvIGBucHggcGxheXdyaWdodGBcbi8vIHJlc29sdmVzIHRoZSB3b3Jrc3BhY2UncyBvd24gUGxheXdyaWdodCBpbnN0ZWFkIG9mIG5vdGhpbmcgKHBhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzKS5cbmNvbnN0IHsgcG5wbVN0b3JlTW91bnRBcmd1bWVudHMgfSA9IGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6cGF0aCcpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJ3BhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzJykpLmhyZWYpXG4vLyBPbmUgcnVsZSB0aWVzIHRoZSB3b3JrZXIgY291bnQgdG8gdGhlIGJvdW5kOiBhIHdvcmtlciBvZiB0aGUgYnJvd3NlciBzdWl0ZXMgbmVlZHMgYXQgbW9zdCBvbmUgQ1BVIGFuZCBhYm91dCBoYWxmIGFcbi8vIEdpQiwgc28gdGhlIGJvdW5kIGlzIG9uZSBDUFUgcGVyIHdvcmtlciBhbmQgb25lIEdpQiBwZXIgd29ya2VyIHBsdXMgb25lIEdpQiBmb3IgdGhlIGJyb3dzZXJzJyBvd24gZml4ZWQgY29zdC5cbi8vIFRoZSB3b3JrZXItY291bnQgc3R1ZHkgYmVsb3cgcmFuIG9uIHRoZSBoZWF2aWVzdCBzaGFwZSB0aGlzIHN1aXRlIGhhcyBoYWQsIGV2ZXJ5IE9QRlMgdGVzdCBmaWxlIG9uIGEgcGVyc2lzdGVudFxuLy8gY29udGV4dCwgd2hvbGUgc3VpdGUsIHRocmVlIHByb2plY3RzLCBwZWFrIG9mIGEgb25lLXNlY29uZCBzYW1wbGUgb2YgYHBvZG1hbiBzdGF0c2AsIGhvc3QgbG9hZCBhdmVyYWdlIDU1IHRvIDY4IG9uXG4vLyA4IENQVXM6XG4vL1xuLy8gICB3b3JrZXJzICBib3VuZCAgICAgcGVhayBtZW1vcnkgIHBlYWsgQ1BVICBwZWFrIHByb2Nlc3NlcyAgd2FsbCB0aW1lICAyMDI2LTExLTA4XG4vLyAgIDIgICAgICAgIDRnLzRjcHUgICAxLDkzNiBNaUIgICAgMjUwJSAgICAgIDY4MCAgICAgICAgICAgICAzMS42IHMgICAgIDIzOjIyOjIwLTA1OjAwXG4vLyAgIDQgICAgICAgIDRnLzRjcHUgICAyLDgwNyBNaUIgICAgMjg2JSAgICAgIDEsMTI5ICAgICAgICAgICAzMy40IHMgICAgIDIzOjIyOjUyLTA1OjAwXG4vLyAgIDggICAgICAgIDhnLzhjcHUgICA0LDE3NCBNaUIgICAgNTQ2JSAgICAgIDEsODYzICAgICAgICAgICAyMS44IHMgICAgIDIzOjIzOjIyLTA1OjAwLCAzIGZpcmVmb3ggdGVzdHMgbG9zdCB0aGVpciBicm93c2VyXG4vL1xuLy8gVGhlIG1lcmdlZCB0cmVlIGF0IHRoaXMgYm91bmQsIG9uZSBPUEZTIHRlc3QgZmlsZSBvbiBhIHBlcnNpc3RlbnQgY29udGV4dCwgMjAyNi0xMS0wOFQyMzo0MjoxMS0wNTowMCBhdCBsb2FkXG4vLyBhdmVyYWdlIDQyOiAzLDA1MiBNaUIsIDMyOCUgQ1BVLCAxLDI0OCBwcm9jZXNzZXMsIDE5LjUgcywgZXhpdCAwLCB3aGljaCBpcyA2MCUgb2YgdGhlIG1lbW9yeSBjYXAgYW5kIDgyJSBvZiB0aGUgQ1BVXG4vLyBxdW90YS4gOCB3b3JrZXJzIGJvdWdodCAxMiBzIG9mIHdhbGwgdGltZSwgYW5vdGhlciAxLjQgR2lCIGFuZCB0aHJlZSBmaXJlZm94IGNyYXNoZXMsIHNvIHRoZSBib3VuZCBhbmQgdGhlIHdvcmtlclxuLy8gY291bnQgYm90aCBzdG9wIGF0IGZvdXIuIFBsYXl3cmlnaHQncyBvd24gZGVmYXVsdCBpcyBoYWxmIHRoZSBob3N0J3MgMzIgbG9naWNhbCBDUFVzLCBiZWNhdXNlIGEgQ0ZTIHF1b3RhIGRvZXMgbm90XG4vLyBjaGFuZ2Ugd2hhdCBgb3MuY3B1cygpLmxlbmd0aGAgcmVwb3J0cywgc28gd2l0aG91dCB0aGlzIGFyZ3VtZW50IHRoZSBydW4gdXNlZCAxNiB3b3JrZXJzOiBhdCB0aGUgZWFybGllciAyZy8yY3B1XG4vLyBib3VuZCB0aGF0IHdhcyBraWxsZWQgYXQgaXRzIG1lbW9yeSBjYXAgYWZ0ZXIgMTYgbWludXRlcyBvbmNlLCBhbmQgZmFpbGVkIDUzIG9mIDg0IHRlc3RzIGluIGZpcmVmb3ggYW5kIHdlYmtpdCBvblxuLy8gMzAgcyB0aW1lb3V0cyBhbmQgcGFnZSBjcmFzaGVzIGFub3RoZXIgdGltZSAoYm90aCBydW5zIGluIGRvYy9oYW5kb3Zlci9jb250YWluZXItbGltaXRzLWV2ZXJ5d2hlcmUubWQsIHNlY3Rpb24gVGhlXG4vLyBzaGFyZWQgcG5wbSBzdG9yZSBpbnNpZGUgYSBjb250YWluZXIpLiAyMDQ4IHByb2Nlc3NlcyBpcyB3aGF0IGBwb2RtYW4gcnVuIC0taGVscGAgcHJpbnRzIGFzIHRoZSBkZWZhdWx0LCBtYWRlXG4vLyBleHBsaWNpdCAoYnJvd3NlcnMgc3RhcnQgbWFueSB0aHJlYWRzLCBhbmQgdGhyZWFkcyBjb3VudCkuXG5jb25zdCBicm93c2VyU3VpdGVXb3JrZXJDb3VudCA9IDRcbmNvbnN0IHBsYXl3cmlnaHRCb3VuZCA9IHsgbWVtb3J5OiBgJHticm93c2VyU3VpdGVXb3JrZXJDb3VudCArIDF9Z2AsIGNwdXM6IGJyb3dzZXJTdWl0ZVdvcmtlckNvdW50LCBwaWRzTGltaXQ6IDIwNDggfVxuY29uc3QgcnVuUGxheXdyaWdodCA9IChjb25maWcsIGV4dHJhRmxhZ3MgPSBbXSkgPT4ge1xuICBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwbGF5d3JpZ2h0LWltYWdlLnRzJyldLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuICAvLyBBIGNhbGxlciB0aGF0IG5hbWVzIGl0cyBvd24gd29ya2VyIGNvdW50IGtlZXBzIGl0OyB0aGUgYm91bmQgc3RheXMgdGhlIG9uZSBhYm92ZSwgc28gaXQgdGFrZXMgZmV3ZXIgd29ya2VycywgbmV2ZXIgbW9yZS5cbiAgY29uc3Qgd29ya2VyQXJndW1lbnRzID0gYXJncy5zb21lKChhcmd1bWVudCkgPT4gYXJndW1lbnQgPT09ICctLXdvcmtlcnMnIHx8IGFyZ3VtZW50LnN0YXJ0c1dpdGgoJy0td29ya2Vycz0nKSB8fCBhcmd1bWVudCA9PT0gJy1qJyB8fCBhcmd1bWVudC5zdGFydHNXaXRoKCctaicpKSA/IFtdIDogW2AtLXdvcmtlcnM9JHticm93c2VyU3VpdGVXb3JrZXJDb3VudH1gXVxuICBleGVjRmlsZVN5bmMoJ3BvZG1hbicsIFsncnVuJywgJy0tcm0nLCAuLi5jb250YWluZXJMaW1pdEFyZ3VtZW50cyhwbGF5d3JpZ2h0Qm91bmQpLCAnLS1zZWN1cml0eS1vcHQnLCAnbGFiZWw9ZGlzYWJsZScsICctdicsIGAke3Byb2Nlc3MuY3dkKCl9Oi93b3JrYCwgLi4ucG5wbVN0b3JlTW91bnRBcmd1bWVudHMoKSwgJy13JywgJy93b3JrJywgJ21vbm9jaHJvbWF0aWMtcGxheXdyaWdodCcsICducHgnLCAncGxheXdyaWdodCcsICd0ZXN0JywgJy0tY29uZmlnJywgY29uZmlnLCAuLi5leHRyYUZsYWdzLCAuLi53b3JrZXJBcmd1bWVudHMsIC4uLmFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cblxucnVuUGxheXdyaWdodCgncGxheXdyaWdodC5lMmUuY29uZmlnLnRzJykiXQ== \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
    tags=["manual"],
)

# task //:test:browser:chromium
# Workspace: root task runs in the checkout
run_shell_command(
    name="test.browser.chromium",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBleGVjRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbi8vIFRoZSBsb3dlc3QgZGlzayB3ZWlnaHQgYW5kIHRoZSBwb2RtYW4gYm91bmQgb3B0aW9ucyBjb21lIGZyb20gcGFja2FnZS9jb250YWluZXItbGltaXQvY29yZSAocmVwb3NpdG9yeSBydWxlIEhYUikuXG5jb25zdCB7IGNvbnRhaW5lckxpbWl0QXJndW1lbnRzIH0gPSBhd2FpdCBpbXBvcnQocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnVybCcpLnBhdGhUb0ZpbGVVUkwocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlL2NvbnRhaW5lci1saW1pdC9jb3JlL3NyYy9pbmRleC50cycpKS5ocmVmKVxuLy8gVGhlIHNoYXJlZCBwbnBtIHN0b3JlLCBtb3VudGVkIHJlYWQtb25seSBhdCB0aGUgcGF0aCB0aGlzIGNoZWNrb3V0J3Mgbm9kZV9tb2R1bGVzIGxpbmtzIG5hbWUsIHNvIGBucHggcGxheXdyaWdodGBcbi8vIHJlc29sdmVzIHRoZSB3b3Jrc3BhY2UncyBvd24gUGxheXdyaWdodCBpbnN0ZWFkIG9mIG5vdGhpbmcgKHBhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzKS5cbmNvbnN0IHsgcG5wbVN0b3JlTW91bnRBcmd1bWVudHMgfSA9IGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6cGF0aCcpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJ3BhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzJykpLmhyZWYpXG4vLyBPbmUgcnVsZSB0aWVzIHRoZSB3b3JrZXIgY291bnQgdG8gdGhlIGJvdW5kOiBhIHdvcmtlciBvZiB0aGUgYnJvd3NlciBzdWl0ZXMgbmVlZHMgYXQgbW9zdCBvbmUgQ1BVIGFuZCBhYm91dCBoYWxmIGFcbi8vIEdpQiwgc28gdGhlIGJvdW5kIGlzIG9uZSBDUFUgcGVyIHdvcmtlciBhbmQgb25lIEdpQiBwZXIgd29ya2VyIHBsdXMgb25lIEdpQiBmb3IgdGhlIGJyb3dzZXJzJyBvd24gZml4ZWQgY29zdC5cbi8vIFRoZSB3b3JrZXItY291bnQgc3R1ZHkgYmVsb3cgcmFuIG9uIHRoZSBoZWF2aWVzdCBzaGFwZSB0aGlzIHN1aXRlIGhhcyBoYWQsIGV2ZXJ5IE9QRlMgdGVzdCBmaWxlIG9uIGEgcGVyc2lzdGVudFxuLy8gY29udGV4dCwgd2hvbGUgc3VpdGUsIHRocmVlIHByb2plY3RzLCBwZWFrIG9mIGEgb25lLXNlY29uZCBzYW1wbGUgb2YgYHBvZG1hbiBzdGF0c2AsIGhvc3QgbG9hZCBhdmVyYWdlIDU1IHRvIDY4IG9uXG4vLyA4IENQVXM6XG4vL1xuLy8gICB3b3JrZXJzICBib3VuZCAgICAgcGVhayBtZW1vcnkgIHBlYWsgQ1BVICBwZWFrIHByb2Nlc3NlcyAgd2FsbCB0aW1lICAyMDI2LTExLTA4XG4vLyAgIDIgICAgICAgIDRnLzRjcHUgICAxLDkzNiBNaUIgICAgMjUwJSAgICAgIDY4MCAgICAgICAgICAgICAzMS42IHMgICAgIDIzOjIyOjIwLTA1OjAwXG4vLyAgIDQgICAgICAgIDRnLzRjcHUgICAyLDgwNyBNaUIgICAgMjg2JSAgICAgIDEsMTI5ICAgICAgICAgICAzMy40IHMgICAgIDIzOjIyOjUyLTA1OjAwXG4vLyAgIDggICAgICAgIDhnLzhjcHUgICA0LDE3NCBNaUIgICAgNTQ2JSAgICAgIDEsODYzICAgICAgICAgICAyMS44IHMgICAgIDIzOjIzOjIyLTA1OjAwLCAzIGZpcmVmb3ggdGVzdHMgbG9zdCB0aGVpciBicm93c2VyXG4vL1xuLy8gVGhlIG1lcmdlZCB0cmVlIGF0IHRoaXMgYm91bmQsIG9uZSBPUEZTIHRlc3QgZmlsZSBvbiBhIHBlcnNpc3RlbnQgY29udGV4dCwgMjAyNi0xMS0wOFQyMzo0MjoxMS0wNTowMCBhdCBsb2FkXG4vLyBhdmVyYWdlIDQyOiAzLDA1MiBNaUIsIDMyOCUgQ1BVLCAxLDI0OCBwcm9jZXNzZXMsIDE5LjUgcywgZXhpdCAwLCB3aGljaCBpcyA2MCUgb2YgdGhlIG1lbW9yeSBjYXAgYW5kIDgyJSBvZiB0aGUgQ1BVXG4vLyBxdW90YS4gOCB3b3JrZXJzIGJvdWdodCAxMiBzIG9mIHdhbGwgdGltZSwgYW5vdGhlciAxLjQgR2lCIGFuZCB0aHJlZSBmaXJlZm94IGNyYXNoZXMsIHNvIHRoZSBib3VuZCBhbmQgdGhlIHdvcmtlclxuLy8gY291bnQgYm90aCBzdG9wIGF0IGZvdXIuIFBsYXl3cmlnaHQncyBvd24gZGVmYXVsdCBpcyBoYWxmIHRoZSBob3N0J3MgMzIgbG9naWNhbCBDUFVzLCBiZWNhdXNlIGEgQ0ZTIHF1b3RhIGRvZXMgbm90XG4vLyBjaGFuZ2Ugd2hhdCBgb3MuY3B1cygpLmxlbmd0aGAgcmVwb3J0cywgc28gd2l0aG91dCB0aGlzIGFyZ3VtZW50IHRoZSBydW4gdXNlZCAxNiB3b3JrZXJzOiBhdCB0aGUgZWFybGllciAyZy8yY3B1XG4vLyBib3VuZCB0aGF0IHdhcyBraWxsZWQgYXQgaXRzIG1lbW9yeSBjYXAgYWZ0ZXIgMTYgbWludXRlcyBvbmNlLCBhbmQgZmFpbGVkIDUzIG9mIDg0IHRlc3RzIGluIGZpcmVmb3ggYW5kIHdlYmtpdCBvblxuLy8gMzAgcyB0aW1lb3V0cyBhbmQgcGFnZSBjcmFzaGVzIGFub3RoZXIgdGltZSAoYm90aCBydW5zIGluIGRvYy9oYW5kb3Zlci9jb250YWluZXItbGltaXRzLWV2ZXJ5d2hlcmUubWQsIHNlY3Rpb24gVGhlXG4vLyBzaGFyZWQgcG5wbSBzdG9yZSBpbnNpZGUgYSBjb250YWluZXIpLiAyMDQ4IHByb2Nlc3NlcyBpcyB3aGF0IGBwb2RtYW4gcnVuIC0taGVscGAgcHJpbnRzIGFzIHRoZSBkZWZhdWx0LCBtYWRlXG4vLyBleHBsaWNpdCAoYnJvd3NlcnMgc3RhcnQgbWFueSB0aHJlYWRzLCBhbmQgdGhyZWFkcyBjb3VudCkuXG5jb25zdCBicm93c2VyU3VpdGVXb3JrZXJDb3VudCA9IDRcbmNvbnN0IHBsYXl3cmlnaHRCb3VuZCA9IHsgbWVtb3J5OiBgJHticm93c2VyU3VpdGVXb3JrZXJDb3VudCArIDF9Z2AsIGNwdXM6IGJyb3dzZXJTdWl0ZVdvcmtlckNvdW50LCBwaWRzTGltaXQ6IDIwNDggfVxuY29uc3QgcnVuUGxheXdyaWdodCA9IChjb25maWcsIGV4dHJhRmxhZ3MgPSBbXSkgPT4ge1xuICBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwbGF5d3JpZ2h0LWltYWdlLnRzJyldLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuICAvLyBBIGNhbGxlciB0aGF0IG5hbWVzIGl0cyBvd24gd29ya2VyIGNvdW50IGtlZXBzIGl0OyB0aGUgYm91bmQgc3RheXMgdGhlIG9uZSBhYm92ZSwgc28gaXQgdGFrZXMgZmV3ZXIgd29ya2VycywgbmV2ZXIgbW9yZS5cbiAgY29uc3Qgd29ya2VyQXJndW1lbnRzID0gYXJncy5zb21lKChhcmd1bWVudCkgPT4gYXJndW1lbnQgPT09ICctLXdvcmtlcnMnIHx8IGFyZ3VtZW50LnN0YXJ0c1dpdGgoJy0td29ya2Vycz0nKSB8fCBhcmd1bWVudCA9PT0gJy1qJyB8fCBhcmd1bWVudC5zdGFydHNXaXRoKCctaicpKSA/IFtdIDogW2AtLXdvcmtlcnM9JHticm93c2VyU3VpdGVXb3JrZXJDb3VudH1gXVxuICBleGVjRmlsZVN5bmMoJ3BvZG1hbicsIFsncnVuJywgJy0tcm0nLCAuLi5jb250YWluZXJMaW1pdEFyZ3VtZW50cyhwbGF5d3JpZ2h0Qm91bmQpLCAnLS1zZWN1cml0eS1vcHQnLCAnbGFiZWw9ZGlzYWJsZScsICctdicsIGAke3Byb2Nlc3MuY3dkKCl9Oi93b3JrYCwgLi4ucG5wbVN0b3JlTW91bnRBcmd1bWVudHMoKSwgJy13JywgJy93b3JrJywgJ21vbm9jaHJvbWF0aWMtcGxheXdyaWdodCcsICducHgnLCAncGxheXdyaWdodCcsICd0ZXN0JywgJy0tY29uZmlnJywgY29uZmlnLCAuLi5leHRyYUZsYWdzLCAuLi53b3JrZXJBcmd1bWVudHMsIC4uLmFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cblxucnVuUGxheXdyaWdodCgncGxheXdyaWdodC5icm93c2VyLmNvbmZpZy50cycsIFsnLS1wcm9qZWN0PWNocm9taXVtJ10pIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:test:browser:firefox
# Workspace: root task runs in the checkout
run_shell_command(
    name="test.browser.firefox",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBleGVjRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbi8vIFRoZSBsb3dlc3QgZGlzayB3ZWlnaHQgYW5kIHRoZSBwb2RtYW4gYm91bmQgb3B0aW9ucyBjb21lIGZyb20gcGFja2FnZS9jb250YWluZXItbGltaXQvY29yZSAocmVwb3NpdG9yeSBydWxlIEhYUikuXG5jb25zdCB7IGNvbnRhaW5lckxpbWl0QXJndW1lbnRzIH0gPSBhd2FpdCBpbXBvcnQocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnVybCcpLnBhdGhUb0ZpbGVVUkwocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlL2NvbnRhaW5lci1saW1pdC9jb3JlL3NyYy9pbmRleC50cycpKS5ocmVmKVxuLy8gVGhlIHNoYXJlZCBwbnBtIHN0b3JlLCBtb3VudGVkIHJlYWQtb25seSBhdCB0aGUgcGF0aCB0aGlzIGNoZWNrb3V0J3Mgbm9kZV9tb2R1bGVzIGxpbmtzIG5hbWUsIHNvIGBucHggcGxheXdyaWdodGBcbi8vIHJlc29sdmVzIHRoZSB3b3Jrc3BhY2UncyBvd24gUGxheXdyaWdodCBpbnN0ZWFkIG9mIG5vdGhpbmcgKHBhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzKS5cbmNvbnN0IHsgcG5wbVN0b3JlTW91bnRBcmd1bWVudHMgfSA9IGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6cGF0aCcpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJ3BhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzJykpLmhyZWYpXG4vLyBPbmUgcnVsZSB0aWVzIHRoZSB3b3JrZXIgY291bnQgdG8gdGhlIGJvdW5kOiBhIHdvcmtlciBvZiB0aGUgYnJvd3NlciBzdWl0ZXMgbmVlZHMgYXQgbW9zdCBvbmUgQ1BVIGFuZCBhYm91dCBoYWxmIGFcbi8vIEdpQiwgc28gdGhlIGJvdW5kIGlzIG9uZSBDUFUgcGVyIHdvcmtlciBhbmQgb25lIEdpQiBwZXIgd29ya2VyIHBsdXMgb25lIEdpQiBmb3IgdGhlIGJyb3dzZXJzJyBvd24gZml4ZWQgY29zdC5cbi8vIFRoZSB3b3JrZXItY291bnQgc3R1ZHkgYmVsb3cgcmFuIG9uIHRoZSBoZWF2aWVzdCBzaGFwZSB0aGlzIHN1aXRlIGhhcyBoYWQsIGV2ZXJ5IE9QRlMgdGVzdCBmaWxlIG9uIGEgcGVyc2lzdGVudFxuLy8gY29udGV4dCwgd2hvbGUgc3VpdGUsIHRocmVlIHByb2plY3RzLCBwZWFrIG9mIGEgb25lLXNlY29uZCBzYW1wbGUgb2YgYHBvZG1hbiBzdGF0c2AsIGhvc3QgbG9hZCBhdmVyYWdlIDU1IHRvIDY4IG9uXG4vLyA4IENQVXM6XG4vL1xuLy8gICB3b3JrZXJzICBib3VuZCAgICAgcGVhayBtZW1vcnkgIHBlYWsgQ1BVICBwZWFrIHByb2Nlc3NlcyAgd2FsbCB0aW1lICAyMDI2LTExLTA4XG4vLyAgIDIgICAgICAgIDRnLzRjcHUgICAxLDkzNiBNaUIgICAgMjUwJSAgICAgIDY4MCAgICAgICAgICAgICAzMS42IHMgICAgIDIzOjIyOjIwLTA1OjAwXG4vLyAgIDQgICAgICAgIDRnLzRjcHUgICAyLDgwNyBNaUIgICAgMjg2JSAgICAgIDEsMTI5ICAgICAgICAgICAzMy40IHMgICAgIDIzOjIyOjUyLTA1OjAwXG4vLyAgIDggICAgICAgIDhnLzhjcHUgICA0LDE3NCBNaUIgICAgNTQ2JSAgICAgIDEsODYzICAgICAgICAgICAyMS44IHMgICAgIDIzOjIzOjIyLTA1OjAwLCAzIGZpcmVmb3ggdGVzdHMgbG9zdCB0aGVpciBicm93c2VyXG4vL1xuLy8gVGhlIG1lcmdlZCB0cmVlIGF0IHRoaXMgYm91bmQsIG9uZSBPUEZTIHRlc3QgZmlsZSBvbiBhIHBlcnNpc3RlbnQgY29udGV4dCwgMjAyNi0xMS0wOFQyMzo0MjoxMS0wNTowMCBhdCBsb2FkXG4vLyBhdmVyYWdlIDQyOiAzLDA1MiBNaUIsIDMyOCUgQ1BVLCAxLDI0OCBwcm9jZXNzZXMsIDE5LjUgcywgZXhpdCAwLCB3aGljaCBpcyA2MCUgb2YgdGhlIG1lbW9yeSBjYXAgYW5kIDgyJSBvZiB0aGUgQ1BVXG4vLyBxdW90YS4gOCB3b3JrZXJzIGJvdWdodCAxMiBzIG9mIHdhbGwgdGltZSwgYW5vdGhlciAxLjQgR2lCIGFuZCB0aHJlZSBmaXJlZm94IGNyYXNoZXMsIHNvIHRoZSBib3VuZCBhbmQgdGhlIHdvcmtlclxuLy8gY291bnQgYm90aCBzdG9wIGF0IGZvdXIuIFBsYXl3cmlnaHQncyBvd24gZGVmYXVsdCBpcyBoYWxmIHRoZSBob3N0J3MgMzIgbG9naWNhbCBDUFVzLCBiZWNhdXNlIGEgQ0ZTIHF1b3RhIGRvZXMgbm90XG4vLyBjaGFuZ2Ugd2hhdCBgb3MuY3B1cygpLmxlbmd0aGAgcmVwb3J0cywgc28gd2l0aG91dCB0aGlzIGFyZ3VtZW50IHRoZSBydW4gdXNlZCAxNiB3b3JrZXJzOiBhdCB0aGUgZWFybGllciAyZy8yY3B1XG4vLyBib3VuZCB0aGF0IHdhcyBraWxsZWQgYXQgaXRzIG1lbW9yeSBjYXAgYWZ0ZXIgMTYgbWludXRlcyBvbmNlLCBhbmQgZmFpbGVkIDUzIG9mIDg0IHRlc3RzIGluIGZpcmVmb3ggYW5kIHdlYmtpdCBvblxuLy8gMzAgcyB0aW1lb3V0cyBhbmQgcGFnZSBjcmFzaGVzIGFub3RoZXIgdGltZSAoYm90aCBydW5zIGluIGRvYy9oYW5kb3Zlci9jb250YWluZXItbGltaXRzLWV2ZXJ5d2hlcmUubWQsIHNlY3Rpb24gVGhlXG4vLyBzaGFyZWQgcG5wbSBzdG9yZSBpbnNpZGUgYSBjb250YWluZXIpLiAyMDQ4IHByb2Nlc3NlcyBpcyB3aGF0IGBwb2RtYW4gcnVuIC0taGVscGAgcHJpbnRzIGFzIHRoZSBkZWZhdWx0LCBtYWRlXG4vLyBleHBsaWNpdCAoYnJvd3NlcnMgc3RhcnQgbWFueSB0aHJlYWRzLCBhbmQgdGhyZWFkcyBjb3VudCkuXG5jb25zdCBicm93c2VyU3VpdGVXb3JrZXJDb3VudCA9IDRcbmNvbnN0IHBsYXl3cmlnaHRCb3VuZCA9IHsgbWVtb3J5OiBgJHticm93c2VyU3VpdGVXb3JrZXJDb3VudCArIDF9Z2AsIGNwdXM6IGJyb3dzZXJTdWl0ZVdvcmtlckNvdW50LCBwaWRzTGltaXQ6IDIwNDggfVxuY29uc3QgcnVuUGxheXdyaWdodCA9IChjb25maWcsIGV4dHJhRmxhZ3MgPSBbXSkgPT4ge1xuICBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwbGF5d3JpZ2h0LWltYWdlLnRzJyldLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuICAvLyBBIGNhbGxlciB0aGF0IG5hbWVzIGl0cyBvd24gd29ya2VyIGNvdW50IGtlZXBzIGl0OyB0aGUgYm91bmQgc3RheXMgdGhlIG9uZSBhYm92ZSwgc28gaXQgdGFrZXMgZmV3ZXIgd29ya2VycywgbmV2ZXIgbW9yZS5cbiAgY29uc3Qgd29ya2VyQXJndW1lbnRzID0gYXJncy5zb21lKChhcmd1bWVudCkgPT4gYXJndW1lbnQgPT09ICctLXdvcmtlcnMnIHx8IGFyZ3VtZW50LnN0YXJ0c1dpdGgoJy0td29ya2Vycz0nKSB8fCBhcmd1bWVudCA9PT0gJy1qJyB8fCBhcmd1bWVudC5zdGFydHNXaXRoKCctaicpKSA/IFtdIDogW2AtLXdvcmtlcnM9JHticm93c2VyU3VpdGVXb3JrZXJDb3VudH1gXVxuICBleGVjRmlsZVN5bmMoJ3BvZG1hbicsIFsncnVuJywgJy0tcm0nLCAuLi5jb250YWluZXJMaW1pdEFyZ3VtZW50cyhwbGF5d3JpZ2h0Qm91bmQpLCAnLS1zZWN1cml0eS1vcHQnLCAnbGFiZWw9ZGlzYWJsZScsICctdicsIGAke3Byb2Nlc3MuY3dkKCl9Oi93b3JrYCwgLi4ucG5wbVN0b3JlTW91bnRBcmd1bWVudHMoKSwgJy13JywgJy93b3JrJywgJ21vbm9jaHJvbWF0aWMtcGxheXdyaWdodCcsICducHgnLCAncGxheXdyaWdodCcsICd0ZXN0JywgJy0tY29uZmlnJywgY29uZmlnLCAuLi5leHRyYUZsYWdzLCAuLi53b3JrZXJBcmd1bWVudHMsIC4uLmFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cblxucnVuUGxheXdyaWdodCgncGxheXdyaWdodC5icm93c2VyLmNvbmZpZy50cycsIFsnLS1wcm9qZWN0PWZpcmVmb3gnXSkiXQ== \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:test:browser:webkit
# Workspace: root task runs in the checkout
run_shell_command(
    name="test.browser.webkit",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBleGVjRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbi8vIFRoZSBsb3dlc3QgZGlzayB3ZWlnaHQgYW5kIHRoZSBwb2RtYW4gYm91bmQgb3B0aW9ucyBjb21lIGZyb20gcGFja2FnZS9jb250YWluZXItbGltaXQvY29yZSAocmVwb3NpdG9yeSBydWxlIEhYUikuXG5jb25zdCB7IGNvbnRhaW5lckxpbWl0QXJndW1lbnRzIH0gPSBhd2FpdCBpbXBvcnQocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnVybCcpLnBhdGhUb0ZpbGVVUkwocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlL2NvbnRhaW5lci1saW1pdC9jb3JlL3NyYy9pbmRleC50cycpKS5ocmVmKVxuLy8gVGhlIHNoYXJlZCBwbnBtIHN0b3JlLCBtb3VudGVkIHJlYWQtb25seSBhdCB0aGUgcGF0aCB0aGlzIGNoZWNrb3V0J3Mgbm9kZV9tb2R1bGVzIGxpbmtzIG5hbWUsIHNvIGBucHggcGxheXdyaWdodGBcbi8vIHJlc29sdmVzIHRoZSB3b3Jrc3BhY2UncyBvd24gUGxheXdyaWdodCBpbnN0ZWFkIG9mIG5vdGhpbmcgKHBhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzKS5cbmNvbnN0IHsgcG5wbVN0b3JlTW91bnRBcmd1bWVudHMgfSA9IGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6cGF0aCcpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJ3BhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzJykpLmhyZWYpXG4vLyBPbmUgcnVsZSB0aWVzIHRoZSB3b3JrZXIgY291bnQgdG8gdGhlIGJvdW5kOiBhIHdvcmtlciBvZiB0aGUgYnJvd3NlciBzdWl0ZXMgbmVlZHMgYXQgbW9zdCBvbmUgQ1BVIGFuZCBhYm91dCBoYWxmIGFcbi8vIEdpQiwgc28gdGhlIGJvdW5kIGlzIG9uZSBDUFUgcGVyIHdvcmtlciBhbmQgb25lIEdpQiBwZXIgd29ya2VyIHBsdXMgb25lIEdpQiBmb3IgdGhlIGJyb3dzZXJzJyBvd24gZml4ZWQgY29zdC5cbi8vIFRoZSB3b3JrZXItY291bnQgc3R1ZHkgYmVsb3cgcmFuIG9uIHRoZSBoZWF2aWVzdCBzaGFwZSB0aGlzIHN1aXRlIGhhcyBoYWQsIGV2ZXJ5IE9QRlMgdGVzdCBmaWxlIG9uIGEgcGVyc2lzdGVudFxuLy8gY29udGV4dCwgd2hvbGUgc3VpdGUsIHRocmVlIHByb2plY3RzLCBwZWFrIG9mIGEgb25lLXNlY29uZCBzYW1wbGUgb2YgYHBvZG1hbiBzdGF0c2AsIGhvc3QgbG9hZCBhdmVyYWdlIDU1IHRvIDY4IG9uXG4vLyA4IENQVXM6XG4vL1xuLy8gICB3b3JrZXJzICBib3VuZCAgICAgcGVhayBtZW1vcnkgIHBlYWsgQ1BVICBwZWFrIHByb2Nlc3NlcyAgd2FsbCB0aW1lICAyMDI2LTExLTA4XG4vLyAgIDIgICAgICAgIDRnLzRjcHUgICAxLDkzNiBNaUIgICAgMjUwJSAgICAgIDY4MCAgICAgICAgICAgICAzMS42IHMgICAgIDIzOjIyOjIwLTA1OjAwXG4vLyAgIDQgICAgICAgIDRnLzRjcHUgICAyLDgwNyBNaUIgICAgMjg2JSAgICAgIDEsMTI5ICAgICAgICAgICAzMy40IHMgICAgIDIzOjIyOjUyLTA1OjAwXG4vLyAgIDggICAgICAgIDhnLzhjcHUgICA0LDE3NCBNaUIgICAgNTQ2JSAgICAgIDEsODYzICAgICAgICAgICAyMS44IHMgICAgIDIzOjIzOjIyLTA1OjAwLCAzIGZpcmVmb3ggdGVzdHMgbG9zdCB0aGVpciBicm93c2VyXG4vL1xuLy8gVGhlIG1lcmdlZCB0cmVlIGF0IHRoaXMgYm91bmQsIG9uZSBPUEZTIHRlc3QgZmlsZSBvbiBhIHBlcnNpc3RlbnQgY29udGV4dCwgMjAyNi0xMS0wOFQyMzo0MjoxMS0wNTowMCBhdCBsb2FkXG4vLyBhdmVyYWdlIDQyOiAzLDA1MiBNaUIsIDMyOCUgQ1BVLCAxLDI0OCBwcm9jZXNzZXMsIDE5LjUgcywgZXhpdCAwLCB3aGljaCBpcyA2MCUgb2YgdGhlIG1lbW9yeSBjYXAgYW5kIDgyJSBvZiB0aGUgQ1BVXG4vLyBxdW90YS4gOCB3b3JrZXJzIGJvdWdodCAxMiBzIG9mIHdhbGwgdGltZSwgYW5vdGhlciAxLjQgR2lCIGFuZCB0aHJlZSBmaXJlZm94IGNyYXNoZXMsIHNvIHRoZSBib3VuZCBhbmQgdGhlIHdvcmtlclxuLy8gY291bnQgYm90aCBzdG9wIGF0IGZvdXIuIFBsYXl3cmlnaHQncyBvd24gZGVmYXVsdCBpcyBoYWxmIHRoZSBob3N0J3MgMzIgbG9naWNhbCBDUFVzLCBiZWNhdXNlIGEgQ0ZTIHF1b3RhIGRvZXMgbm90XG4vLyBjaGFuZ2Ugd2hhdCBgb3MuY3B1cygpLmxlbmd0aGAgcmVwb3J0cywgc28gd2l0aG91dCB0aGlzIGFyZ3VtZW50IHRoZSBydW4gdXNlZCAxNiB3b3JrZXJzOiBhdCB0aGUgZWFybGllciAyZy8yY3B1XG4vLyBib3VuZCB0aGF0IHdhcyBraWxsZWQgYXQgaXRzIG1lbW9yeSBjYXAgYWZ0ZXIgMTYgbWludXRlcyBvbmNlLCBhbmQgZmFpbGVkIDUzIG9mIDg0IHRlc3RzIGluIGZpcmVmb3ggYW5kIHdlYmtpdCBvblxuLy8gMzAgcyB0aW1lb3V0cyBhbmQgcGFnZSBjcmFzaGVzIGFub3RoZXIgdGltZSAoYm90aCBydW5zIGluIGRvYy9oYW5kb3Zlci9jb250YWluZXItbGltaXRzLWV2ZXJ5d2hlcmUubWQsIHNlY3Rpb24gVGhlXG4vLyBzaGFyZWQgcG5wbSBzdG9yZSBpbnNpZGUgYSBjb250YWluZXIpLiAyMDQ4IHByb2Nlc3NlcyBpcyB3aGF0IGBwb2RtYW4gcnVuIC0taGVscGAgcHJpbnRzIGFzIHRoZSBkZWZhdWx0LCBtYWRlXG4vLyBleHBsaWNpdCAoYnJvd3NlcnMgc3RhcnQgbWFueSB0aHJlYWRzLCBhbmQgdGhyZWFkcyBjb3VudCkuXG5jb25zdCBicm93c2VyU3VpdGVXb3JrZXJDb3VudCA9IDRcbmNvbnN0IHBsYXl3cmlnaHRCb3VuZCA9IHsgbWVtb3J5OiBgJHticm93c2VyU3VpdGVXb3JrZXJDb3VudCArIDF9Z2AsIGNwdXM6IGJyb3dzZXJTdWl0ZVdvcmtlckNvdW50LCBwaWRzTGltaXQ6IDIwNDggfVxuY29uc3QgcnVuUGxheXdyaWdodCA9IChjb25maWcsIGV4dHJhRmxhZ3MgPSBbXSkgPT4ge1xuICBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwbGF5d3JpZ2h0LWltYWdlLnRzJyldLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuICAvLyBBIGNhbGxlciB0aGF0IG5hbWVzIGl0cyBvd24gd29ya2VyIGNvdW50IGtlZXBzIGl0OyB0aGUgYm91bmQgc3RheXMgdGhlIG9uZSBhYm92ZSwgc28gaXQgdGFrZXMgZmV3ZXIgd29ya2VycywgbmV2ZXIgbW9yZS5cbiAgY29uc3Qgd29ya2VyQXJndW1lbnRzID0gYXJncy5zb21lKChhcmd1bWVudCkgPT4gYXJndW1lbnQgPT09ICctLXdvcmtlcnMnIHx8IGFyZ3VtZW50LnN0YXJ0c1dpdGgoJy0td29ya2Vycz0nKSB8fCBhcmd1bWVudCA9PT0gJy1qJyB8fCBhcmd1bWVudC5zdGFydHNXaXRoKCctaicpKSA/IFtdIDogW2AtLXdvcmtlcnM9JHticm93c2VyU3VpdGVXb3JrZXJDb3VudH1gXVxuICBleGVjRmlsZVN5bmMoJ3BvZG1hbicsIFsncnVuJywgJy0tcm0nLCAuLi5jb250YWluZXJMaW1pdEFyZ3VtZW50cyhwbGF5d3JpZ2h0Qm91bmQpLCAnLS1zZWN1cml0eS1vcHQnLCAnbGFiZWw9ZGlzYWJsZScsICctdicsIGAke3Byb2Nlc3MuY3dkKCl9Oi93b3JrYCwgLi4ucG5wbVN0b3JlTW91bnRBcmd1bWVudHMoKSwgJy13JywgJy93b3JrJywgJ21vbm9jaHJvbWF0aWMtcGxheXdyaWdodCcsICducHgnLCAncGxheXdyaWdodCcsICd0ZXN0JywgJy0tY29uZmlnJywgY29uZmlnLCAuLi5leHRyYUZsYWdzLCAuLi53b3JrZXJBcmd1bWVudHMsIC4uLmFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cblxucnVuUGxheXdyaWdodCgncGxheXdyaWdodC5icm93c2VyLmNvbmZpZy50cycsIFsnLS1wcm9qZWN0PXdlYmtpdCddKSJd \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:watch:test:unit
# Workspace: root task runs in the checkout
run_shell_command(
    name="watch.test.unit",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W3sibmFtZSI6ImFsbCIsImtpbmQiOiJib29sZWFuIn0seyJuYW1lIjoiYXJjaGl2ZWQiLCJraW5kIjoiYm9vbGVhbiJ9XSwicG9zaXRpb25hbHMiOlt7Im5hbWUiOiJhcmdzIiwidmFyaWFkaWMiOnRydWUsInJlcXVpcmVkIjpmYWxzZX1dfQ== WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBzcGF3biB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuY29uc3QgeyBvbmNlIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6ZXZlbnRzJylcbmNvbnN0IHsgaG9tZWRpciB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOm9zJylcbmNvbnN0IHsgZGlybmFtZSwgam9pbjogam9pblRlc3RQYXRoLCByZXNvbHZlOiByZXNvbHZlVGVzdFBhdGggfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgY2htb2RTeW5jLCBleGlzdHNTeW5jOiB0ZXN0UGF0aEV4aXN0cywgbWtkaXJTeW5jLCByZWFkRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGV4aXN0c1N5bmM6IGFsbG93YW5jZVBhdGhFeGlzdHMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW46IGpvaW5BbGxvd2FuY2VQYXRoLCByZXNvbHZlOiByZXNvbHZlQWxsb3dhbmNlUGF0aCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKVxuY29uc3QgZmluZEFsbG93YW5jZVJvb3QgPSAoc3RhcnQpID0+IHtcbiAgbGV0IGN1cnJlbnQgPSByZXNvbHZlQWxsb3dhbmNlUGF0aChzdGFydClcbiAgd2hpbGUgKCFhbGxvd2FuY2VQYXRoRXhpc3RzKGpvaW5BbGxvd2FuY2VQYXRoKGN1cnJlbnQsICdwYW50cy50b21sJykpKSB7XG4gICAgY29uc3QgcGFyZW50ID0gcmVzb2x2ZUFsbG93YW5jZVBhdGgoY3VycmVudCwgJy4uJylcbiAgICBpZiAocGFyZW50ID09PSBjdXJyZW50KSB7IHJldHVybiByZXNvbHZlQWxsb3dhbmNlUGF0aChzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgYWxsb3dhbmNlTW9ub3JlcG9Sb290ID0gZmluZEFsbG93YW5jZVJvb3QocHJvY2Vzcy5jd2QoKSlcbmNvbnN0IGFsbG93YW5jZU1vZHVsZVBhdGggPSBqb2luQWxsb3dhbmNlUGF0aChhbGxvd2FuY2VNb25vcmVwb1Jvb3QsICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwcm9jZXNzb3ItYWxsb3dhbmNlLnRzJylcbmNvbnN0IGF2YWlsYWJsZVByb2Nlc3NvcnMgPSBhbGxvd2FuY2VQYXRoRXhpc3RzKGFsbG93YW5jZU1vZHVsZVBhdGgpID8gKGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChhbGxvd2FuY2VNb2R1bGVQYXRoKS5ocmVmKSkuYXZhaWxhYmxlUHJvY2Vzc29ycyA6IGFzeW5jICgpID0+IChhd2FpdCBpbXBvcnQoJ25vZGU6b3MnKSkuYXZhaWxhYmxlUGFyYWxsZWxpc20oKVxuXG4vLyBFdmVyeSB0ZXN0IGZpbGUgaXMgc3RhcnRlZCB3aXRoIHRoZSBwcmVsb2FkIHRoYXQgZmFpbHMgb25lIGVuZGluZyB3aXRoIHN0YXR1cyAwIHdpdGhvdXQgaGF2aW5nIHJ1biBhIHRlc3QuXG5jb25zdCByZWZ1c2VBRmlsZVRoYXRSYW5Ob1Rlc3QgPSAnLS1pbXBvcnQ9JyArIHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTp1cmwnKS5wYXRoVG9GaWxlVVJMKGpvaW5BbGxvd2FuY2VQYXRoKGFsbG93YW5jZU1vbm9yZXBvUm9vdCwgJ3BhY2thZ2UnLCAndGVzdC1oYXJuZXNzJywgJ2NvcmUnLCAnc3JjJywgJ3JlZnVzZS1hLXRlc3QtZmlsZS10aGF0LXJhbi1uby10ZXN0LnRzJykpLmhyZWZcbmNvbnN0IHRlc3RGaWxlQ3dkID0gKGZpbGUpID0+IHtcbiAgbGV0IGN1cnJlbnQgPSBkaXJuYW1lKHJlc29sdmVUZXN0UGF0aChmaWxlKSlcbiAgd2hpbGUgKHRydWUpIHtcbiAgICBpZiAodGVzdFBhdGhFeGlzdHMoam9pblRlc3RQYXRoKGN1cnJlbnQsICdCVUlMRCcpKSkgeyByZXR1cm4gY3VycmVudCB9XG4gICAgY29uc3QgcGFyZW50ID0gZGlybmFtZShjdXJyZW50KVxuICAgIGlmIChwYXJlbnQgPT09IGN1cnJlbnQpIHsgcmV0dXJuIHByb2Nlc3MuY3dkKCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxufVxuY29uc3QgdGVzdFJ1bkVudiA9ICgpID0+IHtcbiAgY29uc3QgZW52ID0geyAuLi5wcm9jZXNzLmVudiB9XG4gIGlmIChlbnYuTU9OT0NIUk9NQVRJQ19MT0dfRElSRUNUT1JZICE9PSB1bmRlZmluZWQpIHsgcmV0dXJuIGVudiB9XG4gIGNvbnN0IGFnZW50U2NyYXRjaCA9IGpvaW5UZXN0UGF0aChob21lZGlyKCksICd0ZW1wJywgJ2FnZW50JylcbiAgbWtkaXJTeW5jKGFnZW50U2NyYXRjaCwgeyByZWN1cnNpdmU6IHRydWUsIG1vZGU6IDBvNzAwIH0pXG4gIGNobW9kU3luYyhhZ2VudFNjcmF0Y2gsIDBvNzAwKVxuICBjb25zdCBzdGFtcCA9IG5ldyBEYXRlKCkudG9JU09TdHJpbmcoKS5yZXBsYWNlQWxsKCc6JywgJy0nKVxuICBjb25zdCBydW5Mb2dEaXJlY3RvcnkgPSBqb2luVGVzdFBhdGgoYWdlbnRTY3JhdGNoLCAnbW9kdWxlLXRlc3QtbG9ncycsIGAke3N0YW1wfS0ke3Byb2Nlc3MucGlkfWApXG4gIG1rZGlyU3luYyhydW5Mb2dEaXJlY3RvcnksIHsgcmVjdXJzaXZlOiB0cnVlLCBtb2RlOiAwbzcwMCB9KVxuICBlbnYuTU9OT0NIUk9NQVRJQ19MT0dfRElSRUNUT1JZID0gcnVuTG9nRGlyZWN0b3J5XG4gIHJldHVybiBlbnZcbn1cbi8vIE9wdGlvbmFsIGNhcCBvbiBjb25jdXJyZW50IHRlc3QgZmlsZXMsIGZvciBhIHBhY2thZ2Ugd2hvc2UgdGVzdCBmaWxlcyBzdGFydCBtYW55IHByb2Nlc3Nlcy4gQSBjb250cm9sIGdyb3VwIGNvdW50cyB0aHJlYWRzXG4vLyBhcyB3ZWxsIGFzIHByb2Nlc3NlcyBpbiBgcGlkcy5tYXhgIChzeXN0ZW1kIGBUYXNrc01heD1gKSwgYW5kIGEgTm9kZSBwcm9jZXNzIGhvbGRzIGEgZG96ZW4sIHNvIHRoZSBwcm9jZXNzb3IgY291bnQgYWxvbmUgY2FuXG4vLyBzdGFydCBtb3JlIGZpbGVzIHRoYW4gYSBsaW1pdCBhbGxvd3MuIFRoZSBwYWNrYWdlJ3Mgb3duIHRhc2sgc2V0cyBNT05PQ0hST01BVElDX1RFU1RfRklMRV9UQVNLUywgdGhlIHRhc2tzIG9uZSB0ZXN0IGZpbGVcbi8vIG5lZWRzIGF0IHRoZSBsZWFzdDsgd2l0aCBpdCBhbmQgYSBmaW5pdGUgbGltaXQsIGF0IG1vc3QgODAgcGVyY2VudCBvZiB0aGUgbmVhcmVzdCBsaW1pdCBpcyBwbGFubmVkLCBkaXZpZGVkIGJ5IHRoYXQgbnVtYmVyLlxuLy8gV2l0aG91dCBpdCB0aGUgcnVubmVyIGlzIGJvdW5kZWQgYnkgdGhlIHByb2Nlc3NvcnMgdGhlIGNncm91cCBhbGxvd3MgYWxvbmUuIGBTdHJpbmcuZnJvbUNoYXJDb2RlKDEwKWAgYmVsb3c6IGEgbmV3bGluZSBlc2NhcGVcbi8vIHdvdWxkIGJlIGNvbnN1bWVkIGJ5IFRPTUwgYmVmb3JlIEphdmFTY3JpcHQgc2VlcyBpdC5cbmNvbnN0IHBsYW5uZWRTaGFyZSA9IDAuOFxuLy8gVGhlIGNncm91cCB0aGlzIHByb2Nlc3MgcnVucyBpbiwgdGhlIG9uZSBhIHNjb3BlIG9yIGEgY29udGFpbmVyIHNldHMgYSBydW4ncyBsaW1pdHMgb24uIGAwOjpgIGlzIHRoZSBjZ3JvdXAgdjIgbGluZTogYSBob3N0XG4vLyB3aG9zZSBjZ3JvdXBzIGFyZSBzdGlsbCB2MSBoYXMgbm8gc3VjaCBsaW5lLCBhbmQgZXZlcnkgbGltaXQgYmVsb3cgdGhlbiBhbnN3ZXJzIG5vdGhpbmcgYW5kIHRoZSBydW5uZXIgcGxhbnMgYXMgaXQgZGlkIGJlZm9yZS5cbmNvbnN0IG93bkNncm91cERpcmVjdG9yeSA9ICgpID0+IHtcbiAgdHJ5IHtcbiAgICBjb25zdCBsaW5lID0gcmVhZEZpbGVTeW5jKCcvcHJvYy9zZWxmL2Nncm91cCcsICd1dGY4Jykuc3BsaXQoU3RyaW5nLmZyb21DaGFyQ29kZSgxMCkpLmZpbmQoKGVudHJ5KSA9PiBlbnRyeS5zdGFydHNXaXRoKCcwOjonKSlcbiAgICByZXR1cm4gbGluZSA9PT0gdW5kZWZpbmVkID8gdW5kZWZpbmVkIDogYC9zeXMvZnMvY2dyb3VwJHtsaW5lLnNsaWNlKDMpfWBcbiAgfSBjYXRjaCAoZXJyb3IpIHsgaWYgKGVycm9yLmNvZGUgIT09ICdFTk9FTlQnKSB7IGNvbnNvbGUuZXJyb3IoYENhbm5vdCByZWFkIC9wcm9jL3NlbGYvY2dyb3VwOiAke1N0cmluZyhlcnJvcil9YCkgfSByZXR1cm4gdW5kZWZpbmVkIH1cbn1cbmNvbnN0IG5lYXJlc3RQaWRzTGltaXQgPSAoZGlyZWN0b3J5KSA9PiB7XG4gIGlmICghZGlyZWN0b3J5LnN0YXJ0c1dpdGgoJy9zeXMvZnMvY2dyb3VwJykpIHsgcmV0dXJuIHVuZGVmaW5lZCB9XG4gIGxldCBsaW1pdCA9IE51bWJlci5OYU5cbiAgdHJ5IHsgbGltaXQgPSBOdW1iZXIocmVhZEZpbGVTeW5jKGAke2RpcmVjdG9yeX0vcGlkcy5tYXhgLCAndXRmOCcpLnRyaW0oKSkgfSBjYXRjaCAoZXJyb3IpIHsgaWYgKGVycm9yLmNvZGUgIT09ICdFTk9FTlQnKSB7IGNvbnNvbGUuZXJyb3IoYENhbm5vdCByZWFkICR7ZGlyZWN0b3J5fS9waWRzLm1heDogJHtTdHJpbmcoZXJyb3IpfWApIH0gfVxuICBpZiAoTnVtYmVyLmlzSW50ZWdlcihsaW1pdCkgJiYgbGltaXQgPiAwKSB7IHJldHVybiBsaW1pdCB9XG4gIHJldHVybiBkaXJlY3RvcnkgPT09ICcvc3lzL2ZzL2Nncm91cCcgPyB1bmRlZmluZWQgOiBuZWFyZXN0UGlkc0xpbWl0KGRpcm5hbWUoZGlyZWN0b3J5KSlcbn1cbmNvbnN0IG93blBpZHNMaW1pdCA9ICgpID0+IHtcbiAgY29uc3QgZGlyZWN0b3J5ID0gb3duQ2dyb3VwRGlyZWN0b3J5KClcbiAgcmV0dXJuIGRpcmVjdG9yeSA9PT0gdW5kZWZpbmVkID8gdW5kZWZpbmVkIDogbmVhcmVzdFBpZHNMaW1pdChkaXJlY3RvcnkpXG59XG5jb25zdCBmaWxlV29ya2VyUGxhbiA9IGFzeW5jIChmaWxlQ291bnQpID0+IHtcbiAgY29uc3QgcHJvY2Vzc29ycyA9IE1hdGgubWF4KDEsIE1hdGgubWluKGF3YWl0IGF2YWlsYWJsZVByb2Nlc3NvcnMoKSwgZmlsZUNvdW50KSlcbiAgY29uc3QgZmlsZVRhc2tzID0gTnVtYmVyKHByb2Nlc3MuZW52Lk1PTk9DSFJPTUFUSUNfVEVTVF9GSUxFX1RBU0tTKVxuICBjb25zdCBsaW1pdCA9IG93blBpZHNMaW1pdCgpXG4gIGlmICghKGZpbGVUYXNrcyA+IDApIHx8IGxpbWl0ID09PSB1bmRlZmluZWQpIHsgcmV0dXJuIHsgd29ya2VyczogcHJvY2Vzc29ycyB9IH1cbiAgY29uc3QgYnVkZ2V0ID0gTWF0aC5mbG9vcihsaW1pdCAqIHBsYW5uZWRTaGFyZSlcbiAgcmV0dXJuIHsgd29ya2VyczogTWF0aC5tYXgoMSwgTWF0aC5taW4ocHJvY2Vzc29ycywgTWF0aC5mbG9vcihidWRnZXQgLyBmaWxlVGFza3MpKSksIGJ1ZGdldCB9XG59XG5jb25zdCBydW5UZXN0RmlsZXMgPSBhc3luYyAoZmlsZXMsIG5vZGVBcmdzKSA9PiB7XG4gIGlmIChmaWxlcy5sZW5ndGggPT09IDApIHsgdGhyb3cgbmV3IEVycm9yKCd0ZXN0IGZpbGVzIGZhaWxlZDogbm8gdGVzdCBmaWxlcyB0byBydW4nKSB9XG4gIGNvbnN0IGVudiA9IHRlc3RSdW5FbnYoKVxuICBjb25zdCBwbGFuID0gYXdhaXQgZmlsZVdvcmtlclBsYW4oZmlsZXMubGVuZ3RoKVxuICBjb25zdCBsaW1pdCA9IHBsYW4ud29ya2Vyc1xuICBpZiAocGxhbi5idWRnZXQgIT09IHVuZGVmaW5lZCkge1xuICAgIC8vIFRlbGxzIHRoZSB0ZXN0IGZpbGVzIGhvdyB3aWRlIHRoZSBydW4gaXMgYW5kIGhvdyBtYW55IHRhc2tzIGl0IG1heSBob2xkLCBzbyB0aGF0IGVhY2ggY2FuIHNpemUgd2hhdCBpdCBzdGFydHMuXG4gICAgZW52Lk1PTk9DSFJPTUFUSUNfVEVTVF9GSUxFX1dPUktFUlMgPSBTdHJpbmcobGltaXQpXG4gICAgZW52Lk1PTk9DSFJPTUFUSUNfVEVTVF9UQVNLX0JVREdFVCA9IFN0cmluZyhwbGFuLmJ1ZGdldClcbiAgfVxuICBjb25zdCBmYWlsdXJlcyA9IFtdXG4gIGNvbnN0IHJ1bm5pbmcgPSBuZXcgU2V0KClcbiAgLy8gQSBraWxsZWQgcnVuIGxlYXZlcyBubyB0ZXN0IGZpbGUgYmVoaW5kOiB0aGUgcnVubmVyIHBhc3NlcyBpdHMgZW5kIG9uIHRvIGV2ZXJ5IGZpbGUgaXQgc3RhcnRlZC5cbiAgY29uc3QgZW5kQWxsID0gKCkgPT4geyBmb3IgKGNvbnN0IHByb2Mgb2YgcnVubmluZykgeyBwcm9jLmtpbGwoJ1NJR0tJTEwnKSB9IH1cbiAgcHJvY2Vzcy5vbignZXhpdCcsIGVuZEFsbClcbiAgZm9yIChjb25zdCBzaWduYWwgb2YgWydTSUdJTlQnLCAnU0lHVEVSTScsICdTSUdIVVAnXSkge1xuICAgIHByb2Nlc3Mub25jZShzaWduYWwsICgpID0+IHsgZW5kQWxsKCk7IHByb2Nlc3Mua2lsbChwcm9jZXNzLnBpZCwgc2lnbmFsKSB9KVxuICB9XG4gIGxldCBuZXh0ID0gMFxuICBjb25zdCB3b3JrZXIgPSBhc3luYyAoKSA9PiB7XG4gICAgd2hpbGUgKG5leHQgPCBmaWxlcy5sZW5ndGgpIHtcbiAgICAgIGNvbnN0IGZpbGUgPSByZXNvbHZlVGVzdFBhdGgoZmlsZXNbbmV4dF0pXG4gICAgICBuZXh0ICs9IDFcbiAgICAgIGNvbnN0IHByb2MgPSBzcGF3bignbm9kZScsIFtyZWZ1c2VBRmlsZVRoYXRSYW5Ob1Rlc3QsIC4uLm5vZGVBcmdzLCBmaWxlXSwgeyBjd2Q6IHRlc3RGaWxlQ3dkKGZpbGUpLCBzdGRpbzogJ2luaGVyaXQnLCBlbnYgfSlcbiAgICAgIHJ1bm5pbmcuYWRkKHByb2MpXG4gICAgICBjb25zdCBbY29kZV0gPSBhd2FpdCBvbmNlKHByb2MsICdleGl0JylcbiAgICAgIHJ1bm5pbmcuZGVsZXRlKHByb2MpXG4gICAgICBpZiAoY29kZSAhPT0gMCkgeyBmYWlsdXJlcy5wdXNoKGZpbGUpIH1cbiAgICB9XG4gIH1cbiAgYXdhaXQgUHJvbWlzZS5hbGwoQXJyYXkuZnJvbSh7IGxlbmd0aDogbGltaXQgfSwgd29ya2VyKSlcbiAgaWYgKGZhaWx1cmVzLmxlbmd0aCA+IDApIHsgdGhyb3cgbmV3IEVycm9yKGB0ZXN0IGZpbGVzIGZhaWxlZDogJHtmYWlsdXJlcy5qb2luKCcsICcpfWApIH1cbn1cblxuY29uc3QgeyB3YXRjaCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmZzJylcbmNvbnN0IHsgZ2xvYiwgc3RhdCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmZzL3Byb21pc2VzJylcbmNvbnN0IHsgcmVsYXRpdmUsIHNlcCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKVxuY29uc3Qgam9pbiA9IGpvaW5UZXN0UGF0aFxuY29uc3QgcmVzb2x2ZSA9IHJlc29sdmVUZXN0UGF0aFxuY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuY29uc3QgYWxsID0gKHByb2Nlc3MuZW52LnVzYWdlX2FsbCA/PyAnJykudHJpbSgpID09PSAndHJ1ZSdcbmNvbnN0IGFyY2hpdmVkID0gKHByb2Nlc3MuZW52LnVzYWdlX2FyY2hpdmVkID8/ICcnKS50cmltKCkgPT09ICd0cnVlJ1xuY29uc3Qgcm9vdCA9IHByb2Nlc3MuY3dkKCkgPz8gcHJvY2Vzcy5jd2QoKVxuY29uc3QgaXNJbmFjdGl2ZVRlc3QgPSAoZmlsZSkgPT4gZmlsZS5pbmNsdWRlcygnL2RlcHJlY2F0ZWQvJykgfHwgZmlsZS5zdGFydHNXaXRoKCdwYWNrYWdlLWRlcHJlY2F0ZWQvJykgfHwgZmlsZS5pbmNsdWRlcygnL3BhY2thZ2UtZGVwcmVjYXRlZC8nKSB8fCBmaWxlLnN0YXJ0c1dpdGgoJ3BhY2thZ2UtcGF1c2VkLycpIHx8IGZpbGUuaW5jbHVkZXMoJy9wYWNrYWdlLXBhdXNlZC8nKVxuXG5sZXQgZmlsZXNcbmlmIChhcmdzLmxlbmd0aCA9PT0gMCkge1xuICBmaWxlcyA9IFtdXG4gIGZvciBhd2FpdCAoY29uc3QgZmlsZSBvZiBnbG9iKCcqKi8qLnVuaXQudGVzdC50cycsIHsgY3dkOiByb290LCBleGNsdWRlOiAobmFtZSkgPT4gbmFtZS5pbmNsdWRlcygnbm9kZV9tb2R1bGVzJykgfSkpIHtcbiAgICBpZiAoIWFyY2hpdmVkICYmIGlzSW5hY3RpdmVUZXN0KGZpbGUpKSB7IGNvbnRpbnVlIH1cbiAgICBpZiAoIWFsbCAmJiBmaWxlLmluY2x1ZGVzKCcuZXhwZW5zaXZlLicpKSB7IGNvbnRpbnVlIH1cbiAgICBmaWxlcy5wdXNoKGZpbGUpXG4gIH1cbiAgaWYgKGZpbGVzLmxlbmd0aCA9PT0gMCkgeyB0aHJvdyBuZXcgRXJyb3IoJ3dhdGNoOnRlc3Q6dW5pdCBmb3VuZCBubyBtYXRjaGluZyAqLnVuaXQudGVzdC50cyBmaWxlJykgfVxufSBlbHNlIHtcbiAgZmlsZXMgPSBhcmdzLm1hcCgoZmlsZSkgPT4gcmVzb2x2ZShyb290LCBmaWxlKSlcbn1cbmNvbnN0IGluY2x1ZGVBcmNoaXZlZCA9IGFyY2hpdmVkIHx8IGZpbGVzLnNvbWUoKGZpbGUpID0+IGlzSW5hY3RpdmVUZXN0KGZpbGUuc3RhcnRzV2l0aChyb290KSA/IHJlbGF0aXZlKHJvb3QsIGZpbGUpIDogZmlsZSkpXG4vLyBPbmUgY29vcmRpbmF0b3Igd2F0Y2hlcyB0aGUgYWN0aXZlIHBhY2thZ2UgdHJlZXMgcmVjdXJzaXZlbHkgYW5kIHJlcnVucyB0aGUgc2VsZWN0ZWQgZmlsZXMgaW4gYSBib3VuZGVkIHBvb2wuXG5jb25zdCBJR05PUkVEX0RJUkVDVE9SSUVTID0gbmV3IFNldChbJy5jYWNoZScsICcuY2xhdWRlJywgJy5naXQnLCAnLnR1cmJvJywgJ2NvdmVyYWdlJywgJ2Rpc3QnLCAnbm9kZV9tb2R1bGVzJywgJ3RhcmdldCddKVxuY29uc3QgV0FUQ0hfVFJFRVMgPSBpbmNsdWRlQXJjaGl2ZWQgPyBbJ3BhY2thZ2UnLCAncGFja2FnZS1wYXVzZWQnLCAncGFja2FnZS1kZXByZWNhdGVkJ10gOiBbJ3BhY2thZ2UnXVxuY29uc3Qgd2F0Y2hUYXJnZXRzID0gW11cbmZvciAoY29uc3QgdHJlZSBvZiBXQVRDSF9UUkVFUykge1xuICBjb25zdCBkaXJlY3RvcnkgPSBqb2luKHJvb3QsIHRyZWUpXG4gIGNvbnN0IG1ldGFkYXRhID0gYXdhaXQgc3RhdChkaXJlY3RvcnksIHsgdGhyb3dJZk5vRW50cnk6IGZhbHNlIH0pXG4gIGlmIChtZXRhZGF0YT8uaXNEaXJlY3RvcnkoKSA9PT0gdHJ1ZSkgeyB3YXRjaFRhcmdldHMucHVzaCh7IGRpcmVjdG9yeSwgcmVjdXJzaXZlOiB0cnVlIH0pIH1cbn1cbmZvciAoY29uc3QgZmlsZSBvZiBmaWxlcykge1xuICBjb25zdCBhYnNvbHV0ZSA9IHJlc29sdmUocm9vdCwgZmlsZSlcbiAgY29uc3QgY292ZXJlZCA9IHdhdGNoVGFyZ2V0cy5zb21lKCh0YXJnZXQpID0+IGFic29sdXRlLnN0YXJ0c1dpdGgoYCR7dGFyZ2V0LmRpcmVjdG9yeX0ke3NlcH1gKSlcbiAgaWYgKCFjb3ZlcmVkKSB7XG4gICAgY29uc3QgZGlyZWN0b3J5ID0gZGlybmFtZShhYnNvbHV0ZSlcbiAgICBpZiAoIXdhdGNoVGFyZ2V0cy5zb21lKCh0YXJnZXQpID0+IHRhcmdldC5kaXJlY3RvcnkgPT09IGRpcmVjdG9yeSkpIHsgd2F0Y2hUYXJnZXRzLnB1c2goeyBkaXJlY3RvcnksIHJlY3Vyc2l2ZTogZmFsc2UgfSkgfVxuICB9XG59XG5jb25zdCBpc0lnbm9yZWRXYXRjaFBhdGggPSAoZmlsZW5hbWUpID0+IFN0cmluZyhmaWxlbmFtZSkuc3BsaXQoc2VwKS5zb21lKChwYXJ0KSA9PiBJR05PUkVEX0RJUkVDVE9SSUVTLmhhcyhwYXJ0KSlcbmNvbnN0IGVudmlyb25tZW50ID0gdGVzdFJ1bkVudigpXG5jb25zdCBuZWFyZXN0TWlzZVJvb3QgPSBhc3luYyAoc3RhcnQpID0+IHtcbiAgbGV0IGN1cnJlbnQgPSBzdGFydFxuICB3aGlsZSAodHJ1ZSkge1xuICAgIGlmICgoYXdhaXQgc3RhdChqb2luKGN1cnJlbnQsICdCVUlMRCcpLCB7IHRocm93SWZOb0VudHJ5OiBmYWxzZSB9KSkgIT09IHVuZGVmaW5lZCkgeyByZXR1cm4gY3VycmVudCB9XG4gICAgY29uc3QgcGFyZW50ID0gZGlybmFtZShjdXJyZW50KVxuICAgIGlmIChwYXJlbnQgPT09IGN1cnJlbnQpIHsgcmV0dXJuIHJvb3QgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxufVxuY29uc3QgcnVubmluZyA9IG5ldyBTZXQoKVxuY29uc3Qgd2F0Y2hlcnMgPSBbXVxuY29uc3Qgc2lnbmFsSGFuZGxlcnMgPSBuZXcgTWFwKClcbmxldCBkZWJvdW5jZVRpbWVyXG5sZXQgcGVuZGluZyA9IGZhbHNlXG5sZXQgcHVtcGluZyA9IGZhbHNlXG5sZXQgZ2VuZXJhdGlvbiA9IDBcbmxldCBzdG9wcGluZyA9IGZhbHNlXG5sZXQgZmluaXNoXG5jb25zdCBzaWduYWxDaGlsZCA9ICh0cmFja2VkLCBzaWduYWwpID0+IHtcbiAgY29uc3QgcGlkID0gdHJhY2tlZC5jaGlsZC5waWRcbiAgaWYgKHBpZCA9PT0gdW5kZWZpbmVkIHx8IHRyYWNrZWQuZXhpdGVkKSB7IHJldHVybiB9XG4gIGlmIChwcm9jZXNzLnBsYXRmb3JtID09PSAnd2luMzInKSB7IHRyYWNrZWQuY2hpbGQua2lsbChzaWduYWwpOyByZXR1cm4gfVxuICB0cnkgeyBwcm9jZXNzLmtpbGwoLXBpZCwgc2lnbmFsKSB9IGNhdGNoIChlcnJvcikgeyBpZiAoZXJyb3I/LmNvZGUgIT09ICdFU1JDSCcpIHsgdHJhY2tlZC5jaGlsZC5raWxsKHNpZ25hbCkgfSB9XG59XG5jb25zdCB0ZXJtaW5hdGVDaGlsZCA9ICh0cmFja2VkKSA9PiB7XG4gIHRyYWNrZWQuY2FuY2VsbGVkID0gdHJ1ZVxuICBzaWduYWxDaGlsZCh0cmFja2VkLCAnU0lHVEVSTScpXG4gIGlmICh0cmFja2VkLmtpbGxUaW1lciAhPT0gdW5kZWZpbmVkKSB7IHJldHVybiB9XG4gIHRyYWNrZWQua2lsbFRpbWVyID0gc2V0VGltZW91dCgoKSA9PiB7XG4gICAgdHJhY2tlZC5raWxsVGltZXIgPSB1bmRlZmluZWRcbiAgICBpZiAoIXRyYWNrZWQuZXhpdGVkKSB7IHNpZ25hbENoaWxkKHRyYWNrZWQsICdTSUdLSUxMJykgfVxuICB9LCAyMDAwKVxuICB0cmFja2VkLmtpbGxUaW1lci51bnJlZigpXG59XG5jb25zdCBjYW5jZWxSdW5uaW5nID0gKCkgPT4geyBmb3IgKGNvbnN0IHRyYWNrZWQgb2YgcnVubmluZykgeyB0ZXJtaW5hdGVDaGlsZCh0cmFja2VkKSB9IH1cbmNvbnN0IHJlbGVhc2VDaGlsZCA9ICh0cmFja2VkKSA9PiB7XG4gIHRyYWNrZWQuZXhpdGVkID0gdHJ1ZVxuICBpZiAodHJhY2tlZC5raWxsVGltZXIgIT09IHVuZGVmaW5lZCkgeyBjbGVhclRpbWVvdXQodHJhY2tlZC5raWxsVGltZXIpOyB0cmFja2VkLmtpbGxUaW1lciA9IHVuZGVmaW5lZCB9XG4gIHJ1bm5pbmcuZGVsZXRlKHRyYWNrZWQpXG59XG5jb25zdCBydW5PbmUgPSBhc3luYyAoZmlsZSwgcnVuR2VuZXJhdGlvbikgPT4ge1xuICBpZiAoc3RvcHBpbmcgfHwgcnVuR2VuZXJhdGlvbiAhPT0gZ2VuZXJhdGlvbikgeyByZXR1cm4gfVxuICBjb25zdCBhYnNvbHV0ZSA9IHJlc29sdmUocm9vdCwgZmlsZSlcbiAgY29uc3QgY3dkID0gYXdhaXQgbmVhcmVzdE1pc2VSb290KGRpcm5hbWUoYWJzb2x1dGUpKVxuICBpZiAoc3RvcHBpbmcgfHwgcnVuR2VuZXJhdGlvbiAhPT0gZ2VuZXJhdGlvbikgeyByZXR1cm4gfVxuICBjb25zdCBjaGlsZCA9IHNwYXduKHByb2Nlc3MuZXhlY1BhdGgsIFtyZWZ1c2VBRmlsZVRoYXRSYW5Ob1Rlc3QsIGFic29sdXRlXSwgeyBjd2QsIGVudjogZW52aXJvbm1lbnQsIHN0ZGlvOiAnaW5oZXJpdCcsIGRldGFjaGVkOiBwcm9jZXNzLnBsYXRmb3JtICE9PSAnd2luMzInIH0pXG4gIGNvbnN0IHRyYWNrZWQgPSB7IGNoaWxkLCBmaWxlLCBjYW5jZWxsZWQ6IGZhbHNlLCBleGl0ZWQ6IGZhbHNlLCBraWxsVGltZXI6IHVuZGVmaW5lZCB9XG4gIHJ1bm5pbmcuYWRkKHRyYWNrZWQpXG4gIHRyeSB7XG4gICAgYXdhaXQgb25jZShjaGlsZCwgJ2Nsb3NlJylcbiAgICBjb25zdCBjb2RlID0gY2hpbGQuZXhpdENvZGVcbiAgICBjb25zdCBzaWduYWwgPSBjaGlsZC5zaWduYWxDb2RlXG4gICAgcmVsZWFzZUNoaWxkKHRyYWNrZWQpXG4gICAgaWYgKGNvZGUgIT09IDAgJiYgIXRyYWNrZWQuY2FuY2VsbGVkICYmICFzdG9wcGluZykge1xuICAgICAgY29uc3QgcmVhc29uID0gY29kZSA9PT0gbnVsbCA/IGBzaWduYWwgJHtzaWduYWwgPz8gJ3Vua25vd24nfWAgOiBgZXhpdCBjb2RlICR7Y29kZX1gXG4gICAgICBjb25zb2xlLmVycm9yKGB3YXRjaDp0ZXN0OnVuaXQ6ICR7ZmlsZX0gZmFpbGVkICgke3JlYXNvbn0pYClcbiAgICB9XG4gIH0gY2F0Y2ggKGVycm9yKSB7XG4gICAgcmVsZWFzZUNoaWxkKHRyYWNrZWQpXG4gICAgaWYgKCF0cmFja2VkLmNhbmNlbGxlZCAmJiAhc3RvcHBpbmcpIHsgY29uc29sZS5lcnJvcihgd2F0Y2g6dGVzdDp1bml0OiAke2ZpbGV9IGNvdWxkIG5vdCBzdGFydCBvciBiZSBvYnNlcnZlZDogJHtTdHJpbmcoZXJyb3IpfWApIH1cbiAgfVxufVxuY29uc3QgcnVuU2VsZWN0ZWQgPSBhc3luYyAocnVuR2VuZXJhdGlvbikgPT4ge1xuICBjb25zdCBzZWxlY3RlZCA9IFsuLi5maWxlc11cbiAgY29uc3QgeyB3b3JrZXJzIH0gPSBhd2FpdCBmaWxlV29ya2VyUGxhbihzZWxlY3RlZC5sZW5ndGgpXG4gIGNvbnNvbGUuZXJyb3IoYHdhdGNoOnRlc3Q6dW5pdDogcnVubmluZyAke3NlbGVjdGVkLmxlbmd0aH0gdGVzdCBmaWxlKHMpYClcbiAgbGV0IG5leHQgPSAwXG4gIGNvbnN0IHdvcmtlciA9IGFzeW5jICgpID0+IHtcbiAgICB3aGlsZSAobmV4dCA8IHNlbGVjdGVkLmxlbmd0aCkge1xuICAgICAgaWYgKHN0b3BwaW5nIHx8IHJ1bkdlbmVyYXRpb24gIT09IGdlbmVyYXRpb24pIHsgcmV0dXJuIH1cbiAgICAgIGNvbnN0IGZpbGUgPSBzZWxlY3RlZFtuZXh0XVxuICAgICAgbmV4dCArPSAxXG4gICAgICBhd2FpdCBydW5PbmUoZmlsZSwgcnVuR2VuZXJhdGlvbilcbiAgICB9XG4gIH1cbiAgYXdhaXQgUHJvbWlzZS5hbGwoQXJyYXkuZnJvbSh7IGxlbmd0aDogd29ya2VycyB9LCAoKSA9PiB3b3JrZXIoKSkpXG59XG5jb25zdCBwdW1wID0gYXN5bmMgKCkgPT4ge1xuICB3aGlsZSAocGVuZGluZyAmJiAhc3RvcHBpbmcpIHtcbiAgICBwZW5kaW5nID0gZmFsc2VcbiAgICBjb25zdCBydW5HZW5lcmF0aW9uID0gZ2VuZXJhdGlvblxuICAgIGF3YWl0IHJ1blNlbGVjdGVkKHJ1bkdlbmVyYXRpb24pXG4gIH1cbiAgcHVtcGluZyA9IGZhbHNlXG59XG5jb25zdCByZXF1ZXN0UnVuID0gKGNhbmNlbEN1cnJlbnQpID0+IHtcbiAgaWYgKHN0b3BwaW5nKSB7IHJldHVybiB9XG4gIHBlbmRpbmcgPSB0cnVlXG4gIGlmIChjYW5jZWxDdXJyZW50KSB7IGdlbmVyYXRpb24gKz0gMTsgY2FuY2VsUnVubmluZygpIH1cbiAgaWYgKHB1bXBpbmcpIHsgcmV0dXJuIH1cbiAgcHVtcGluZyA9IHRydWVcbiAgdm9pZCAoYXN5bmMgKCkgPT4ge1xuICAgIHRyeSB7IGF3YWl0IHB1bXAoKSB9IGNhdGNoIChlcnJvcikgeyBjb25zb2xlLmVycm9yKGB3YXRjaDp0ZXN0OnVuaXQ6IGNvb3JkaW5hdG9yIGZhaWxlZDogJHtTdHJpbmcoZXJyb3IpfWApOyBwdW1waW5nID0gZmFsc2UgfVxuICB9KSgpXG59XG5jb25zdCBzY2hlZHVsZVJ1biA9ICgpID0+IHtcbiAgaWYgKHN0b3BwaW5nKSB7IHJldHVybiB9XG4gIGlmIChkZWJvdW5jZVRpbWVyICE9PSB1bmRlZmluZWQpIHsgY2xlYXJUaW1lb3V0KGRlYm91bmNlVGltZXIpIH1cbiAgZGVib3VuY2VUaW1lciA9IHNldFRpbWVvdXQoKCkgPT4geyBkZWJvdW5jZVRpbWVyID0gdW5kZWZpbmVkOyByZXF1ZXN0UnVuKHRydWUpIH0sIDEwMClcbn1cbmZvciAoY29uc3QgdGFyZ2V0IG9mIHdhdGNoVGFyZ2V0cykge1xuICB0cnkge1xuICAgIGNvbnN0IHdhdGNoZXIgPSB3YXRjaCh0YXJnZXQuZGlyZWN0b3J5LCB7IHJlY3Vyc2l2ZTogdGFyZ2V0LnJlY3Vyc2l2ZSB9LCAoX2V2ZW50LCBmaWxlbmFtZSkgPT4ge1xuICAgICAgaWYgKGZpbGVuYW1lICE9PSBudWxsICYmIGlzSWdub3JlZFdhdGNoUGF0aChmaWxlbmFtZSkpIHsgcmV0dXJuIH1cbiAgICAgIHNjaGVkdWxlUnVuKClcbiAgICB9KVxuICAgIHdhdGNoZXIub24oJ2Vycm9yJywgKGVycm9yKSA9PiBjb25zb2xlLmVycm9yKGB3YXRjaDp0ZXN0OnVuaXQ6IHdhdGNoZXIgZXJyb3IgaW4gJHt0YXJnZXQuZGlyZWN0b3J5fTogJHtTdHJpbmcoZXJyb3IpfWApKVxuICAgIHdhdGNoZXJzLnB1c2god2F0Y2hlcilcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICBjb25zb2xlLmVycm9yKGB3YXRjaDp0ZXN0OnVuaXQ6IGNhbm5vdCB3YXRjaCAke3RhcmdldC5kaXJlY3Rvcnl9OiAke1N0cmluZyhlcnJvcil9YClcbiAgfVxufVxuY29uc3Qgc2h1dGRvd24gPSBhc3luYyAoKSA9PiB7XG4gIGlmIChzdG9wcGluZykgeyByZXR1cm4gfVxuICBzdG9wcGluZyA9IHRydWVcbiAgZ2VuZXJhdGlvbiArPSAxXG4gIGlmIChkZWJvdW5jZVRpbWVyICE9PSB1bmRlZmluZWQpIHsgY2xlYXJUaW1lb3V0KGRlYm91bmNlVGltZXIpOyBkZWJvdW5jZVRpbWVyID0gdW5kZWZpbmVkIH1cbiAgZm9yIChjb25zdCB3YXRjaGVyIG9mIHdhdGNoZXJzKSB7IHdhdGNoZXIuY2xvc2UoKSB9XG4gIHdhdGNoZXJzLmxlbmd0aCA9IDBcbiAgZm9yIChjb25zdCBbc2lnbmFsLCBoYW5kbGVyXSBvZiBzaWduYWxIYW5kbGVycykgeyBwcm9jZXNzLm9mZihzaWduYWwsIGhhbmRsZXIpIH1cbiAgc2lnbmFsSGFuZGxlcnMuY2xlYXIoKVxuICBjYW5jZWxSdW5uaW5nKClcbiAgaWYgKHJ1bm5pbmcuc2l6ZSA+IDApIHtcbiAgICBjb25zdCBjbG9zZWQgPSBQcm9taXNlLmFsbChBcnJheS5mcm9tKHJ1bm5pbmcsICh0cmFja2VkKSA9PiB0cmFja2VkLmV4aXRlZCA/IFByb21pc2UucmVzb2x2ZSgpIDogb25jZSh0cmFja2VkLmNoaWxkLCAnY2xvc2UnKS5jYXRjaCgoKSA9PiB7fSkpKVxuICAgIGNvbnN0IGdyYWNlID0gbmV3IFByb21pc2UoKHJlc29sdmVHcmFjZSkgPT4geyBjb25zdCB0aW1lciA9IHNldFRpbWVvdXQocmVzb2x2ZUdyYWNlLCAyMDAwKTsgdGltZXIudW5yZWYoKSB9KVxuICAgIGF3YWl0IFByb21pc2UucmFjZShbY2xvc2VkLCBncmFjZV0pXG4gIH1cbiAgZm9yIChjb25zdCB0cmFja2VkIG9mIHJ1bm5pbmcpIHsgaWYgKCF0cmFja2VkLmV4aXRlZCkgeyBzaWduYWxDaGlsZCh0cmFja2VkLCAnU0lHS0lMTCcpIH0gfVxuICBmaW5pc2g/LigpXG59XG5jb25zdCBzdG9wcGVkID0gbmV3IFByb21pc2UoKHJlc29sdmVTdG9wKSA9PiB7IGZpbmlzaCA9IHJlc29sdmVTdG9wIH0pXG5mb3IgKGNvbnN0IHNpZ25hbCBvZiBbJ1NJR0lOVCcsICdTSUdURVJNJywgJ1NJR0hVUCddKSB7XG4gIGNvbnN0IGhhbmRsZXIgPSAoKSA9PiB7IHZvaWQgc2h1dGRvd24oKSB9XG4gIHByb2Nlc3Mub24oc2lnbmFsLCBoYW5kbGVyKVxuICBzaWduYWxIYW5kbGVycy5zZXQoc2lnbmFsLCBoYW5kbGVyKVxufVxucmVxdWVzdFJ1bihmYWxzZSlcbmF3YWl0IHN0b3BwZWQiXQ== \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

adhoc_tool(
    name="_dependency_watch.test.unit",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\n\nconst { spawn } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { homedir } = await import('node:os')\nconst { dirname, join: joinTestPath, resolve: resolveTestPath } = await import('node:path')\nconst { chmodSync, existsSync: testPathExists, mkdirSync, readFileSync } = await import('node:fs')\nconst { existsSync: allowancePathExists } = await import('node:fs')\nconst { join: joinAllowancePath, resolve: resolveAllowancePath } = await import('node:path')\nconst findAllowanceRoot = (start) => {\n  let current = resolveAllowancePath(start)\n  while (!allowancePathExists(joinAllowancePath(current, 'pants.toml'))) {\n    const parent = resolveAllowancePath(current, '..')\n    if (parent === current) { return resolveAllowancePath(start) }\n    current = parent\n  }\n  return current\n}\nconst allowanceMonorepoRoot = findAllowanceRoot(process.cwd())\nconst allowanceModulePath = joinAllowancePath(allowanceMonorepoRoot, 'package', 'monorepo-task', 'core-exec', 'src', 'processor-allowance.ts')\nconst availableProcessors = allowancePathExists(allowanceModulePath) ? (await import(process.getBuiltinModule('node:url').pathToFileURL(allowanceModulePath).href)).availableProcessors : async () => (await import('node:os')).availableParallelism()\n\n// Every test file is started with the preload that fails one ending with status 0 without having run a test.\nconst refuseAFileThatRanNoTest = '--import=' + process.getBuiltinModule('node:url').pathToFileURL(joinAllowancePath(allowanceMonorepoRoot, 'package', 'test-harness', 'core', 'src', 'refuse-a-test-file-that-ran-no-test.ts')).href\nconst testFileCwd = (file) => {\n  let current = dirname(resolveTestPath(file))\n  while (true) {\n    if (testPathExists(joinTestPath(current, 'BUILD'))) { return current }\n    const parent = dirname(current)\n    if (parent === current) { return process.cwd() }\n    current = parent\n  }\n}\nconst testRunEnv = () => {\n  const env = { ...process.env }\n  if (env.MONOCHROMATIC_LOG_DIRECTORY !== undefined) { return env }\n  const agentScratch = joinTestPath(homedir(), 'temp', 'agent')\n  mkdirSync(agentScratch, { recursive: true, mode: 0o700 })\n  chmodSync(agentScratch, 0o700)\n  const stamp = new Date().toISOString().replaceAll(':', '-')\n  const runLogDirectory = joinTestPath(agentScratch, 'module-test-logs', `${stamp}-${process.pid}`)\n  mkdirSync(runLogDirectory, { recursive: true, mode: 0o700 })\n  env.MONOCHROMATIC_LOG_DIRECTORY = runLogDirectory\n  return env\n}\n// Optional cap on concurrent test files, for a package whose test files start many processes. A control group counts threads\n// as well as processes in `pids.max` (systemd `TasksMax=`), and a Node process holds a dozen, so the processor count alone can\n// start more files than a limit allows. The package's own task sets MONOCHROMATIC_TEST_FILE_TASKS, the tasks one test file\n// needs at the least; with it and a finite limit, at most 80 percent of the nearest limit is planned, divided by that number.\n// Without it the runner is bounded by the processors the cgroup allows alone. `String.fromCharCode(10)` below: a newline escape\n// would be consumed by TOML before JavaScript sees it.\nconst plannedShare = 0.8\n// The cgroup this process runs in, the one a scope or a container sets a run's limits on. `0::` is the cgroup v2 line: a host\n// whose cgroups are still v1 has no such line, and every limit below then answers nothing and the runner plans as it did before.\nconst ownCgroupDirectory = () => {\n  try {\n    const line = readFileSync('/proc/self/cgroup', 'utf8').split(String.fromCharCode(10)).find((entry) => entry.startsWith('0::'))\n    return line === undefined ? undefined : `/sys/fs/cgroup${line.slice(3)}`\n  } catch (error) { if (error.code !== 'ENOENT') { console.error(`Cannot read /proc/self/cgroup: ${String(error)}`) } return undefined }\n}\nconst nearestPidsLimit = (directory) => {\n  if (!directory.startsWith('/sys/fs/cgroup')) { return undefined }\n  let limit = Number.NaN\n  try { limit = Number(readFileSync(`${directory}/pids.max`, 'utf8').trim()) } catch (error) { if (error.code !== 'ENOENT') { console.error(`Cannot read ${directory}/pids.max: ${String(error)}`) } }\n  if (Number.isInteger(limit) && limit > 0) { return limit }\n  return directory === '/sys/fs/cgroup' ? undefined : nearestPidsLimit(dirname(directory))\n}\nconst ownPidsLimit = () => {\n  const directory = ownCgroupDirectory()\n  return directory === undefined ? undefined : nearestPidsLimit(directory)\n}\nconst fileWorkerPlan = async (fileCount) => {\n  const processors = Math.max(1, Math.min(await availableProcessors(), fileCount))\n  const fileTasks = Number(process.env.MONOCHROMATIC_TEST_FILE_TASKS)\n  const limit = ownPidsLimit()\n  if (!(fileTasks > 0) || limit === undefined) { return { workers: processors } }\n  const budget = Math.floor(limit * plannedShare)\n  return { workers: Math.max(1, Math.min(processors, Math.floor(budget / fileTasks))), budget }\n}\nconst runTestFiles = async (files, nodeArgs) => {\n  if (files.length === 0) { throw new Error('test files failed: no test files to run') }\n  const env = testRunEnv()\n  const plan = await fileWorkerPlan(files.length)\n  const limit = plan.workers\n  if (plan.budget !== undefined) {\n    // Tells the test files how wide the run is and how many tasks it may hold, so that each can size what it starts.\n    env.MONOCHROMATIC_TEST_FILE_WORKERS = String(limit)\n    env.MONOCHROMATIC_TEST_TASK_BUDGET = String(plan.budget)\n  }\n  const failures = []\n  const running = new Set()\n  // A killed run leaves no test file behind: the runner passes its end on to every file it started.\n  const endAll = () => { for (const proc of running) { proc.kill('SIGKILL') } }\n  process.on('exit', endAll)\n  for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {\n    process.once(signal, () => { endAll(); process.kill(process.pid, signal) })\n  }\n  let next = 0\n  const worker = async () => {\n    while (next < files.length) {\n      const file = resolveTestPath(files[next])\n      next += 1\n      const proc = spawn('node', [refuseAFileThatRanNoTest, ...nodeArgs, file], { cwd: testFileCwd(file), stdio: 'inherit', env })\n      running.add(proc)\n      const [code] = await once(proc, 'exit')\n      running.delete(proc)\n      if (code !== 0) { failures.push(file) }\n    }\n  }\n  await Promise.all(Array.from({ length: limit }, worker))\n  if (failures.length > 0) { throw new Error(`test files failed: ${failures.join(', ')}`) }\n}\n\nconst { watch } = await import('node:fs')\nconst { stat } = await import('node:fs/promises')\nconst { relative, sep } = await import('node:path')\nconst join = joinTestPath\nconst resolve = resolveTestPath\nconst args = []\nconst all = ('' ?? '').trim() === 'true'\nconst archived = ('' ?? '').trim() === 'true'\nconst root = process.cwd() ?? process.cwd()\nconst isInactiveTest = (file) => file.includes('/deprecated/') || file.startsWith('package-deprecated/') || file.includes('/package-deprecated/') || file.startsWith('package-paused/') || file.includes('/package-paused/')\n\nlet files\nif (args.length === 0) {\n  files = []\n  for (const file of await (await import('./package/test-harness/core/src/list-files-with-git.ts')).listFilesWithGit({ repositoryRoot: root, filesAskedFor: 'tracked-and-new', pathspecs: [':(glob)**/*.unit.test.ts'] })) {\n    if (!archived && isInactiveTest(file)) { continue }\n    if (!all && file.includes('.expensive.')) { continue }\n    files.push(file)\n  }\n  if (files.length === 0) { throw new Error('watch:test:unit found no matching *.unit.test.ts file') }\n} else {\n  files = args.map((file) => resolve(root, file))\n}\nconst includeArchived = archived || files.some((file) => isInactiveTest(file.startsWith(root) ? relative(root, file) : file))\n// One coordinator watches the active package trees recursively and reruns the selected files in a bounded pool.\nconst IGNORED_DIRECTORIES = new Set(['.cache', '.claude', '.git', '.turbo', 'coverage', 'dist', 'node_modules', 'target'])\nconst WATCH_TREES = includeArchived ? ['package', 'package-paused', 'package-deprecated'] : ['package']\nconst watchTargets = []\nfor (const tree of WATCH_TREES) {\n  const directory = join(root, tree)\n  const metadata = await stat(directory, { throwIfNoEntry: false })\n  if (metadata?.isDirectory() === true) { watchTargets.push({ directory, recursive: true }) }\n}\nfor (const file of files) {\n  const absolute = resolve(root, file)\n  const covered = watchTargets.some((target) => absolute.startsWith(`${target.directory}${sep}`))\n  if (!covered) {\n    const directory = dirname(absolute)\n    if (!watchTargets.some((target) => target.directory === directory)) { watchTargets.push({ directory, recursive: false }) }\n  }\n}\nconst isIgnoredWatchPath = (filename) => String(filename).split(sep).some((part) => IGNORED_DIRECTORIES.has(part))\nconst environment = testRunEnv()\nconst nearestMiseRoot = async (start) => {\n  let current = start\n  while (true) {\n    if ((await stat(join(current, 'BUILD'), { throwIfNoEntry: false })) !== undefined) { return current }\n    const parent = dirname(current)\n    if (parent === current) { return root }\n    current = parent\n  }\n}\nconst running = new Set()\nconst watchers = []\nconst signalHandlers = new Map()\nlet debounceTimer\nlet pending = false\nlet pumping = false\nlet generation = 0\nlet stopping = false\nlet finish\nconst signalChild = (tracked, signal) => {\n  const pid = tracked.child.pid\n  if (pid === undefined || tracked.exited) { return }\n  if (process.platform === 'win32') { tracked.child.kill(signal); return }\n  try { process.kill(-pid, signal) } catch (error) { if (error?.code !== 'ESRCH') { tracked.child.kill(signal) } }\n}\nconst terminateChild = (tracked) => {\n  tracked.cancelled = true\n  signalChild(tracked, 'SIGTERM')\n  if (tracked.killTimer !== undefined) { return }\n  tracked.killTimer = setTimeout(() => {\n    tracked.killTimer = undefined\n    if (!tracked.exited) { signalChild(tracked, 'SIGKILL') }\n  }, 2000)\n  tracked.killTimer.unref()\n}\nconst cancelRunning = () => { for (const tracked of running) { terminateChild(tracked) } }\nconst releaseChild = (tracked) => {\n  tracked.exited = true\n  if (tracked.killTimer !== undefined) { clearTimeout(tracked.killTimer); tracked.killTimer = undefined }\n  running.delete(tracked)\n}\nconst runOne = async (file, runGeneration) => {\n  if (stopping || runGeneration !== generation) { return }\n  const absolute = resolve(root, file)\n  const cwd = await nearestMiseRoot(dirname(absolute))\n  if (stopping || runGeneration !== generation) { return }\n  const child = spawn(process.execPath, [refuseAFileThatRanNoTest, absolute], { cwd, env: environment, stdio: 'inherit', detached: process.platform !== 'win32' })\n  const tracked = { child, file, cancelled: false, exited: false, killTimer: undefined }\n  running.add(tracked)\n  try {\n    await once(child, 'close')\n    const code = child.exitCode\n    const signal = child.signalCode\n    releaseChild(tracked)\n    if (code !== 0 && !tracked.cancelled && !stopping) {\n      const reason = code === null ? `signal ${signal ?? 'unknown'}` : `exit code ${code}`\n      console.error(`watch:test:unit: ${file} failed (${reason})`)\n    }\n  } catch (error) {\n    releaseChild(tracked)\n    if (!tracked.cancelled && !stopping) { console.error(`watch:test:unit: ${file} could not start or be observed: ${String(error)}`) }\n  }\n}\nconst runSelected = async (runGeneration) => {\n  const selected = [...files]\n  const { workers } = await fileWorkerPlan(selected.length)\n  console.error(`watch:test:unit: running ${selected.length} test file(s)`)\n  let next = 0\n  const worker = async () => {\n    while (next < selected.length) {\n      if (stopping || runGeneration !== generation) { return }\n      const file = selected[next]\n      next += 1\n      await runOne(file, runGeneration)\n    }\n  }\n  await Promise.all(Array.from({ length: workers }, () => worker()))\n}\nconst pump = async () => {\n  while (pending && !stopping) {\n    pending = false\n    const runGeneration = generation\n    await runSelected(runGeneration)\n  }\n  pumping = false\n}\nconst requestRun = (cancelCurrent) => {\n  if (stopping) { return }\n  pending = true\n  if (cancelCurrent) { generation += 1; cancelRunning() }\n  if (pumping) { return }\n  pumping = true\n  void (async () => {\n    try { await pump() } catch (error) { console.error(`watch:test:unit: coordinator failed: ${String(error)}`); pumping = false }\n  })()\n}\nconst scheduleRun = () => {\n  if (stopping) { return }\n  if (debounceTimer !== undefined) { clearTimeout(debounceTimer) }\n  debounceTimer = setTimeout(() => { debounceTimer = undefined; requestRun(true) }, 100)\n}\nfor (const target of watchTargets) {\n  try {\n    const watcher = watch(target.directory, { recursive: target.recursive }, (_event, filename) => {\n      if (filename !== null && isIgnoredWatchPath(filename)) { return }\n      scheduleRun()\n    })\n    watcher.on('error', (error) => console.error(`watch:test:unit: watcher error in ${target.directory}: ${String(error)}`))\n    watchers.push(watcher)\n  } catch (error) {\n    console.error(`watch:test:unit: cannot watch ${target.directory}: ${String(error)}`)\n  }\n}\nconst shutdown = async () => {\n  if (stopping) { return }\n  stopping = true\n  generation += 1\n  if (debounceTimer !== undefined) { clearTimeout(debounceTimer); debounceTimer = undefined }\n  for (const watcher of watchers) { watcher.close() }\n  watchers.length = 0\n  for (const [signal, handler] of signalHandlers) { process.off(signal, handler) }\n  signalHandlers.clear()\n  cancelRunning()\n  if (running.size > 0) {\n    const closed = Promise.all(Array.from(running, (tracked) => tracked.exited ? Promise.resolve() : once(tracked.child, 'close').catch(() => {})))\n    const grace = new Promise((resolveGrace) => { const timer = setTimeout(resolveGrace, 2000); timer.unref() })\n    await Promise.race([closed, grace])\n  }\n  for (const tracked of running) { if (!tracked.exited) { signalChild(tracked, 'SIGKILL') } }\n  finish?.()\n}\nconst stopped = new Promise((resolveStop) => { finish = resolveStop })\nfor (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {\n  const handler = () => { void shutdown() }\n  process.on(signal, handler)\n  signalHandlers.set(signal, handler)\n}\nrequestRun(false)\nawait stopped",
    ],
    execution_dependencies=["//:gitignore"],
    log_output=True,
    timeout=86400,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    workdir=".",
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
)

# task //:watch:test
# Workspace: root task runs in the checkout
run_shell_command(
    name="watch.test",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W3sibmFtZSI6ImFsbCIsImtpbmQiOiJib29sZWFuIn0seyJuYW1lIjoiYXJjaGl2ZWQiLCJraW5kIjoiYm9vbGVhbiJ9XSwicG9zaXRpb25hbHMiOlt7Im5hbWUiOiJhcmdzIiwidmFyaWFkaWMiOnRydWUsInJlcXVpcmVkIjpmYWxzZX1dfQ== WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBzcGF3biB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmNoaWxkX3Byb2Nlc3MnKVxuY29uc3QgeyBvbmNlIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6ZXZlbnRzJylcbmNvbnN0IHsgaG9tZWRpciB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOm9zJylcbmNvbnN0IHsgZGlybmFtZSwgam9pbjogam9pblRlc3RQYXRoLCByZXNvbHZlOiByZXNvbHZlVGVzdFBhdGggfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgY2htb2RTeW5jLCBleGlzdHNTeW5jOiB0ZXN0UGF0aEV4aXN0cywgbWtkaXJTeW5jLCByZWFkRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGV4aXN0c1N5bmM6IGFsbG93YW5jZVBhdGhFeGlzdHMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW46IGpvaW5BbGxvd2FuY2VQYXRoLCByZXNvbHZlOiByZXNvbHZlQWxsb3dhbmNlUGF0aCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKVxuY29uc3QgZmluZEFsbG93YW5jZVJvb3QgPSAoc3RhcnQpID0+IHtcbiAgbGV0IGN1cnJlbnQgPSByZXNvbHZlQWxsb3dhbmNlUGF0aChzdGFydClcbiAgd2hpbGUgKCFhbGxvd2FuY2VQYXRoRXhpc3RzKGpvaW5BbGxvd2FuY2VQYXRoKGN1cnJlbnQsICdwYW50cy50b21sJykpKSB7XG4gICAgY29uc3QgcGFyZW50ID0gcmVzb2x2ZUFsbG93YW5jZVBhdGgoY3VycmVudCwgJy4uJylcbiAgICBpZiAocGFyZW50ID09PSBjdXJyZW50KSB7IHJldHVybiByZXNvbHZlQWxsb3dhbmNlUGF0aChzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgYWxsb3dhbmNlTW9ub3JlcG9Sb290ID0gZmluZEFsbG93YW5jZVJvb3QocHJvY2Vzcy5jd2QoKSlcbmNvbnN0IGFsbG93YW5jZU1vZHVsZVBhdGggPSBqb2luQWxsb3dhbmNlUGF0aChhbGxvd2FuY2VNb25vcmVwb1Jvb3QsICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwcm9jZXNzb3ItYWxsb3dhbmNlLnRzJylcbmNvbnN0IGF2YWlsYWJsZVByb2Nlc3NvcnMgPSBhbGxvd2FuY2VQYXRoRXhpc3RzKGFsbG93YW5jZU1vZHVsZVBhdGgpID8gKGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChhbGxvd2FuY2VNb2R1bGVQYXRoKS5ocmVmKSkuYXZhaWxhYmxlUHJvY2Vzc29ycyA6IGFzeW5jICgpID0+IChhd2FpdCBpbXBvcnQoJ25vZGU6b3MnKSkuYXZhaWxhYmxlUGFyYWxsZWxpc20oKVxuXG4vLyBFdmVyeSB0ZXN0IGZpbGUgaXMgc3RhcnRlZCB3aXRoIHRoZSBwcmVsb2FkIHRoYXQgZmFpbHMgb25lIGVuZGluZyB3aXRoIHN0YXR1cyAwIHdpdGhvdXQgaGF2aW5nIHJ1biBhIHRlc3QuXG5jb25zdCByZWZ1c2VBRmlsZVRoYXRSYW5Ob1Rlc3QgPSAnLS1pbXBvcnQ9JyArIHByb2Nlc3MuZ2V0QnVpbHRpbk1vZHVsZSgnbm9kZTp1cmwnKS5wYXRoVG9GaWxlVVJMKGpvaW5BbGxvd2FuY2VQYXRoKGFsbG93YW5jZU1vbm9yZXBvUm9vdCwgJ3BhY2thZ2UnLCAndGVzdC1oYXJuZXNzJywgJ2NvcmUnLCAnc3JjJywgJ3JlZnVzZS1hLXRlc3QtZmlsZS10aGF0LXJhbi1uby10ZXN0LnRzJykpLmhyZWZcbmNvbnN0IHRlc3RGaWxlQ3dkID0gKGZpbGUpID0+IHtcbiAgbGV0IGN1cnJlbnQgPSBkaXJuYW1lKHJlc29sdmVUZXN0UGF0aChmaWxlKSlcbiAgd2hpbGUgKHRydWUpIHtcbiAgICBpZiAodGVzdFBhdGhFeGlzdHMoam9pblRlc3RQYXRoKGN1cnJlbnQsICdCVUlMRCcpKSkgeyByZXR1cm4gY3VycmVudCB9XG4gICAgY29uc3QgcGFyZW50ID0gZGlybmFtZShjdXJyZW50KVxuICAgIGlmIChwYXJlbnQgPT09IGN1cnJlbnQpIHsgcmV0dXJuIHByb2Nlc3MuY3dkKCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxufVxuY29uc3QgdGVzdFJ1bkVudiA9ICgpID0+IHtcbiAgY29uc3QgZW52ID0geyAuLi5wcm9jZXNzLmVudiB9XG4gIGlmIChlbnYuTU9OT0NIUk9NQVRJQ19MT0dfRElSRUNUT1JZICE9PSB1bmRlZmluZWQpIHsgcmV0dXJuIGVudiB9XG4gIGNvbnN0IGFnZW50U2NyYXRjaCA9IGpvaW5UZXN0UGF0aChob21lZGlyKCksICd0ZW1wJywgJ2FnZW50JylcbiAgbWtkaXJTeW5jKGFnZW50U2NyYXRjaCwgeyByZWN1cnNpdmU6IHRydWUsIG1vZGU6IDBvNzAwIH0pXG4gIGNobW9kU3luYyhhZ2VudFNjcmF0Y2gsIDBvNzAwKVxuICBjb25zdCBzdGFtcCA9IG5ldyBEYXRlKCkudG9JU09TdHJpbmcoKS5yZXBsYWNlQWxsKCc6JywgJy0nKVxuICBjb25zdCBydW5Mb2dEaXJlY3RvcnkgPSBqb2luVGVzdFBhdGgoYWdlbnRTY3JhdGNoLCAnbW9kdWxlLXRlc3QtbG9ncycsIGAke3N0YW1wfS0ke3Byb2Nlc3MucGlkfWApXG4gIG1rZGlyU3luYyhydW5Mb2dEaXJlY3RvcnksIHsgcmVjdXJzaXZlOiB0cnVlLCBtb2RlOiAwbzcwMCB9KVxuICBlbnYuTU9OT0NIUk9NQVRJQ19MT0dfRElSRUNUT1JZID0gcnVuTG9nRGlyZWN0b3J5XG4gIHJldHVybiBlbnZcbn1cbi8vIE9wdGlvbmFsIGNhcCBvbiBjb25jdXJyZW50IHRlc3QgZmlsZXMsIGZvciBhIHBhY2thZ2Ugd2hvc2UgdGVzdCBmaWxlcyBzdGFydCBtYW55IHByb2Nlc3Nlcy4gQSBjb250cm9sIGdyb3VwIGNvdW50cyB0aHJlYWRzXG4vLyBhcyB3ZWxsIGFzIHByb2Nlc3NlcyBpbiBgcGlkcy5tYXhgIChzeXN0ZW1kIGBUYXNrc01heD1gKSwgYW5kIGEgTm9kZSBwcm9jZXNzIGhvbGRzIGEgZG96ZW4sIHNvIHRoZSBwcm9jZXNzb3IgY291bnQgYWxvbmUgY2FuXG4vLyBzdGFydCBtb3JlIGZpbGVzIHRoYW4gYSBsaW1pdCBhbGxvd3MuIFRoZSBwYWNrYWdlJ3Mgb3duIHRhc2sgc2V0cyBNT05PQ0hST01BVElDX1RFU1RfRklMRV9UQVNLUywgdGhlIHRhc2tzIG9uZSB0ZXN0IGZpbGVcbi8vIG5lZWRzIGF0IHRoZSBsZWFzdDsgd2l0aCBpdCBhbmQgYSBmaW5pdGUgbGltaXQsIGF0IG1vc3QgODAgcGVyY2VudCBvZiB0aGUgbmVhcmVzdCBsaW1pdCBpcyBwbGFubmVkLCBkaXZpZGVkIGJ5IHRoYXQgbnVtYmVyLlxuLy8gV2l0aG91dCBpdCB0aGUgcnVubmVyIGlzIGJvdW5kZWQgYnkgdGhlIHByb2Nlc3NvcnMgdGhlIGNncm91cCBhbGxvd3MgYWxvbmUuIGBTdHJpbmcuZnJvbUNoYXJDb2RlKDEwKWAgYmVsb3c6IGEgbmV3bGluZSBlc2NhcGVcbi8vIHdvdWxkIGJlIGNvbnN1bWVkIGJ5IFRPTUwgYmVmb3JlIEphdmFTY3JpcHQgc2VlcyBpdC5cbmNvbnN0IHBsYW5uZWRTaGFyZSA9IDAuOFxuLy8gVGhlIGNncm91cCB0aGlzIHByb2Nlc3MgcnVucyBpbiwgdGhlIG9uZSBhIHNjb3BlIG9yIGEgY29udGFpbmVyIHNldHMgYSBydW4ncyBsaW1pdHMgb24uIGAwOjpgIGlzIHRoZSBjZ3JvdXAgdjIgbGluZTogYSBob3N0XG4vLyB3aG9zZSBjZ3JvdXBzIGFyZSBzdGlsbCB2MSBoYXMgbm8gc3VjaCBsaW5lLCBhbmQgZXZlcnkgbGltaXQgYmVsb3cgdGhlbiBhbnN3ZXJzIG5vdGhpbmcgYW5kIHRoZSBydW5uZXIgcGxhbnMgYXMgaXQgZGlkIGJlZm9yZS5cbmNvbnN0IG93bkNncm91cERpcmVjdG9yeSA9ICgpID0+IHtcbiAgdHJ5IHtcbiAgICBjb25zdCBsaW5lID0gcmVhZEZpbGVTeW5jKCcvcHJvYy9zZWxmL2Nncm91cCcsICd1dGY4Jykuc3BsaXQoU3RyaW5nLmZyb21DaGFyQ29kZSgxMCkpLmZpbmQoKGVudHJ5KSA9PiBlbnRyeS5zdGFydHNXaXRoKCcwOjonKSlcbiAgICByZXR1cm4gbGluZSA9PT0gdW5kZWZpbmVkID8gdW5kZWZpbmVkIDogYC9zeXMvZnMvY2dyb3VwJHtsaW5lLnNsaWNlKDMpfWBcbiAgfSBjYXRjaCAoZXJyb3IpIHsgaWYgKGVycm9yLmNvZGUgIT09ICdFTk9FTlQnKSB7IGNvbnNvbGUuZXJyb3IoYENhbm5vdCByZWFkIC9wcm9jL3NlbGYvY2dyb3VwOiAke1N0cmluZyhlcnJvcil9YCkgfSByZXR1cm4gdW5kZWZpbmVkIH1cbn1cbmNvbnN0IG5lYXJlc3RQaWRzTGltaXQgPSAoZGlyZWN0b3J5KSA9PiB7XG4gIGlmICghZGlyZWN0b3J5LnN0YXJ0c1dpdGgoJy9zeXMvZnMvY2dyb3VwJykpIHsgcmV0dXJuIHVuZGVmaW5lZCB9XG4gIGxldCBsaW1pdCA9IE51bWJlci5OYU5cbiAgdHJ5IHsgbGltaXQgPSBOdW1iZXIocmVhZEZpbGVTeW5jKGAke2RpcmVjdG9yeX0vcGlkcy5tYXhgLCAndXRmOCcpLnRyaW0oKSkgfSBjYXRjaCAoZXJyb3IpIHsgaWYgKGVycm9yLmNvZGUgIT09ICdFTk9FTlQnKSB7IGNvbnNvbGUuZXJyb3IoYENhbm5vdCByZWFkICR7ZGlyZWN0b3J5fS9waWRzLm1heDogJHtTdHJpbmcoZXJyb3IpfWApIH0gfVxuICBpZiAoTnVtYmVyLmlzSW50ZWdlcihsaW1pdCkgJiYgbGltaXQgPiAwKSB7IHJldHVybiBsaW1pdCB9XG4gIHJldHVybiBkaXJlY3RvcnkgPT09ICcvc3lzL2ZzL2Nncm91cCcgPyB1bmRlZmluZWQgOiBuZWFyZXN0UGlkc0xpbWl0KGRpcm5hbWUoZGlyZWN0b3J5KSlcbn1cbmNvbnN0IG93blBpZHNMaW1pdCA9ICgpID0+IHtcbiAgY29uc3QgZGlyZWN0b3J5ID0gb3duQ2dyb3VwRGlyZWN0b3J5KClcbiAgcmV0dXJuIGRpcmVjdG9yeSA9PT0gdW5kZWZpbmVkID8gdW5kZWZpbmVkIDogbmVhcmVzdFBpZHNMaW1pdChkaXJlY3RvcnkpXG59XG5jb25zdCBmaWxlV29ya2VyUGxhbiA9IGFzeW5jIChmaWxlQ291bnQpID0+IHtcbiAgY29uc3QgcHJvY2Vzc29ycyA9IE1hdGgubWF4KDEsIE1hdGgubWluKGF3YWl0IGF2YWlsYWJsZVByb2Nlc3NvcnMoKSwgZmlsZUNvdW50KSlcbiAgY29uc3QgZmlsZVRhc2tzID0gTnVtYmVyKHByb2Nlc3MuZW52Lk1PTk9DSFJPTUFUSUNfVEVTVF9GSUxFX1RBU0tTKVxuICBjb25zdCBsaW1pdCA9IG93blBpZHNMaW1pdCgpXG4gIGlmICghKGZpbGVUYXNrcyA+IDApIHx8IGxpbWl0ID09PSB1bmRlZmluZWQpIHsgcmV0dXJuIHsgd29ya2VyczogcHJvY2Vzc29ycyB9IH1cbiAgY29uc3QgYnVkZ2V0ID0gTWF0aC5mbG9vcihsaW1pdCAqIHBsYW5uZWRTaGFyZSlcbiAgcmV0dXJuIHsgd29ya2VyczogTWF0aC5tYXgoMSwgTWF0aC5taW4ocHJvY2Vzc29ycywgTWF0aC5mbG9vcihidWRnZXQgLyBmaWxlVGFza3MpKSksIGJ1ZGdldCB9XG59XG5jb25zdCBydW5UZXN0RmlsZXMgPSBhc3luYyAoZmlsZXMsIG5vZGVBcmdzKSA9PiB7XG4gIGlmIChmaWxlcy5sZW5ndGggPT09IDApIHsgdGhyb3cgbmV3IEVycm9yKCd0ZXN0IGZpbGVzIGZhaWxlZDogbm8gdGVzdCBmaWxlcyB0byBydW4nKSB9XG4gIGNvbnN0IGVudiA9IHRlc3RSdW5FbnYoKVxuICBjb25zdCBwbGFuID0gYXdhaXQgZmlsZVdvcmtlclBsYW4oZmlsZXMubGVuZ3RoKVxuICBjb25zdCBsaW1pdCA9IHBsYW4ud29ya2Vyc1xuICBpZiAocGxhbi5idWRnZXQgIT09IHVuZGVmaW5lZCkge1xuICAgIC8vIFRlbGxzIHRoZSB0ZXN0IGZpbGVzIGhvdyB3aWRlIHRoZSBydW4gaXMgYW5kIGhvdyBtYW55IHRhc2tzIGl0IG1heSBob2xkLCBzbyB0aGF0IGVhY2ggY2FuIHNpemUgd2hhdCBpdCBzdGFydHMuXG4gICAgZW52Lk1PTk9DSFJPTUFUSUNfVEVTVF9GSUxFX1dPUktFUlMgPSBTdHJpbmcobGltaXQpXG4gICAgZW52Lk1PTk9DSFJPTUFUSUNfVEVTVF9UQVNLX0JVREdFVCA9IFN0cmluZyhwbGFuLmJ1ZGdldClcbiAgfVxuICBjb25zdCBmYWlsdXJlcyA9IFtdXG4gIGNvbnN0IHJ1bm5pbmcgPSBuZXcgU2V0KClcbiAgLy8gQSBraWxsZWQgcnVuIGxlYXZlcyBubyB0ZXN0IGZpbGUgYmVoaW5kOiB0aGUgcnVubmVyIHBhc3NlcyBpdHMgZW5kIG9uIHRvIGV2ZXJ5IGZpbGUgaXQgc3RhcnRlZC5cbiAgY29uc3QgZW5kQWxsID0gKCkgPT4geyBmb3IgKGNvbnN0IHByb2Mgb2YgcnVubmluZykgeyBwcm9jLmtpbGwoJ1NJR0tJTEwnKSB9IH1cbiAgcHJvY2Vzcy5vbignZXhpdCcsIGVuZEFsbClcbiAgZm9yIChjb25zdCBzaWduYWwgb2YgWydTSUdJTlQnLCAnU0lHVEVSTScsICdTSUdIVVAnXSkge1xuICAgIHByb2Nlc3Mub25jZShzaWduYWwsICgpID0+IHsgZW5kQWxsKCk7IHByb2Nlc3Mua2lsbChwcm9jZXNzLnBpZCwgc2lnbmFsKSB9KVxuICB9XG4gIGxldCBuZXh0ID0gMFxuICBjb25zdCB3b3JrZXIgPSBhc3luYyAoKSA9PiB7XG4gICAgd2hpbGUgKG5leHQgPCBmaWxlcy5sZW5ndGgpIHtcbiAgICAgIGNvbnN0IGZpbGUgPSByZXNvbHZlVGVzdFBhdGgoZmlsZXNbbmV4dF0pXG4gICAgICBuZXh0ICs9IDFcbiAgICAgIGNvbnN0IHByb2MgPSBzcGF3bignbm9kZScsIFtyZWZ1c2VBRmlsZVRoYXRSYW5Ob1Rlc3QsIC4uLm5vZGVBcmdzLCBmaWxlXSwgeyBjd2Q6IHRlc3RGaWxlQ3dkKGZpbGUpLCBzdGRpbzogJ2luaGVyaXQnLCBlbnYgfSlcbiAgICAgIHJ1bm5pbmcuYWRkKHByb2MpXG4gICAgICBjb25zdCBbY29kZV0gPSBhd2FpdCBvbmNlKHByb2MsICdleGl0JylcbiAgICAgIHJ1bm5pbmcuZGVsZXRlKHByb2MpXG4gICAgICBpZiAoY29kZSAhPT0gMCkgeyBmYWlsdXJlcy5wdXNoKGZpbGUpIH1cbiAgICB9XG4gIH1cbiAgYXdhaXQgUHJvbWlzZS5hbGwoQXJyYXkuZnJvbSh7IGxlbmd0aDogbGltaXQgfSwgd29ya2VyKSlcbiAgaWYgKGZhaWx1cmVzLmxlbmd0aCA+IDApIHsgdGhyb3cgbmV3IEVycm9yKGB0ZXN0IGZpbGVzIGZhaWxlZDogJHtmYWlsdXJlcy5qb2luKCcsICcpfWApIH1cbn1cblxuY29uc3QgeyB3YXRjaCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmZzJylcbmNvbnN0IHsgZ2xvYiwgc3RhdCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOmZzL3Byb21pc2VzJylcbmNvbnN0IHsgcmVsYXRpdmUsIHNlcCB9ID0gYXdhaXQgaW1wb3J0KCdub2RlOnBhdGgnKVxuY29uc3Qgam9pbiA9IGpvaW5UZXN0UGF0aFxuY29uc3QgcmVzb2x2ZSA9IHJlc29sdmVUZXN0UGF0aFxuY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuY29uc3QgYWxsID0gKHByb2Nlc3MuZW52LnVzYWdlX2FsbCA/PyAnJykudHJpbSgpID09PSAndHJ1ZSdcbmNvbnN0IGFyY2hpdmVkID0gKHByb2Nlc3MuZW52LnVzYWdlX2FyY2hpdmVkID8/ICcnKS50cmltKCkgPT09ICd0cnVlJ1xuY29uc3Qgcm9vdCA9IHByb2Nlc3MuY3dkKCkgPz8gcHJvY2Vzcy5jd2QoKVxuY29uc3QgaXNJbmFjdGl2ZVRlc3QgPSAoZmlsZSkgPT4gZmlsZS5pbmNsdWRlcygnL2RlcHJlY2F0ZWQvJykgfHwgZmlsZS5zdGFydHNXaXRoKCdwYWNrYWdlLWRlcHJlY2F0ZWQvJykgfHwgZmlsZS5pbmNsdWRlcygnL3BhY2thZ2UtZGVwcmVjYXRlZC8nKSB8fCBmaWxlLnN0YXJ0c1dpdGgoJ3BhY2thZ2UtcGF1c2VkLycpIHx8IGZpbGUuaW5jbHVkZXMoJy9wYWNrYWdlLXBhdXNlZC8nKVxuXG5sZXQgZmlsZXNcbmlmIChhcmdzLmxlbmd0aCA9PT0gMCkge1xuICBmaWxlcyA9IFtdXG4gIGZvciBhd2FpdCAoY29uc3QgZmlsZSBvZiBnbG9iKCcqKi8qLnVuaXQudGVzdC50cycsIHsgY3dkOiByb290LCBleGNsdWRlOiAobmFtZSkgPT4gbmFtZS5pbmNsdWRlcygnbm9kZV9tb2R1bGVzJykgfSkpIHtcbiAgICBpZiAoIWFyY2hpdmVkICYmIGlzSW5hY3RpdmVUZXN0KGZpbGUpKSB7IGNvbnRpbnVlIH1cbiAgICBpZiAoIWFsbCAmJiBmaWxlLmluY2x1ZGVzKCcuZXhwZW5zaXZlLicpKSB7IGNvbnRpbnVlIH1cbiAgICBmaWxlcy5wdXNoKGZpbGUpXG4gIH1cbiAgaWYgKGZpbGVzLmxlbmd0aCA9PT0gMCkgeyB0aHJvdyBuZXcgRXJyb3IoJ3dhdGNoOnRlc3Q6dW5pdCBmb3VuZCBubyBtYXRjaGluZyAqLnVuaXQudGVzdC50cyBmaWxlJykgfVxufSBlbHNlIHtcbiAgZmlsZXMgPSBhcmdzLm1hcCgoZmlsZSkgPT4gcmVzb2x2ZShyb290LCBmaWxlKSlcbn1cbmNvbnN0IGluY2x1ZGVBcmNoaXZlZCA9IGFyY2hpdmVkIHx8IGZpbGVzLnNvbWUoKGZpbGUpID0+IGlzSW5hY3RpdmVUZXN0KGZpbGUuc3RhcnRzV2l0aChyb290KSA/IHJlbGF0aXZlKHJvb3QsIGZpbGUpIDogZmlsZSkpXG4vLyBPbmUgY29vcmRpbmF0b3Igd2F0Y2hlcyB0aGUgYWN0aXZlIHBhY2thZ2UgdHJlZXMgcmVjdXJzaXZlbHkgYW5kIHJlcnVucyB0aGUgc2VsZWN0ZWQgZmlsZXMgaW4gYSBib3VuZGVkIHBvb2wuXG5jb25zdCBJR05PUkVEX0RJUkVDVE9SSUVTID0gbmV3IFNldChbJy5jYWNoZScsICcuY2xhdWRlJywgJy5naXQnLCAnLnR1cmJvJywgJ2NvdmVyYWdlJywgJ2Rpc3QnLCAnbm9kZV9tb2R1bGVzJywgJ3RhcmdldCddKVxuY29uc3QgV0FUQ0hfVFJFRVMgPSBpbmNsdWRlQXJjaGl2ZWQgPyBbJ3BhY2thZ2UnLCAncGFja2FnZS1wYXVzZWQnLCAncGFja2FnZS1kZXByZWNhdGVkJ10gOiBbJ3BhY2thZ2UnXVxuY29uc3Qgd2F0Y2hUYXJnZXRzID0gW11cbmZvciAoY29uc3QgdHJlZSBvZiBXQVRDSF9UUkVFUykge1xuICBjb25zdCBkaXJlY3RvcnkgPSBqb2luKHJvb3QsIHRyZWUpXG4gIGNvbnN0IG1ldGFkYXRhID0gYXdhaXQgc3RhdChkaXJlY3RvcnksIHsgdGhyb3dJZk5vRW50cnk6IGZhbHNlIH0pXG4gIGlmIChtZXRhZGF0YT8uaXNEaXJlY3RvcnkoKSA9PT0gdHJ1ZSkgeyB3YXRjaFRhcmdldHMucHVzaCh7IGRpcmVjdG9yeSwgcmVjdXJzaXZlOiB0cnVlIH0pIH1cbn1cbmZvciAoY29uc3QgZmlsZSBvZiBmaWxlcykge1xuICBjb25zdCBhYnNvbHV0ZSA9IHJlc29sdmUocm9vdCwgZmlsZSlcbiAgY29uc3QgY292ZXJlZCA9IHdhdGNoVGFyZ2V0cy5zb21lKCh0YXJnZXQpID0+IGFic29sdXRlLnN0YXJ0c1dpdGgoYCR7dGFyZ2V0LmRpcmVjdG9yeX0ke3NlcH1gKSlcbiAgaWYgKCFjb3ZlcmVkKSB7XG4gICAgY29uc3QgZGlyZWN0b3J5ID0gZGlybmFtZShhYnNvbHV0ZSlcbiAgICBpZiAoIXdhdGNoVGFyZ2V0cy5zb21lKCh0YXJnZXQpID0+IHRhcmdldC5kaXJlY3RvcnkgPT09IGRpcmVjdG9yeSkpIHsgd2F0Y2hUYXJnZXRzLnB1c2goeyBkaXJlY3RvcnksIHJlY3Vyc2l2ZTogZmFsc2UgfSkgfVxuICB9XG59XG5jb25zdCBpc0lnbm9yZWRXYXRjaFBhdGggPSAoZmlsZW5hbWUpID0+IFN0cmluZyhmaWxlbmFtZSkuc3BsaXQoc2VwKS5zb21lKChwYXJ0KSA9PiBJR05PUkVEX0RJUkVDVE9SSUVTLmhhcyhwYXJ0KSlcbmNvbnN0IGVudmlyb25tZW50ID0gdGVzdFJ1bkVudigpXG5jb25zdCBuZWFyZXN0TWlzZVJvb3QgPSBhc3luYyAoc3RhcnQpID0+IHtcbiAgbGV0IGN1cnJlbnQgPSBzdGFydFxuICB3aGlsZSAodHJ1ZSkge1xuICAgIGlmICgoYXdhaXQgc3RhdChqb2luKGN1cnJlbnQsICdCVUlMRCcpLCB7IHRocm93SWZOb0VudHJ5OiBmYWxzZSB9KSkgIT09IHVuZGVmaW5lZCkgeyByZXR1cm4gY3VycmVudCB9XG4gICAgY29uc3QgcGFyZW50ID0gZGlybmFtZShjdXJyZW50KVxuICAgIGlmIChwYXJlbnQgPT09IGN1cnJlbnQpIHsgcmV0dXJuIHJvb3QgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxufVxuY29uc3QgcnVubmluZyA9IG5ldyBTZXQoKVxuY29uc3Qgd2F0Y2hlcnMgPSBbXVxuY29uc3Qgc2lnbmFsSGFuZGxlcnMgPSBuZXcgTWFwKClcbmxldCBkZWJvdW5jZVRpbWVyXG5sZXQgcGVuZGluZyA9IGZhbHNlXG5sZXQgcHVtcGluZyA9IGZhbHNlXG5sZXQgZ2VuZXJhdGlvbiA9IDBcbmxldCBzdG9wcGluZyA9IGZhbHNlXG5sZXQgZmluaXNoXG5jb25zdCBzaWduYWxDaGlsZCA9ICh0cmFja2VkLCBzaWduYWwpID0+IHtcbiAgY29uc3QgcGlkID0gdHJhY2tlZC5jaGlsZC5waWRcbiAgaWYgKHBpZCA9PT0gdW5kZWZpbmVkIHx8IHRyYWNrZWQuZXhpdGVkKSB7IHJldHVybiB9XG4gIGlmIChwcm9jZXNzLnBsYXRmb3JtID09PSAnd2luMzInKSB7IHRyYWNrZWQuY2hpbGQua2lsbChzaWduYWwpOyByZXR1cm4gfVxuICB0cnkgeyBwcm9jZXNzLmtpbGwoLXBpZCwgc2lnbmFsKSB9IGNhdGNoIChlcnJvcikgeyBpZiAoZXJyb3I/LmNvZGUgIT09ICdFU1JDSCcpIHsgdHJhY2tlZC5jaGlsZC5raWxsKHNpZ25hbCkgfSB9XG59XG5jb25zdCB0ZXJtaW5hdGVDaGlsZCA9ICh0cmFja2VkKSA9PiB7XG4gIHRyYWNrZWQuY2FuY2VsbGVkID0gdHJ1ZVxuICBzaWduYWxDaGlsZCh0cmFja2VkLCAnU0lHVEVSTScpXG4gIGlmICh0cmFja2VkLmtpbGxUaW1lciAhPT0gdW5kZWZpbmVkKSB7IHJldHVybiB9XG4gIHRyYWNrZWQua2lsbFRpbWVyID0gc2V0VGltZW91dCgoKSA9PiB7XG4gICAgdHJhY2tlZC5raWxsVGltZXIgPSB1bmRlZmluZWRcbiAgICBpZiAoIXRyYWNrZWQuZXhpdGVkKSB7IHNpZ25hbENoaWxkKHRyYWNrZWQsICdTSUdLSUxMJykgfVxuICB9LCAyMDAwKVxuICB0cmFja2VkLmtpbGxUaW1lci51bnJlZigpXG59XG5jb25zdCBjYW5jZWxSdW5uaW5nID0gKCkgPT4geyBmb3IgKGNvbnN0IHRyYWNrZWQgb2YgcnVubmluZykgeyB0ZXJtaW5hdGVDaGlsZCh0cmFja2VkKSB9IH1cbmNvbnN0IHJlbGVhc2VDaGlsZCA9ICh0cmFja2VkKSA9PiB7XG4gIHRyYWNrZWQuZXhpdGVkID0gdHJ1ZVxuICBpZiAodHJhY2tlZC5raWxsVGltZXIgIT09IHVuZGVmaW5lZCkgeyBjbGVhclRpbWVvdXQodHJhY2tlZC5raWxsVGltZXIpOyB0cmFja2VkLmtpbGxUaW1lciA9IHVuZGVmaW5lZCB9XG4gIHJ1bm5pbmcuZGVsZXRlKHRyYWNrZWQpXG59XG5jb25zdCBydW5PbmUgPSBhc3luYyAoZmlsZSwgcnVuR2VuZXJhdGlvbikgPT4ge1xuICBpZiAoc3RvcHBpbmcgfHwgcnVuR2VuZXJhdGlvbiAhPT0gZ2VuZXJhdGlvbikgeyByZXR1cm4gfVxuICBjb25zdCBhYnNvbHV0ZSA9IHJlc29sdmUocm9vdCwgZmlsZSlcbiAgY29uc3QgY3dkID0gYXdhaXQgbmVhcmVzdE1pc2VSb290KGRpcm5hbWUoYWJzb2x1dGUpKVxuICBpZiAoc3RvcHBpbmcgfHwgcnVuR2VuZXJhdGlvbiAhPT0gZ2VuZXJhdGlvbikgeyByZXR1cm4gfVxuICBjb25zdCBjaGlsZCA9IHNwYXduKHByb2Nlc3MuZXhlY1BhdGgsIFtyZWZ1c2VBRmlsZVRoYXRSYW5Ob1Rlc3QsIGFic29sdXRlXSwgeyBjd2QsIGVudjogZW52aXJvbm1lbnQsIHN0ZGlvOiAnaW5oZXJpdCcsIGRldGFjaGVkOiBwcm9jZXNzLnBsYXRmb3JtICE9PSAnd2luMzInIH0pXG4gIGNvbnN0IHRyYWNrZWQgPSB7IGNoaWxkLCBmaWxlLCBjYW5jZWxsZWQ6IGZhbHNlLCBleGl0ZWQ6IGZhbHNlLCBraWxsVGltZXI6IHVuZGVmaW5lZCB9XG4gIHJ1bm5pbmcuYWRkKHRyYWNrZWQpXG4gIHRyeSB7XG4gICAgYXdhaXQgb25jZShjaGlsZCwgJ2Nsb3NlJylcbiAgICBjb25zdCBjb2RlID0gY2hpbGQuZXhpdENvZGVcbiAgICBjb25zdCBzaWduYWwgPSBjaGlsZC5zaWduYWxDb2RlXG4gICAgcmVsZWFzZUNoaWxkKHRyYWNrZWQpXG4gICAgaWYgKGNvZGUgIT09IDAgJiYgIXRyYWNrZWQuY2FuY2VsbGVkICYmICFzdG9wcGluZykge1xuICAgICAgY29uc3QgcmVhc29uID0gY29kZSA9PT0gbnVsbCA/IGBzaWduYWwgJHtzaWduYWwgPz8gJ3Vua25vd24nfWAgOiBgZXhpdCBjb2RlICR7Y29kZX1gXG4gICAgICBjb25zb2xlLmVycm9yKGB3YXRjaDp0ZXN0OnVuaXQ6ICR7ZmlsZX0gZmFpbGVkICgke3JlYXNvbn0pYClcbiAgICB9XG4gIH0gY2F0Y2ggKGVycm9yKSB7XG4gICAgcmVsZWFzZUNoaWxkKHRyYWNrZWQpXG4gICAgaWYgKCF0cmFja2VkLmNhbmNlbGxlZCAmJiAhc3RvcHBpbmcpIHsgY29uc29sZS5lcnJvcihgd2F0Y2g6dGVzdDp1bml0OiAke2ZpbGV9IGNvdWxkIG5vdCBzdGFydCBvciBiZSBvYnNlcnZlZDogJHtTdHJpbmcoZXJyb3IpfWApIH1cbiAgfVxufVxuY29uc3QgcnVuU2VsZWN0ZWQgPSBhc3luYyAocnVuR2VuZXJhdGlvbikgPT4ge1xuICBjb25zdCBzZWxlY3RlZCA9IFsuLi5maWxlc11cbiAgY29uc3QgeyB3b3JrZXJzIH0gPSBhd2FpdCBmaWxlV29ya2VyUGxhbihzZWxlY3RlZC5sZW5ndGgpXG4gIGNvbnNvbGUuZXJyb3IoYHdhdGNoOnRlc3Q6dW5pdDogcnVubmluZyAke3NlbGVjdGVkLmxlbmd0aH0gdGVzdCBmaWxlKHMpYClcbiAgbGV0IG5leHQgPSAwXG4gIGNvbnN0IHdvcmtlciA9IGFzeW5jICgpID0+IHtcbiAgICB3aGlsZSAobmV4dCA8IHNlbGVjdGVkLmxlbmd0aCkge1xuICAgICAgaWYgKHN0b3BwaW5nIHx8IHJ1bkdlbmVyYXRpb24gIT09IGdlbmVyYXRpb24pIHsgcmV0dXJuIH1cbiAgICAgIGNvbnN0IGZpbGUgPSBzZWxlY3RlZFtuZXh0XVxuICAgICAgbmV4dCArPSAxXG4gICAgICBhd2FpdCBydW5PbmUoZmlsZSwgcnVuR2VuZXJhdGlvbilcbiAgICB9XG4gIH1cbiAgYXdhaXQgUHJvbWlzZS5hbGwoQXJyYXkuZnJvbSh7IGxlbmd0aDogd29ya2VycyB9LCAoKSA9PiB3b3JrZXIoKSkpXG59XG5jb25zdCBwdW1wID0gYXN5bmMgKCkgPT4ge1xuICB3aGlsZSAocGVuZGluZyAmJiAhc3RvcHBpbmcpIHtcbiAgICBwZW5kaW5nID0gZmFsc2VcbiAgICBjb25zdCBydW5HZW5lcmF0aW9uID0gZ2VuZXJhdGlvblxuICAgIGF3YWl0IHJ1blNlbGVjdGVkKHJ1bkdlbmVyYXRpb24pXG4gIH1cbiAgcHVtcGluZyA9IGZhbHNlXG59XG5jb25zdCByZXF1ZXN0UnVuID0gKGNhbmNlbEN1cnJlbnQpID0+IHtcbiAgaWYgKHN0b3BwaW5nKSB7IHJldHVybiB9XG4gIHBlbmRpbmcgPSB0cnVlXG4gIGlmIChjYW5jZWxDdXJyZW50KSB7IGdlbmVyYXRpb24gKz0gMTsgY2FuY2VsUnVubmluZygpIH1cbiAgaWYgKHB1bXBpbmcpIHsgcmV0dXJuIH1cbiAgcHVtcGluZyA9IHRydWVcbiAgdm9pZCAoYXN5bmMgKCkgPT4ge1xuICAgIHRyeSB7IGF3YWl0IHB1bXAoKSB9IGNhdGNoIChlcnJvcikgeyBjb25zb2xlLmVycm9yKGB3YXRjaDp0ZXN0OnVuaXQ6IGNvb3JkaW5hdG9yIGZhaWxlZDogJHtTdHJpbmcoZXJyb3IpfWApOyBwdW1waW5nID0gZmFsc2UgfVxuICB9KSgpXG59XG5jb25zdCBzY2hlZHVsZVJ1biA9ICgpID0+IHtcbiAgaWYgKHN0b3BwaW5nKSB7IHJldHVybiB9XG4gIGlmIChkZWJvdW5jZVRpbWVyICE9PSB1bmRlZmluZWQpIHsgY2xlYXJUaW1lb3V0KGRlYm91bmNlVGltZXIpIH1cbiAgZGVib3VuY2VUaW1lciA9IHNldFRpbWVvdXQoKCkgPT4geyBkZWJvdW5jZVRpbWVyID0gdW5kZWZpbmVkOyByZXF1ZXN0UnVuKHRydWUpIH0sIDEwMClcbn1cbmZvciAoY29uc3QgdGFyZ2V0IG9mIHdhdGNoVGFyZ2V0cykge1xuICB0cnkge1xuICAgIGNvbnN0IHdhdGNoZXIgPSB3YXRjaCh0YXJnZXQuZGlyZWN0b3J5LCB7IHJlY3Vyc2l2ZTogdGFyZ2V0LnJlY3Vyc2l2ZSB9LCAoX2V2ZW50LCBmaWxlbmFtZSkgPT4ge1xuICAgICAgaWYgKGZpbGVuYW1lICE9PSBudWxsICYmIGlzSWdub3JlZFdhdGNoUGF0aChmaWxlbmFtZSkpIHsgcmV0dXJuIH1cbiAgICAgIHNjaGVkdWxlUnVuKClcbiAgICB9KVxuICAgIHdhdGNoZXIub24oJ2Vycm9yJywgKGVycm9yKSA9PiBjb25zb2xlLmVycm9yKGB3YXRjaDp0ZXN0OnVuaXQ6IHdhdGNoZXIgZXJyb3IgaW4gJHt0YXJnZXQuZGlyZWN0b3J5fTogJHtTdHJpbmcoZXJyb3IpfWApKVxuICAgIHdhdGNoZXJzLnB1c2god2F0Y2hlcilcbiAgfSBjYXRjaCAoZXJyb3IpIHtcbiAgICBjb25zb2xlLmVycm9yKGB3YXRjaDp0ZXN0OnVuaXQ6IGNhbm5vdCB3YXRjaCAke3RhcmdldC5kaXJlY3Rvcnl9OiAke1N0cmluZyhlcnJvcil9YClcbiAgfVxufVxuY29uc3Qgc2h1dGRvd24gPSBhc3luYyAoKSA9PiB7XG4gIGlmIChzdG9wcGluZykgeyByZXR1cm4gfVxuICBzdG9wcGluZyA9IHRydWVcbiAgZ2VuZXJhdGlvbiArPSAxXG4gIGlmIChkZWJvdW5jZVRpbWVyICE9PSB1bmRlZmluZWQpIHsgY2xlYXJUaW1lb3V0KGRlYm91bmNlVGltZXIpOyBkZWJvdW5jZVRpbWVyID0gdW5kZWZpbmVkIH1cbiAgZm9yIChjb25zdCB3YXRjaGVyIG9mIHdhdGNoZXJzKSB7IHdhdGNoZXIuY2xvc2UoKSB9XG4gIHdhdGNoZXJzLmxlbmd0aCA9IDBcbiAgZm9yIChjb25zdCBbc2lnbmFsLCBoYW5kbGVyXSBvZiBzaWduYWxIYW5kbGVycykgeyBwcm9jZXNzLm9mZihzaWduYWwsIGhhbmRsZXIpIH1cbiAgc2lnbmFsSGFuZGxlcnMuY2xlYXIoKVxuICBjYW5jZWxSdW5uaW5nKClcbiAgaWYgKHJ1bm5pbmcuc2l6ZSA+IDApIHtcbiAgICBjb25zdCBjbG9zZWQgPSBQcm9taXNlLmFsbChBcnJheS5mcm9tKHJ1bm5pbmcsICh0cmFja2VkKSA9PiB0cmFja2VkLmV4aXRlZCA/IFByb21pc2UucmVzb2x2ZSgpIDogb25jZSh0cmFja2VkLmNoaWxkLCAnY2xvc2UnKS5jYXRjaCgoKSA9PiB7fSkpKVxuICAgIGNvbnN0IGdyYWNlID0gbmV3IFByb21pc2UoKHJlc29sdmVHcmFjZSkgPT4geyBjb25zdCB0aW1lciA9IHNldFRpbWVvdXQocmVzb2x2ZUdyYWNlLCAyMDAwKTsgdGltZXIudW5yZWYoKSB9KVxuICAgIGF3YWl0IFByb21pc2UucmFjZShbY2xvc2VkLCBncmFjZV0pXG4gIH1cbiAgZm9yIChjb25zdCB0cmFja2VkIG9mIHJ1bm5pbmcpIHsgaWYgKCF0cmFja2VkLmV4aXRlZCkgeyBzaWduYWxDaGlsZCh0cmFja2VkLCAnU0lHS0lMTCcpIH0gfVxuICBmaW5pc2g/LigpXG59XG5jb25zdCBzdG9wcGVkID0gbmV3IFByb21pc2UoKHJlc29sdmVTdG9wKSA9PiB7IGZpbmlzaCA9IHJlc29sdmVTdG9wIH0pXG5mb3IgKGNvbnN0IHNpZ25hbCBvZiBbJ1NJR0lOVCcsICdTSUdURVJNJywgJ1NJR0hVUCddKSB7XG4gIGNvbnN0IGhhbmRsZXIgPSAoKSA9PiB7IHZvaWQgc2h1dGRvd24oKSB9XG4gIHByb2Nlc3Mub24oc2lnbmFsLCBoYW5kbGVyKVxuICBzaWduYWxIYW5kbGVycy5zZXQoc2lnbmFsLCBoYW5kbGVyKVxufVxucmVxdWVzdFJ1bihmYWxzZSlcbmF3YWl0IHN0b3BwZWQiXQ== \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:buildAndTest
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="_buildAndTest_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":build"],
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
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_buildAndTest_step_0", ":test"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

run_shell_command(
    name="buildAndTest",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwiLS1pbnB1dC10eXBlPW1vZHVsZS10eXBlc2NyaXB0IiwiLWUiLCJcbmNvbnN0IHsgZXhpc3RzU3luYywgcmVhZEZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6ZnMnKVxuY29uc3QgeyBzcGF3blN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbmNvbnN0IHsgaXNBYnNvbHV0ZSwgam9pbiwgcmVsYXRpdmUsIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHJvb3QgPSBwcm9jZXNzLmN3ZCgpXG5jb25zdCBhcmdzID0gSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gJ1tdJylcbmNvbnN0IHJ1blBhbnRzID0gKHBhbnRzQXJncykgPT4ge1xuICBjb25zdCByZXN1bHQgPSBzcGF3blN5bmMoJ3BhbnRzJywgcGFudHNBcmdzLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgaWYgKHJlc3VsdC5lcnJvcikgdGhyb3cgcmVzdWx0LmVycm9yXG4gIHJldHVybiByZXN1bHQuc3RhdHVzID8/IDFcbn1cbmlmIChhcmdzLmxlbmd0aCA9PT0gMCkge1xuICBwcm9jZXNzLmV4aXRDb2RlID0gcnVuUGFudHMoWyctLW5vLXBhbnRzZCcsICdleHBvcnQtY29kZWdlbicsICcvLzpidWlsZCcsICcvLzpfdGVzdF9zdGVwXzMnXSlcbn0gZWxzZSB7XG4gIGNvbnN0IHRhcmdldHMgPSBhcmdzLm1hcCgoYXJnKSA9PiB7XG4gICAgY29uc3QgYWJzb2x1dGUgPSByZXNvbHZlKHJvb3QsIGFyZy5yZXBsYWNlQWxsKCdcXFxcJywgJy8nKSlcbiAgICByZXR1cm4geyBhcmcsIGFic29sdXRlLCByZWxhdGl2ZVBhdGg6IHJlbGF0aXZlKHJvb3QsIGFic29sdXRlKS5yZXBsYWNlQWxsKCdcXFxcJywgJy8nKSB9XG4gIH0pXG4gIGNvbnN0IHBhY2thZ2VQYXRocyA9IFtdXG4gIGNvbnN0IG91dHNpZGVSb290cyA9IFtdXG4gIGZvciAoY29uc3QgdGFyZ2V0IG9mIHRhcmdldHMpIHtcbiAgICBjb25zdCBpbnNpZGVSb290ID0gdGFyZ2V0LnJlbGF0aXZlUGF0aCAhPT0gJycgJiYgdGFyZ2V0LnJlbGF0aXZlUGF0aCAhPT0gJy4uJyAmJiAhdGFyZ2V0LnJlbGF0aXZlUGF0aC5zdGFydHNXaXRoKCcuLi8nKSAmJiAhaXNBYnNvbHV0ZSh0YXJnZXQucmVsYXRpdmVQYXRoKVxuICAgIGNvbnN0IHBhcnRzID0gdGFyZ2V0LnJlbGF0aXZlUGF0aC5zcGxpdCgnLycpXG4gICAgaWYgKGluc2lkZVJvb3QgJiYgcGFydHMubGVuZ3RoID49IDMgJiYgcGFydHNbMF0gPT09ICdwYWNrYWdlJyAmJiBwYXJ0c1sxXSAhPT0gJycgJiYgcGFydHNbMl0gIT09ICcnKSB7XG4gICAgICBjb25zdCBwYWNrYWdlUGF0aCA9IHBhcnRzLnNsaWNlKDAsIDMpLmpvaW4oJy8nKVxuICAgICAgaWYgKCFwYWNrYWdlUGF0aHMuaW5jbHVkZXMocGFja2FnZVBhdGgpKSBwYWNrYWdlUGF0aHMucHVzaChwYWNrYWdlUGF0aClcbiAgICB9IGVsc2Uge1xuICAgICAgb3V0c2lkZVJvb3RzLnB1c2godGFyZ2V0LnJlbGF0aXZlUGF0aCA9PT0gJycgPyB0YXJnZXQuYXJnIDogdGFyZ2V0LnJlbGF0aXZlUGF0aClcbiAgICB9XG4gIH1cbiAgaWYgKG91dHNpZGVSb290cy5sZW5ndGggPiAwKSB7XG4gICAgdGhyb3cgbmV3IEVycm9yKGBidWlsZEFuZFRlc3Q6IHRlc3QgZmlsZSBvdXRzaWRlIGFjdGl2ZSBwYWNrYWdlLyovKiByb290czogJHtvdXRzaWRlUm9vdHMuam9pbignLCAnKX0uIFBhc3MgdGVzdCBmaWxlcyB1bmRlciBwYWNrYWdlLzxjYXRlZ29yeT4vPG5hbWU+OyBmaWxlcyBvdXRzaWRlIGFjdGl2ZSByb290cyBidWlsZCBubyBwYWNrYWdlLmApXG4gIH1cbiAgY29uc3QgZmFpbHVyZXMgPSBbXVxuICBmb3IgKGNvbnN0IHBhY2thZ2VQYXRoIG9mIHBhY2thZ2VQYXRocykge1xuICAgIGNvbnN0IGJ1aWxkRmlsZSA9IGpvaW4ocm9vdCwgcGFja2FnZVBhdGgsICdCVUlMRCcpXG4gICAgaWYgKCFleGlzdHNTeW5jKGJ1aWxkRmlsZSkgfHwgIS9uYW1lPVtcIiddYnVpbGRbXCInXS91LnRlc3QocmVhZEZpbGVTeW5jKGJ1aWxkRmlsZSwgJ3V0ZjgnKSkpIGNvbnRpbnVlXG4gICAgY29uc3QgYnVpbGRUYXNrID0gYC8vJHtwYWNrYWdlUGF0aH06YnVpbGRgXG4gICAgY29uc3QgdGV4dCA9IHJlYWRGaWxlU3luYyhidWlsZEZpbGUsICd1dGY4JylcbiAgICBjb25zdCBuYW1lSW5kZXggPSB0ZXh0LnNwbGl0KCdcXG4nKS5maW5kSW5kZXgoKGxpbmUpID0+IGxpbmUgPT09IGAgICAgbmFtZT1cImJ1aWxkXCIsYCB8fCBsaW5lID09PSBgICAgIG5hbWU9J2J1aWxkJyxgKVxuICAgIGxldCBraW5kID0gJ2FkaG9jX3Rvb2wnXG4gICAgaWYgKG5hbWVJbmRleCAhPT0gLTEpIHtcbiAgICAgIGNvbnN0IGxpbmVzID0gdGV4dC5zcGxpdCgnXFxuJylcbiAgICAgIGZvciAobGV0IGluZGV4ID0gbmFtZUluZGV4OyBpbmRleCA+PSAwOyBpbmRleCAtPSAxKSB7XG4gICAgICAgIGNvbnN0IGxpbmUgPSBsaW5lc1tpbmRleF0gPz8gJydcbiAgICAgICAgaWYgKGxpbmUuc3RhcnRzV2l0aCgncnVuX3NoZWxsX2NvbW1hbmQoJykpIHsga2luZCA9ICdydW5fc2hlbGxfY29tbWFuZCc7IGJyZWFrIH1cbiAgICAgICAgaWYgKGxpbmUuc3RhcnRzV2l0aCgnYWRob2NfdG9vbCgnKSkgeyBraW5kID0gJ2FkaG9jX3Rvb2wnOyBicmVhayB9XG4gICAgICB9XG4gICAgfVxuICAgIGNvbnN0IHN0YXR1cyA9IHJ1blBhbnRzKFsnLS1uby1wYW50c2QnLCBraW5kID09PSAncnVuX3NoZWxsX2NvbW1hbmQnID8gJ3J1bicgOiAnZXhwb3J0LWNvZGVnZW4nLCBidWlsZFRhc2tdKVxuICAgIGlmIChzdGF0dXMgIT09IDApIGZhaWx1cmVzLnB1c2gobmV3IEVycm9yKGBidWlsZCBwaGFzZSBmYWlsZWQ6ICR7YnVpbGRUYXNrfWApKVxuICB9XG4gIGNvbnN0IHRlc3RSZXN1bHQgPSBzcGF3blN5bmMocHJvY2Vzcy5leGVjUGF0aCwgWydwYWNrYWdlL21vbm9yZXBvLXRhc2svY29yZS1leGVjL3NyYy9yb290LXVuaXQtdGVzdC1kaXNjb3ZlcnkudHMnLCAuLi5hcmdzXSwgeyBzdGRpbzogJ2luaGVyaXQnIH0pXG4gIGlmICh0ZXN0UmVzdWx0LmVycm9yKSBmYWlsdXJlcy5wdXNoKHRlc3RSZXN1bHQuZXJyb3IpXG4gIGVsc2UgaWYgKCh0ZXN0UmVzdWx0LnN0YXR1cyA/PyAxKSAhPT0gMCkgZmFpbHVyZXMucHVzaChuZXcgRXJyb3IoJ3Rlc3QgcGhhc2UgZmFpbGVkJykpXG4gIGlmIChmYWlsdXJlcy5sZW5ndGggPiAwKSB0aHJvdyBuZXcgQWdncmVnYXRlRXJyb3IoZmFpbHVyZXMsICdidWlsZEFuZFRlc3QgZmFpbGVkJylcbn1cbiJd \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:watch:buildAndTest
# Workspace: root task runs in the checkout
adhoc_tool(
    name="_watch.buildAndTest_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":watch.build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

adhoc_tool(
    name="_watch.buildAndTest_step_1",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\n\nconst { spawn } = await import('node:child_process')\nconst { once } = await import('node:events')\nconst { homedir } = await import('node:os')\nconst { dirname, join: joinTestPath, resolve: resolveTestPath } = await import('node:path')\nconst { chmodSync, existsSync: testPathExists, mkdirSync, readFileSync } = await import('node:fs')\nconst { existsSync: allowancePathExists } = await import('node:fs')\nconst { join: joinAllowancePath, resolve: resolveAllowancePath } = await import('node:path')\nconst findAllowanceRoot = (start) => {\n  let current = resolveAllowancePath(start)\n  while (!allowancePathExists(joinAllowancePath(current, 'pants.toml'))) {\n    const parent = resolveAllowancePath(current, '..')\n    if (parent === current) { return resolveAllowancePath(start) }\n    current = parent\n  }\n  return current\n}\nconst allowanceMonorepoRoot = findAllowanceRoot(process.cwd())\nconst allowanceModulePath = joinAllowancePath(allowanceMonorepoRoot, 'package', 'monorepo-task', 'core-exec', 'src', 'processor-allowance.ts')\nconst availableProcessors = allowancePathExists(allowanceModulePath) ? (await import(process.getBuiltinModule('node:url').pathToFileURL(allowanceModulePath).href)).availableProcessors : async () => (await import('node:os')).availableParallelism()\n\n// Every test file is started with the preload that fails one ending with status 0 without having run a test.\nconst refuseAFileThatRanNoTest = '--import=' + process.getBuiltinModule('node:url').pathToFileURL(joinAllowancePath(allowanceMonorepoRoot, 'package', 'test-harness', 'core', 'src', 'refuse-a-test-file-that-ran-no-test.ts')).href\nconst testFileCwd = (file) => {\n  let current = dirname(resolveTestPath(file))\n  while (true) {\n    if (testPathExists(joinTestPath(current, 'BUILD'))) { return current }\n    const parent = dirname(current)\n    if (parent === current) { return process.cwd() }\n    current = parent\n  }\n}\nconst testRunEnv = () => {\n  const env = { ...process.env }\n  if (env.MONOCHROMATIC_LOG_DIRECTORY !== undefined) { return env }\n  const agentScratch = joinTestPath(homedir(), 'temp', 'agent')\n  mkdirSync(agentScratch, { recursive: true, mode: 0o700 })\n  chmodSync(agentScratch, 0o700)\n  const stamp = new Date().toISOString().replaceAll(':', '-')\n  const runLogDirectory = joinTestPath(agentScratch, 'module-test-logs', `${stamp}-${process.pid}`)\n  mkdirSync(runLogDirectory, { recursive: true, mode: 0o700 })\n  env.MONOCHROMATIC_LOG_DIRECTORY = runLogDirectory\n  return env\n}\n// Optional cap on concurrent test files, for a package whose test files start many processes. A control group counts threads\n// as well as processes in `pids.max` (systemd `TasksMax=`), and a Node process holds a dozen, so the processor count alone can\n// start more files than a limit allows. The package's own task sets MONOCHROMATIC_TEST_FILE_TASKS, the tasks one test file\n// needs at the least; with it and a finite limit, at most 80 percent of the nearest limit is planned, divided by that number.\n// Without it the runner is bounded by the processors the cgroup allows alone. `String.fromCharCode(10)` below: a newline escape\n// would be consumed by TOML before JavaScript sees it.\nconst plannedShare = 0.8\n// The cgroup this process runs in, the one a scope or a container sets a run's limits on. `0::` is the cgroup v2 line: a host\n// whose cgroups are still v1 has no such line, and every limit below then answers nothing and the runner plans as it did before.\nconst ownCgroupDirectory = () => {\n  try {\n    const line = readFileSync('/proc/self/cgroup', 'utf8').split(String.fromCharCode(10)).find((entry) => entry.startsWith('0::'))\n    return line === undefined ? undefined : `/sys/fs/cgroup${line.slice(3)}`\n  } catch (error) { if (error.code !== 'ENOENT') { console.error(`Cannot read /proc/self/cgroup: ${String(error)}`) } return undefined }\n}\nconst nearestPidsLimit = (directory) => {\n  if (!directory.startsWith('/sys/fs/cgroup')) { return undefined }\n  let limit = Number.NaN\n  try { limit = Number(readFileSync(`${directory}/pids.max`, 'utf8').trim()) } catch (error) { if (error.code !== 'ENOENT') { console.error(`Cannot read ${directory}/pids.max: ${String(error)}`) } }\n  if (Number.isInteger(limit) && limit > 0) { return limit }\n  return directory === '/sys/fs/cgroup' ? undefined : nearestPidsLimit(dirname(directory))\n}\nconst ownPidsLimit = () => {\n  const directory = ownCgroupDirectory()\n  return directory === undefined ? undefined : nearestPidsLimit(directory)\n}\nconst fileWorkerPlan = async (fileCount) => {\n  const processors = Math.max(1, Math.min(await availableProcessors(), fileCount))\n  const fileTasks = Number(process.env.MONOCHROMATIC_TEST_FILE_TASKS)\n  const limit = ownPidsLimit()\n  if (!(fileTasks > 0) || limit === undefined) { return { workers: processors } }\n  const budget = Math.floor(limit * plannedShare)\n  return { workers: Math.max(1, Math.min(processors, Math.floor(budget / fileTasks))), budget }\n}\nconst runTestFiles = async (files, nodeArgs) => {\n  if (files.length === 0) { throw new Error('test files failed: no test files to run') }\n  const env = testRunEnv()\n  const plan = await fileWorkerPlan(files.length)\n  const limit = plan.workers\n  if (plan.budget !== undefined) {\n    // Tells the test files how wide the run is and how many tasks it may hold, so that each can size what it starts.\n    env.MONOCHROMATIC_TEST_FILE_WORKERS = String(limit)\n    env.MONOCHROMATIC_TEST_TASK_BUDGET = String(plan.budget)\n  }\n  const failures = []\n  const running = new Set()\n  // A killed run leaves no test file behind: the runner passes its end on to every file it started.\n  const endAll = () => { for (const proc of running) { proc.kill('SIGKILL') } }\n  process.on('exit', endAll)\n  for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {\n    process.once(signal, () => { endAll(); process.kill(process.pid, signal) })\n  }\n  let next = 0\n  const worker = async () => {\n    while (next < files.length) {\n      const file = resolveTestPath(files[next])\n      next += 1\n      const proc = spawn('node', [refuseAFileThatRanNoTest, ...nodeArgs, file], { cwd: testFileCwd(file), stdio: 'inherit', env })\n      running.add(proc)\n      const [code] = await once(proc, 'exit')\n      running.delete(proc)\n      if (code !== 0) { failures.push(file) }\n    }\n  }\n  await Promise.all(Array.from({ length: limit }, worker))\n  if (failures.length > 0) { throw new Error(`test files failed: ${failures.join(', ')}`) }\n}\n\nconst { watch } = await import('node:fs')\nconst { stat } = await import('node:fs/promises')\nconst { relative, sep } = await import('node:path')\nconst join = joinTestPath\nconst resolve = resolveTestPath\nconst args = []\nconst all = ('' ?? '').trim() === 'true'\nconst archived = ('' ?? '').trim() === 'true'\nconst root = process.cwd() ?? process.cwd()\nconst isInactiveTest = (file) => file.includes('/deprecated/') || file.startsWith('package-deprecated/') || file.includes('/package-deprecated/') || file.startsWith('package-paused/') || file.includes('/package-paused/')\n\nlet files\nif (args.length === 0) {\n  files = []\n  for (const file of await (await import('./package/test-harness/core/src/list-files-with-git.ts')).listFilesWithGit({ repositoryRoot: root, filesAskedFor: 'tracked-and-new', pathspecs: [':(glob)**/*.unit.test.ts'] })) {\n    if (!archived && isInactiveTest(file)) { continue }\n    if (!all && file.includes('.expensive.')) { continue }\n    files.push(file)\n  }\n  if (files.length === 0) { throw new Error('watch:test:unit found no matching *.unit.test.ts file') }\n} else {\n  files = args.map((file) => resolve(root, file))\n}\nconst includeArchived = archived || files.some((file) => isInactiveTest(file.startsWith(root) ? relative(root, file) : file))\n// One coordinator watches the active package trees recursively and reruns the selected files in a bounded pool.\nconst IGNORED_DIRECTORIES = new Set(['.cache', '.claude', '.git', '.turbo', 'coverage', 'dist', 'node_modules', 'target'])\nconst WATCH_TREES = includeArchived ? ['package', 'package-paused', 'package-deprecated'] : ['package']\nconst watchTargets = []\nfor (const tree of WATCH_TREES) {\n  const directory = join(root, tree)\n  const metadata = await stat(directory, { throwIfNoEntry: false })\n  if (metadata?.isDirectory() === true) { watchTargets.push({ directory, recursive: true }) }\n}\nfor (const file of files) {\n  const absolute = resolve(root, file)\n  const covered = watchTargets.some((target) => absolute.startsWith(`${target.directory}${sep}`))\n  if (!covered) {\n    const directory = dirname(absolute)\n    if (!watchTargets.some((target) => target.directory === directory)) { watchTargets.push({ directory, recursive: false }) }\n  }\n}\nconst isIgnoredWatchPath = (filename) => String(filename).split(sep).some((part) => IGNORED_DIRECTORIES.has(part))\nconst environment = testRunEnv()\nconst nearestMiseRoot = async (start) => {\n  let current = start\n  while (true) {\n    if ((await stat(join(current, 'BUILD'), { throwIfNoEntry: false })) !== undefined) { return current }\n    const parent = dirname(current)\n    if (parent === current) { return root }\n    current = parent\n  }\n}\nconst running = new Set()\nconst watchers = []\nconst signalHandlers = new Map()\nlet debounceTimer\nlet pending = false\nlet pumping = false\nlet generation = 0\nlet stopping = false\nlet finish\nconst signalChild = (tracked, signal) => {\n  const pid = tracked.child.pid\n  if (pid === undefined || tracked.exited) { return }\n  if (process.platform === 'win32') { tracked.child.kill(signal); return }\n  try { process.kill(-pid, signal) } catch (error) { if (error?.code !== 'ESRCH') { tracked.child.kill(signal) } }\n}\nconst terminateChild = (tracked) => {\n  tracked.cancelled = true\n  signalChild(tracked, 'SIGTERM')\n  if (tracked.killTimer !== undefined) { return }\n  tracked.killTimer = setTimeout(() => {\n    tracked.killTimer = undefined\n    if (!tracked.exited) { signalChild(tracked, 'SIGKILL') }\n  }, 2000)\n  tracked.killTimer.unref()\n}\nconst cancelRunning = () => { for (const tracked of running) { terminateChild(tracked) } }\nconst releaseChild = (tracked) => {\n  tracked.exited = true\n  if (tracked.killTimer !== undefined) { clearTimeout(tracked.killTimer); tracked.killTimer = undefined }\n  running.delete(tracked)\n}\nconst runOne = async (file, runGeneration) => {\n  if (stopping || runGeneration !== generation) { return }\n  const absolute = resolve(root, file)\n  const cwd = await nearestMiseRoot(dirname(absolute))\n  if (stopping || runGeneration !== generation) { return }\n  const child = spawn(process.execPath, [refuseAFileThatRanNoTest, absolute], { cwd, env: environment, stdio: 'inherit', detached: process.platform !== 'win32' })\n  const tracked = { child, file, cancelled: false, exited: false, killTimer: undefined }\n  running.add(tracked)\n  try {\n    await once(child, 'close')\n    const code = child.exitCode\n    const signal = child.signalCode\n    releaseChild(tracked)\n    if (code !== 0 && !tracked.cancelled && !stopping) {\n      const reason = code === null ? `signal ${signal ?? 'unknown'}` : `exit code ${code}`\n      console.error(`watch:test:unit: ${file} failed (${reason})`)\n    }\n  } catch (error) {\n    releaseChild(tracked)\n    if (!tracked.cancelled && !stopping) { console.error(`watch:test:unit: ${file} could not start or be observed: ${String(error)}`) }\n  }\n}\nconst runSelected = async (runGeneration) => {\n  const selected = [...files]\n  const { workers } = await fileWorkerPlan(selected.length)\n  console.error(`watch:test:unit: running ${selected.length} test file(s)`)\n  let next = 0\n  const worker = async () => {\n    while (next < selected.length) {\n      if (stopping || runGeneration !== generation) { return }\n      const file = selected[next]\n      next += 1\n      await runOne(file, runGeneration)\n    }\n  }\n  await Promise.all(Array.from({ length: workers }, () => worker()))\n}\nconst pump = async () => {\n  while (pending && !stopping) {\n    pending = false\n    const runGeneration = generation\n    await runSelected(runGeneration)\n  }\n  pumping = false\n}\nconst requestRun = (cancelCurrent) => {\n  if (stopping) { return }\n  pending = true\n  if (cancelCurrent) { generation += 1; cancelRunning() }\n  if (pumping) { return }\n  pumping = true\n  void (async () => {\n    try { await pump() } catch (error) { console.error(`watch:test:unit: coordinator failed: ${String(error)}`); pumping = false }\n  })()\n}\nconst scheduleRun = () => {\n  if (stopping) { return }\n  if (debounceTimer !== undefined) { clearTimeout(debounceTimer) }\n  debounceTimer = setTimeout(() => { debounceTimer = undefined; requestRun(true) }, 100)\n}\nfor (const target of watchTargets) {\n  try {\n    const watcher = watch(target.directory, { recursive: target.recursive }, (_event, filename) => {\n      if (filename !== null && isIgnoredWatchPath(filename)) { return }\n      scheduleRun()\n    })\n    watcher.on('error', (error) => console.error(`watch:test:unit: watcher error in ${target.directory}: ${String(error)}`))\n    watchers.push(watcher)\n  } catch (error) {\n    console.error(`watch:test:unit: cannot watch ${target.directory}: ${String(error)}`)\n  }\n}\nconst shutdown = async () => {\n  if (stopping) { return }\n  stopping = true\n  generation += 1\n  if (debounceTimer !== undefined) { clearTimeout(debounceTimer); debounceTimer = undefined }\n  for (const watcher of watchers) { watcher.close() }\n  watchers.length = 0\n  for (const [signal, handler] of signalHandlers) { process.off(signal, handler) }\n  signalHandlers.clear()\n  cancelRunning()\n  if (running.size > 0) {\n    const closed = Promise.all(Array.from(running, (tracked) => tracked.exited ? Promise.resolve() : once(tracked.child, 'close').catch(() => {})))\n    const grace = new Promise((resolveGrace) => { const timer = setTimeout(resolveGrace, 2000); timer.unref() })\n    await Promise.race([closed, grace])\n  }\n  for (const tracked of running) { if (!tracked.exited) { signalChild(tracked, 'SIGKILL') } }\n  finish?.()\n}\nconst stopped = new Promise((resolveStop) => { finish = resolveStop })\nfor (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {\n  const handler = () => { void shutdown() }\n  process.on(signal, handler)\n  signalHandlers.set(signal, handler)\n}\nrequestRun(false)\nawait stopped",
    ],
    execution_dependencies=["//:gitignore", ":_watch.buildAndTest_step_0"],
    log_output=True,
    timeout=86400,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    workdir=".",
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
)

adhoc_tool(
    name="watch.buildAndTest",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_watch.buildAndTest_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=86400,
    log_output=True,
)

# task //:lint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_lint_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        "//:gitignore",
        "//package/advisor/claude-code-mcp:lint",
        "//package/advisor/core:lint",
        "//package/advisor/dsh-plugin:lint",
        "//package/advisor/evidence-size:lint",
        "//package/advisor/pi-plugin:lint",
        "//package/advisor/reviewer-prompt:lint",
        "//package/agent-harness-shared/config-file:lint",
        "//package/agent-harness-shared/current-time-context:lint",
        "//package/agent-harness-shared/model-selection:lint",
        "//package/agent-harness-shared/neuralwatt-listing:lint",
        "//package/agent-harness-shared/qwen-token-plan-individual-listing:lint",
        "//package/agent-harness-shared/session-discovery:lint",
        "//package/agent-harness-shared/shell-command-analyzer:lint",
        "//package/agent-harness-shared/terminal-title:lint",
        "//package/agent-harness-shared/text-scan:lint",
        "//package/agent-harness-shared/truncate:lint",
        "//package/agent-harness-shared/usage-projection:lint",
        "//package/android-exempt-unused/cli:lint",
        "//package/array-at/core:lint",
        "//package/async-iter/core:lint",
        "//package/async-prompt/cli:lint",
        "//package/async-time/core:lint",
        "//package/audio-decode/aac:lint",
        "//package/audio-decode/mp3:lint",
        "//package/audio-file-facts/core-rust:lint",
        "//package/backup-path/cli:lint",
        "//package/before-enter/cli:lint",
        "//package/browser-selector/desktop-app:lint",
        "//package/browser-selector/shared-by-client-and-server:lint",
        "//package/connection-between-a-client-and-its-server/core-rust:lint",
        "//package/browserslist/core-rust:lint",
        "//package/cachyos-image/core:lint",
        "//package/cargo-build-folder-copy/core-rust:lint",
        "//package/git-policy-test-fixtures/core-rust:lint",
        "//package/quoting-a-word-for-every-shell/core-rust:lint",
        "//package/waits-logs-and-checksums/core-rust:lint",
        "//package/cargo-shadow/cli:lint",
        "//package/catalog-specifier/core-rust:lint",
        "//package/caught-value/core:lint",
        "//package/third-party-notices/core:lint",
        "//package/chromapm/cli:lint",
        "//package/claude-code-plugin/bash-output-filter:lint",
        "//package/claude-code-plugin/claude-spawn:lint",
        "//package/claude-code-plugin/correction-reminder:lint",
        "//package/claude-code-plugin/guardrail:lint",
        "//package/claude-code-plugin/hooks-answered-by-one-service:lint",
        "//package/claude-code-plugin/hook-type:lint",
        "//package/claude-code-plugin/prompt-time:lint",
        "//package/claude-code-plugin/session-start-housekeeping:lint",
        "//package/claude-code-plugin/session-transcript:lint",
        "//package/claude-code-plugin/source:lint",
        "//package/claude-code-plugin/statusline:lint",
        "//package/claude-code-plugin/stop-reminder:lint",
        "//package/claude-code-plugin/terminal-title:lint",
        "//package/claude-cpu-cap/daemon:lint",
        "//package/cloudflare-worker/rand:lint",
        "//package/codex-plugin/bash-limit:lint",
        "//package/common-folder/core-rust:lint",
        "//package/disk-stored-names/core-rust:lint",
        "//package/opened-files/core-rust:lint",
        "//package/config/dprint:lint",
        "//package/config/flatpak-r2-worker:lint",
        "//package/config/r2-bucket-worker-support:lint",
        "//package/config/lfs-r2-worker:lint",
        "//package/config/opensnitch-ebpf-module-rebuild:lint",
        "//package/config/oxlint:lint",
        "//package/config/pnpr:lint",
        "//package/config/rolldown:lint",
        "//package/config/sudo-request-notice:lint",
        "//package/config/tofu:lint",
        "//package/config/typescript:lint",
        "//package/const/core:lint",
        "//package/container-limit/core:lint",
        "//package/cpu-temperature/cli:lint",
        "//package/crate-release/cli:lint",
        "//package/css/cli:lint",
        "//package/css/core-edit.bench:lint",
        "//package/css/core-edit.conformance:lint",
        "//package/css/core-edit.fuzz:lint",
        "//package/css/core-edit:lint",
        "//package/dependency-catalog/cli-cube:lint",
        "//package/dependency-catalog/cli-tighten.matrix:lint",
        "//package/dependency-catalog/cli-tighten:lint",
        "//package/dependency-catalog/core-native:lint",
        "//package/dependency-catalog/core-pnpm:lint",
        "//package/dependency-catalog/core-rust:lint",
        "//package/dependent-version-bump-check/core-rust:lint",
        "//package/deps-update/cli:lint",
        "//package/desktop-notification/c-library:lint",
        "//package/desktop-notification/core:lint",
        "//package/disposable-test-folders/core-rust:lint",
        "//package/drive-answer/core-rust:lint",
        "//package/drive-unmount-notice/core-rust:lint",
        "//package/dom/core:lint",
        "//package/done/app:lint",
        "//package/doodle-widget/app:lint",
        "//package/download-retry/core:lint",
        "//package/dsh-plugin/neuralwatt:lint",
        "//package/dsh-plugin/qwen-token-plan-individual:lint",
        "//package/duplicate-prose/cli:lint",
        "//package/env-local-json/core:lint",
        "//package/environment/checkout-folders-on-search-path:lint",
        "//package/figma/kiwi:lint",
        "//package/figma/to-penpot:lint",
        "//package/file-enforcer/cli:lint",
        "//package/file-enforcer/core-rust:lint",
        "//package/debounced-folder-watch/core-rust:lint",
        "//package/file-read-ahead/core-rust:lint",
        "//package/sound-engine/core-rust:lint",
        "//package/find-many-included-strings/core:lint",
        "//package/firewall/ivpn-ipv6-rule-repair:lint",
        "//package/fix-packages-after-copying-a-folder/core-rust:lint",
        "//package/folder-variables/cli:lint",
        "//package/forbidden-strings/cli:lint",
        "//package/forbidden-strings/core.bench:lint",
        "//package/forbidden-strings/core.fuzz:lint",
        "//package/forbidden-strings/core:lint",
        "//package/fs-id/c-library:lint",
        "//package/fs-id/cli:lint",
        "//package/fs-id/core-rust:lint",
        "//package/fs-id/core:lint",
        "//package/fs-path/core:lint",
        "//package/fs-path/tool-folders:lint",
        "//package/fs-path/tool-folders-rust:lint",
        "//package/function-arity/core:lint",
        "//package/fuzz/coverage-gate:lint",
        "//package/fy/cli-rust:lint",
        "//package/fy/cli:lint",
        "//package/garage-file-sync/linux-client:lint",
        "//package/git-clone-size/cli:lint",
        "//package/git-executable/core:lint",
        "//package/git-policy/cli.fuzz:lint",
        "//package/git-policy/cli:lint",
        "//package/hardware-error/watch:lint",
        "//package/hidden-kwin-session/starting-a-program-in-a-test-rust:lint",
        "//package/hyperscript/core:lint",
        "//package/i18n-compose/core:lint",
        "//package/ide/app:lint",
        "//package/imitated-storage/core:lint",
        "//package/installing-a-user-unit/core-rust:lint",
        "//package/installing-a-user-unit/core-ts:lint",
        "//package/intellij-plugin/islands-black:lint",
        "//package/jsonc-edit/core-rust:lint",
        "//package/jsonc-edit/core-ts.bench:lint",
        "//package/jsonc-edit/core-ts.conformance:lint",
        "//package/jsonc-edit/core-ts.fuzz:lint",
        "//package/jsonc-edit/core-ts:lint",
        "//package/kv-store/core:lint",
        "//package/kv-store/memoize:lint",
        "//package/kwin/key-helper:lint",
        "//package/linter/kotlin:lint",
        "//package/linter/monochromatic-lint-closure:lint",
        "//package/linter/monochromatic-lint:lint",
        "//package/llm/image-diff:lint",
        "//package/llm/llm-type:lint",
        "//package/llm/token-count:lint",
        "//package/logger/core.fuzz:lint",
        "//package/logger/core:lint",
        "//package/mcp/mvm:lint",
        "//package/mcp/stdio:lint",
        "//package/monorepo-task/core-exec:lint",
        "//package/music-player/android-app/uniffi-bindgen:lint",
        "//package/mounted-volumes/core-rust:lint",
        "//package/music-player/android-app:lint",
        "//package/music-player/design:lint",
        "//package/music-player/desktop-app:lint",
        "//package/music-player/desktop-e2e:lint",
        "//package/music-player/readme-gallery:lint",
        "//package/music-player/folder-rail:lint",
        "//package/music-player/license-notice-blocks:lint",
        "//package/music-player/row-templates:lint",
        "//package/music-player/play-queue:lint",
        "//package/music-player/play-session:lint",
        "//package/music-player/theme-roles:lint",
        "//package/music-player/search-core:lint",
        "//package/music-player/truepeak-core.bench:lint",
        "//package/music-player/truepeak-core:lint",
        "//package/mutation-test/cli-cargo-mutants:lint",
        "//package/mutation-test/cli-unused-export:lint",
        "//package/mutation-test/cli.fixture:lint",
        "//package/mutation-test/cli:lint",
        "//package/mvm/cli-rust:lint",
        "//package/mvm/cli:lint",
        "//package/mvm/guest-name:lint",
        "//package/mvm/dev-tools-recipe:lint",
        "//package/mvm/machine-traces:lint",
        "//package/named-error/core:lint",
        "//package/nearest-vectors/core-rust:lint",
        "//package/nested-wayland-session/cli:lint",
        "//package/no-shadow-starts-a-shadow/core-rust:lint",
        "//package/nested-wayland-session/starting-a-program-in-a-test-rust:lint",
        "//package/null-record/core:lint",
        "//package/numeric-format/core:lint",
        "//package/observable/core:lint",
        "//package/old-leftover-removal/core-rust:lint",
        "//package/open-code-review-issue/cli:lint",
        "//package/or-throw/core:lint",
        "//package/ownership-marker/foreign-borrowed:lint",
        "//package/oxlint-plugin/no-restricted-syntax:lint",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:lint",
        "//package/oxlint-plugin/shared:lint",
        "//package/oxlint-plugin/stylistic:lint",
        "//package/oxlint-plugin/test-import:lint",
        "//package/oxlint-plugin/test-support:lint",
        "//package/oxlint-plugin/tsdoc:lint",
        "//package/page-weight/cli:lint",
        "//package/parallel-work-within-a-budget/core-rust:lint",
        "//package/pattern-for-the-whole-text/core-rust:lint",
        "//package/pi-plugin/agent-settled-notification:lint",
        "//package/pi-plugin/ask-user-question:lint",
        "//package/pi-plugin/bash-poke:lint",
        "//package/pi-plugin/current-time-context:lint",
        "//package/pi-plugin/goal:lint",
        "//package/pi-plugin/guardrail:lint",
        "//package/pi-plugin/model-retirement:lint",
        "//package/pi-plugin/neuralwatt:lint",
        "//package/pi-plugin/openai-fast:lint",
        "//package/pi-plugin/openference:lint",
        "//package/computer-load/core:lint",
        "//package/pi-plugin/qwen-token-plan-individual:lint",
        "//package/pi-plugin/rate-limit-fallback:lint",
        "//package/pi-plugin/refresh-before-load:lint",
        "//package/pi-plugin/spawn:lint",
        "//package/pi-plugin/statusline:lint",
        "//package/pi-plugin/terminal-title:lint",
        "//package/pi-plugin/thinking-default:lint",
        "//package/pi-shared/extension-verification:lint",
        "//package/pi-shared/model-pool:lint",
        "//package/pi-shared/model-review:lint",
        "//package/pi-shared/subagent-driver:lint",
        "//package/pipe/core:lint",
        "//package/plasma/systemtray-two-rows:lint",
        "//package/pnpm-override/shim-katex:lint",
        "//package/pnpm-override/shim-node-domexception:lint",
        "//package/pnpm-override/shim-proper-lockfile:lint",
        "//package/pnpm-override/shim-readable-stream:lint",
        "//package/pnpm-override/shim-ungap-structured-clone:lint",
        "//package/pnpm-override/stub-silent:lint",
        "//package/pnpm-override/stub-throwing:lint",
        "//package/pnpm-shadow/cli:lint",
        "//package/podman-shadow/cli:lint",
        "//package/putting-a-hook-into-every-shell/core-rust:lint",
        "//package/reading-a-shells-screen/core-rust:lint",
        "//package/repository-link/check:lint",
        "//package/repository-move/cli:lint",
        "//package/rgffplay/cli:lint",
        "//package/rss/app:lint",
        "//package/scratch/parent:lint",
        "//package/search-fetch/cli:lint",
        "//package/search-fetch/core:lint",
        "//package/search-fetch/mcp:lint",
        "//package/search-fetch/pi-plugin:lint",
        "//package/search-shadow/cli:lint",
        "//package/shell-argument/core:lint",
        "//package/rewrite-template/core-rust:lint",
        "//package/speed-comparison-in-turns/core-rust:lint",
        "//package/ssg/aquati.cat:lint",
        "//package/server-life/core-rust:lint",
        "//package/starting-and-watching-programs/core-rust:lint",
        "//package/syllable-break-demo/app:lint",
        "//package/system-monitor/app:lint",
        "//package/system-monitor/core-rust:lint",
        "//package/terminal-exec/cli:lint",
        "//package/terminal-recording/bash-command-colors:lint",
        "//package/terminal-recording/player-page:lint",
        "//package/terminal-recording/readme-images:lint",
        "//package/terminal-recording/recorder:lint",
        "//package/terminal-recording/windows-desktop-video:lint",
        "//package/test-fixture/data-sequence:lint",
        "//package/test-fixture/oxlint-tsdoc:lint",
        "//package/test-harness/core-diagnostic:lint",
        "//package/test-harness/core-expect:lint",
        "//package/test-harness/core-matrix:lint",
        "//package/test-harness/core-sandbox:lint",
        "//package/test-harness/core:lint",
        "//package/throws/core:lint",
        "//package/toml-edit/core.conformance:lint",
        "//package/toml-edit/core.fuzz:lint",
        "//package/toml-edit/core:lint",
        "//package/type-guard/core:lint",
        "//package/typeface/aquaticat:lint",
        "//package/upstream-fork/conf.fuzz:lint",
        "//package/upstream-fork/conf:lint",
        "//package/upstream-fork/deepmerge-ts.fuzz:lint",
        "//package/upstream-fork/make-asynchronous.fuzz:lint",
        "//package/upstream-fork/make-asynchronous:lint",
        "//package/upstream-fork/matcher.fuzz:lint",
        "//package/upstream-fork/matcher:lint",
        "//package/upstream-fork/p-limit.fuzz:lint",
        "//package/upstream-fork/p-limit:lint",
        "//package/upstream-fork/p-map.fuzz:lint",
        "//package/upstream-fork/p-map:lint",
        "//package/upstream-fork/p-memoize.fuzz:lint",
        "//package/upstream-fork/p-memoize:lint",
        "//package/upstream-fork/pify.fuzz:lint",
        "//package/upstream-fork/pify:lint",
        "//package/upstream-fork/quick-lru.fuzz:lint",
        "//package/upstream-fork/quick-lru:lint",
        "//package/waiting-in-tests/core-rust:lint",
        "//package/wc/app:lint",
        "//package/wg/cli-allowedips:lint",
        "//package/wg/cli-quicker-exempt:lint",
        "//package/wg/cli-quicker:lint",
        "//package/wg/core-allowedips:lint",
        "//package/windows-firewall/command-app:lint",
        "//package/windows-firewall/pop-up-app:lint",
        "//package/windows-firewall/rule-core-rust:lint",
        "//package/windows-firewall/service-app:lint",
        "//package/windows-firewall/service-messages-rust:lint",
        "//package/windows-firewall/windows-access-rust:lint",
        "//package/xml-edit/core-rust:lint",
        "//package/zfs/request-to-openzfs-kernel-device:lint",
        "//package/zip-writer/core:lint",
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
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_2",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'lint-monochromatic-lint', [])",
    ],
    execution_dependencies=["//:gitignore", ":_lint_step_0"],
    log_output=True,
    timeout=900,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    workdir=".",
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
)

adhoc_tool(
    name="_lint_step_3",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\n\nimport { existsSync, readdirSync, readFileSync } from 'node:fs';\nimport { join, resolve } from 'node:path';\nimport { parse } from 'yaml';\n\nconst ALLOWED_KEYS = new Set([\n  'name',\n  'description',\n  'license',\n  'compatibility',\n  'metadata',\n  'allowed-tools',\n  'owner',\n  'tags',\n  'disable-model-invocation',\n]);\nconst NAME_PATTERN = /^[a-z0-9]+(-[a-z0-9]+)*$/u;\n\nconst passedRoots = [];\nconst roots = passedRoots.length > 0 ? passedRoots : ['.agents/skills'];\nconst problems = [];\nconst warnings = [];\nlet checked = 0;\n\nfor (const root of roots) {\n  const rootDir = resolve(root);\n  if (!existsSync(rootDir)) {\n    problems.push(`${root}: no such skill root`);\n    continue;\n  }\n  for (const entry of readdirSync(rootDir, { withFileTypes: true })) {\n    if (!entry.isDirectory()) continue;\n    const file = join(rootDir, entry.name, 'SKILL.md');\n    if (!existsSync(file)) continue;\n    checked += 1;\n    const text = readFileSync(file, 'utf8');\n    const block = /^---\\r?\\n([\\s\\S]*?)\\r?\\n---/u.exec(text);\n    if (block === null) {\n      problems.push(`${file}: no closed --- frontmatter block`);\n      continue;\n    }\n    let data;\n    try {\n      data = parse(block[1]);\n    } catch (error) {\n      problems.push(`${file}: ${error.code ?? error.name}: ${String(error.message).split('\\n')[0]}`);\n      continue;\n    }\n    if (data === null || typeof data !== 'object' || Array.isArray(data)) {\n      problems.push(`${file}: frontmatter is not a mapping`);\n      continue;\n    }\n    const name = data.name;\n    const description = data.description;\n    if (typeof name !== 'string' || name.length === 0) {\n      problems.push(`${file}: missing name`);\n    } else {\n      if (!NAME_PATTERN.test(name)) problems.push(`${file}: name ${name} is not kebab-case`);\n      if (name.length > 64) problems.push(`${file}: name is ${name.length} characters (max 64)`);\n      if (name !== entry.name) {\n        problems.push(`${file}: name ${name} does not match directory ${entry.name}`);\n      }\n    }\n    if (typeof description !== 'string' || description.length === 0) {\n      problems.push(`${file}: missing description`);\n    } else if (description.length > 1024) {\n      problems.push(`${file}: description is ${description.length} characters (max 1024)`);\n    }\n    for (const key of Object.keys(data)) {\n      if (!ALLOWED_KEYS.has(key)) warnings.push(`${file}: unknown frontmatter key ${key}`);\n    }\n  }\n}\n\nfor (const problem of problems) console.error(problem);\nfor (const warning of warnings) console.error(`warning: ${warning}`);\nconsole.log(\n  `lint:skills: ${checked} SKILL.md files checked, ${problems.length} problems, ${warnings.length} warnings`,\n);\nif (problems.length > 0) process.exitCode = 1;",
    ],
    execution_dependencies=["//:gitignore", ":_lint_step_2"],
    log_output=True,
    timeout=900,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    workdir=".",
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
)

adhoc_tool(
    name="_lint_step_4",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'lint-agents-rules', [])",
    ],
    execution_dependencies=["//:gitignore", ":_lint_step_3"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_5",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nimport { readFileSync } from 'node:fs';\n\nconst RECORD = 'doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md';\nconst ANSWERS = 'doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md';\nconst FORCED = 'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/';\n\nconst AMENDED = [\n  {\n    heading: '### How much a forced removal ends in another mount namespace',\n    rule: 'It never falls back to ending every task of the namespace.',\n    answers: [\n      {\n        lines: '1100-1101',\n        quoted:\n          \"the processes of a locked mount namespace that is not the person's own service are ended, which frees the copy;\",\n      },\n    ],\n    release: {\n      place: FORCED + 'holder_endings.rs:336',\n      file: FORCED + 'holder_endings.rs',\n      first: 336,\n      last: 336,\n      shows: 'ending: Ending::EndBlockersThenUnmount,',\n    },\n  },\n  {\n    heading: '### Which processes a forced removal never ends',\n    rule:\n      \"a forced removal never ends the caller's session or any ancestor of the command up to the first process, and refuses, naming it, when one of them holds the clone; and it refuses `--force` outright when the command's parent is the service manager, telling the person to run the removal as a child of the process that wants it.\",\n    answers: [\n      {\n        lines: '302-303',\n        quoted: 'Two force does everything. One force - you pick.',\n      },\n      {\n        lines: '325-328',\n        quoted:\n          \"force also ends processes of your own session and the command's own ancestors when they hold the clone, and is accepted under the service manager. The command can then end the shell it runs in before it has finished, leaving a destruction plan for the next run.\",\n      },\n    ],\n    release: {\n      place: FORCED + 'the_never_end_set.rs:14',\n      file: FORCED + 'the_never_end_set.rs',\n      first: 14,\n      last: 14,\n      shows: \"The set is the requester's own unit and not the command's session or its ancestors:\",\n    },\n  },\n];\n\nconst problems = [];\nconst contents = new Map();\n\nfunction textOf(file) {\n  if (!contents.has(file)) {\n    try {\n      contents.set(file, readFileSync(file, 'utf8'));\n    } catch (error) {\n      problems.push(`${file}: cannot be read, so nothing this task holds about it is checked (${error.message})`);\n      contents.set(file, '');\n    }\n  }\n  return contents.get(file);\n}\n\nfunction wordOf(text) {\n  const stripped = text\n    .split('\\n')\n    .map((line) => line.replace(/^ {1,4}/u, '').replace(/^> ?/u, '').replace(/^\\/\\/! ?/u, ''));\n  return stripped.join(' ').split(/\\s+/u).join(' ').trim();\n}\n\nfunction linesHold(file, lines, expected) {\n  const parts = lines.split('-').map((part) => Number(part));\n  const last = parts.length > 1 ? parts[1] : parts[0];\n  const held = textOf(file)\n    .split('\\n')\n    .slice(parts[0] - 1, last)\n    .join('\\n');\n  if (held.length === 0) return false;\n  return wordOf(held).includes(wordOf(expected));\n}\n\nfunction sectionOf(record, heading) {\n  const first = record.indexOf(heading);\n  if (first < 0) return undefined;\n  if (record.indexOf(heading, first + 1) >= 0) return undefined;\n  const after = record.slice(first + heading.length);\n  const next = after.search(/\\n#{2,3} /u);\n  return next < 0 ? after : after.slice(0, next);\n}\n\nconst record = textOf(RECORD);\nlet found = 0;\nfor (const amended of AMENDED) {\n  const section = sectionOf(record, amended.heading);\n  if (section === undefined) {\n    problems.push(`${RECORD}: no single section headed \"${amended.heading}\", so its rule and the note beside it cannot be found`);\n    continue;\n  }\n  const paragraphs = section\n    .split(/\\n\\r?\\n/u)\n    .map((paragraph) => paragraph.trim())\n    .filter((paragraph) => paragraph.length > 0);\n  const wanted = wordOf(amended.rule);\n  const at = paragraphs.findIndex((paragraph) => wordOf(paragraph).includes(wanted));\n  if (at < 0) {\n    problems.push(`${RECORD}: section \"${amended.heading}\" no longer states its rule word for word, so this task cannot tell what a note beside it amends (expected: \"${amended.rule}\")`);\n    continue;\n  }\n  found += 1;\n  const note = wordOf(paragraphs.slice(at + 1).join('\\n\\n'));\n  for (const answer of amended.answers) {\n    const place = `${ANSWERS}:${answer.lines}`;\n    if (!note.includes(place)) {\n      problems.push(`${RECORD}: the note after the rule of section \"${amended.heading}\" names no ${place}, which is the owner's answer that changed it`);\n    }\n    if (!note.includes(wordOf(answer.quoted))) {\n      problems.push(`${RECORD}: the note after the rule of section \"${amended.heading}\" quotes none of the words of ${place}, which a reader needs verbatim (\"${answer.quoted}\")`);\n    }\n    if (!linesHold(ANSWERS, answer.lines, answer.quoted)) {\n      problems.push(`${place} no longer holds the words the note quotes (\"${answer.quoted}\"), so the note would misquote the owner`);\n    }\n  }\n  const release = amended.release;\n  if (!note.includes(release.place)) {\n    problems.push(`${RECORD}: the note after the rule of section \"${amended.heading}\" names no ${release.place}, which is the release line that shows what the build does`);\n  }\n  if (!linesHold(release.file, `${release.first}-${release.last}`, release.shows)) {\n    problems.push(`${release.place} no longer holds \"${release.shows}\", so the note beside the rule is a claim about a line the build does not write`);\n  }\n}\n\nfor (const problem of problems) console.error(problem);\nconst summary = `lint:forced-removal-record-amendments: ${AMENDED.length} amended rules, ${found} found word for word, ${problems.length} problems`;\n// A failing run says its own summary on the same stream as its findings, so a log holding both\n// streams in one file reads in one order rather than the summary standing among its findings.\nif (problems.length > 0 || AMENDED.length === 0) {\n  console.error(summary);\n  process.exitCode = 1;\n} else {\n  console.log(summary);\n}",
    ],
    execution_dependencies=["//:gitignore", ":_lint_step_4"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_6",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nimport { execFileSync } from 'node:child_process';\nimport { existsSync, readFileSync, statSync } from 'node:fs';\n\nconst LEGACY_NAME_CARRIERS = new Set([]);\n\nconst OLD_NAMES = /toolchain-(?:bin|launchers)|\\.cache\\/toolchain-daily-update/u;\n\nfunction isDatedRecord(path) {\n  if (path.startsWith('doc/') && !path.startsWith('doc/runbook/')) return true;\n  if (path === 'doc/runbook/publish-crate-first-time.md') return true;\n  if (/^package\\/[^/]+\\/[^/]+\\/doc\\//u.test(path) && !path.endsWith('/rules-every-pi-brief-carries.md')) return true;\n  if (path.startsWith('package-paused/') && path.includes('/doc/')) return true;\n  if (path.includes('/SURVEY.')) return true;\n  if (path.startsWith('package/git-policy/cli/src/merge/word_merge_corpus/')) return true;\n  if (path === 'chromapm.plan.jsonc') return true;\n  return false;\n}\n\nconst listed = execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }).split('\\0').filter(Boolean);\nconst problems = [];\nfor (const path of listed) {\n  if (LEGACY_NAME_CARRIERS.has(path) || isDatedRecord(path) || (path.startsWith('.config/') && path.endsWith('/conf.d/20-env.toml'))) continue;\n  if (!existsSync(path)) continue;\n  if (!statSync(path).isFile()) continue;\n  const text = readFileSync(path, 'utf8');\n  if (text.includes('\\0')) continue;\n  const lines = text.split('\\n');\n  for (let index = 0; index < lines.length; index += 1) {\n    if (OLD_NAMES.test(lines[index])) {\n      problems.push(`${path}:${index + 1}: names an old .cache/toolchain-* folder: ${lines[index].trim()}`);\n    }\n  }\n}\n\nfor (const problem of problems) console.error(problem);\nconst summary = `lint:chromapm-cache-folder-names: ${listed.length} tracked files checked, ${problems.length} lines name an old folder`;\nif (problems.length > 0) {\n  console.error(summary);\n  process.exitCode = 1;\n} else {\n  console.log(summary);\n}",
    ],
    execution_dependencies=["//:gitignore", ":_lint_step_5"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "USER",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_lint_step_6", ":lint.pnpm-overrides"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
    ],
    timeout=900,
    log_output=True,
)

# task //:lint:oxlint
# Workspace: root task runs in the checkout
adhoc_tool(
    name="lint.oxlint",
    runnable="//:oxlint",
    args=[],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:fetch:rust-dependencies
# Workspace: root task runs in the checkout
run_shell_command(
    name="fetch.rust-dependencies",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W3sibmFtZSI6Imhvc3Rfb25seSIsImtpbmQiOiJib29sZWFuIn1dLCJwb3NpdGlvbmFscyI6W3sibmFtZSI6ImRpcmVjdG9yaWVzIiwidmFyaWFkaWMiOnRydWUsInJlcXVpcmVkIjpmYWxzZX1dfQ== WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbmNvbnN0IGhvc3RPbmx5RmxhZyA9ICctLWhvc3Qtb25seSdcbmNvbnN0IHJlcXVlc3RlZFdvcmRzID0gSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9kaXJlY3Rvcmllc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuLy8gdGhlIHVzYWdlIHBhcnNlciBsaWZ0cyBhIGRlY2xhcmVkIGZsYWcgaW50byB1c2FnZV9ob3N0X29ubHksIGFuZCBwYXN0ZXMgdGhlIHdvcmRzIGludG8gdGhlIHNjcmlwdCBpbnN0ZWFkIHdoZW4gaXRcbi8vIGJ5cGFzc2VzIHRoYXQgcGFyc2VyLCBzbyBib3RoIGFyZSByZWFkLiBFaXRoZXIgd2F5IHRoZSBmbGFnIGlzIHN0cnVjayBvdXQgb2YgdGhlIGRpcmVjdG9yeSBsaXN0OiByZWFkIGFzIGEgZGlyZWN0b3J5XG4vLyBpdCB3b3VsZCBiZSBmZXRjaGVkIGFzIGAtLWhvc3Qtb25seS9DYXJnby50b21sYCwgd2hpY2ggbm8gcGFja2FnZSBoYXMuXG5jb25zdCBob3N0T25seSA9IChwcm9jZXNzLmVudi51c2FnZV9ob3N0X29ubHkgPz8gJycpLnRyaW0oKSA9PT0gJ3RydWUnIHx8IHJlcXVlc3RlZFdvcmRzLmluY2x1ZGVzKGhvc3RPbmx5RmxhZylcbmNvbnN0IHJlcXVlc3RlZCA9IHJlcXVlc3RlZFdvcmRzLmZpbHRlcigod29yZCkgPT4gd29yZCAhPT0gaG9zdE9ubHlGbGFnKVxucnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdmZXRjaC1ydXN0LWRlcGVuZGVuY2llcy10aGF0LWFyZS1taXNzaW5nJywgW1xuICAuLi4oaG9zdE9ubHkgPyBbaG9zdE9ubHlGbGFnXSA6IFtdKSxcbiAgLi4ucmVxdWVzdGVkLFxuXSkiXQ== \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:lint:monochromatic-lint
# Workspace: root task runs in the checkout
run_shell_command(
    name="lint.monochromatic-lint",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJjb25zdCB7IGV4aXN0c1N5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpmcycpXG5jb25zdCB7IGpvaW4sIHJlc29sdmUgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpwYXRoJylcbmNvbnN0IHsgZXhlY0ZpbGVTeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6Y2hpbGRfcHJvY2VzcycpXG5jb25zdCBmaW5kTW9ub3JlcG9Sb290ID0gKHN0YXJ0KSA9PiB7XG4gIGxldCBjdXJyZW50ID0gcmVzb2x2ZShzdGFydClcbiAgd2hpbGUgKCFleGlzdHNTeW5jKGpvaW4oY3VycmVudCwgJ3BhbnRzLnRvbWwnKSkpIHtcbiAgICBjb25zdCBwYXJlbnQgPSByZXNvbHZlKGN1cnJlbnQsICcuLicpXG4gICAgaWYgKHBhcmVudCA9PT0gY3VycmVudCkgeyByZXR1cm4gcmVzb2x2ZShzdGFydCkgfVxuICAgIGN1cnJlbnQgPSBwYXJlbnRcbiAgfVxuICByZXR1cm4gY3VycmVudFxufVxuY29uc3QgbW9ub3JlcG9Sb290ID0gZmluZE1vbm9yZXBvUm9vdChwcm9jZXNzLmN3ZCgpKVxuY29uc3QgcnVuV29ya3NwYWNlTm9kZSA9IChwYWNrYWdlUGF0aCwgZW50cnlOYW1lLCBlbnRyeUFyZ3MpID0+IHtcbiAgY29uc3QgcGFja2FnZVJvb3QgPSBqb2luKG1vbm9yZXBvUm9vdCwgcGFja2FnZVBhdGgpXG4gIGNvbnN0IGJ1aWx0ID0gam9pbihwYWNrYWdlUm9vdCwgJ2Rpc3QnLCAnZmluYWwnLCAnbm9kZScsIGVudHJ5TmFtZSArICcubWpzJylcbiAgY29uc3Qgc291cmNlID0gam9pbihwYWNrYWdlUm9vdCwgJ3NyYycsIGVudHJ5TmFtZSArICcudHMnKVxuICBjb25zdCBlbnRyeSA9IGV4aXN0c1N5bmMoYnVpbHQpID8gYnVpbHQgOiBleGlzdHNTeW5jKHNvdXJjZSkgPyBzb3VyY2UgOiBudWxsXG4gIGlmIChlbnRyeSA9PT0gbnVsbCkgeyB0aHJvdyBuZXcgRXJyb3IoJ21pc3NpbmcgYnVpbHQgb3Igc291cmNlIGVudHJ5OiAnICsgcGFja2FnZVBhdGggKyAnLycgKyBlbnRyeU5hbWUpIH1cbiAgZXhlY0ZpbGVTeW5jKCdub2RlJywgW2VudHJ5LCAuLi5lbnRyeUFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cbmNvbnN0IGVuc3VyZU94bGludENvbmZpZyA9ICgpID0+IHtcbiAgcnVuV29ya3NwYWNlTm9kZSgncGFja2FnZS9tb25vcmVwby10YXNrL2NvcmUtZXhlYycsICdlbnN1cmUtb3hsaW50LWNvbmZpZycsIFtdKVxufVxuXG5cbnJ1bldvcmtzcGFjZU5vZGUoJ3BhY2thZ2UvbW9ub3JlcG8tdGFzay9jb3JlLWV4ZWMnLCAnbGludC1tb25vY2hyb21hdGljLWxpbnQnLCBKU09OLnBhcnNlKHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyBwcm9jZXNzLmVudi51c2FnZV9hcmdzX2pzb24gPz8gJ1tdJykpIl0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:lint:agents-rules
# Workspace: root task runs in the checkout
adhoc_tool(
    name="lint.agents-rules",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'lint-agents-rules', [])",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:lint:skills
# Workspace: root task runs in the checkout
run_shell_command(
    name="lint.skills",
    command="exec node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoicm9vdHMiLCJ2YXJpYWRpYyI6dHJ1ZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuaW1wb3J0IHsgZXhpc3RzU3luYywgcmVhZGRpclN5bmMsIHJlYWRGaWxlU3luYyB9IGZyb20gJ25vZGU6ZnMnO1xuaW1wb3J0IHsgam9pbiwgcmVzb2x2ZSB9IGZyb20gJ25vZGU6cGF0aCc7XG5pbXBvcnQgeyBwYXJzZSB9IGZyb20gJ3lhbWwnO1xuXG5jb25zdCBBTExPV0VEX0tFWVMgPSBuZXcgU2V0KFtcbiAgJ25hbWUnLFxuICAnZGVzY3JpcHRpb24nLFxuICAnbGljZW5zZScsXG4gICdjb21wYXRpYmlsaXR5JyxcbiAgJ21ldGFkYXRhJyxcbiAgJ2FsbG93ZWQtdG9vbHMnLFxuICAnb3duZXInLFxuICAndGFncycsXG4gICdkaXNhYmxlLW1vZGVsLWludm9jYXRpb24nLFxuXSk7XG5jb25zdCBOQU1FX1BBVFRFUk4gPSAvXlthLXowLTldKygtW2EtejAtOV0rKSokL3U7XG5cbmNvbnN0IHBhc3NlZFJvb3RzID0gSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9yb290c19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKTtcbmNvbnN0IHJvb3RzID0gcGFzc2VkUm9vdHMubGVuZ3RoID4gMCA/IHBhc3NlZFJvb3RzIDogWycuYWdlbnRzL3NraWxscyddO1xuY29uc3QgcHJvYmxlbXMgPSBbXTtcbmNvbnN0IHdhcm5pbmdzID0gW107XG5sZXQgY2hlY2tlZCA9IDA7XG5cbmZvciAoY29uc3Qgcm9vdCBvZiByb290cykge1xuICBjb25zdCByb290RGlyID0gcmVzb2x2ZShyb290KTtcbiAgaWYgKCFleGlzdHNTeW5jKHJvb3REaXIpKSB7XG4gICAgcHJvYmxlbXMucHVzaChgJHtyb290fTogbm8gc3VjaCBza2lsbCByb290YCk7XG4gICAgY29udGludWU7XG4gIH1cbiAgZm9yIChjb25zdCBlbnRyeSBvZiByZWFkZGlyU3luYyhyb290RGlyLCB7IHdpdGhGaWxlVHlwZXM6IHRydWUgfSkpIHtcbiAgICBpZiAoIWVudHJ5LmlzRGlyZWN0b3J5KCkpIGNvbnRpbnVlO1xuICAgIGNvbnN0IGZpbGUgPSBqb2luKHJvb3REaXIsIGVudHJ5Lm5hbWUsICdTS0lMTC5tZCcpO1xuICAgIGlmICghZXhpc3RzU3luYyhmaWxlKSkgY29udGludWU7XG4gICAgY2hlY2tlZCArPSAxO1xuICAgIGNvbnN0IHRleHQgPSByZWFkRmlsZVN5bmMoZmlsZSwgJ3V0ZjgnKTtcbiAgICBjb25zdCBibG9jayA9IC9eLS0tXFxyP1xcbihbXFxzXFxTXSo/KVxccj9cXG4tLS0vdS5leGVjKHRleHQpO1xuICAgIGlmIChibG9jayA9PT0gbnVsbCkge1xuICAgICAgcHJvYmxlbXMucHVzaChgJHtmaWxlfTogbm8gY2xvc2VkIC0tLSBmcm9udG1hdHRlciBibG9ja2ApO1xuICAgICAgY29udGludWU7XG4gICAgfVxuICAgIGxldCBkYXRhO1xuICAgIHRyeSB7XG4gICAgICBkYXRhID0gcGFyc2UoYmxvY2tbMV0pO1xuICAgIH0gY2F0Y2ggKGVycm9yKSB7XG4gICAgICBwcm9ibGVtcy5wdXNoKGAke2ZpbGV9OiAke2Vycm9yLmNvZGUgPz8gZXJyb3IubmFtZX06ICR7U3RyaW5nKGVycm9yLm1lc3NhZ2UpLnNwbGl0KCdcXG4nKVswXX1gKTtcbiAgICAgIGNvbnRpbnVlO1xuICAgIH1cbiAgICBpZiAoZGF0YSA9PT0gbnVsbCB8fCB0eXBlb2YgZGF0YSAhPT0gJ29iamVjdCcgfHwgQXJyYXkuaXNBcnJheShkYXRhKSkge1xuICAgICAgcHJvYmxlbXMucHVzaChgJHtmaWxlfTogZnJvbnRtYXR0ZXIgaXMgbm90IGEgbWFwcGluZ2ApO1xuICAgICAgY29udGludWU7XG4gICAgfVxuICAgIGNvbnN0IG5hbWUgPSBkYXRhLm5hbWU7XG4gICAgY29uc3QgZGVzY3JpcHRpb24gPSBkYXRhLmRlc2NyaXB0aW9uO1xuICAgIGlmICh0eXBlb2YgbmFtZSAhPT0gJ3N0cmluZycgfHwgbmFtZS5sZW5ndGggPT09IDApIHtcbiAgICAgIHByb2JsZW1zLnB1c2goYCR7ZmlsZX06IG1pc3NpbmcgbmFtZWApO1xuICAgIH0gZWxzZSB7XG4gICAgICBpZiAoIU5BTUVfUEFUVEVSTi50ZXN0KG5hbWUpKSBwcm9ibGVtcy5wdXNoKGAke2ZpbGV9OiBuYW1lICR7bmFtZX0gaXMgbm90IGtlYmFiLWNhc2VgKTtcbiAgICAgIGlmIChuYW1lLmxlbmd0aCA+IDY0KSBwcm9ibGVtcy5wdXNoKGAke2ZpbGV9OiBuYW1lIGlzICR7bmFtZS5sZW5ndGh9IGNoYXJhY3RlcnMgKG1heCA2NClgKTtcbiAgICAgIGlmIChuYW1lICE9PSBlbnRyeS5uYW1lKSB7XG4gICAgICAgIHByb2JsZW1zLnB1c2goYCR7ZmlsZX06IG5hbWUgJHtuYW1lfSBkb2VzIG5vdCBtYXRjaCBkaXJlY3RvcnkgJHtlbnRyeS5uYW1lfWApO1xuICAgICAgfVxuICAgIH1cbiAgICBpZiAodHlwZW9mIGRlc2NyaXB0aW9uICE9PSAnc3RyaW5nJyB8fCBkZXNjcmlwdGlvbi5sZW5ndGggPT09IDApIHtcbiAgICAgIHByb2JsZW1zLnB1c2goYCR7ZmlsZX06IG1pc3NpbmcgZGVzY3JpcHRpb25gKTtcbiAgICB9IGVsc2UgaWYgKGRlc2NyaXB0aW9uLmxlbmd0aCA+IDEwMjQpIHtcbiAgICAgIHByb2JsZW1zLnB1c2goYCR7ZmlsZX06IGRlc2NyaXB0aW9uIGlzICR7ZGVzY3JpcHRpb24ubGVuZ3RofSBjaGFyYWN0ZXJzIChtYXggMTAyNClgKTtcbiAgICB9XG4gICAgZm9yIChjb25zdCBrZXkgb2YgT2JqZWN0LmtleXMoZGF0YSkpIHtcbiAgICAgIGlmICghQUxMT1dFRF9LRVlTLmhhcyhrZXkpKSB3YXJuaW5ncy5wdXNoKGAke2ZpbGV9OiB1bmtub3duIGZyb250bWF0dGVyIGtleSAke2tleX1gKTtcbiAgICB9XG4gIH1cbn1cblxuZm9yIChjb25zdCBwcm9ibGVtIG9mIHByb2JsZW1zKSBjb25zb2xlLmVycm9yKHByb2JsZW0pO1xuZm9yIChjb25zdCB3YXJuaW5nIG9mIHdhcm5pbmdzKSBjb25zb2xlLmVycm9yKGB3YXJuaW5nOiAke3dhcm5pbmd9YCk7XG5jb25zb2xlLmxvZyhcbiAgYGxpbnQ6c2tpbGxzOiAke2NoZWNrZWR9IFNLSUxMLm1kIGZpbGVzIGNoZWNrZWQsICR7cHJvYmxlbXMubGVuZ3RofSBwcm9ibGVtcywgJHt3YXJuaW5ncy5sZW5ndGh9IHdhcm5pbmdzYCxcbik7XG5pZiAocHJvYmxlbXMubGVuZ3RoID4gMCkgcHJvY2Vzcy5leGl0Q29kZSA9IDE7Il0= \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:lint:forced-removal-record-amendments
# Workspace: root task runs in the checkout
adhoc_tool(
    name="lint.forced-removal-record-amendments",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nimport { readFileSync } from 'node:fs';\n\nconst RECORD = 'doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md';\nconst ANSWERS = 'doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md';\nconst FORCED = 'package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/';\n\nconst AMENDED = [\n  {\n    heading: '### How much a forced removal ends in another mount namespace',\n    rule: 'It never falls back to ending every task of the namespace.',\n    answers: [\n      {\n        lines: '1100-1101',\n        quoted:\n          \"the processes of a locked mount namespace that is not the person's own service are ended, which frees the copy;\",\n      },\n    ],\n    release: {\n      place: FORCED + 'holder_endings.rs:336',\n      file: FORCED + 'holder_endings.rs',\n      first: 336,\n      last: 336,\n      shows: 'ending: Ending::EndBlockersThenUnmount,',\n    },\n  },\n  {\n    heading: '### Which processes a forced removal never ends',\n    rule:\n      \"a forced removal never ends the caller's session or any ancestor of the command up to the first process, and refuses, naming it, when one of them holds the clone; and it refuses `--force` outright when the command's parent is the service manager, telling the person to run the removal as a child of the process that wants it.\",\n    answers: [\n      {\n        lines: '302-303',\n        quoted: 'Two force does everything. One force - you pick.',\n      },\n      {\n        lines: '325-328',\n        quoted:\n          \"force also ends processes of your own session and the command's own ancestors when they hold the clone, and is accepted under the service manager. The command can then end the shell it runs in before it has finished, leaving a destruction plan for the next run.\",\n      },\n    ],\n    release: {\n      place: FORCED + 'the_never_end_set.rs:14',\n      file: FORCED + 'the_never_end_set.rs',\n      first: 14,\n      last: 14,\n      shows: \"The set is the requester's own unit and not the command's session or its ancestors:\",\n    },\n  },\n];\n\nconst problems = [];\nconst contents = new Map();\n\nfunction textOf(file) {\n  if (!contents.has(file)) {\n    try {\n      contents.set(file, readFileSync(file, 'utf8'));\n    } catch (error) {\n      problems.push(`${file}: cannot be read, so nothing this task holds about it is checked (${error.message})`);\n      contents.set(file, '');\n    }\n  }\n  return contents.get(file);\n}\n\nfunction wordOf(text) {\n  const stripped = text\n    .split('\\n')\n    .map((line) => line.replace(/^ {1,4}/u, '').replace(/^> ?/u, '').replace(/^\\/\\/! ?/u, ''));\n  return stripped.join(' ').split(/\\s+/u).join(' ').trim();\n}\n\nfunction linesHold(file, lines, expected) {\n  const parts = lines.split('-').map((part) => Number(part));\n  const last = parts.length > 1 ? parts[1] : parts[0];\n  const held = textOf(file)\n    .split('\\n')\n    .slice(parts[0] - 1, last)\n    .join('\\n');\n  if (held.length === 0) return false;\n  return wordOf(held).includes(wordOf(expected));\n}\n\nfunction sectionOf(record, heading) {\n  const first = record.indexOf(heading);\n  if (first < 0) return undefined;\n  if (record.indexOf(heading, first + 1) >= 0) return undefined;\n  const after = record.slice(first + heading.length);\n  const next = after.search(/\\n#{2,3} /u);\n  return next < 0 ? after : after.slice(0, next);\n}\n\nconst record = textOf(RECORD);\nlet found = 0;\nfor (const amended of AMENDED) {\n  const section = sectionOf(record, amended.heading);\n  if (section === undefined) {\n    problems.push(`${RECORD}: no single section headed \"${amended.heading}\", so its rule and the note beside it cannot be found`);\n    continue;\n  }\n  const paragraphs = section\n    .split(/\\n\\r?\\n/u)\n    .map((paragraph) => paragraph.trim())\n    .filter((paragraph) => paragraph.length > 0);\n  const wanted = wordOf(amended.rule);\n  const at = paragraphs.findIndex((paragraph) => wordOf(paragraph).includes(wanted));\n  if (at < 0) {\n    problems.push(`${RECORD}: section \"${amended.heading}\" no longer states its rule word for word, so this task cannot tell what a note beside it amends (expected: \"${amended.rule}\")`);\n    continue;\n  }\n  found += 1;\n  const note = wordOf(paragraphs.slice(at + 1).join('\\n\\n'));\n  for (const answer of amended.answers) {\n    const place = `${ANSWERS}:${answer.lines}`;\n    if (!note.includes(place)) {\n      problems.push(`${RECORD}: the note after the rule of section \"${amended.heading}\" names no ${place}, which is the owner's answer that changed it`);\n    }\n    if (!note.includes(wordOf(answer.quoted))) {\n      problems.push(`${RECORD}: the note after the rule of section \"${amended.heading}\" quotes none of the words of ${place}, which a reader needs verbatim (\"${answer.quoted}\")`);\n    }\n    if (!linesHold(ANSWERS, answer.lines, answer.quoted)) {\n      problems.push(`${place} no longer holds the words the note quotes (\"${answer.quoted}\"), so the note would misquote the owner`);\n    }\n  }\n  const release = amended.release;\n  if (!note.includes(release.place)) {\n    problems.push(`${RECORD}: the note after the rule of section \"${amended.heading}\" names no ${release.place}, which is the release line that shows what the build does`);\n  }\n  if (!linesHold(release.file, `${release.first}-${release.last}`, release.shows)) {\n    problems.push(`${release.place} no longer holds \"${release.shows}\", so the note beside the rule is a claim about a line the build does not write`);\n  }\n}\n\nfor (const problem of problems) console.error(problem);\nconst summary = `lint:forced-removal-record-amendments: ${AMENDED.length} amended rules, ${found} found word for word, ${problems.length} problems`;\n// A failing run says its own summary on the same stream as its findings, so a log holding both\n// streams in one file reads in one order rather than the summary standing among its findings.\nif (problems.length > 0 || AMENDED.length === 0) {\n  console.error(summary);\n  process.exitCode = 1;\n} else {\n  console.log(summary);\n}",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# Reads the installed parent manifests before pnpm applied its overrides.
adhoc_tool(
    name="lint.pnpm-overrides",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        r"""
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, realpathSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { YAMLMap, parseDocument } from 'yaml';

const workspace = parseDocument(readFileSync('pnpm-workspace.yaml', 'utf8'));
if (workspace.errors.length) throw workspace.errors[0];
const overrides = workspace.get('overrides');
if (!(overrides instanceof YAMLMap)) throw new Error('pnpm-workspace.yaml needs its overrides mapping.');
const selectors = [];
const parents = new Set();
for (const [key, entry] of overrides.values) {
  if (typeof key !== 'string' || !key.includes('>')) continue;
  const [parent, child, extra] = key.split('>');
  if (!parent || !child || extra !== undefined || parent.startsWith('-')) {
    throw new Error('Cannot check the parent and child of ' + key + '. Check the selector syntax.');
  }
  selectors.push({ key, parent, child, note: entry.value?.comment?.trim() ?? '' });
  parents.add(parent);
}
if (!selectors.length) process.exit(0);

// Ask pnpm for dependency paths in this install, then resolve the real links.
// pnpm 12 shows synthetic virtual store paths for transitive entries in a global store.
const graph = JSON.parse(execFileSync('pnpm', [
  'list', '--recursive', '--include-workspace-root', '--json', '--depth', 'Infinity', ...parents,
], { encoding: 'utf8' }));
const queue = graph.map(node => ({ node, folder: node.path }));
const manifests = new Map();
const edges = new Set();
while (queue.length) {
  const { node, folder } = queue.pop();
  const from = createRequire(join(folder, 'package.json'));
  for (const field of ['dependencies', 'devDependencies', 'optionalDependencies']) {
    for (const [name, next] of Object.entries(node[field] ?? {})) {
      const link = from.resolve.paths(name)?.map(base => join(base, name)).find(path => existsSync(join(path, 'package.json')));
      if (!link) throw new Error('Install the locked dependencies. Missing ' + name + ' from ' + folder);
      const path = realpathSync(link);
      queue.push({ node: next, folder: path });
      if (!parents.has(name) || manifests.has(path)) continue;
      const manifest = JSON.parse(readFileSync(join(path, 'package.json'), 'utf8'));
      if (manifest.name !== name || manifest.version !== next.version) {
        throw new Error('Installed manifest disagrees with pnpm list for ' + name + ' at ' + path);
      }
      manifests.set(path, manifest.version);
      // pnpm already removed the dependency from the resolved snapshot.
      // Check the source declaration, excluding dependencies used only to develop this parent.
      for (const group of [manifest.dependencies, manifest.optionalDependencies, manifest.peerDependencies]) {
        for (const child of Object.keys(group ?? {})) edges.add(name + '>' + child);
      }
    }
  }
}
const problems = [];
const prefix = 'future guard:';
for (const { key, note } of selectors) {
  const deliberate = note.startsWith(prefix) && note.slice(prefix.length).trim() !== '';
  if (!edges.has(key) && !deliberate) problems.push(key + ' matches no installed dependency. Remove it or explain the intended future guard in a trailing comment.');
  if (edges.has(key) && deliberate) problems.push(key + ' now applies. Replace the future guard comment with the current reason.');
}
console.log('Checked ' + selectors.length + ' parent-scoped overrides across ' + manifests.size + ' installed package folders.');
if (problems.length) throw new Error(problems.join('\n'));
""",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_CACHE_HOME",
        "PNPM_CONFIG_STORE_DIR",
    ],
    log_output=True,
)

# task //:lint:chromapm-cache-folder-names
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="lint.chromapm-cache-folder-names",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nimport { execFileSync } from 'node:child_process';\nimport { existsSync, readFileSync, statSync } from 'node:fs';\n\nconst LEGACY_NAME_CARRIERS = new Set([]);\n\nconst OLD_NAMES = /toolchain-(?:bin|launchers)|\\.cache\\/toolchain-daily-update/u;\n\nfunction isDatedRecord(path) {\n  if (path.startsWith('doc/') && !path.startsWith('doc/runbook/')) return true;\n  if (path === 'doc/runbook/publish-crate-first-time.md') return true;\n  if (/^package\\/[^/]+\\/[^/]+\\/doc\\//u.test(path) && !path.endsWith('/rules-every-pi-brief-carries.md')) return true;\n  if (path.startsWith('package-paused/') && path.includes('/doc/')) return true;\n  if (path.includes('/SURVEY.')) return true;\n  if (path.startsWith('package/git-policy/cli/src/merge/word_merge_corpus/')) return true;\n  if (path === 'chromapm.plan.jsonc') return true;\n  return false;\n}\n\nconst listed = execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }).split('\\0').filter(Boolean);\nconst problems = [];\nfor (const path of listed) {\n  if (LEGACY_NAME_CARRIERS.has(path) || isDatedRecord(path) || (path.startsWith('.config/') && path.endsWith('/conf.d/20-env.toml'))) continue;\n  if (!existsSync(path)) continue;\n  if (!statSync(path).isFile()) continue;\n  const text = readFileSync(path, 'utf8');\n  if (text.includes('\\0')) continue;\n  const lines = text.split('\\n');\n  for (let index = 0; index < lines.length; index += 1) {\n    if (OLD_NAMES.test(lines[index])) {\n      problems.push(`${path}:${index + 1}: names an old .cache/toolchain-* folder: ${lines[index].trim()}`);\n    }\n  }\n}\n\nfor (const problem of problems) console.error(problem);\nconst summary = `lint:chromapm-cache-folder-names: ${listed.length} tracked files checked, ${problems.length} lines name an old folder`;\nif (problems.length > 0) {\n  console.error(summary);\n  process.exitCode = 1;\n} else {\n  console.log(summary);\n}",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "USER",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
    ],
    timeout=900,
    log_output=True,
)

# task //:lint:detekt
# Workspace: root task runs in the checkout
adhoc_tool(
    name="lint.detekt",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        "//:gitignore",
        "//package/linter/kotlin:lint.detekt",
        "//package/music-player/android-app:lint.detekt",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:format
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_format_step_0",
    runnable="//:dprint",
    args=["fmt"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_format_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_format_step_0", ":format.oxlint"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_format_step_2",
    runnable="//:monochromatic-lint",
    args=["--fix"],
    execution_dependencies=["//:gitignore", ":_format_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="format",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_format_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:format:oxlint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.oxlint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        "//:gitignore",
        "//package/advisor/claude-code-mcp:format.oxlint",
        "//package/advisor/core:format.oxlint",
        "//package/advisor/dsh-plugin:format.oxlint",
        "//package/advisor/evidence-size:format.oxlint",
        "//package/advisor/pi-plugin:format.oxlint",
        "//package/advisor/reviewer-prompt:format.oxlint",
        "//package/agent-harness-shared/config-file:format.oxlint",
        "//package/agent-harness-shared/current-time-context:format.oxlint",
        "//package/agent-harness-shared/model-selection:format.oxlint",
        "//package/agent-harness-shared/neuralwatt-listing:format.oxlint",
        "//package/agent-harness-shared/qwen-token-plan-individual-listing:format.oxlint",
        "//package/agent-harness-shared/session-discovery:format.oxlint",
        "//package/agent-harness-shared/shell-command-analyzer:format.oxlint",
        "//package/agent-harness-shared/terminal-title:format.oxlint",
        "//package/agent-harness-shared/text-scan:format.oxlint",
        "//package/agent-harness-shared/truncate:format.oxlint",
        "//package/agent-harness-shared/usage-projection:format.oxlint",
        "//package/android-exempt-unused/cli:format.oxlint",
        "//package/array-at/core:format.oxlint",
        "//package/async-iter/core:format.oxlint",
        "//package/async-time/core:format.oxlint",
        "//package/backup-path/cli:format.oxlint",
        "//package/cachyos-image/core:format.oxlint",
        "//package/caught-value/core:format.oxlint",
        "//package/third-party-notices/core:format.oxlint",
        "//package/claude-code-plugin/bash-output-filter:format.oxlint",
        "//package/claude-code-plugin/claude-spawn:format.oxlint",
        "//package/claude-code-plugin/correction-reminder:format.oxlint",
        "//package/claude-code-plugin/guardrail:format.oxlint",
        "//package/claude-code-plugin/hooks-answered-by-one-service:format.oxlint",
        "//package/claude-code-plugin/hook-type:format.oxlint",
        "//package/claude-code-plugin/prompt-time:format.oxlint",
        "//package/claude-code-plugin/session-start-housekeeping:format.oxlint",
        "//package/claude-code-plugin/session-transcript:format.oxlint",
        "//package/claude-code-plugin/source:format.oxlint",
        "//package/claude-code-plugin/statusline:format.oxlint",
        "//package/claude-code-plugin/stop-reminder:format.oxlint",
        "//package/claude-code-plugin/terminal-title:format.oxlint",
        "//package/claude-cpu-cap/daemon:format.oxlint",
        "//package/cloudflare-worker/rand:format.oxlint",
        "//package/config/flatpak-r2-worker:format.oxlint",
        "//package/config/r2-bucket-worker-support:format.oxlint",
        "//package/config/lfs-r2-worker:format.oxlint",
        "//package/config/opensnitch-ebpf-module-rebuild:format.oxlint",
        "//package/config/oxlint:format.oxlint",
        "//package/config/pnpr:format.oxlint",
        "//package/config/rolldown:format.oxlint",
        "//package/config/sudo-request-notice:format.oxlint",
        "//package/config/tofu:format.oxlint",
        "//package/config/typescript:format.oxlint",
        "//package/const/core:format.oxlint",
        "//package/container-limit/core:format.oxlint",
        "//package/crate-release/cli:format.oxlint",
        "//package/css/cli:format.oxlint",
        "//package/css/core-edit.bench:format.oxlint",
        "//package/css/core-edit.conformance:format.oxlint",
        "//package/css/core-edit.fuzz:format.oxlint",
        "//package/css/core-edit:format.oxlint",
        "//package/dependency-catalog/cli-cube:format.oxlint",
        "//package/dependency-catalog/cli-tighten.matrix:format.oxlint",
        "//package/dependency-catalog/cli-tighten:format.oxlint",
        "//package/dependency-catalog/core-pnpm:format.oxlint",
        "//package/dependency-catalog/core-rust:format.oxlint",
        "//package/deps-update/cli:format.oxlint",
        "//package/desktop-notification/core:format.oxlint",
        "//package/dom/core:format.oxlint",
        "//package/done/app:format.oxlint",
        "//package/doodle-widget/app:format.oxlint",
        "//package/download-retry/core:format.oxlint",
        "//package/dsh-plugin/neuralwatt:format.oxlint",
        "//package/dsh-plugin/qwen-token-plan-individual:format.oxlint",
        "//package/env-local-json/core:format.oxlint",
        "//package/environment/checkout-folders-on-search-path:format.oxlint",
        "//package/figma/kiwi:format.oxlint",
        "//package/figma/to-penpot:format.oxlint",
        "//package/find-many-included-strings/core:format.oxlint",
        "//package/firewall/ivpn-ipv6-rule-repair:format.oxlint",
        "//package/fs-id/core:format.oxlint",
        "//package/fs-path/core:format.oxlint",
        "//package/fs-path/tool-folders:format.oxlint",
        "//package/function-arity/core:format.oxlint",
        "//package/fuzz/coverage-gate:format.oxlint",
        "//package/fy/cli:format.oxlint",
        "//package/garage-file-sync/linux-client:format.oxlint",
        "//package/git-clone-size/cli:format.oxlint",
        "//package/git-executable/core:format.oxlint",
        "//package/hardware-error/watch:format.oxlint",
        "//package/hyperscript/core:format.oxlint",
        "//package/i18n-compose/core:format.oxlint",
        "//package/ide/app:format.oxlint",
        "//package/imitated-storage/core:format.oxlint",
        "//package/installing-a-user-unit/core-ts:format.oxlint",
        "//package/intellij-plugin/islands-black:format.oxlint",
        "//package/jsonc-edit/core-ts.bench:format.oxlint",
        "//package/jsonc-edit/core-ts.conformance:format.oxlint",
        "//package/jsonc-edit/core-ts.fuzz:format.oxlint",
        "//package/jsonc-edit/core-ts:format.oxlint",
        "//package/kv-store/core:format.oxlint",
        "//package/kv-store/memoize:format.oxlint",
        "//package/kwin/key-helper:format.oxlint",
        "//package/linter/monochromatic-lint:format.oxlint",
        "//package/llm/image-diff:format.oxlint",
        "//package/llm/llm-type:format.oxlint",
        "//package/llm/token-count:format.oxlint",
        "//package/logger/core.fuzz:format.oxlint",
        "//package/logger/core:format.oxlint",
        "//package/mcp/mvm:format.oxlint",
        "//package/mcp/stdio:format.oxlint",
        "//package/monorepo-task/core-exec:_dependency_format.oxlint",
        "//package/monorepo-task/pants-build:format.oxlint",
        "//package/music-player/desktop-e2e:format.oxlint",
        "//package/music-player/readme-gallery:format.oxlint",
        "//package/mutation-test/cli-cargo-mutants:format.oxlint",
        "//package/mutation-test/cli-unused-export:format.oxlint",
        "//package/mutation-test/cli.fixture:format.oxlint",
        "//package/mutation-test/cli:format.oxlint",
        "//package/mvm/cli:format.oxlint",
        "//package/mvm/guest-name:format.oxlint",
        "//package/mvm/dev-tools-recipe:format.oxlint",
        "//package/mvm/machine-traces:format.oxlint",
        "//package/named-error/core:format.oxlint",
        "//package/null-record/core:format.oxlint",
        "//package/numeric-format/core:format.oxlint",
        "//package/observable/core:format.oxlint",
        "//package/open-code-review-issue/cli:format.oxlint",
        "//package/or-throw/core:format.oxlint",
        "//package/ownership-marker/foreign-borrowed:format.oxlint",
        "//package/oxlint-plugin/no-restricted-syntax:format.oxlint",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:format.oxlint",
        "//package/oxlint-plugin/shared:format.oxlint",
        "//package/oxlint-plugin/stylistic:format.oxlint",
        "//package/oxlint-plugin/test-import:format.oxlint",
        "//package/oxlint-plugin/test-support:format.oxlint",
        "//package/oxlint-plugin/tsdoc:format.oxlint",
        "//package/page-weight/cli:format.oxlint",
        "//package/pi-plugin/agent-settled-notification:format.oxlint",
        "//package/pi-plugin/ask-user-question:format.oxlint",
        "//package/pi-plugin/bash-poke:format.oxlint",
        "//package/pi-plugin/current-time-context:format.oxlint",
        "//package/pi-plugin/goal:format.oxlint",
        "//package/pi-plugin/guardrail:format.oxlint",
        "//package/pi-plugin/model-retirement:format.oxlint",
        "//package/pi-plugin/neuralwatt:format.oxlint",
        "//package/pi-plugin/openai-fast:format.oxlint",
        "//package/pi-plugin/openference:format.oxlint",
        "//package/computer-load/core:format.oxlint",
        "//package/pi-plugin/qwen-token-plan-individual:format.oxlint",
        "//package/pi-plugin/rate-limit-fallback:format.oxlint",
        "//package/pi-plugin/refresh-before-load:format.oxlint",
        "//package/pi-plugin/spawn:format.oxlint",
        "//package/pi-plugin/statusline:format.oxlint",
        "//package/pi-plugin/terminal-title:format.oxlint",
        "//package/pi-plugin/thinking-default:format.oxlint",
        "//package/pi-shared/extension-verification:format.oxlint",
        "//package/pi-shared/model-pool:format.oxlint",
        "//package/pi-shared/model-review:format.oxlint",
        "//package/pi-shared/subagent-driver:format.oxlint",
        "//package/pipe/core:format.oxlint",
        "//package/plasma/systemtray-two-rows:format.oxlint",
        "//package/pnpm-override/shim-katex:format.oxlint",
        "//package/pnpm-override/shim-node-domexception:format.oxlint",
        "//package/pnpm-override/shim-proper-lockfile:format.oxlint",
        "//package/pnpm-override/shim-readable-stream:format.oxlint",
        "//package/pnpm-override/shim-ungap-structured-clone:format.oxlint",
        "//package/pnpm-override/stub-silent:format.oxlint",
        "//package/pnpm-override/stub-throwing:format.oxlint",
        "//package/repository-link/check:format.oxlint",
        "//package/repository-move/cli:format.oxlint",
        "//package/rgffplay/cli:format.oxlint",
        "//package/rss/app:format.oxlint",
        "//package/scratch/parent:format.oxlint",
        "//package/search-fetch/cli:format.oxlint",
        "//package/search-fetch/core:format.oxlint",
        "//package/search-fetch/mcp:format.oxlint",
        "//package/search-fetch/pi-plugin:format.oxlint",
        "//package/search-shadow/cli:format.oxlint",
        "//package/shell-argument/core:format.oxlint",
        "//package/ssg/aquati.cat:format.oxlint",
        "//package/syllable-break-demo/app:format.oxlint",
        "//package/terminal-exec/cli:format.oxlint",
        "//package/terminal-recording/player-page:format.oxlint",
        "//package/terminal-recording/readme-images:format.oxlint",
        "//package/terminal-recording/recorder:format.oxlint",
        "//package/terminal-recording/windows-desktop-video:format.oxlint",
        "//package/test-harness/core-diagnostic:format.oxlint",
        "//package/test-harness/core-expect:format.oxlint",
        "//package/test-harness/core-matrix:format.oxlint",
        "//package/test-harness/core-sandbox:format.oxlint",
        "//package/test-harness/core:_dependency_format.oxlint",
        "//package/throws/core:format.oxlint",
        "//package/toml-edit/core.conformance:format.oxlint",
        "//package/toml-edit/core.fuzz:format.oxlint",
        "//package/toml-edit/core:format.oxlint",
        "//package/type-guard/core:format.oxlint",
        "//package/typeface/aquaticat:format.oxlint",
        "//package/upstream-fork/conf.fuzz:_dependency_format.oxlint",
        "//package/upstream-fork/conf:format.oxlint",
        "//package/upstream-fork/deepmerge-ts.fuzz:format.oxlint",
        "//package/upstream-fork/make-asynchronous.fuzz:format.oxlint",
        "//package/upstream-fork/make-asynchronous:format.oxlint",
        "//package/upstream-fork/matcher.fuzz:format.oxlint",
        "//package/upstream-fork/matcher:format.oxlint",
        "//package/upstream-fork/p-limit.fuzz:format.oxlint",
        "//package/upstream-fork/p-limit:format.oxlint",
        "//package/upstream-fork/p-map.fuzz:format.oxlint",
        "//package/upstream-fork/p-map:format.oxlint",
        "//package/upstream-fork/p-memoize.fuzz:format.oxlint",
        "//package/upstream-fork/p-memoize:format.oxlint",
        "//package/upstream-fork/pify.fuzz:format.oxlint",
        "//package/upstream-fork/pify:format.oxlint",
        "//package/upstream-fork/quick-lru.fuzz:format.oxlint",
        "//package/upstream-fork/quick-lru:format.oxlint",
        "//package/wc/app:format.oxlint",
        "//package/wg/cli-allowedips:format.oxlint",
        "//package/wg/cli-quicker:format.oxlint",
        "//package/wg/core-allowedips:format.oxlint",
        "//package/zip-writer/core:format.oxlint",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:format:monochromatic-lint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
run_shell_command(
    name="format.monochromatic-lint",
    command="exec monochromatic-lint --fix \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:validate
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_validate_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":format"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_validate_step_1",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_validate_step_0", ":build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_validate_step_2",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_validate_step_1", ":test"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="validate",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_validate_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:bootstrap
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="_bootstrap_step_0",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\n\nconst runChromapm = (verbArgs) => {\n  try {\n    runWorkspaceNode('package/monorepo-task/core-exec', 'chromapm', [...verbArgs, ...[]])\n  } catch (error) {\n    // The program printed why it failed; only a failure of the runner itself has no status to pass on.\n    if (typeof error.status !== 'number') { throw error }\n    process.exit(error.status)\n  }\n}\n\nrunChromapm(['install'])",
    ],
    execution_dependencies=["//:gitignore"],
    log_output=True,
    timeout=900,
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "USER",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
    ],
    workdir=".",
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
    tags=["manual"],
)

adhoc_tool(
    name="bootstrap",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_bootstrap_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:prepare
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_prepare_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":prepare.pnpm"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_prepare_step_1",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'playwright-image', [])",
    ],
    execution_dependencies=["//:gitignore", ":_prepare_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_prepare_step_2",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_prepare_step_1", ":prepare.android"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="prepare",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_prepare_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:prepare:pnpm
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_prepare.pnpm_step_0",
    runnable="//:pnpm",
    args=["install"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "USER",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
    ],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_prepare.pnpm_step_1",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst { existsSync, lstatSync, readdirSync, readFileSync, readlinkSync } = await import('node:fs')\nconst { dirname, join, resolve } = await import('node:path')\n\nconst WORKSPACE_STATE = 'node_modules/.pnpm-workspace-state-v1.json'\nconst NODE_MODULES_MARKER = '/node_modules/'\n\nconst LINK_OVERRIDE = /^\\s+'?([^':\\n]+)'?:\\s*'link:[^'\\n]*'/gmu\nconst workspaceYaml = readFileSync('pnpm-workspace.yaml', 'utf8')\nconst overrideNames = [...workspaceYaml.matchAll(LINK_OVERRIDE)]\n  .map((match) => match[1].split('>').at(-1))\nif (overrideNames.length === 0) {\n  if (workspaceYaml.includes('link:'))\n    throw new Error('pnpm-workspace.yaml holds a `link:` override this check cannot read, so it would prove nothing; teach `LINK_OVERRIDE` the new shape')\n  console.log('store links: pnpm-workspace.yaml has no `link:` override, nothing to check')\n  process.exit(0)\n}\n\nif (!existsSync(WORKSPACE_STATE)) {\n  console.log('store links: no node_modules yet, nothing to check')\n  process.exit(0)\n}\n\nconst projects = Object.keys(JSON.parse(readFileSync(WORKSPACE_STATE, 'utf8')).projects ?? {})\n\n/** Every package link a project's node_modules holds, scoped names included. */\nfunction packageLinks(nodeModules) {\n  if (!existsSync(nodeModules))\n    return []\n  const names = []\n  for (const entry of readdirSync(nodeModules, { withFileTypes: true })) {\n    if (entry.name.startsWith('.'))\n      continue\n    if (entry.name.startsWith('@')) {\n      for (const scoped of readdirSync(join(nodeModules, entry.name), { withFileTypes: true }))\n        names.push(`${entry.name}/${scoped.name}`)\n      continue\n    }\n    names.push(entry.name)\n  }\n  return names.map((name) => join(nodeModules, name))\n}\n\n/** Store instance directories this workspace's dependency links point into. */\nconst instances = new Set()\nfor (const project of projects) {\n  for (const link of packageLinks(join(project, 'node_modules'))) {\n    let target\n    try {\n      target = readlinkSync(link)\n    }\n    catch {\n      continue\n    }\n    const reached = resolve(dirname(link), target)\n    const marker = reached.lastIndexOf(NODE_MODULES_MARKER)\n    if (marker === -1)\n      continue\n    instances.add(reached.slice(0, marker))\n  }\n}\n\n/** Overridden names whose link inside a store instance does not resolve. */\nfunction danglingLinks() {\n  const broken = []\n  for (const instance of instances) {\n    for (const name of overrideNames) {\n      const link = join(instance, 'node_modules', name)\n      let stats\n      try {\n        stats = lstatSync(link)\n      }\n      catch {\n        continue\n      }\n      if (!stats.isSymbolicLink() || existsSync(link))\n        continue\n      const target = readlinkSync(link)\n      broken.push({ link, target, reached: resolve(dirname(link), target) })\n    }\n  }\n  return broken\n}\n\nfunction report(broken) {\n  for (const entry of broken)\n    console.error(`store link does not resolve: ${entry.link}`)\n  for (const entry of broken)\n    console.error(`  it climbs to ${entry.reached}, which does not exist`)\n}\n\nconst before = danglingLinks()\nif (before.length === 0) {\n  console.log(`store links: ${String(instances.size)} store instance(s) checked, every ${overrideNames.join(', ')} link resolves`)\n  process.exit(0)\n}\n\nreport(before)\nconsole.log('store links: asking pnpm to rewrite them with a forced install')\nexecFileSync('pnpm', ['install', '--force', '--frozen-lockfile', '--ignore-scripts'], { stdio: 'inherit' })\n\nconst after = danglingLinks()\nif (after.length > 0) {\n  report(after)\n  throw new Error(`${String(after.length)} store link(s) still do not resolve after a forced install; the cause is recorded in doc/troubleshooting/pnpm-symlinked-store-path.md`)\n}\nconsole.log(`store links: pnpm rewrote ${String(before.length)} dangling link(s), every ${overrideNames.join(', ')} link now resolves`)",
    ],
    execution_dependencies=["//:gitignore", ":_prepare.pnpm_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_prepare.pnpm_step_2",
    runnable="//:pnpm",
    args=["approve-builds", "sharp"],
    execution_dependencies=["//:gitignore", ":_prepare.pnpm_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_prepare.pnpm_step_3",
    runnable="//:file-enforcer",
    args=["write"],
    execution_dependencies=["//:gitignore", ":_prepare.pnpm_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "FILE_ENFORCER_IDLE_SECONDS",
    ],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="prepare.pnpm",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_prepare.pnpm_step_3"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:prepare:pnpm:install
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="prepare.pnpm.install",
    runnable="//:pnpm",
    args=["install"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "USER",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
    ],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //:prepare:pnpm:store-links
# Workspace: root task runs in the checkout
adhoc_tool(
    name="prepare.pnpm.store-links",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst { existsSync, lstatSync, readdirSync, readFileSync, readlinkSync } = await import('node:fs')\nconst { dirname, join, resolve } = await import('node:path')\n\nconst WORKSPACE_STATE = 'node_modules/.pnpm-workspace-state-v1.json'\nconst NODE_MODULES_MARKER = '/node_modules/'\n\nconst LINK_OVERRIDE = /^\\s+'?([^':\\n]+)'?:\\s*'link:[^'\\n]*'/gmu\nconst workspaceYaml = readFileSync('pnpm-workspace.yaml', 'utf8')\nconst overrideNames = [...workspaceYaml.matchAll(LINK_OVERRIDE)]\n  .map((match) => match[1].split('>').at(-1))\nif (overrideNames.length === 0) {\n  if (workspaceYaml.includes('link:'))\n    throw new Error('pnpm-workspace.yaml holds a `link:` override this check cannot read, so it would prove nothing; teach `LINK_OVERRIDE` the new shape')\n  console.log('store links: pnpm-workspace.yaml has no `link:` override, nothing to check')\n  process.exit(0)\n}\n\nif (!existsSync(WORKSPACE_STATE)) {\n  console.log('store links: no node_modules yet, nothing to check')\n  process.exit(0)\n}\n\nconst projects = Object.keys(JSON.parse(readFileSync(WORKSPACE_STATE, 'utf8')).projects ?? {})\n\n/** Every package link a project's node_modules holds, scoped names included. */\nfunction packageLinks(nodeModules) {\n  if (!existsSync(nodeModules))\n    return []\n  const names = []\n  for (const entry of readdirSync(nodeModules, { withFileTypes: true })) {\n    if (entry.name.startsWith('.'))\n      continue\n    if (entry.name.startsWith('@')) {\n      for (const scoped of readdirSync(join(nodeModules, entry.name), { withFileTypes: true }))\n        names.push(`${entry.name}/${scoped.name}`)\n      continue\n    }\n    names.push(entry.name)\n  }\n  return names.map((name) => join(nodeModules, name))\n}\n\n/** Store instance directories this workspace's dependency links point into. */\nconst instances = new Set()\nfor (const project of projects) {\n  for (const link of packageLinks(join(project, 'node_modules'))) {\n    let target\n    try {\n      target = readlinkSync(link)\n    }\n    catch {\n      continue\n    }\n    const reached = resolve(dirname(link), target)\n    const marker = reached.lastIndexOf(NODE_MODULES_MARKER)\n    if (marker === -1)\n      continue\n    instances.add(reached.slice(0, marker))\n  }\n}\n\n/** Overridden names whose link inside a store instance does not resolve. */\nfunction danglingLinks() {\n  const broken = []\n  for (const instance of instances) {\n    for (const name of overrideNames) {\n      const link = join(instance, 'node_modules', name)\n      let stats\n      try {\n        stats = lstatSync(link)\n      }\n      catch {\n        continue\n      }\n      if (!stats.isSymbolicLink() || existsSync(link))\n        continue\n      const target = readlinkSync(link)\n      broken.push({ link, target, reached: resolve(dirname(link), target) })\n    }\n  }\n  return broken\n}\n\nfunction report(broken) {\n  for (const entry of broken)\n    console.error(`store link does not resolve: ${entry.link}`)\n  for (const entry of broken)\n    console.error(`  it climbs to ${entry.reached}, which does not exist`)\n}\n\nconst before = danglingLinks()\nif (before.length === 0) {\n  console.log(`store links: ${String(instances.size)} store instance(s) checked, every ${overrideNames.join(', ')} link resolves`)\n  process.exit(0)\n}\n\nreport(before)\nconsole.log('store links: asking pnpm to rewrite them with a forced install')\nexecFileSync('pnpm', ['install', '--force', '--frozen-lockfile', '--ignore-scripts'], { stdio: 'inherit' })\n\nconst after = danglingLinks()\nif (after.length > 0) {\n  report(after)\n  throw new Error(`${String(after.length)} store link(s) still do not resolve after a forced install; the cause is recorded in doc/troubleshooting/pnpm-symlinked-store-path.md`)\n}\nconsole.log(`store links: pnpm rewrote ${String(before.length)} dangling link(s), every ${overrideNames.join(', ')} link now resolves`)",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:prepare:pnpm:others:approve-builds
# Workspace: root task runs in the checkout
adhoc_tool(
    name="prepare.pnpm.others.approve-builds",
    runnable="//:pnpm",
    args=["approve-builds", "sharp"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:prepare:pnpm:others:files
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="prepare.pnpm.others.files",
    runnable="//:file-enforcer",
    args=["write"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "FILE_ENFORCER_IDLE_SECONDS",
    ],
    timeout=900,
    log_output=True,
)

# task //:prepare:playwright
# Workspace: root task runs in the checkout
adhoc_tool(
    name="prepare.playwright",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\nrunWorkspaceNode('package/monorepo-task/core-exec', 'playwright-image', [])",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:prepare:android
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="_prepare.android_step_0",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "const { existsSync } = await import('node:fs')\nconst { join, resolve } = await import('node:path')\nconst { execFileSync } = await import('node:child_process')\nconst findMonorepoRoot = (start) => {\n  let current = resolve(start)\n  while (!existsSync(join(current, 'pants.toml'))) {\n    const parent = resolve(current, '..')\n    if (parent === current) { return resolve(start) }\n    current = parent\n  }\n  return current\n}\nconst monorepoRoot = findMonorepoRoot(process.cwd())\nconst runWorkspaceNode = (packagePath, entryName, entryArgs) => {\n  const packageRoot = join(monorepoRoot, packagePath)\n  const built = join(packageRoot, 'dist', 'final', 'node', entryName + '.mjs')\n  const source = join(packageRoot, 'src', entryName + '.ts')\n  const entry = existsSync(built) ? built : existsSync(source) ? source : null\n  if (entry === null) { throw new Error('missing built or source entry: ' + packagePath + '/' + entryName) }\n  execFileSync('node', [entry, ...entryArgs], { stdio: 'inherit' })\n}\nconst ensureOxlintConfig = () => {\n  runWorkspaceNode('package/monorepo-task/core-exec', 'ensure-oxlint-config', [])\n}\n\n\nconst runChromapm = (verbArgs) => {\n  try {\n    runWorkspaceNode('package/monorepo-task/core-exec', 'chromapm', [...verbArgs, ...[]])\n  } catch (error) {\n    // The program printed why it failed; only a failure of the runner itself has no status to pass on.\n    if (typeof error.status !== 'number') { throw error }\n    process.exit(error.status)\n  }\n}\n\nrunChromapm(['install'])\n// No lock row names an NDK: it is the highest one GitHub's machines carry.\nrunWorkspaceNode('package/monorepo-task/core-exec', 'give-the-android-sdk-githubs-highest-ndk', [])",
    ],
    execution_dependencies=["//:gitignore"],
    log_output=True,
    timeout=900,
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "DBUS_SESSION_BUS_ADDRESS",
        "USER",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
    ],
    workdir=".",
    outputs_match_mode="allow_empty",
    cache_scope="session",
    environment="workspace",
    tags=["manual"],
)

adhoc_tool(
    name="prepare.android",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_prepare.android_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "ANDROID_HOME",
        "ANDROID_NDK_HOME",
        "ANDROID_SERIAL",
        "JAVA_HOME",
    ],
    timeout=900,
    log_output=True,
)

# task //:prepareAndBuild
# Workspace: root task runs in the checkout
run_shell_command(
    name="prepareAndBuild",
    command="pants --no-pantsd export-codegen //:prepare && pants --no-pantsd export-codegen //:build",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:prepareAndBuild--allowFailure
# Workspace: root task runs in the checkout
run_shell_command(
    name="prepareAndBuild--allowFailure",
    command="pants --no-pantsd export-codegen //:prepare || true; pants --no-pantsd export-codegen //:build || true",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:sync:files
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="sync.files",
    runnable="//:file-enforcer",
    args=["write"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "FILE_ENFORCER_IDLE_SECONDS",
    ],
    timeout=900,
    log_output=True,
)

# task //:check:files
# Workspace: root task runs in the checkout
# Checks tracked generated outputs only: local outputs are gitignored per-checkout state.
adhoc_tool(
    name="check.files",
    runnable="//:file-enforcer",
    args=["check", "--outputs", "committed"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "FILE_ENFORCER_IDLE_SECONDS",
    ],
    timeout=900,
    log_output=True,
)

# task //:watch:sync:files
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="watch.sync.files",
    runnable="//:file-enforcer",
    args=["watch"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "FILE_ENFORCER_IDLE_SECONDS",
    ],
    timeout=86400,
    log_output=True,
)

# task //:secrets:edit
# Workspace: root task runs in the checkout
adhoc_tool(
    name="_secrets.edit_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", "//package/env-local-json/core:build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_secrets.edit_step_1",
    runnable="//:node",
    args=[
        "package/env-local-json/core/dist/final/node/bin.mjs",
        "edit",
        ".env.local.json",
    ],
    execution_dependencies=["//:gitignore", ":_secrets.edit_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="secrets.edit",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_secrets.edit_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:secrets:migrate
# Workspace: root task runs in the checkout
adhoc_tool(
    name="_secrets.migrate_step_0",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", "//package/search-fetch/core:build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="_secrets.migrate_step_1",
    runnable="//:node",
    args=["package/search-fetch/core/dist/final/node/migrate.mjs"],
    execution_dependencies=["//:gitignore", ":_secrets.migrate_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

adhoc_tool(
    name="secrets.migrate",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_secrets.migrate_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //:catalog:tighten
# Workspace: root task runs in the checkout
run_shell_command(
    name="catalog.tighten",
    command="exec node package/dependency-catalog/cli-tighten/src/index.ts \"$@\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# task //:deps:update
# Workspace: root task runs in the checkout
adhoc_tool(
    name="deps.update",
    runnable="//:node",
    args=["package/deps-update/cli/src/index.ts"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:page:weight
# Workspace: root task runs in the checkout
adhoc_tool(
    name="page.weight",
    runnable="//:node",
    args=["package/page-weight/cli/src/index.ts"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:fix:reinstall
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="fix.reinstall",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { rmSync } = await import('node:fs')\nconst { execFileSync } = await import('node:child_process')\nrmSync('node_modules', { recursive: true, force: true })\nexecFileSync('pnpm', ['install'], { stdio: 'inherit' })",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:npm:package:pack
# Workspace: runs shell text or a checkout executable from the workspace
adhoc_tool(
    name="npm.package.pack",
    runnable="//:sh",
    args=[
        "-c",
        "pnpm --filter \"./package/$NPM_PACKAGE\" pack --pack-destination \"$NPM_PACK_DIR\"",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=[
        "PATH",
        "HOME",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "NPM_PACKAGE",
        "NPM_PACK_DIR",
    ],
    timeout=900,
    log_output=True,
)

# task //:npm:package:publish
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="npm.package.publish",
    runnable="//:sh",
    args=[
        "-c",
        "npm publish \"$NPM_PACK_DIR\"/*.tgz --access public --provenance --registry=https://registry.npmjs.org",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "NPM_PACK_DIR"],
    timeout=900,
    tags=["manual"],
    log_output=True,
)

# task //:changeset:add
# Workspace: root task runs in the checkout
adhoc_tool(
    name="changeset.add",
    runnable="//:changeset",
    args=["add"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:changeset:status
# Workspace: root task runs in the checkout
adhoc_tool(
    name="changeset.status",
    runnable="//:changeset",
    args=["status", "--verbose"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:changeset:version
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_changeset.version_step_0",
    runnable="//:changeset",
    args=["version"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_changeset.version_step_1",
    runnable="//:monochromatic-git-policy-cli",
    args=[
        "monochromatic-git-policy-cli",
        "fix",
        "--all",
        "--policy",
        "mono/dependent-version-bump",
    ],
    execution_dependencies=["//:gitignore", ":_changeset.version_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_changeset.version_step_2",
    runnable="//:pnpm",
    args=["install", "--lockfile-only"],
    execution_dependencies=["//:gitignore", ":_changeset.version_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="changeset.version",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_changeset.version_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# The changesets action reads every changed package's changelog, so its own script runs only changeset version.
adhoc_tool(
    name="changeset.version_changesets",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_changeset.version_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# Runs on the version pull request's branch after the changesets action, which must not see packages without changelogs.
adhoc_tool(
    name="_changeset.version_dependents_step_0",
    runnable="//:monochromatic-git-policy-cli",
    args=[
        "monochromatic-git-policy-cli",
        "fix",
        "--all",
        "--policy",
        "mono/dependent-version-bump",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_changeset.version_dependents_step_1",
    runnable="//:pnpm",
    args=["install", "--lockfile-only"],
    execution_dependencies=["//:gitignore", ":_changeset.version_dependents_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="changeset.version_dependents",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=["//:gitignore", ":_changeset.version_dependents_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:changeset:build
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="changeset.build",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nimport { execFileSync, } from 'node:child_process';\nimport { mkdirSync, mkdtempDisposableSync, readFileSync, } from 'node:fs';\nimport { join, relative, } from 'node:path';\n\nconst scratchBase = join(process.cwd() ?? process.cwd(), 'node_modules', '.monochromatic', 'task-scratch');\nmkdirSync(scratchBase, { recursive: true, });\n\ntype PlanEntry = { readonly kind: string; readonly name: string; };\ntype WorkspacePackage = { readonly name: string; readonly path: string; };\n\nfunction buildPublishPlan(): void {\n  using planDirectory = mkdtempDisposableSync(join(scratchBase, 'changeset-plan-',),);\n  const planPath = join(planDirectory.path, 'plan.json',);\n  execFileSync('changeset', ['publish-plan', '--output', planPath,], { stdio: 'inherit', },);\n  const { plan, } = JSON.parse(readFileSync(planPath, 'utf8',),) as { readonly plan: readonly (readonly PlanEntry[])[]; };\n  const names = plan.flat().filter(function isPublish(entry,) { return entry.kind === 'publish'; },).map(function toName(entry,) { return entry.name; },);\n  if (names.length === 0) {\n    console.log('changeset:build: the publish plan is empty; nothing to build',);\n    return;\n  }\n  const workspace = JSON.parse(execFileSync('pnpm', ['list', '--recursive', '--depth', '-1', '--json',], { encoding: 'utf8', },),) as readonly WorkspacePackage[];\n  for (const name of names) {\n    const entry = workspace.find(function byName(candidate,) { return candidate.name === name; },);\n    if (entry === undefined)\n      throw new Error(`changeset:build: workspace package ${name} is in the publish plan but not in the workspace`,);\n    const task = `//${relative(process.cwd(), entry.path,)}:build`;\n    console.log(`changeset:build: ${name} -> pants --no-pantsd export-codegen ${task}`,);\n    execFileSync('pants', ['--no-pantsd', 'export-codegen', task,], { stdio: 'inherit', },);\n  }\n}\n\nbuildPublishPlan();",
    ],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:changeset"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //:music-player-flatpak-repository-trial
# Workspace: runs the local Worker trial of the Flatpak repository on a disposable machine
run_shell_command(
    name="music-player-flatpak-repository-trial",
    command="exec node doc/planning/music-player-desktop-the-flatpak-repository-of-our-own-evidence/scripts/publish-and-update-flatpak-repository-trial.ts",
    execution_dependencies=["//:gitignore"],
    workdir=".",
)

# What every check of every package reads beside its own packages.
files(
    name="what_every_check_reads",
    sources=[
        ".browserslistrc",
        ".cargo/config.toml",
        ".gitignore",
        "browserslist-data.lock.json",
        "chromapm.lock.json",
        "chromapm.plan.jsonc",
        "clippy.toml",
        "oxlint.config.ts",
        "package.json",
        "pants.toml",
        "pnpm-lock.yaml",
        "pnpm-workspace.yaml",
        "rustfmt.toml",
        "tsconfig.json",
        "unit_test_exempt_packages.json",
    ],
)

# The lint rules are packages of this repository, so a changed rule is a change for every lint.
target(
    name="what_oxlint_reads",
    dependencies=[
        "//package/config/oxlint:reads",
        "//package/oxlint-plugin/no-restricted-syntax:reads",
        "//package/oxlint-plugin/prefer-readonly-parameter-type:reads",
        "//package/oxlint-plugin/shared:reads",
        "//package/oxlint-plugin/stylistic:reads",
        "//package/oxlint-plugin/test-import:reads",
        "//package/oxlint-plugin/test-support:reads",
        "//package/oxlint-plugin/tsdoc:reads",
    ],
)

# Files outside a package that only a few checks read.
files(name="file_AGENTS_md", sources=["AGENTS.md"])
files(name="file_BUILD", sources=["BUILD"])
files(name="file_LICENSE", sources=["LICENSE"])
files(name="file_SECURITY_md", sources=["SECURITY.md"])
files(name="file_agents_skills_testing_practices_SKILL_md", sources=[".agents/skills/testing-practices/SKILL.md"])
files(name="file_bunfig_toml", sources=["bunfig.toml"])
files(name="file_claude_plugin_marketplace_json", sources=[".claude-plugin/marketplace.json"])
files(name="file_doc_audit_regex_necessity_build_mirror_mjs", sources=["doc/audit/regex-necessity/build-mirror.mjs"])
files(name="file_doc_audit_regex_necessity_pattern_analysis_mjs", sources=["doc/audit/regex-necessity/pattern-analysis.mjs"])
files(name="file_doc_audit_regex_necessity_pipeline_mjs", sources=["doc/audit/regex-necessity/pipeline.mjs"])
files(name="file_doc_audit_regex_necessity_reconcile_mjs", sources=["doc/audit/regex-necessity/reconcile.mjs"])
files(name="file_doc_decision_codex_shell_worker_limits_md", sources=["doc/decision/codex-shell-worker-limits.md"])
files(name="file_doc_dependency_blocklist_md", sources=["doc/dependency-blocklist.md"])
files(name="file_doc_handover_pi_auto_mode_current_frontier_md", sources=["doc/handover/pi-auto-mode-current-frontier.md"])
files(name="file_doc_howto_deprecate_package_md", sources=["doc/howto/deprecate-package.md"])
files(name="file_doc_planning_codex_shell_worker_budget_md", sources=["doc/planning/codex-shell-worker-budget.md"])
files(name="file_doc_troubleshooting_claude_code_opus_5_premature_turn_end_md", sources=["doc/troubleshooting/claude-code-opus-5-premature-turn-end.md"])
files(name="file_doc_troubleshooting_codex_background_commands_md", sources=["doc/troubleshooting/codex-background-commands.md"])
files(name="file_doc_troubleshooting_codex_hook_exit_127_missing_bash_limit_md", sources=["doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md"])
files(name="file_doc_troubleshooting_codex_shell_worker_limits_md", sources=["doc/troubleshooting/codex-shell-worker-limits.md"])
files(name="file_doc_troubleshooting_libvirt_undefine_leaves_an_active_domain_running_md", sources=["doc/troubleshooting/libvirt-undefine-leaves-an-active-domain-running.md"])
files(name="file_dprint_json", sources=["dprint.json"])
files(name="file_duplicate_prose_config_jsonc", sources=["duplicate-prose.config.jsonc"])
files(name="file_editorconfig", sources=[".editorconfig"])
files(name="file_eslintignore", sources=[".eslintignore"])
files(name="file_final_message_ledger_md", sources=["final-message-ledger.md"])
files(name="file_forbidden_strings_append_txt", sources=["forbidden-strings.append.txt"])
files(name="file_github_actions_repo_tools_setup_action_yml", sources=[".github/actions/repo-tools-setup/action.yml"])
files(name="file_github_workflows_cargo_publish_yml", sources=[".github/workflows/cargo-publish.yml"])
files(name="file_github_workflows_ide_release_yml", sources=[".github/workflows/ide-release.yml"])
files(name="file_github_workflows_monochromatic_lint_config_jsonc", sources=[".github/workflows/monochromatic-lint.config.jsonc"])
files(name="file_github_workflows_music_player_release_yml", sources=[".github/workflows/music-player-release.yml"])
files(name="file_github_workflows_pnpr_publish_yml", sources=[".github/workflows/pnpr-publish.yml"])
files(name="file_github_workflows_push_checks_yml", sources=[".github/workflows/push-checks.yml"])
files(name="file_github_workflows_site_publish_yml", sources=[".github/workflows/site-publish.yml"])
files(name="file_green", sources=["green"])
files(name="file_idea_AndroidProjectSystem_xml", sources=[".idea/AndroidProjectSystem.xml"])
files(name="file_idea_OxcSettings_xml", sources=[".idea/OxcSettings.xml"])
files(name="file_idea_OxfmtSettings_xml", sources=[".idea/OxfmtSettings.xml"])
files(name="file_idea_codeStyles_codeStyleConfig_xml", sources=[".idea/codeStyles/codeStyleConfig.xml"])
files(name="file_idea_compiler_xml", sources=[".idea/compiler.xml"])
files(name="file_idea_cssdialects_xml", sources=[".idea/cssdialects.xml"])
files(name="file_idea_deviceManager_xml", sources=[".idea/deviceManager.xml"])
files(name="file_idea_dprintProjectConfig_xml", sources=[".idea/dprintProjectConfig.xml"])
files(name="file_idea_encodings_xml", sources=[".idea/encodings.xml"])
files(name="file_idea_externalDependencies_xml", sources=[".idea/externalDependencies.xml"])
files(name="file_idea_fileColors_xml", sources=[".idea/fileColors.xml"])
files(name="file_idea_gradle_xml", sources=[".idea/gradle.xml"])
files(name="file_idea_inspectionProfiles_Project_Default_xml", sources=[".idea/inspectionProfiles/Project_Default.xml"])
files(name="file_idea_inspectionProfiles_profiles_settings_xml", sources=[".idea/inspectionProfiles/profiles_settings.xml"])
files(name="file_idea_j2kLlmSettings_xml", sources=[".idea/j2kLlmSettings.xml"])
files(name="file_idea_jsLibraryMappings_xml", sources=[".idea/jsLibraryMappings.xml"])
files(name="file_idea_jsLinters_eslint_xml", sources=[".idea/jsLinters/eslint.xml"])
files(name="file_idea_jsonCatalog_xml", sources=[".idea/jsonCatalog.xml"])
files(name="file_idea_jsonSchemas_xml", sources=[".idea/jsonSchemas.xml"])
files(name="file_idea_kotlinc_xml", sources=[".idea/kotlinc.xml"])
files(name="file_idea_markdown_xml", sources=[".idea/markdown.xml"])
files(name="file_idea_misc_xml", sources=[".idea/misc.xml"])
files(name="file_idea_opentofu_settings_xml", sources=[".idea/opentofu_settings.xml"])
files(name="file_idea_reason_xml", sources=[".idea/reason.xml"])
files(name="file_idea_scopes_Bench_xml", sources=[".idea/scopes/Bench.xml"])
files(name="file_idea_vcs_xml", sources=[".idea/vcs.xml"])
files(name="file_lfsconfig", sources=[".lfsconfig"])
files(name="file_monochromatic_code_workspace", sources=["monochromatic.code-workspace"])
files(name="file_monochromatic_git_policy_cli_config_jsonc", sources=["monochromatic-git-policy-cli.config.jsonc"])
files(name="file_monochromatic_lint_config_jsonc", sources=["monochromatic-lint.config.jsonc"])
files(name="file_node_config_json", sources=["node.config.json"])
files(name="file_package_claude_code_plugin_research_agent_claude_plugin_plugin_json", sources=["package/claude-code-plugin/research-agent/.claude-plugin/plugin.json"])
files(name="file_package_paused_README_md", sources=["package-paused/README.md"])
files(name="file_playwright_Dockerfile", sources=["playwright.Dockerfile"])
files(name="file_playwright_active_package_discovery_ts", sources=["playwright/active-package-discovery.ts"])
files(name="file_playwright_browser_config_ts", sources=["playwright.browser.config.ts"])
files(name="file_playwright_e2e_config_ts", sources=["playwright.e2e.config.ts"])
files(name="file_playwright_harness_routes_json", sources=["playwright/harness-routes.json"])
files(name="file_playwright_test_harness_html", sources=["playwright/test-harness.html"])
files(name="file_pnpmfile_mjs", sources=[".pnpmfile.mjs"])
files(name="file_pnpmfile_policies_json", sources=[".pnpmfile.policies.json"])
files(name="file_rust_catalog_toml", sources=["rust-catalog.toml"])
files(name="file_sandbox_deps_json", sources=["sandbox-deps.json"])
files(name="file_slopo_ignore_txt", sources=["slopo.ignore.txt"])
files(name="file_socket_json", sources=["socket.json"])
files(name="file_speed_test_entries_json", sources=["speed_test_entries.json"])
files(name="file_triage_run_15_out", sources=["triage-run-15.out"])
files(name="files_Cargo_lock", sources=["**/Cargo.lock"])
files(name="files_LICENSES", sources=["LICENSES/**"])
files(name="files_github", sources=[".github/**"])
files(name="files_github_actions", sources=[".github/actions/**"])
files(name="files_github_actions_action_yml", sources=[".github/actions/*/action.yml"])
files(name="files_github_actions_cargo_github_release_crate", sources=[".github/actions/cargo-github-release-crate/**"])
files(name="files_github_actions_pants_setup", sources=[".github/actions/pants-setup/**"])
files(name="files_github_actions_repo_tools_setup", sources=[".github/actions/repo-tools-setup/**"])
files(name="files_github_workflows", sources=[".github/workflows/**"])
files(name="files_github_workflows_yml", sources=[".github/workflows/*.yml"])
files(name="files_package_BUILD", sources=["package/*/*/BUILD"])
files(name="files_package_Cargo_toml", sources=["package/**/Cargo.toml"])
files(name="files_package_browser_test_ts", sources=["package/**/*.browser.test.ts"])
files(name="files_package_e2e_test_ts", sources=["package/**/*.e2e.test.ts"])
files(name="files_package_package_json", sources=["package/*/*/package.json"])
files(name="files_package_pi_plugin_src_verify_extension_ts", sources=["package/pi-plugin/*/src/verify-extension.ts"])
files(name="files_package_rolldown_config_ts", sources=["package/*/*/rolldown.*.config.ts"])
files(name="files_package_test_fixture", sources=["package/test-fixture/**"])
files(name="files_package_tsconfig_json", sources=["package/*/*/tsconfig.*.json"])

# Everything that belongs to no package.
files(
    name="files_outside_the_packages",
    sources=["*", ".agents/**", ".github/**", "LICENSES/**", "doc/**", "playwright/**"],
)
target(name="own_checks_read", dependencies=[":files_outside_the_packages"])
files(name="configuration_of_the_repository_linter", sources=["monochromatic-lint.config.jsonc"])
check(
    "check.repository-lint",
    "git ls-files -z ':!package' ':!package-paused' ':!package-deprecated' | xargs --null monochromatic-lint --no-error-on-unmatched-pattern",
)
check("check.agents-rules", "true", needs=["//:lint.agents-rules"])
check("check.pnpm-overrides", "true", needs=["//:lint.pnpm-overrides"])
check("check.skills", "node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoicm9vdHMiLCJ2YXJpYWRpYyI6dHJ1ZSwicmVxdWlyZWQiOmZhbHNlfV19 WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuaW1wb3J0IHsgZXhpc3RzU3luYywgcmVhZGRpclN5bmMsIHJlYWRGaWxlU3luYyB9IGZyb20gJ25vZGU6ZnMnO1xuaW1wb3J0IHsgam9pbiwgcmVzb2x2ZSB9IGZyb20gJ25vZGU6cGF0aCc7XG5pbXBvcnQgeyBwYXJzZSB9IGZyb20gJ3lhbWwnO1xuXG5jb25zdCBBTExPV0VEX0tFWVMgPSBuZXcgU2V0KFtcbiAgJ25hbWUnLFxuICAnZGVzY3JpcHRpb24nLFxuICAnbGljZW5zZScsXG4gICdjb21wYXRpYmlsaXR5JyxcbiAgJ21ldGFkYXRhJyxcbiAgJ2FsbG93ZWQtdG9vbHMnLFxuICAnb3duZXInLFxuICAndGFncycsXG4gICdkaXNhYmxlLW1vZGVsLWludm9jYXRpb24nLFxuXSk7XG5jb25zdCBOQU1FX1BBVFRFUk4gPSAvXlthLXowLTldKygtW2EtejAtOV0rKSokL3U7XG5cbmNvbnN0IHBhc3NlZFJvb3RzID0gSlNPTi5wYXJzZShwcm9jZXNzLmVudi51c2FnZV9yb290c19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKTtcbmNvbnN0IHJvb3RzID0gcGFzc2VkUm9vdHMubGVuZ3RoID4gMCA/IHBhc3NlZFJvb3RzIDogWycuYWdlbnRzL3NraWxscyddO1xuY29uc3QgcHJvYmxlbXMgPSBbXTtcbmNvbnN0IHdhcm5pbmdzID0gW107XG5sZXQgY2hlY2tlZCA9IDA7XG5cbmZvciAoY29uc3Qgcm9vdCBvZiByb290cykge1xuICBjb25zdCByb290RGlyID0gcmVzb2x2ZShyb290KTtcbiAgaWYgKCFleGlzdHNTeW5jKHJvb3REaXIpKSB7XG4gICAgcHJvYmxlbXMucHVzaChgJHtyb290fTogbm8gc3VjaCBza2lsbCByb290YCk7XG4gICAgY29udGludWU7XG4gIH1cbiAgZm9yIChjb25zdCBlbnRyeSBvZiByZWFkZGlyU3luYyhyb290RGlyLCB7IHdpdGhGaWxlVHlwZXM6IHRydWUgfSkpIHtcbiAgICBpZiAoIWVudHJ5LmlzRGlyZWN0b3J5KCkpIGNvbnRpbnVlO1xuICAgIGNvbnN0IGZpbGUgPSBqb2luKHJvb3REaXIsIGVudHJ5Lm5hbWUsICdTS0lMTC5tZCcpO1xuICAgIGlmICghZXhpc3RzU3luYyhmaWxlKSkgY29udGludWU7XG4gICAgY2hlY2tlZCArPSAxO1xuICAgIGNvbnN0IHRleHQgPSByZWFkRmlsZVN5bmMoZmlsZSwgJ3V0ZjgnKTtcbiAgICBjb25zdCBibG9jayA9IC9eLS0tXFxyP1xcbihbXFxzXFxTXSo/KVxccj9cXG4tLS0vdS5leGVjKHRleHQpO1xuICAgIGlmIChibG9jayA9PT0gbnVsbCkge1xuICAgICAgcHJvYmxlbXMucHVzaChgJHtmaWxlfTogbm8gY2xvc2VkIC0tLSBmcm9udG1hdHRlciBibG9ja2ApO1xuICAgICAgY29udGludWU7XG4gICAgfVxuICAgIGxldCBkYXRhO1xuICAgIHRyeSB7XG4gICAgICBkYXRhID0gcGFyc2UoYmxvY2tbMV0pO1xuICAgIH0gY2F0Y2ggKGVycm9yKSB7XG4gICAgICBwcm9ibGVtcy5wdXNoKGAke2ZpbGV9OiAke2Vycm9yLmNvZGUgPz8gZXJyb3IubmFtZX06ICR7U3RyaW5nKGVycm9yLm1lc3NhZ2UpLnNwbGl0KCdcXG4nKVswXX1gKTtcbiAgICAgIGNvbnRpbnVlO1xuICAgIH1cbiAgICBpZiAoZGF0YSA9PT0gbnVsbCB8fCB0eXBlb2YgZGF0YSAhPT0gJ29iamVjdCcgfHwgQXJyYXkuaXNBcnJheShkYXRhKSkge1xuICAgICAgcHJvYmxlbXMucHVzaChgJHtmaWxlfTogZnJvbnRtYXR0ZXIgaXMgbm90IGEgbWFwcGluZ2ApO1xuICAgICAgY29udGludWU7XG4gICAgfVxuICAgIGNvbnN0IG5hbWUgPSBkYXRhLm5hbWU7XG4gICAgY29uc3QgZGVzY3JpcHRpb24gPSBkYXRhLmRlc2NyaXB0aW9uO1xuICAgIGlmICh0eXBlb2YgbmFtZSAhPT0gJ3N0cmluZycgfHwgbmFtZS5sZW5ndGggPT09IDApIHtcbiAgICAgIHByb2JsZW1zLnB1c2goYCR7ZmlsZX06IG1pc3NpbmcgbmFtZWApO1xuICAgIH0gZWxzZSB7XG4gICAgICBpZiAoIU5BTUVfUEFUVEVSTi50ZXN0KG5hbWUpKSBwcm9ibGVtcy5wdXNoKGAke2ZpbGV9OiBuYW1lICR7bmFtZX0gaXMgbm90IGtlYmFiLWNhc2VgKTtcbiAgICAgIGlmIChuYW1lLmxlbmd0aCA+IDY0KSBwcm9ibGVtcy5wdXNoKGAke2ZpbGV9OiBuYW1lIGlzICR7bmFtZS5sZW5ndGh9IGNoYXJhY3RlcnMgKG1heCA2NClgKTtcbiAgICAgIGlmIChuYW1lICE9PSBlbnRyeS5uYW1lKSB7XG4gICAgICAgIHByb2JsZW1zLnB1c2goYCR7ZmlsZX06IG5hbWUgJHtuYW1lfSBkb2VzIG5vdCBtYXRjaCBkaXJlY3RvcnkgJHtlbnRyeS5uYW1lfWApO1xuICAgICAgfVxuICAgIH1cbiAgICBpZiAodHlwZW9mIGRlc2NyaXB0aW9uICE9PSAnc3RyaW5nJyB8fCBkZXNjcmlwdGlvbi5sZW5ndGggPT09IDApIHtcbiAgICAgIHByb2JsZW1zLnB1c2goYCR7ZmlsZX06IG1pc3NpbmcgZGVzY3JpcHRpb25gKTtcbiAgICB9IGVsc2UgaWYgKGRlc2NyaXB0aW9uLmxlbmd0aCA+IDEwMjQpIHtcbiAgICAgIHByb2JsZW1zLnB1c2goYCR7ZmlsZX06IGRlc2NyaXB0aW9uIGlzICR7ZGVzY3JpcHRpb24ubGVuZ3RofSBjaGFyYWN0ZXJzIChtYXggMTAyNClgKTtcbiAgICB9XG4gICAgZm9yIChjb25zdCBrZXkgb2YgT2JqZWN0LmtleXMoZGF0YSkpIHtcbiAgICAgIGlmICghQUxMT1dFRF9LRVlTLmhhcyhrZXkpKSB3YXJuaW5ncy5wdXNoKGAke2ZpbGV9OiB1bmtub3duIGZyb250bWF0dGVyIGtleSAke2tleX1gKTtcbiAgICB9XG4gIH1cbn1cblxuZm9yIChjb25zdCBwcm9ibGVtIG9mIHByb2JsZW1zKSBjb25zb2xlLmVycm9yKHByb2JsZW0pO1xuZm9yIChjb25zdCB3YXJuaW5nIG9mIHdhcm5pbmdzKSBjb25zb2xlLmVycm9yKGB3YXJuaW5nOiAke3dhcm5pbmd9YCk7XG5jb25zb2xlLmxvZyhcbiAgYGxpbnQ6c2tpbGxzOiAke2NoZWNrZWR9IFNLSUxMLm1kIGZpbGVzIGNoZWNrZWQsICR7cHJvYmxlbXMubGVuZ3RofSBwcm9ibGVtcywgJHt3YXJuaW5ncy5sZW5ndGh9IHdhcm5pbmdzYCxcbik7XG5pZiAocHJvYmxlbXMubGVuZ3RoID4gMCkgcHJvY2Vzcy5leGl0Q29kZSA9IDE7Il0= \"$@\"")
check(
    "check.generated-files",
    # The outputs Git ignores are written first, because a fresh checkout has none of them.
    "file-enforcer check --outputs committed && file-enforcer write --outputs local && file-enforcer check",
    reads=["//:files_package_Cargo_toml", "//:files_package_package_json"],
)
check("check.toolchain-lock", "chromapm install --lockfile-only --frozen-lockfile")
check("check.cache-folder-names", "true", needs=["//:lint.chromapm-cache-folder-names"])
check("check.forced-removal-records", "true", needs=["//:lint.forced-removal-record-amendments"])
check(
    "check.browser-tests",
    "node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBleGVjRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbi8vIFRoZSBsb3dlc3QgZGlzayB3ZWlnaHQgYW5kIHRoZSBwb2RtYW4gYm91bmQgb3B0aW9ucyBjb21lIGZyb20gcGFja2FnZS9jb250YWluZXItbGltaXQvY29yZSAocmVwb3NpdG9yeSBydWxlIEhYUikuXG5jb25zdCB7IGNvbnRhaW5lckxpbWl0QXJndW1lbnRzIH0gPSBhd2FpdCBpbXBvcnQocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnVybCcpLnBhdGhUb0ZpbGVVUkwocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlL2NvbnRhaW5lci1saW1pdC9jb3JlL3NyYy9pbmRleC50cycpKS5ocmVmKVxuLy8gVGhlIHNoYXJlZCBwbnBtIHN0b3JlLCBtb3VudGVkIHJlYWQtb25seSBhdCB0aGUgcGF0aCB0aGlzIGNoZWNrb3V0J3Mgbm9kZV9tb2R1bGVzIGxpbmtzIG5hbWUsIHNvIGBucHggcGxheXdyaWdodGBcbi8vIHJlc29sdmVzIHRoZSB3b3Jrc3BhY2UncyBvd24gUGxheXdyaWdodCBpbnN0ZWFkIG9mIG5vdGhpbmcgKHBhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzKS5cbmNvbnN0IHsgcG5wbVN0b3JlTW91bnRBcmd1bWVudHMgfSA9IGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6cGF0aCcpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJ3BhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzJykpLmhyZWYpXG4vLyBPbmUgcnVsZSB0aWVzIHRoZSB3b3JrZXIgY291bnQgdG8gdGhlIGJvdW5kOiBhIHdvcmtlciBvZiB0aGUgYnJvd3NlciBzdWl0ZXMgbmVlZHMgYXQgbW9zdCBvbmUgQ1BVIGFuZCBhYm91dCBoYWxmIGFcbi8vIEdpQiwgc28gdGhlIGJvdW5kIGlzIG9uZSBDUFUgcGVyIHdvcmtlciBhbmQgb25lIEdpQiBwZXIgd29ya2VyIHBsdXMgb25lIEdpQiBmb3IgdGhlIGJyb3dzZXJzJyBvd24gZml4ZWQgY29zdC5cbi8vIFRoZSB3b3JrZXItY291bnQgc3R1ZHkgYmVsb3cgcmFuIG9uIHRoZSBoZWF2aWVzdCBzaGFwZSB0aGlzIHN1aXRlIGhhcyBoYWQsIGV2ZXJ5IE9QRlMgdGVzdCBmaWxlIG9uIGEgcGVyc2lzdGVudFxuLy8gY29udGV4dCwgd2hvbGUgc3VpdGUsIHRocmVlIHByb2plY3RzLCBwZWFrIG9mIGEgb25lLXNlY29uZCBzYW1wbGUgb2YgYHBvZG1hbiBzdGF0c2AsIGhvc3QgbG9hZCBhdmVyYWdlIDU1IHRvIDY4IG9uXG4vLyA4IENQVXM6XG4vL1xuLy8gICB3b3JrZXJzICBib3VuZCAgICAgcGVhayBtZW1vcnkgIHBlYWsgQ1BVICBwZWFrIHByb2Nlc3NlcyAgd2FsbCB0aW1lICAyMDI2LTExLTA4XG4vLyAgIDIgICAgICAgIDRnLzRjcHUgICAxLDkzNiBNaUIgICAgMjUwJSAgICAgIDY4MCAgICAgICAgICAgICAzMS42IHMgICAgIDIzOjIyOjIwLTA1OjAwXG4vLyAgIDQgICAgICAgIDRnLzRjcHUgICAyLDgwNyBNaUIgICAgMjg2JSAgICAgIDEsMTI5ICAgICAgICAgICAzMy40IHMgICAgIDIzOjIyOjUyLTA1OjAwXG4vLyAgIDggICAgICAgIDhnLzhjcHUgICA0LDE3NCBNaUIgICAgNTQ2JSAgICAgIDEsODYzICAgICAgICAgICAyMS44IHMgICAgIDIzOjIzOjIyLTA1OjAwLCAzIGZpcmVmb3ggdGVzdHMgbG9zdCB0aGVpciBicm93c2VyXG4vL1xuLy8gVGhlIG1lcmdlZCB0cmVlIGF0IHRoaXMgYm91bmQsIG9uZSBPUEZTIHRlc3QgZmlsZSBvbiBhIHBlcnNpc3RlbnQgY29udGV4dCwgMjAyNi0xMS0wOFQyMzo0MjoxMS0wNTowMCBhdCBsb2FkXG4vLyBhdmVyYWdlIDQyOiAzLDA1MiBNaUIsIDMyOCUgQ1BVLCAxLDI0OCBwcm9jZXNzZXMsIDE5LjUgcywgZXhpdCAwLCB3aGljaCBpcyA2MCUgb2YgdGhlIG1lbW9yeSBjYXAgYW5kIDgyJSBvZiB0aGUgQ1BVXG4vLyBxdW90YS4gOCB3b3JrZXJzIGJvdWdodCAxMiBzIG9mIHdhbGwgdGltZSwgYW5vdGhlciAxLjQgR2lCIGFuZCB0aHJlZSBmaXJlZm94IGNyYXNoZXMsIHNvIHRoZSBib3VuZCBhbmQgdGhlIHdvcmtlclxuLy8gY291bnQgYm90aCBzdG9wIGF0IGZvdXIuIFBsYXl3cmlnaHQncyBvd24gZGVmYXVsdCBpcyBoYWxmIHRoZSBob3N0J3MgMzIgbG9naWNhbCBDUFVzLCBiZWNhdXNlIGEgQ0ZTIHF1b3RhIGRvZXMgbm90XG4vLyBjaGFuZ2Ugd2hhdCBgb3MuY3B1cygpLmxlbmd0aGAgcmVwb3J0cywgc28gd2l0aG91dCB0aGlzIGFyZ3VtZW50IHRoZSBydW4gdXNlZCAxNiB3b3JrZXJzOiBhdCB0aGUgZWFybGllciAyZy8yY3B1XG4vLyBib3VuZCB0aGF0IHdhcyBraWxsZWQgYXQgaXRzIG1lbW9yeSBjYXAgYWZ0ZXIgMTYgbWludXRlcyBvbmNlLCBhbmQgZmFpbGVkIDUzIG9mIDg0IHRlc3RzIGluIGZpcmVmb3ggYW5kIHdlYmtpdCBvblxuLy8gMzAgcyB0aW1lb3V0cyBhbmQgcGFnZSBjcmFzaGVzIGFub3RoZXIgdGltZSAoYm90aCBydW5zIGluIGRvYy9oYW5kb3Zlci9jb250YWluZXItbGltaXRzLWV2ZXJ5d2hlcmUubWQsIHNlY3Rpb24gVGhlXG4vLyBzaGFyZWQgcG5wbSBzdG9yZSBpbnNpZGUgYSBjb250YWluZXIpLiAyMDQ4IHByb2Nlc3NlcyBpcyB3aGF0IGBwb2RtYW4gcnVuIC0taGVscGAgcHJpbnRzIGFzIHRoZSBkZWZhdWx0LCBtYWRlXG4vLyBleHBsaWNpdCAoYnJvd3NlcnMgc3RhcnQgbWFueSB0aHJlYWRzLCBhbmQgdGhyZWFkcyBjb3VudCkuXG5jb25zdCBicm93c2VyU3VpdGVXb3JrZXJDb3VudCA9IDRcbmNvbnN0IHBsYXl3cmlnaHRCb3VuZCA9IHsgbWVtb3J5OiBgJHticm93c2VyU3VpdGVXb3JrZXJDb3VudCArIDF9Z2AsIGNwdXM6IGJyb3dzZXJTdWl0ZVdvcmtlckNvdW50LCBwaWRzTGltaXQ6IDIwNDggfVxuY29uc3QgcnVuUGxheXdyaWdodCA9IChjb25maWcsIGV4dHJhRmxhZ3MgPSBbXSkgPT4ge1xuICBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwbGF5d3JpZ2h0LWltYWdlLnRzJyldLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuICAvLyBBIGNhbGxlciB0aGF0IG5hbWVzIGl0cyBvd24gd29ya2VyIGNvdW50IGtlZXBzIGl0OyB0aGUgYm91bmQgc3RheXMgdGhlIG9uZSBhYm92ZSwgc28gaXQgdGFrZXMgZmV3ZXIgd29ya2VycywgbmV2ZXIgbW9yZS5cbiAgY29uc3Qgd29ya2VyQXJndW1lbnRzID0gYXJncy5zb21lKChhcmd1bWVudCkgPT4gYXJndW1lbnQgPT09ICctLXdvcmtlcnMnIHx8IGFyZ3VtZW50LnN0YXJ0c1dpdGgoJy0td29ya2Vycz0nKSB8fCBhcmd1bWVudCA9PT0gJy1qJyB8fCBhcmd1bWVudC5zdGFydHNXaXRoKCctaicpKSA/IFtdIDogW2AtLXdvcmtlcnM9JHticm93c2VyU3VpdGVXb3JrZXJDb3VudH1gXVxuICBleGVjRmlsZVN5bmMoJ3BvZG1hbicsIFsncnVuJywgJy0tcm0nLCAuLi5jb250YWluZXJMaW1pdEFyZ3VtZW50cyhwbGF5d3JpZ2h0Qm91bmQpLCAnLS1zZWN1cml0eS1vcHQnLCAnbGFiZWw9ZGlzYWJsZScsICctdicsIGAke3Byb2Nlc3MuY3dkKCl9Oi93b3JrYCwgLi4ucG5wbVN0b3JlTW91bnRBcmd1bWVudHMoKSwgJy13JywgJy93b3JrJywgJ21vbm9jaHJvbWF0aWMtcGxheXdyaWdodCcsICducHgnLCAncGxheXdyaWdodCcsICd0ZXN0JywgJy0tY29uZmlnJywgY29uZmlnLCAuLi5leHRyYUZsYWdzLCAuLi53b3JrZXJBcmd1bWVudHMsIC4uLmFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cblxucnVuUGxheXdyaWdodCgncGxheXdyaWdodC5icm93c2VyLmNvbmZpZy50cycpIl0= \"$@\"",
    needs=["//:prepare.playwright"],
    reads=["//:files_package_browser_test_ts"],
    timeout=3600,
)
check(
    "check.e2e-tests",
    "node package/monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBleGVjRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbi8vIFRoZSBsb3dlc3QgZGlzayB3ZWlnaHQgYW5kIHRoZSBwb2RtYW4gYm91bmQgb3B0aW9ucyBjb21lIGZyb20gcGFja2FnZS9jb250YWluZXItbGltaXQvY29yZSAocmVwb3NpdG9yeSBydWxlIEhYUikuXG5jb25zdCB7IGNvbnRhaW5lckxpbWl0QXJndW1lbnRzIH0gPSBhd2FpdCBpbXBvcnQocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnVybCcpLnBhdGhUb0ZpbGVVUkwocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlL2NvbnRhaW5lci1saW1pdC9jb3JlL3NyYy9pbmRleC50cycpKS5ocmVmKVxuLy8gVGhlIHNoYXJlZCBwbnBtIHN0b3JlLCBtb3VudGVkIHJlYWQtb25seSBhdCB0aGUgcGF0aCB0aGlzIGNoZWNrb3V0J3Mgbm9kZV9tb2R1bGVzIGxpbmtzIG5hbWUsIHNvIGBucHggcGxheXdyaWdodGBcbi8vIHJlc29sdmVzIHRoZSB3b3Jrc3BhY2UncyBvd24gUGxheXdyaWdodCBpbnN0ZWFkIG9mIG5vdGhpbmcgKHBhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzKS5cbmNvbnN0IHsgcG5wbVN0b3JlTW91bnRBcmd1bWVudHMgfSA9IGF3YWl0IGltcG9ydChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6dXJsJykucGF0aFRvRmlsZVVSTChwcm9jZXNzLmdldEJ1aWx0aW5Nb2R1bGUoJ25vZGU6cGF0aCcpLnJlc29sdmUocHJvY2Vzcy5jd2QoKSwgJ3BhY2thZ2UvdGVzdC1oYXJuZXNzL2NvcmUtbWF0cml4L3NyYy9wbnBtLXN0b3JlLW1vdW50LnRzJykpLmhyZWYpXG4vLyBPbmUgcnVsZSB0aWVzIHRoZSB3b3JrZXIgY291bnQgdG8gdGhlIGJvdW5kOiBhIHdvcmtlciBvZiB0aGUgYnJvd3NlciBzdWl0ZXMgbmVlZHMgYXQgbW9zdCBvbmUgQ1BVIGFuZCBhYm91dCBoYWxmIGFcbi8vIEdpQiwgc28gdGhlIGJvdW5kIGlzIG9uZSBDUFUgcGVyIHdvcmtlciBhbmQgb25lIEdpQiBwZXIgd29ya2VyIHBsdXMgb25lIEdpQiBmb3IgdGhlIGJyb3dzZXJzJyBvd24gZml4ZWQgY29zdC5cbi8vIFRoZSB3b3JrZXItY291bnQgc3R1ZHkgYmVsb3cgcmFuIG9uIHRoZSBoZWF2aWVzdCBzaGFwZSB0aGlzIHN1aXRlIGhhcyBoYWQsIGV2ZXJ5IE9QRlMgdGVzdCBmaWxlIG9uIGEgcGVyc2lzdGVudFxuLy8gY29udGV4dCwgd2hvbGUgc3VpdGUsIHRocmVlIHByb2plY3RzLCBwZWFrIG9mIGEgb25lLXNlY29uZCBzYW1wbGUgb2YgYHBvZG1hbiBzdGF0c2AsIGhvc3QgbG9hZCBhdmVyYWdlIDU1IHRvIDY4IG9uXG4vLyA4IENQVXM6XG4vL1xuLy8gICB3b3JrZXJzICBib3VuZCAgICAgcGVhayBtZW1vcnkgIHBlYWsgQ1BVICBwZWFrIHByb2Nlc3NlcyAgd2FsbCB0aW1lICAyMDI2LTExLTA4XG4vLyAgIDIgICAgICAgIDRnLzRjcHUgICAxLDkzNiBNaUIgICAgMjUwJSAgICAgIDY4MCAgICAgICAgICAgICAzMS42IHMgICAgIDIzOjIyOjIwLTA1OjAwXG4vLyAgIDQgICAgICAgIDRnLzRjcHUgICAyLDgwNyBNaUIgICAgMjg2JSAgICAgIDEsMTI5ICAgICAgICAgICAzMy40IHMgICAgIDIzOjIyOjUyLTA1OjAwXG4vLyAgIDggICAgICAgIDhnLzhjcHUgICA0LDE3NCBNaUIgICAgNTQ2JSAgICAgIDEsODYzICAgICAgICAgICAyMS44IHMgICAgIDIzOjIzOjIyLTA1OjAwLCAzIGZpcmVmb3ggdGVzdHMgbG9zdCB0aGVpciBicm93c2VyXG4vL1xuLy8gVGhlIG1lcmdlZCB0cmVlIGF0IHRoaXMgYm91bmQsIG9uZSBPUEZTIHRlc3QgZmlsZSBvbiBhIHBlcnNpc3RlbnQgY29udGV4dCwgMjAyNi0xMS0wOFQyMzo0MjoxMS0wNTowMCBhdCBsb2FkXG4vLyBhdmVyYWdlIDQyOiAzLDA1MiBNaUIsIDMyOCUgQ1BVLCAxLDI0OCBwcm9jZXNzZXMsIDE5LjUgcywgZXhpdCAwLCB3aGljaCBpcyA2MCUgb2YgdGhlIG1lbW9yeSBjYXAgYW5kIDgyJSBvZiB0aGUgQ1BVXG4vLyBxdW90YS4gOCB3b3JrZXJzIGJvdWdodCAxMiBzIG9mIHdhbGwgdGltZSwgYW5vdGhlciAxLjQgR2lCIGFuZCB0aHJlZSBmaXJlZm94IGNyYXNoZXMsIHNvIHRoZSBib3VuZCBhbmQgdGhlIHdvcmtlclxuLy8gY291bnQgYm90aCBzdG9wIGF0IGZvdXIuIFBsYXl3cmlnaHQncyBvd24gZGVmYXVsdCBpcyBoYWxmIHRoZSBob3N0J3MgMzIgbG9naWNhbCBDUFVzLCBiZWNhdXNlIGEgQ0ZTIHF1b3RhIGRvZXMgbm90XG4vLyBjaGFuZ2Ugd2hhdCBgb3MuY3B1cygpLmxlbmd0aGAgcmVwb3J0cywgc28gd2l0aG91dCB0aGlzIGFyZ3VtZW50IHRoZSBydW4gdXNlZCAxNiB3b3JrZXJzOiBhdCB0aGUgZWFybGllciAyZy8yY3B1XG4vLyBib3VuZCB0aGF0IHdhcyBraWxsZWQgYXQgaXRzIG1lbW9yeSBjYXAgYWZ0ZXIgMTYgbWludXRlcyBvbmNlLCBhbmQgZmFpbGVkIDUzIG9mIDg0IHRlc3RzIGluIGZpcmVmb3ggYW5kIHdlYmtpdCBvblxuLy8gMzAgcyB0aW1lb3V0cyBhbmQgcGFnZSBjcmFzaGVzIGFub3RoZXIgdGltZSAoYm90aCBydW5zIGluIGRvYy9oYW5kb3Zlci9jb250YWluZXItbGltaXRzLWV2ZXJ5d2hlcmUubWQsIHNlY3Rpb24gVGhlXG4vLyBzaGFyZWQgcG5wbSBzdG9yZSBpbnNpZGUgYSBjb250YWluZXIpLiAyMDQ4IHByb2Nlc3NlcyBpcyB3aGF0IGBwb2RtYW4gcnVuIC0taGVscGAgcHJpbnRzIGFzIHRoZSBkZWZhdWx0LCBtYWRlXG4vLyBleHBsaWNpdCAoYnJvd3NlcnMgc3RhcnQgbWFueSB0aHJlYWRzLCBhbmQgdGhyZWFkcyBjb3VudCkuXG5jb25zdCBicm93c2VyU3VpdGVXb3JrZXJDb3VudCA9IDRcbmNvbnN0IHBsYXl3cmlnaHRCb3VuZCA9IHsgbWVtb3J5OiBgJHticm93c2VyU3VpdGVXb3JrZXJDb3VudCArIDF9Z2AsIGNwdXM6IGJyb3dzZXJTdWl0ZVdvcmtlckNvdW50LCBwaWRzTGltaXQ6IDIwNDggfVxuY29uc3QgcnVuUGxheXdyaWdodCA9IChjb25maWcsIGV4dHJhRmxhZ3MgPSBbXSkgPT4ge1xuICBleGVjRmlsZVN5bmMoJ25vZGUnLCBbcHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksICdwYWNrYWdlJywgJ21vbm9yZXBvLXRhc2snLCAnY29yZS1leGVjJywgJ3NyYycsICdwbGF5d3JpZ2h0LWltYWdlLnRzJyldLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbiAgY29uc3QgYXJncyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuICAvLyBBIGNhbGxlciB0aGF0IG5hbWVzIGl0cyBvd24gd29ya2VyIGNvdW50IGtlZXBzIGl0OyB0aGUgYm91bmQgc3RheXMgdGhlIG9uZSBhYm92ZSwgc28gaXQgdGFrZXMgZmV3ZXIgd29ya2VycywgbmV2ZXIgbW9yZS5cbiAgY29uc3Qgd29ya2VyQXJndW1lbnRzID0gYXJncy5zb21lKChhcmd1bWVudCkgPT4gYXJndW1lbnQgPT09ICctLXdvcmtlcnMnIHx8IGFyZ3VtZW50LnN0YXJ0c1dpdGgoJy0td29ya2Vycz0nKSB8fCBhcmd1bWVudCA9PT0gJy1qJyB8fCBhcmd1bWVudC5zdGFydHNXaXRoKCctaicpKSA/IFtdIDogW2AtLXdvcmtlcnM9JHticm93c2VyU3VpdGVXb3JrZXJDb3VudH1gXVxuICBleGVjRmlsZVN5bmMoJ3BvZG1hbicsIFsncnVuJywgJy0tcm0nLCAuLi5jb250YWluZXJMaW1pdEFyZ3VtZW50cyhwbGF5d3JpZ2h0Qm91bmQpLCAnLS1zZWN1cml0eS1vcHQnLCAnbGFiZWw9ZGlzYWJsZScsICctdicsIGAke3Byb2Nlc3MuY3dkKCl9Oi93b3JrYCwgLi4ucG5wbVN0b3JlTW91bnRBcmd1bWVudHMoKSwgJy13JywgJy93b3JrJywgJ21vbm9jaHJvbWF0aWMtcGxheXdyaWdodCcsICducHgnLCAncGxheXdyaWdodCcsICd0ZXN0JywgJy0tY29uZmlnJywgY29uZmlnLCAuLi5leHRyYUZsYWdzLCAuLi53b3JrZXJBcmd1bWVudHMsIC4uLmFyZ3NdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn1cblxucnVuUGxheXdyaWdodCgncGxheXdyaWdodC5lMmUuY29uZmlnLnRzJykiXQ== \"$@\"",
    needs=["//:prepare.playwright"],
    reads=["//:files_package_e2e_test_ts"],
    timeout=3600,
)
