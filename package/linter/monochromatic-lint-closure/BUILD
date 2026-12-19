# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/linter/monochromatic-lint-closure:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo-with-lock-toolchain",
    args=["build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "rust-toolchain.toml", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo-with-lock-toolchain",
    args=["nextest", "run", "--all-targets"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "rust-toolchain.toml", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo-with-lock-toolchain",
    args=["clippy", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "rust-toolchain.toml", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:lint:rustfmt
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="lint.rustfmt",
    runnable="//:cargo-with-lock-toolchain",
    args=["fmt", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:format:rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:cargo-with-lock-toolchain",
    args=["fmt"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:lint
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="_lint_step_0",
    runnable="//:cargo-with-lock-toolchain",
    args=["check", "--all-targets"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_1",
    runnable="//:cargo-with-lock-toolchain",
    args=["clippy", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_lint_step_2",
    runnable="//:cargo-with-lock-toolchain",
    args=["fmt", "--check"],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_1"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":_lint_step_2"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:bless
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="bless",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nimport { spawnSync } from 'node:child_process';\nimport { copyFileSync, mkdtempSync, readdirSync } from 'node:fs';\nimport { tmpdir } from 'node:os';\nimport { join } from 'node:path';\n// compiletest writes each differing actual output next to its scratch files in TMPDIR, so a fresh TMPDIR collects exactly them.\nconst scratch = mkdtempSync(join(tmpdir(), 'bless-'));\nconst cargo = join(process.cwd(), '../../../package/linter/monochromatic-lint-closure/bin/cargo-with-lock-toolchain.ts');\nconst run = spawnSync(cargo, ['nextest', 'run', 'ui_tests::ui', '--no-fail-fast'], {\n  env: { ...process.env, TMPDIR: scratch },\n  stdio: 'inherit',\n});\nif (run.error) throw run.error;\nfor (const name of readdirSync(scratch)) {\n  if (name.endsWith('.stage-id.stderr')) {\n    // The harness pads each golden file with a blank line; the commit policy trims it again, and the test pads it back.\n    copyFileSync(join(scratch, name), join('tests/ui', name.replace('.stage-id.stderr', '.stderr')));\n    console.log('blessed ' + name);\n  }\n}"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "LICENSES/**", "README.md", "rust-toolchain.toml", "src/**", "tests/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:run
# Workspace: run tasks execute in the checkout and are never cached
adhoc_tool(
    name="run",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\n\nimport { spawnSync } from 'node:child_process';\nimport { existsSync } from 'node:fs';\nimport { join, resolve } from 'node:path';\nconst directory = process.env.usage_directory;\nif (directory === undefined) throw new Error('Pass the directory of the package to lint');\n// Pants runs a task in this package's directory, so a relative argument is resolved against the directory it was typed in.\nconst manifest = join(resolve(process.getBuiltinModule('node:path').resolve(process.cwd(), \"../../..\") ?? process.cwd(), directory), 'Cargo.toml');\nif (!existsSync(manifest)) throw new Error('No Cargo.toml at ' + manifest);\nconst cargo = join(process.cwd(), '../../../package/linter/monochromatic-lint-closure/bin/cargo-with-lock-toolchain.ts');\nconst result = spawnSync(cargo, ['dylint', '--path', process.cwd(), '--manifest-path', manifest, '--', '--all-targets'], { stdio: 'inherit' });\nif (result.error) throw result.error;\nprocess.exitCode = result.status ?? 1;"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)
