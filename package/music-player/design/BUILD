# Pants task definitions for this package.

files(
    name="sources",
    sources=[
        "**/*",
        "!dist/**",
        "!target/**",
        "!questions/evidence/gboard-*",
    ],
)

# task //package/music-player/design:build
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build",
    runnable="//:node",
    args=["selected-search-question.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint
adhoc_tool(
    name="lint",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "selected-search-question.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:unit
# The checks of the committed design pages and prose, the same list the package's test task ran before Pants.
adhoc_tool(
    name="test.unit",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":lint",
        ":test.text-scan",
        ":test.offline-pages",
        ":test.candidate-catalog",
        ":test.prose.dashes",
        ":test.prose.emphasis",
        ":test.crease.floor",
        ":test.command-question",
        ":test.evidence-text-scan",
        ":test.evidence-html-scan",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:test:text-scan
adhoc_tool(
    name="test.text-scan",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "text-scan-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:command-question
adhoc_tool(
    name="test.command-question",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "command-question-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:evidence-text-scan
adhoc_tool(
    name="test.evidence-text-scan",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "evidence-text-scan-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:evidence-html-scan
adhoc_tool(
    name="test.evidence-html-scan",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "evidence-html-scan-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:candidate-catalog
adhoc_tool(
    name="test.candidate-catalog",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "candidate-catalog-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:prose:dashes
adhoc_tool(
    name="test.prose.dashes",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "prose-dashes-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:prose:emphasis
adhoc_tool(
    name="test.prose.emphasis",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "prose-emphasis-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:build:search:status-evidence
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.search.status-evidence",
    runnable="//:node",
    args=["search-status-evidence.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:search:status-evidence
adhoc_tool(
    name="lint.search.status-evidence",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "search-status-evidence.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:build:search:filename-comparison
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.search.filename-comparison",
    runnable="//:node",
    args=["search-filename-comparison.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:search:filename-comparison
adhoc_tool(
    name="lint.search.filename-comparison",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "search-filename-comparison.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:verify:search:filename-comparison
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_verify.search.filename-comparison_step_0",
    runnable="//:node",
    args=["search-filename-comparison.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_verify.search.filename-comparison_step_1",
    runnable="//:node",
    args=["search-filename-comparison.mjs", "validate"],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_verify.search.filename-comparison_step_0",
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
    name="verify.search.filename-comparison",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_verify.search.filename-comparison_step_1",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:test:search:filename-comparison
adhoc_tool(
    name="test.search.filename-comparison",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "search-filename-comparison-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:keyboard-map
adhoc_tool(
    name="test.keyboard-map",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "keyboard-map-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:build:first-run:access
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.first-run.access",
    runnable="//:node",
    args=["first-run-access.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:first-run:access
adhoc_tool(
    name="lint.first-run.access",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "first-run-access.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:verify:first-run:access
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_verify.first-run.access_step_0",
    runnable="//:node",
    args=["first-run-access.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_verify.first-run.access_step_1",
    runnable="//:node",
    args=["first-run-access.mjs", "validate"],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_verify.first-run.access_step_0",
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
    name="verify.first-run.access",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_verify.first-run.access_step_1",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:build:feedback:overlay
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.feedback.overlay",
    runnable="//:node",
    args=["feedback-overlay.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:feedback:overlay
adhoc_tool(
    name="lint.feedback.overlay",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "feedback-overlay.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:feedback:overlay
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.feedback.overlay",
    runnable="//:node",
    args=["feedback-overlay-test.mjs"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# task //package/music-player/design:build:track-menu
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.track-menu",
    runnable="//:node",
    args=["track-menu.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:track-menu
adhoc_tool(
    name="lint.track-menu",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "track-menu.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:track-menu
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.track-menu",
    runnable="//:node",
    args=["track-menu-test.mjs"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# task //package/music-player/design:build:scan-indicator
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.scan-indicator",
    runnable="//:node",
    args=["scan-indicator.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:scan-indicator
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.scan-indicator",
    runnable="//:node",
    args=["scan-indicator.mjs", "validate"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# task //package/music-player/design:test:scan-indicator
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.scan-indicator",
    runnable="//:node",
    args=["scan-indicator-test.mjs"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# task //package/music-player/design:build:settings-pane
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.settings-pane",
    runnable="//:node",
    args=["settings-pane.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:settings-pane
adhoc_tool(
    name="lint.settings-pane",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "settings-pane.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:settings-pane
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.settings-pane",
    runnable="//:node",
    args=["settings-pane-test.mjs"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# task //package/music-player/design:test:first-run:access
adhoc_tool(
    name="_test.first-run.access_step_0",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "first-run-scroll-evidence-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

adhoc_tool(
    name="_test.first-run.access_step_1",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "first-run-access-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_test.first-run.access_step_0",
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

adhoc_tool(
    name="test.first-run.access",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_test.first-run.access_step_1",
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

# task //package/music-player/design:test:template-reference
adhoc_tool(
    name="_test.template-reference_step_0",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "template-reference-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

adhoc_tool(
    name="_test.template-reference_step_1",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "template-editor-scenes-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_test.template-reference_step_0",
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

adhoc_tool(
    name="test.template-reference",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_test.template-reference_step_1",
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

# task //package/music-player/design:build:template-editor
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.template-editor",
    runnable="//:node",
    args=["template-editor.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:template-editor
adhoc_tool(
    name="lint.template-editor",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "template-editor.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:verify:template-editor
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_verify.template-editor_step_0",
    runnable="//:node",
    args=["template-editor.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_verify.template-editor_step_1",
    runnable="//:node",
    args=["template-editor.mjs", "validate"],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_verify.template-editor_step_0",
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
    name="verify.template-editor",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_verify.template-editor_step_1",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:test:template-editor
adhoc_tool(
    name="_test.template-editor_step_0",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "template-editor-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

adhoc_tool(
    name="_test.template-editor_step_1",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "template-editor-markup-scans-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_test.template-editor_step_0",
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

adhoc_tool(
    name="test.template-editor",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_test.template-editor_step_1",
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

# task //package/music-player/design:build:search:ranking
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.search.ranking",
    runnable="//:node",
    args=["search-ranking-question.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:search:ranking
adhoc_tool(
    name="lint.search.ranking",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "search-ranking-question.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:build:search:word-boundary
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.search.word-boundary",
    runnable="//:node",
    args=["search-word-boundary-question.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:search:word-boundary
adhoc_tool(
    name="lint.search.word-boundary",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "search-word-boundary-question.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:evidence:gboard
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="evidence.gboard",
    runnable="//:node",
    args=["gboard-evidence.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:fc-match", "//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:gboard:evidence
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.gboard.evidence",
    runnable="//:node",
    args=["gboard-evidence.mjs", "validate"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:fc-match", "//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# task //package/music-player/design:build:search:cover-viewport
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.search.cover-viewport",
    runnable="//:node",
    args=["cover-viewport-question.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:search:cover-viewport
adhoc_tool(
    name="lint.search.cover-viewport",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "cover-viewport-question.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:build:search:floating-results
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.search.floating-results",
    runnable="//:node",
    args=["floating-results-question.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:search:floating-results
adhoc_tool(
    name="lint.search.floating-results",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "floating-results-question.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:build:crease:floor
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.crease.floor",
    runnable="//:node",
    args=["crease-floor-question.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:crease:floor
adhoc_tool(
    name="lint.crease.floor",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "crease-floor-question.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:crease:floor
adhoc_tool(
    name="test.crease.floor",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "crease-floor-question-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:build:search:historical
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.search.historical",
    runnable="//:node",
    args=["search-page-question.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:search:historical
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.search.historical",
    runnable="//:node",
    args=["search-page-question.mjs", "validate"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# task //package/music-player/design:build:cover
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.cover",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { existsSync, readFileSync, writeFileSync } = await import(\"node:fs\")\nconst { join } = await import(\"node:path\")\nconst root = process.cwd()\nconst templatePath = join(root, \"questions\", \"archive\", \"cover-p.template.html\")\nconst outputPath = join(root, \"questions\", \"archive\", \"cover-p.html\")\nconst darkCards = [\n  { basename: \"cover-round-cover-dark-wallpaper-s100\", code: \"D100\", title: \"Dark cover · wallpaper seed · 100% text\", alt: \"folded cover in dark mode under the measured wallpaper seed at default text size\" },\n  { basename: \"cover-round-cover-dark-wallpaper-s085\", code: \"D085\", title: \"Dark cover · wallpaper seed · 85% text\", alt: \"folded cover in dark mode under the measured wallpaper seed at the smallest Android text preset\" },\n  { basename: \"cover-round-cover-dark-wallpaper-s150\", code: \"D150\", title: \"Dark cover · wallpaper seed · 150% text\", alt: \"folded cover in dark mode under the measured wallpaper seed at 150 percent text with the two-by-two mode arrangement\" },\n  { basename: \"cover-round-cover-dark-wallpaper-s200\", code: \"D200\", title: \"Dark cover · wallpaper seed · 200% text\", alt: \"folded cover in dark mode under the measured wallpaper seed at 200 percent text with the four-row mode arrangement\" },\n  { basename: \"cover-round-cover-dark-coral-s100\", code: \"DCOR\", title: \"Dark cover · coral seed · 100% text\", alt: \"folded cover in dark mode under an uncontrolled warm coral palette at default text size\" },\n]\nconst pickerCards = [\n  { basename: \"cover-round-cover-picker-p1-s100\", code: \"P1\", title: \"Picker opened · P1 dropdown field plus floating menu panel · 100% text\", alt: \"outlined dropdown field trigger with an inset menu container panel over the list\" },\n  { basename: \"cover-round-cover-picker-p2-s100\", code: \"P2\", title: \"Picker opened · P2 dropdown field plus in-slot picker · 100% text\", alt: \"outlined dropdown field trigger with the picker replacing the list slot above the visible deck\" },\n  { basename: \"cover-round-cover-picker-p3-s100\", code: \"P3\", title: \"Picker opened · P3 app-bar title plus floating menu panel · 100% text\", alt: \"app-bar title trigger with an inset menu container panel over the list\" },\n  { basename: \"cover-round-cover-picker-p4-s100\", code: \"P4\", title: \"Picker opened · P4 app-bar title plus in-slot picker · 100% text\", alt: \"app-bar title trigger with the picker replacing the list slot above the visible deck\" },\n  { basename: \"cover-round-cover-picker-p2-s200\", code: \"P2-200\", title: \"Picker opened · P2 in-slot picker · 200% text\", alt: \"in-slot picker at 200 percent text with the deck still visible\" },\n]\nconst lightCards = [\n  { basename: \"cover-round-cover-picker-p2-light-s100\", code: \"L3\", title: \"Settled light (D45) · P2 in-slot picker · 100% text\", alt: \"in-slot picker in light mode on the settled flat surface with hairlines at both seams\" },\n]\nconst cardHtml = (card) => {\n  const relativePath = join(\"questions\", \"render\", `${card.basename}.png`)\n  if (!existsSync(join(root, relativePath))) throw new Error(`${relativePath} is missing, and the page would name it.`)\n  const source = `../render/${card.basename}.png`\n  return `<article class=\"evidence-card\"><span class=\"code\">${card.code}</span><button class=\"evidence-button\" type=\"button\" data-preview-title=\"${card.title}\" data-preview-src=\"${source}\"><img src=\"${source}\" width=\"411\" height=\"923\" alt=\"${card.alt}\"><span class=\"evidence-label\">Open ${card.code} at panel scale</span></button></article>`\n}\nlet html = readFileSync(templatePath, \"utf8\")\nhtml = html.replace(\"@@DARK_CARDS@@\", darkCards.map(cardHtml).join(\"\\n\"))\nhtml = html.replace(\"@@LIGHT_CARDS@@\", lightCards.map(cardHtml).join(\"\\n\"))\nhtml = html.replace(\"@@PICKER_CARDS@@\", pickerCards.map(cardHtml).join(\"\\n\"))\nif (html.includes(\"@@DARK_CARDS@@\") || html.includes(\"@@LIGHT_CARDS@@\") || html.includes(\"@@PICKER_CARDS@@\")) {\n  throw new Error(\"Cover questionnaire still contains a card placeholder.\")\n}\nwriteFileSync(outputPath, html)\nconsole.log(\"Built self-contained folded cover questionnaire.\")",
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

# task //package/music-player/design:lint:cover
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="lint.cover",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import(\"node:child_process\")\nconst { readFileSync } = await import(\"node:fs\")\nconst { join } = await import(\"node:path\")\nconst root = process.cwd()\nconst htmlPath = join(root, \"questions\", \"archive\", \"cover-p.html\")\nconst html = readFileSync(htmlPath, \"utf8\")\nif (html.includes(\"@@DARK_CARDS@@\") || html.includes(\"@@LIGHT_CARDS@@\") || html.includes(\"@@PICKER_CARDS@@\")) {\n  throw new Error(\"Cover questionnaire contains an unresolved card placeholder.\")\n}\nif (/<script\\s+[^>]*src=|<link\\s+[^>]*href=/i.test(html)) {\n  throw new Error(\"Cover questionnaire depends on an external script or stylesheet.\")\n}\nconst imageUrls = [...html.matchAll(/ (?:data-preview-src|src)=\"(\\.\\.\\/render\\/[^\"]+\\.png)\"/g)]\nif (imageUrls.length !== 22) {\n  throw new Error(`Cover questionnaire names ${imageUrls.length} images; expected 22.`)\n}\nconst uniqueImages = new Map(imageUrls.map((match) => [match[1], readFileSync(join(root, \"questions\", \"archive\", match[1]))]))\nif (uniqueImages.size !== 11) {\n  throw new Error(`Cover questionnaire shows ${uniqueImages.size} distinct captures; expected 11.`)\n}\nconst pngSignature = \"89504e470d0a1a0a\"\nfor (const [url, image] of uniqueImages) {\n  if (image.subarray(0, 8).toString(\"hex\") !== pngSignature) {\n    throw new Error(`${url} is not a PNG.`)\n  }\n  const width = image.readUInt32BE(16)\n  const height = image.readUInt32BE(20)\n  if (width !== 1080 || height !== 2424) {\n    throw new Error(`${url} is ${width} × ${height}; expected 1080 × 2424.`)\n  }\n}\nconst required = [\n  \"Choose the cover light surface\",\n  \"It does not authorize production implementation.\",\n  \"D43\",\n  \"no in-app volume\",\n  \"One row at 85% and 100%\",\n  \"2 × 2 at 150%\",\n  \"four rows at 200%\",\n  \"Light surface: settled (D45)\",\n  \"Decision: cover subdirectory picker opened state\",\n  \"P1\",\n  \"P2 · recommended\",\n  \"P3\",\n  \"P4\",\n  \"Ranking: P2 &gt; P4 &gt; P1 &gt; P3.\",\n  \"name=\\\"pickerOpenedState\\\"\",\n  \"spaces alone do not complete this field\",\n  \"Native pixels\",\n  \"Reset 100%\",\n  \"Source 1080 × 2424 physical px · design 411 × 923dp\",\n  \"Response path:\",\n  \"reply in chat with the light code\",\n  \"@media (prefers-color-scheme: dark)\",\n  \"color-scheme: light dark\",\n]\nfor (const fragment of required) {\n  if (!html.includes(fragment)) {\n    throw new Error(`Cover questionnaire is missing required content: ${fragment}`)\n  }\n}\nconst radioCount = (html.match(/type=\"radio\"/g) ?? []).length\nif (radioCount !== 4) {\n  throw new Error(`Cover questionnaire has ${radioCount} radio choices; expected 4.`)\n}\nif (html.includes('id=\"copy-answer\"') || html.includes(\"navigator.clipboard\") || html.includes(\"execCommand('copy')\")) {\n  throw new Error(\"Cover questionnaire includes an unnecessary clipboard control or API.\")\n}\nconst basenames = [\n  \"cover-round-cover-dark-wallpaper-s100\",\n  \"cover-round-cover-dark-wallpaper-s085\",\n  \"cover-round-cover-dark-wallpaper-s150\",\n  \"cover-round-cover-dark-wallpaper-s200\",\n  \"cover-round-cover-dark-coral-s100\",\n  \"cover-round-cover-picker-p1-s100\",\n  \"cover-round-cover-picker-p2-s100\",\n  \"cover-round-cover-picker-p3-s100\",\n  \"cover-round-cover-picker-p4-s100\",\n  \"cover-round-cover-picker-p2-s200\",\n  \"cover-round-cover-picker-p2-light-s100\",\n]\nconst hexToRgb = (hex) => [1, 3, 5].map((start) => Number.parseInt(hex.slice(start, start + 2), 16))\nconst toPixel = (hex) => `srgba(${hexToRgb(hex).join(\",\")},1)`\nconst luminance = (hex) => hexToRgb(hex)\n  .map((value) => value / 255)\n  .map((value) => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4)\n  .reduce((sum, value, index) => sum + value * [0.2126, 0.7152, 0.0722][index], 0)\nconst contrastRatio = (first, second) => {\n  const [lighter, darker] = [luminance(first), luminance(second)].sort((left, right) => right - left)\n  return (lighter + 0.05) / (darker + 0.05)\n}\nconst readRoles = (environment, mode) => {\n  const evidence = JSON.parse(readFileSync(join(root, \"questions\", \"evidence\", `cover-round-${environment}-roles-${mode}.json`), \"utf8\"))\n  const expected = environment === \"wallpaper\"\n    ? { seed: \"45588C\", style: \"TONAL_SPOT\", contrast: \"0.0\" }\n    : { seed: \"D45D42\", style: \"TONAL_SPOT\", contrast: \"0.0\" }\n  if (\n    evidence.request.seed !== expected.seed\n    || evidence.request.style !== expected.style\n    || evidence.request.contrast !== expected.contrast\n  ) {\n    throw new Error(`${environment}/${mode} role evidence does not match its requested Android environment.`)\n  }\n  return evidence.resolvedRoles\n}\nconst modeRows = (scale) => {\n  const hierarchy = readFileSync(join(root, \"questions\", \"evidence\", `cover-round-cover-dark-wallpaper-${scale}.xml`), \"utf8\")\n  const tops = [\"Repeat track\", \"Play in order\", \"Shuffle Camellia\", \"Shuffle all folders\"].map((label) => {\n    const match = hierarchy.match(new RegExp(`content-desc=\"${label}\"[^>]*bounds=\"\\\\[(\\\\d+),(\\\\d+)\\\\]`))\n    if (!match) {\n      throw new Error(`${scale} hierarchy is missing mode target ${label}.`)\n    }\n    return Number(match[2])\n  })\n  return new Set(tops).size\n}\nif (modeRows(\"s085\") !== 1 || modeRows(\"s100\") !== 1) {\n  throw new Error(\"Cover mode control does not use one row at 85% and 100% text.\")\n}\nif (modeRows(\"s150\") !== 2) {\n  throw new Error(\"Cover mode control does not use the connected 2 × 2 arrangement at 150% text.\")\n}\nif (modeRows(\"s200\") !== 4) {\n  throw new Error(\"Cover mode control does not use four rows at 200% text.\")\n}\nconst seamRowCount = (basename, outlineHex) => {\n  const column = execFileSync(\"magick\", [\n    join(root, \"questions\", \"render\", `${basename}.png`),\n    \"-crop\", \"1x2424+540+0\", \"+repage\", \"txt:\",\n  ], { encoding: \"utf8\" })\n  const needle = outlineHex.slice(1).toUpperCase()\n  return column.split(\"\\n\").filter((line) => line.includes(needle)).length\n}\nfor (const [index, basename] of basenames.entries()) {\n  const hierarchyPath = join(root, \"questions\", \"evidence\", `${basename}.xml`)\n  const hierarchy = readFileSync(hierarchyPath, \"utf8\")\n  const markers = (basename.includes(\"-picker-p1\") || basename.includes(\"-picker-p3\"))\n    ? [\n      'bounds=\"[0,0][1080,2424]\"',\n      'text=\"Camellia\"',\n      'text=\"Cult of Luna\"',\n      'text=\"Open\"',\n    ]\n    : basename.includes(\"-picker-\") && !basename.includes(\"-s200\")\n      ? [\n        'bounds=\"[0,0][1080,2424]\"',\n        'text=\"Camellia\"',\n        'text=\"Cult of Luna\"',\n        'content-desc=\"Pause\"',\n      ]\n      : basename.includes(\"-picker-\")\n        ? [\n          'bounds=\"[0,0][1080,2424]\"',\n          'text=\"Camellia\"',\n          'content-desc=\"Pause\"',\n        ]\n        : [\n        'bounds=\"[0,0][1080,2424]\"',\n        'text=\"Camellia\"',\n        'text=\"Open\"',\n        'text=\"Another Xronixle\"',\n        'content-desc=\"Pause\"',\n        'content-desc=\"Previous track\"',\n        'content-desc=\"Next track\"',\n        'content-desc=\"Repeat track\"',\n        'content-desc=\"Settings\"',\n      ]\n  const missing = markers.filter((marker) => !hierarchy.includes(marker))\n  if (missing.length > 0) {\n    throw new Error(`${basename} hierarchy is missing accepted markers: ${missing.join(\", \")}.`)\n  }\n  if (hierarchy.includes('content-desc=\"Volume\"')) {\n    throw new Error(`${basename} restored the in-app volume control removed by D43.`)\n  }\n  if (hierarchy.includes('content-desc=\"Playing\"')) {\n    throw new Error(`${basename} restored the rejected current-row play icon.`)\n  }\n  const boundsOf = (text) => {\n    const match = hierarchy.match(new RegExp(`text=\"${text}\"[^>]*bounds=\"\\\\[(\\\\d+),(\\\\d+)\\\\]\\\\[(\\\\d+),(\\\\d+)\\\\]`))\n    if (!match) {\n      throw new Error(`${basename} hierarchy has no bounds for ${text}.`)\n    }\n    return match.slice(1).map(Number)\n  }\n  const imagePath = join(root, \"questions\", \"render\", `${basename}.png`)\n  const sample = (...points) => execFileSync(\"magick\", [\n    imagePath, \"-format\",\n    [\"%[fx:minima.a]\", \"%[fx:maxima.a]\", ...points.map(([x, y]) => `%[pixel:p{${x},${y}}]`)].join(\"|\"),\n    \"info:\",\n  ], { encoding: \"utf8\" }).trim().split(\"|\")\n  if (basename.includes(\"-picker-\")) {\n    const yMid = basename.includes(\"-s200\") ? 600 : 1200\n    const pickerPixels = sample([540, 60], [20, yMid], [1040, yMid], [600, 1200], [540, 2300], [540, 400])\n    if (pickerPixels[0] !== \"1\" || pickerPixels[1] !== \"1\") {\n      throw new Error(`${basename}.png is not fully opaque.`)\n    }\n    const [barTop, rail, names, floating, behindDeck] = pickerPixels.slice(2)\n    if (basename.includes(\"-light\")) {\n      const roles = readRoles(\"wallpaper\", \"light\")\n      const lowest = toPixel(roles.surface_container_lowest)\n      if (rail !== lowest || names !== lowest || barTop !== lowest || behindDeck !== lowest) {\n        throw new Error(`${basename}.png does not match the D45 flat light mapping.`)\n      }\n      const seams = seamRowCount(basename, roles.outline_variant)\n      if (seams < 3 || seams > 5) {\n        throw new Error(`${basename}.png shows ${seams} hairline rows; D45 expects two 1dp seams.`)\n      }\n    } else if (basename.includes(\"-p1\") || basename.includes(\"-p3\")) {\n      // D32 fixed ladder: the stable strategy substitutes container roles, so the\n      // floating picker surface is the fixed high step, not the generated role.\n      const high = \"srgba(26,26,31,1)\"\n      if (floating !== high || rail !== high) {\n        throw new Error(`${basename}.png does not match its disclosed floating picker surface.`)\n      }\n      if (behindDeck !== \"srgba(10,10,13,1)\") {\n        throw new Error(`${basename}.png lost the player deck behind the picker panel.`)\n      }\n      if (barTop !== \"srgba(0,0,0,1)\") {\n        throw new Error(`${basename}.png lost its true-black top row.`)\n      }\n    } else {\n      if (barTop !== \"srgba(0,0,0,1)\" || rail !== \"srgba(0,0,0,1)\" || names !== \"srgba(0,0,0,1)\") {\n        throw new Error(`${basename}.png lost its true-black in-slot picker surfaces.`)\n      }\n      if (behindDeck !== \"srgba(10,10,13,1)\") {\n        throw new Error(`${basename}.png lost its fixed D41 deck neutral.`)\n      }\n    }\n    const expectedUrl = `../render/${basename}.png`\n    const firstShown = imageUrls[index * 2]?.[1]\n    const secondShown = imageUrls[index * 2 + 1]?.[1]\n    if (firstShown !== expectedUrl || secondShown !== expectedUrl) {\n      throw new Error(`${basename}.png is not what its card and preview show.`)\n    }\n    continue\n  }\n  const chip = boundsOf(\"Camellia\")\n  const currentRow = boundsOf(\"Another Xronixle\")\n  const secondRow = boundsOf(\"Burning Aquamarine\")\n  const topPoint = [chip[0] + 20, Math.round((chip[1] + chip[3]) / 2)]\n  const currentPoint = [Math.min(1060, currentRow[2] + 30), Math.round((currentRow[1] + currentRow[3]) / 2)]\n  const listPoint = [Math.min(1060, secondRow[2] + 30), Math.round((secondRow[1] + secondRow[3]) / 2)]\n  const deckPoint = [540, 2414]\n  const pixels = sample(topPoint, listPoint, deckPoint, currentPoint)\n  if (pixels[0] !== \"1\" || pixels[1] !== \"1\") {\n    throw new Error(`${basename}.png is not fully opaque.`)\n  }\n  const [top, list, deck, current] = [pixels[2], pixels[3], pixels[4], pixels[5]]\n  if (basename.includes(\"-dark-\")) {\n    const roles = readRoles(basename.includes(\"coral\") ? \"coral\" : \"wallpaper\", \"dark\")\n    if (top !== \"srgba(0,0,0,1)\" || list !== \"srgba(0,0,0,1)\") {\n      throw new Error(`${basename}.png lost its true-black cover window or list canvas.`)\n    }\n    if (deck !== \"srgba(10,10,13,1)\") {\n      throw new Error(`${basename}.png lost its fixed D41 deck neutral.`)\n    }\n    if (current !== toPixel(roles.surface_container_low)) {\n      throw new Error(`${basename}.png does not carry the D42 generated current-row neutral.`)\n    }\n  } else {\n    const roles = readRoles(\"wallpaper\", \"light\")\n    const low = toPixel(roles.surface_container_low)\n    const lowest = toPixel(roles.surface_container_lowest)\n    if (current !== low) {\n      throw new Error(`${basename}.png does not carry the D42 generated current-row neutral on light.`)\n    }\n    if (basename.includes(\"-l3-\")) {\n      if (top !== lowest || list !== lowest || deck !== lowest) {\n        throw new Error(`${basename}.png does not match the L3 flat surface mapping.`)\n      }\n      const seams = seamRowCount(basename, roles.outline_variant)\n      if (seams < 3 || seams > 5) {\n        throw new Error(`${basename}.png shows ${seams} hairline rows; L3 expects two 1dp seams.`)\n      }\n    } else {\n      if (top !== low || list !== lowest || deck !== low) {\n        throw new Error(`${basename}.png does not match the L1/L2 ramp mapping.`)\n      }\n      const seams = seamRowCount(basename, roles.outline_variant)\n      if (basename.includes(\"-l1-\") && (seams < 1 || seams > 3)) {\n        throw new Error(`${basename}.png shows ${seams} hairline rows; L1 expects one 1dp deck seam.`)\n      }\n      if (basename.includes(\"-l2-\") && seams !== 0) {\n        throw new Error(`${basename}.png shows ${seams} hairline rows; L2 expects none.`)\n      }\n    }\n  }\n  const expectedUrl = `../render/${basename}.png`\n  const firstShown = imageUrls[index * 2]?.[1]\n  const secondShown = imageUrls[index * 2 + 1]?.[1]\n  if (firstShown !== expectedUrl || secondShown !== expectedUrl) {\n    throw new Error(`${basename}.png is not what its card and preview show.`)\n  }\n}\nfor (const environment of [\"wallpaper\", \"coral\"]) {\n  for (const mode of [\"dark\", \"light\"]) {\n    const roles = readRoles(environment, mode)\n    const surfacePairs = mode === \"dark\"\n      ? [\n        [\"#000000\", roles.on_surface],\n        [\"#000000\", roles.on_surface_variant],\n        [\"#0A0A0D\", roles.on_surface],\n        [roles.surface_container_low, roles.on_surface],\n        [roles.surface_container_low, roles.on_surface_variant],\n      ]\n      : [\n        [roles.surface_container_lowest, roles.on_surface],\n        [roles.surface_container_low, roles.on_surface],\n        [roles.surface_container_lowest, roles.on_surface_variant],\n        [roles.surface_container_low, roles.on_surface_variant],\n      ]\n    const accentPairs = [\n      [roles.primary, roles.on_primary],\n      [roles.secondary_container, roles.on_secondary_container],\n    ]\n    const outlinePairs = mode === \"dark\"\n      ? [[\"#000000\", roles.outline], [roles.surface_container_low, roles.outline]]\n      : [[roles.surface_container_lowest, roles.outline], [roles.surface_container_low, roles.outline]]\n    for (const pair of [...surfacePairs, ...accentPairs]) {\n      const ratio = contrastRatio(pair[0], pair[1])\n      if (!Number.isFinite(ratio) || ratio < 4.5) {\n        throw new Error(`${environment}/${mode} text pair ${pair.join(\"/\")} contrast is ${ratio.toFixed(2)}; expected at least 4.5.`)\n      }\n    }\n    for (const pair of outlinePairs) {\n      const ratio = contrastRatio(pair[0], pair[1])\n      if (!Number.isFinite(ratio) || ratio < 3) {\n        throw new Error(`${environment}/${mode} outline pair ${pair.join(\"/\")} contrast is ${ratio.toFixed(2)}; expected at least 3.`)\n      }\n    }\n  }\n}\nif (!html.includes(\"dialog.showModal()\") || !html.includes(\"returnTarget.focus()\") || !html.includes(\"nativeScaleY\")) {\n  throw new Error(\"Cover preview does not retain modal, focus restoration, and exact native scaling behavior.\")\n}\nconsole.log(\"Folded cover questionnaire is valid.\")",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:magick"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# task //package/music-player/design:build:cover-picker:revisit
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="build.cover-picker.revisit",
    runnable="//:node",
    args=["cover-picker-revisit.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:lint:cover-picker:revisit
adhoc_tool(
    name="lint.cover-picker.revisit",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "cover-picker-revisit.mjs",
        "validate",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:verify:cover-picker:revisit
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_verify.cover-picker.revisit_step_0",
    runnable="//:node",
    args=["cover-picker-revisit.mjs", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_verify.cover-picker.revisit_step_1",
    runnable="//:node",
    args=["cover-picker-revisit.mjs", "validate"],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_verify.cover-picker.revisit_step_0",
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
    name="verify.cover-picker.revisit",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
        ":_verify.cover-picker.revisit_step_1",
    ],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/music-player/design:test:cover-picker:revisit
adhoc_tool(
    name="test.cover-picker.revisit",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "cover-picker-revisit-test.mjs",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:offline-pages
adhoc_tool(
    name="test.offline-pages",
    runnable="//:node",
    args=[
        "../../monorepo-task/pants-build/src/sandbox-setup.ts",
        "--",
        "node",
        "offline-design-pages-test.ts",
    ],
    execution_dependencies=[
        ":sources",
        "//:gitignore",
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

# task //package/music-player/design:test:offline-pages:render
# Workspace: runs host programs or toolchains from the workspace
adhoc_tool(
    name="test.offline-pages.render",
    runnable="//:node",
    args=["offline-design-pages-render-test.ts"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    runnable_dependencies=["//:agent-browser"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Decisions.dc.html",
        "HANDOFF.md",
        "README.md",
        "_ds/**",
        "candidate-catalog-test.mjs",
        "candidates/**",
        "candidates.md",
        "command-question-test.mjs",
        "command-question.markup-scan.mjs",
        "command-question.mjs",
        "cover-picker-revisit-test.mjs",
        "cover-picker-revisit.mjs",
        "cover-viewport-question.mjs",
        "crease-floor-question-test.mjs",
        "crease-floor-question.mjs",
        "decisions.md",
        "design-page-dependencies.ts",
        "design-page-headless-sweep.ts",
        "design-page-offline-checks.ts",
        "design-page-offline-controls.ts",
        "device-metrics.md",
        "evidence/**",
        "evidence-html-scan-test.mjs",
        "evidence-html-scan.mjs",
        "evidence-text-scan-test.mjs",
        "evidence-text-scan.mjs",
        "feedback-overlay-test.mjs",
        "feedback-overlay.mjs",
        "first-run-access-test.mjs",
        "first-run-access.mjs",
        "first-run-scroll-evidence-test.mjs",
        "first-run-scroll-evidence.mjs",
        "floating-results-question.mjs",
        "gboard-evidence.mjs",
        "keyboard-map-test.mjs",
        "material-3-compliance.md",
        "md3-tokens.md",
        "offline-design-pages-render-test.ts",
        "offline-design-pages-test.ts",
        "offline-guard-scratch.ts",
        "open-questions.md",
        "package.json",
        "prose-dashes-test.mjs",
        "prose-emphasis-test.mjs",
        "questions/**",
        "review-notes.md",
        "scan-indicator-test.mjs",
        "scan-indicator.mjs",
        "screenshots/**",
        "search-filename-comparison-test.mjs",
        "search-filename-comparison.mjs",
        "search-page-question.mjs",
        "search-ranking-question.mjs",
        "search-status-evidence.mjs",
        "search-word-boundary-question.mjs",
        "selected-search-question.mjs",
        "settings-pane-test.mjs",
        "settings-pane.mjs",
        "support.js",
        "template-editor-markup-scans-test.mjs",
        "template-editor-markup-scans.mjs",
        "template-editor-scenes-test.mjs",
        "template-editor-scenes.mjs",
        "template-editor-test.mjs",
        "template-editor.mjs",
        "template-reference-test.mjs",
        "template-reference.mjs",
        "text-scan-test.mjs",
        "text-scan.mjs",
        "track-menu-test.mjs",
        "track-menu.mjs",
        "uploads/**",
        "vendor/**",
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

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(others=["//:sandbox_deps_manifest", "//:sandbox_root_inputs", "//:sandbox_setup", "//:sandbox_tools"])
check("check.unit", "node selected-search-question.mjs validate")
check("check.unit.2", "node text-scan-test.mjs")
check("check.unit.3", "node offline-design-pages-test.ts")
check("check.unit.4", "node candidate-catalog-test.mjs")
check("check.unit.5", "node prose-dashes-test.mjs")
check("check.unit.6", "node prose-emphasis-test.mjs")
check("check.unit.7", "node crease-floor-question-test.mjs")
check("check.unit.8", "node command-question-test.mjs")
check("check.unit.9", "node evidence-text-scan-test.mjs")
check("check.unit.10", "node evidence-html-scan-test.mjs")
check("check.lint.search.status-evidence", "node search-status-evidence.mjs validate")
check("check.lint.search.filename-comparison", "node search-filename-comparison.mjs validate")
check("check.verify.search.filename-comparison", "node search-filename-comparison.mjs build && node search-filename-comparison.mjs validate")
check("check.test.search.filename-comparison", "node search-filename-comparison-test.mjs")
check("check.test.keyboard-map", "node keyboard-map-test.mjs")
check("check.lint.first-run.access", "node first-run-access.mjs validate")
check("check.verify.first-run.access", "node first-run-access.mjs build && node first-run-access.mjs validate")
check("check.lint.feedback.overlay", "node feedback-overlay.mjs validate")
check("check.test.feedback.overlay", "node feedback-overlay-test.mjs")
check("check.lint.track-menu", "node track-menu.mjs validate")
check("check.test.track-menu", "node track-menu-test.mjs")
check("check.lint.scan-indicator", "node scan-indicator.mjs validate")
check("check.test.scan-indicator", "node scan-indicator-test.mjs")
check("check.lint.settings-pane", "node settings-pane.mjs validate")
check("check.test.settings-pane", "node settings-pane-test.mjs")
check("check.test.first-run.access", "node first-run-scroll-evidence-test.mjs && node first-run-access-test.mjs")
check("check.test.template-reference", "node template-reference-test.mjs && node template-editor-scenes-test.mjs")
check("check.lint.template-editor", "node template-editor.mjs validate")
check("check.verify.template-editor", "node template-editor.mjs build && node template-editor.mjs validate")
check("check.test.template-editor", "node template-editor-test.mjs && node template-editor-markup-scans-test.mjs")
check("check.lint.search.ranking", "node search-ranking-question.mjs validate")
check("check.lint.search.word-boundary", "node search-word-boundary-question.mjs validate")
check("check.lint.gboard.evidence", "node gboard-evidence.mjs validate")
check("check.lint.search.cover-viewport", "node cover-viewport-question.mjs validate")
check("check.lint.search.floating-results", "node floating-results-question.mjs validate")
check("check.lint.crease.floor", "node crease-floor-question.mjs validate")
check("check.lint.search.historical", "node search-page-question.mjs validate")
check_script("check.lint.cover", r"""
const { execFileSync } = await import("node:child_process")
const { readFileSync } = await import("node:fs")
const { join } = await import("node:path")
const root = process.cwd()
const htmlPath = join(root, "questions", "archive", "cover-p.html")
const html = readFileSync(htmlPath, "utf8")
if (html.includes("@@DARK_CARDS@@") || html.includes("@@LIGHT_CARDS@@") || html.includes("@@PICKER_CARDS@@")) {
  throw new Error("Cover questionnaire contains an unresolved card placeholder.")
}
if (/<script\s+[^>]*src=|<link\s+[^>]*href=/i.test(html)) {
  throw new Error("Cover questionnaire depends on an external script or stylesheet.")
}
const imageUrls = [...html.matchAll(/ (?:data-preview-src|src)="(\.\.\/render\/[^"]+\.png)"/g)]
if (imageUrls.length !== 22) {
  throw new Error(`Cover questionnaire names ${imageUrls.length} images; expected 22.`)
}
const uniqueImages = new Map(imageUrls.map((match) => [match[1], readFileSync(join(root, "questions", "archive", match[1]))]))
if (uniqueImages.size !== 11) {
  throw new Error(`Cover questionnaire shows ${uniqueImages.size} distinct captures; expected 11.`)
}
const pngSignature = "89504e470d0a1a0a"
for (const [url, image] of uniqueImages) {
  if (image.subarray(0, 8).toString("hex") !== pngSignature) {
    throw new Error(`${url} is not a PNG.`)
  }
  const width = image.readUInt32BE(16)
  const height = image.readUInt32BE(20)
  if (width !== 1080 || height !== 2424) {
    throw new Error(`${url} is ${width} × ${height}; expected 1080 × 2424.`)
  }
}
const required = [
  "Choose the cover light surface",
  "It does not authorize production implementation.",
  "D43",
  "no in-app volume",
  "One row at 85% and 100%",
  "2 × 2 at 150%",
  "four rows at 200%",
  "Light surface: settled (D45)",
  "Decision: cover subdirectory picker opened state",
  "P1",
  "P2 · recommended",
  "P3",
  "P4",
  "Ranking: P2 &gt; P4 &gt; P1 &gt; P3.",
  "name=\"pickerOpenedState\"",
  "spaces alone do not complete this field",
  "Native pixels",
  "Reset 100%",
  "Source 1080 × 2424 physical px · design 411 × 923dp",
  "Response path:",
  "reply in chat with the light code",
  "@media (prefers-color-scheme: dark)",
  "color-scheme: light dark",
]
for (const fragment of required) {
  if (!html.includes(fragment)) {
    throw new Error(`Cover questionnaire is missing required content: ${fragment}`)
  }
}
const radioCount = (html.match(/type="radio"/g) ?? []).length
if (radioCount !== 4) {
  throw new Error(`Cover questionnaire has ${radioCount} radio choices; expected 4.`)
}
if (html.includes('id="copy-answer"') || html.includes("navigator.clipboard") || html.includes("execCommand('copy')")) {
  throw new Error("Cover questionnaire includes an unnecessary clipboard control or API.")
}
const basenames = [
  "cover-round-cover-dark-wallpaper-s100",
  "cover-round-cover-dark-wallpaper-s085",
  "cover-round-cover-dark-wallpaper-s150",
  "cover-round-cover-dark-wallpaper-s200",
  "cover-round-cover-dark-coral-s100",
  "cover-round-cover-picker-p1-s100",
  "cover-round-cover-picker-p2-s100",
  "cover-round-cover-picker-p3-s100",
  "cover-round-cover-picker-p4-s100",
  "cover-round-cover-picker-p2-s200",
  "cover-round-cover-picker-p2-light-s100",
]
const hexToRgb = (hex) => [1, 3, 5].map((start) => Number.parseInt(hex.slice(start, start + 2), 16))
const toPixel = (hex) => `srgba(${hexToRgb(hex).join(",")},1)`
const luminance = (hex) => hexToRgb(hex)
  .map((value) => value / 255)
  .map((value) => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4)
  .reduce((sum, value, index) => sum + value * [0.2126, 0.7152, 0.0722][index], 0)
const contrastRatio = (first, second) => {
  const [lighter, darker] = [luminance(first), luminance(second)].sort((left, right) => right - left)
  return (lighter + 0.05) / (darker + 0.05)
}
const readRoles = (environment, mode) => {
  const evidence = JSON.parse(readFileSync(join(root, "questions", "evidence", `cover-round-${environment}-roles-${mode}.json`), "utf8"))
  const expected = environment === "wallpaper"
    ? { seed: "45588C", style: "TONAL_SPOT", contrast: "0.0" }
    : { seed: "D45D42", style: "TONAL_SPOT", contrast: "0.0" }
  if (
    evidence.request.seed !== expected.seed
    || evidence.request.style !== expected.style
    || evidence.request.contrast !== expected.contrast
  ) {
    throw new Error(`${environment}/${mode} role evidence does not match its requested Android environment.`)
  }
  return evidence.resolvedRoles
}
const modeRows = (scale) => {
  const hierarchy = readFileSync(join(root, "questions", "evidence", `cover-round-cover-dark-wallpaper-${scale}.xml`), "utf8")
  const tops = ["Repeat track", "Play in order", "Shuffle Camellia", "Shuffle all folders"].map((label) => {
    const match = hierarchy.match(new RegExp(`content-desc="${label}"[^>]*bounds="\\[(\\d+),(\\d+)\\]`))
    if (!match) {
      throw new Error(`${scale} hierarchy is missing mode target ${label}.`)
    }
    return Number(match[2])
  })
  return new Set(tops).size
}
if (modeRows("s085") !== 1 || modeRows("s100") !== 1) {
  throw new Error("Cover mode control does not use one row at 85% and 100% text.")
}
if (modeRows("s150") !== 2) {
  throw new Error("Cover mode control does not use the connected 2 × 2 arrangement at 150% text.")
}
if (modeRows("s200") !== 4) {
  throw new Error("Cover mode control does not use four rows at 200% text.")
}
const seamRowCount = (basename, outlineHex) => {
  const column = execFileSync("magick", [
    join(root, "questions", "render", `${basename}.png`),
    "-crop", "1x2424+540+0", "+repage", "txt:",
  ], { encoding: "utf8" })
  const needle = outlineHex.slice(1).toUpperCase()
  return column.split("\n").filter((line) => line.includes(needle)).length
}
for (const [index, basename] of basenames.entries()) {
  const hierarchyPath = join(root, "questions", "evidence", `${basename}.xml`)
  const hierarchy = readFileSync(hierarchyPath, "utf8")
  const markers = (basename.includes("-picker-p1") || basename.includes("-picker-p3"))
    ? [
      'bounds="[0,0][1080,2424]"',
      'text="Camellia"',
      'text="Cult of Luna"',
      'text="Open"',
    ]
    : basename.includes("-picker-") && !basename.includes("-s200")
      ? [
        'bounds="[0,0][1080,2424]"',
        'text="Camellia"',
        'text="Cult of Luna"',
        'content-desc="Pause"',
      ]
      : basename.includes("-picker-")
        ? [
          'bounds="[0,0][1080,2424]"',
          'text="Camellia"',
          'content-desc="Pause"',
        ]
        : [
        'bounds="[0,0][1080,2424]"',
        'text="Camellia"',
        'text="Open"',
        'text="Another Xronixle"',
        'content-desc="Pause"',
        'content-desc="Previous track"',
        'content-desc="Next track"',
        'content-desc="Repeat track"',
        'content-desc="Settings"',
      ]
  const missing = markers.filter((marker) => !hierarchy.includes(marker))
  if (missing.length > 0) {
    throw new Error(`${basename} hierarchy is missing accepted markers: ${missing.join(", ")}.`)
  }
  if (hierarchy.includes('content-desc="Volume"')) {
    throw new Error(`${basename} restored the in-app volume control removed by D43.`)
  }
  if (hierarchy.includes('content-desc="Playing"')) {
    throw new Error(`${basename} restored the rejected current-row play icon.`)
  }
  const boundsOf = (text) => {
    const match = hierarchy.match(new RegExp(`text="${text}"[^>]*bounds="\\[(\\d+),(\\d+)\\]\\[(\\d+),(\\d+)\\]`))
    if (!match) {
      throw new Error(`${basename} hierarchy has no bounds for ${text}.`)
    }
    return match.slice(1).map(Number)
  }
  const imagePath = join(root, "questions", "render", `${basename}.png`)
  const sample = (...points) => execFileSync("magick", [
    imagePath, "-format",
    ["%[fx:minima.a]", "%[fx:maxima.a]", ...points.map(([x, y]) => `%[pixel:p{${x},${y}}]`)].join("|"),
    "info:",
  ], { encoding: "utf8" }).trim().split("|")
  if (basename.includes("-picker-")) {
    const yMid = basename.includes("-s200") ? 600 : 1200
    const pickerPixels = sample([540, 60], [20, yMid], [1040, yMid], [600, 1200], [540, 2300], [540, 400])
    if (pickerPixels[0] !== "1" || pickerPixels[1] !== "1") {
      throw new Error(`${basename}.png is not fully opaque.`)
    }
    const [barTop, rail, names, floating, behindDeck] = pickerPixels.slice(2)
    if (basename.includes("-light")) {
      const roles = readRoles("wallpaper", "light")
      const lowest = toPixel(roles.surface_container_lowest)
      if (rail !== lowest || names !== lowest || barTop !== lowest || behindDeck !== lowest) {
        throw new Error(`${basename}.png does not match the D45 flat light mapping.`)
      }
      const seams = seamRowCount(basename, roles.outline_variant)
      if (seams < 3 || seams > 5) {
        throw new Error(`${basename}.png shows ${seams} hairline rows; D45 expects two 1dp seams.`)
      }
    } else if (basename.includes("-p1") || basename.includes("-p3")) {
      // D32 fixed ladder: the stable strategy substitutes container roles, so the
      // floating picker surface is the fixed high step, not the generated role.
      const high = "srgba(26,26,31,1)"
      if (floating !== high || rail !== high) {
        throw new Error(`${basename}.png does not match its disclosed floating picker surface.`)
      }
      if (behindDeck !== "srgba(10,10,13,1)") {
        throw new Error(`${basename}.png lost the player deck behind the picker panel.`)
      }
      if (barTop !== "srgba(0,0,0,1)") {
        throw new Error(`${basename}.png lost its true-black top row.`)
      }
    } else {
      if (barTop !== "srgba(0,0,0,1)" || rail !== "srgba(0,0,0,1)" || names !== "srgba(0,0,0,1)") {
        throw new Error(`${basename}.png lost its true-black in-slot picker surfaces.`)
      }
      if (behindDeck !== "srgba(10,10,13,1)") {
        throw new Error(`${basename}.png lost its fixed D41 deck neutral.`)
      }
    }
    const expectedUrl = `../render/${basename}.png`
    const firstShown = imageUrls[index * 2]?.[1]
    const secondShown = imageUrls[index * 2 + 1]?.[1]
    if (firstShown !== expectedUrl || secondShown !== expectedUrl) {
      throw new Error(`${basename}.png is not what its card and preview show.`)
    }
    continue
  }
  const chip = boundsOf("Camellia")
  const currentRow = boundsOf("Another Xronixle")
  const secondRow = boundsOf("Burning Aquamarine")
  const topPoint = [chip[0] + 20, Math.round((chip[1] + chip[3]) / 2)]
  const currentPoint = [Math.min(1060, currentRow[2] + 30), Math.round((currentRow[1] + currentRow[3]) / 2)]
  const listPoint = [Math.min(1060, secondRow[2] + 30), Math.round((secondRow[1] + secondRow[3]) / 2)]
  const deckPoint = [540, 2414]
  const pixels = sample(topPoint, listPoint, deckPoint, currentPoint)
  if (pixels[0] !== "1" || pixels[1] !== "1") {
    throw new Error(`${basename}.png is not fully opaque.`)
  }
  const [top, list, deck, current] = [pixels[2], pixels[3], pixels[4], pixels[5]]
  if (basename.includes("-dark-")) {
    const roles = readRoles(basename.includes("coral") ? "coral" : "wallpaper", "dark")
    if (top !== "srgba(0,0,0,1)" || list !== "srgba(0,0,0,1)") {
      throw new Error(`${basename}.png lost its true-black cover window or list canvas.`)
    }
    if (deck !== "srgba(10,10,13,1)") {
      throw new Error(`${basename}.png lost its fixed D41 deck neutral.`)
    }
    if (current !== toPixel(roles.surface_container_low)) {
      throw new Error(`${basename}.png does not carry the D42 generated current-row neutral.`)
    }
  } else {
    const roles = readRoles("wallpaper", "light")
    const low = toPixel(roles.surface_container_low)
    const lowest = toPixel(roles.surface_container_lowest)
    if (current !== low) {
      throw new Error(`${basename}.png does not carry the D42 generated current-row neutral on light.`)
    }
    if (basename.includes("-l3-")) {
      if (top !== lowest || list !== lowest || deck !== lowest) {
        throw new Error(`${basename}.png does not match the L3 flat surface mapping.`)
      }
      const seams = seamRowCount(basename, roles.outline_variant)
      if (seams < 3 || seams > 5) {
        throw new Error(`${basename}.png shows ${seams} hairline rows; L3 expects two 1dp seams.`)
      }
    } else {
      if (top !== low || list !== lowest || deck !== low) {
        throw new Error(`${basename}.png does not match the L1/L2 ramp mapping.`)
      }
      const seams = seamRowCount(basename, roles.outline_variant)
      if (basename.includes("-l1-") && (seams < 1 || seams > 3)) {
        throw new Error(`${basename}.png shows ${seams} hairline rows; L1 expects one 1dp deck seam.`)
      }
      if (basename.includes("-l2-") && seams !== 0) {
        throw new Error(`${basename}.png shows ${seams} hairline rows; L2 expects none.`)
      }
    }
  }
  const expectedUrl = `../render/${basename}.png`
  const firstShown = imageUrls[index * 2]?.[1]
  const secondShown = imageUrls[index * 2 + 1]?.[1]
  if (firstShown !== expectedUrl || secondShown !== expectedUrl) {
    throw new Error(`${basename}.png is not what its card and preview show.`)
  }
}
for (const environment of ["wallpaper", "coral"]) {
  for (const mode of ["dark", "light"]) {
    const roles = readRoles(environment, mode)
    const surfacePairs = mode === "dark"
      ? [
        ["#000000", roles.on_surface],
        ["#000000", roles.on_surface_variant],
        ["#0A0A0D", roles.on_surface],
        [roles.surface_container_low, roles.on_surface],
        [roles.surface_container_low, roles.on_surface_variant],
      ]
      : [
        [roles.surface_container_lowest, roles.on_surface],
        [roles.surface_container_low, roles.on_surface],
        [roles.surface_container_lowest, roles.on_surface_variant],
        [roles.surface_container_low, roles.on_surface_variant],
      ]
    const accentPairs = [
      [roles.primary, roles.on_primary],
      [roles.secondary_container, roles.on_secondary_container],
    ]
    const outlinePairs = mode === "dark"
      ? [["#000000", roles.outline], [roles.surface_container_low, roles.outline]]
      : [[roles.surface_container_lowest, roles.outline], [roles.surface_container_low, roles.outline]]
    for (const pair of [...surfacePairs, ...accentPairs]) {
      const ratio = contrastRatio(pair[0], pair[1])
      if (!Number.isFinite(ratio) || ratio < 4.5) {
        throw new Error(`${environment}/${mode} text pair ${pair.join("/")} contrast is ${ratio.toFixed(2)}; expected at least 4.5.`)
      }
    }
    for (const pair of outlinePairs) {
      const ratio = contrastRatio(pair[0], pair[1])
      if (!Number.isFinite(ratio) || ratio < 3) {
        throw new Error(`${environment}/${mode} outline pair ${pair.join("/")} contrast is ${ratio.toFixed(2)}; expected at least 3.`)
      }
    }
  }
}
if (!html.includes("dialog.showModal()") || !html.includes("returnTarget.focus()") || !html.includes("nativeScaleY")) {
  throw new Error("Cover preview does not retain modal, focus restoration, and exact native scaling behavior.")
}
console.log("Folded cover questionnaire is valid.")
""")
check("check.lint.cover-picker.revisit", "node cover-picker-revisit.mjs validate")
check("check.verify.cover-picker.revisit", "node cover-picker-revisit.mjs build && node cover-picker-revisit.mjs validate")
check("check.test.cover-picker.revisit", "node cover-picker-revisit-test.mjs")
check("check.test.offline-pages.render", "node offline-design-pages-render-test.ts")
check_repository_lint()
