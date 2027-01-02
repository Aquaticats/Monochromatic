# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/linter/monochromatic-lint-closure:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:node",
    args=["bin/cargo-with-lock-toolchain.ts", "build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "rust-toolchain.toml",
        "src/**",
        "tests/**",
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
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:node",
    args=["bin/cargo-with-lock-toolchain.ts", "nextest", "run", "--all-targets"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "rust-toolchain.toml",
        "src/**",
        "tests/**",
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
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:node",
    args=[
        "bin/cargo-with-lock-toolchain.ts",
        "clippy",
        "--all-targets",
        "--",
        "--deny",
        "warnings",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "rust-toolchain.toml",
        "src/**",
        "tests/**",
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
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:lint:rustfmt
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="lint.rustfmt",
    runnable="//:node",
    args=["bin/cargo-with-lock-toolchain.ts", "fmt", "--check"],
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
    runnable="//:node",
    args=["bin/cargo-with-lock-toolchain.ts", "fmt"],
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
    runnable="//:node",
    args=["bin/cargo-with-lock-toolchain.ts", "check", "--all-targets"],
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
    runnable="//:node",
    args=[
        "bin/cargo-with-lock-toolchain.ts",
        "clippy",
        "--all-targets",
        "--",
        "--deny",
        "warnings",
    ],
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
    runnable="//:node",
    args=["bin/cargo-with-lock-toolchain.ts", "fmt", "--check"],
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
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nimport { spawnSync } from 'node:child_process';\nimport { copyFileSync, mkdtempSync, readdirSync } from 'node:fs';\nimport { tmpdir } from 'node:os';\nimport { join } from 'node:path';\n// compiletest writes each differing actual output next to its scratch files in TMPDIR, so a fresh TMPDIR collects exactly them.\nconst scratch = mkdtempSync(join(tmpdir(), 'bless-'));\nconst cargo = join(process.cwd(), '../../../package/linter/monochromatic-lint-closure/bin/cargo-with-lock-toolchain.ts');\nconst run = spawnSync(cargo, ['nextest', 'run', 'ui_tests::ui', '--no-fail-fast'], {\n  env: { ...process.env, TMPDIR: scratch },\n  stdio: 'inherit',\n});\nif (run.error) throw run.error;\nfor (const name of readdirSync(scratch)) {\n  if (name.endsWith('.stage-id.stderr')) {\n    // The harness pads each golden file with a blank line; the commit policy trims it again, and the test pads it back.\n    copyFileSync(join(scratch, name), join('tests/ui', name.replace('.stage-id.stderr', '.stderr')));\n    console.log('blessed ' + name);\n  }\n}",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "LICENSES/**",
        "README.md",
        "rust-toolchain.toml",
        "src/**",
        "tests/**",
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
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "CARGO_BUILD_JOBS=2"],
    timeout=900,
    log_output=True,
)

# task //package/linter/monochromatic-lint-closure:run
# Workspace: run tasks execute in the checkout and are never cached
run_shell_command(
    name="run",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoiZGlyZWN0b3J5IiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6dHJ1ZX1dLCJlbnZpcm9ubWVudCI6eyJDQVJHT19CVUlMRF9KT0JTIjoiMiJ9fQ== WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuXG5pbXBvcnQgeyBzcGF3blN5bmMgfSBmcm9tICdub2RlOmNoaWxkX3Byb2Nlc3MnO1xuaW1wb3J0IHsgZXhpc3RzU3luYyB9IGZyb20gJ25vZGU6ZnMnO1xuaW1wb3J0IHsgam9pbiwgcmVzb2x2ZSB9IGZyb20gJ25vZGU6cGF0aCc7XG5jb25zdCBkaXJlY3RvcnkgPSBwcm9jZXNzLmVudi51c2FnZV9kaXJlY3Rvcnk7XG5pZiAoZGlyZWN0b3J5ID09PSB1bmRlZmluZWQpIHRocm93IG5ldyBFcnJvcignUGFzcyB0aGUgZGlyZWN0b3J5IG9mIHRoZSBwYWNrYWdlIHRvIGxpbnQnKTtcbi8vIFBhbnRzIHJ1bnMgYSB0YXNrIGluIHRoaXMgcGFja2FnZSdzIGRpcmVjdG9yeSwgc28gYSByZWxhdGl2ZSBhcmd1bWVudCBpcyByZXNvbHZlZCBhZ2FpbnN0IHRoZSBkaXJlY3RvcnkgaXQgd2FzIHR5cGVkIGluLlxuY29uc3QgbWFuaWZlc3QgPSBqb2luKHJlc29sdmUocHJvY2Vzcy5nZXRCdWlsdGluTW9kdWxlKCdub2RlOnBhdGgnKS5yZXNvbHZlKHByb2Nlc3MuY3dkKCksIFwiLi4vLi4vLi5cIikgPz8gcHJvY2Vzcy5jd2QoKSwgZGlyZWN0b3J5KSwgJ0NhcmdvLnRvbWwnKTtcbmlmICghZXhpc3RzU3luYyhtYW5pZmVzdCkpIHRocm93IG5ldyBFcnJvcignTm8gQ2FyZ28udG9tbCBhdCAnICsgbWFuaWZlc3QpO1xuY29uc3QgY2FyZ28gPSBqb2luKHByb2Nlc3MuY3dkKCksICcuLi8uLi8uLi9wYWNrYWdlL2xpbnRlci9tb25vY2hyb21hdGljLWxpbnQtY2xvc3VyZS9iaW4vY2FyZ28td2l0aC1sb2NrLXRvb2xjaGFpbi50cycpO1xuY29uc3QgcmVzdWx0ID0gc3Bhd25TeW5jKGNhcmdvLCBbJ2R5bGludCcsICctLXBhdGgnLCBwcm9jZXNzLmN3ZCgpLCAnLS1tYW5pZmVzdC1wYXRoJywgbWFuaWZlc3QsICctLScsICctLWFsbC10YXJnZXRzJ10sIHsgc3RkaW86ICdpbmhlcml0JyB9KTtcbmlmIChyZXN1bHQuZXJyb3IpIHRocm93IHJlc3VsdC5lcnJvcjtcbnByb2Nlc3MuZXhpdENvZGUgPSByZXN1bHQuc3RhdHVzID8/IDE7Il0= \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/linter/monochromatic-lint-closure:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/linter/monochromatic-lint-closure",
        "--check",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# The rule on closures asks the compiler through a program of Dylint's that is built anew for each day's compiler.
# The repository linter never downloads anything, so it stops in every Rust package until somebody has built that program.
# It stays in the home folder, and where it is there this takes a second.
adhoc_tool(
    name="driver",
    runnable="//:node",
    args=[
        "bin/cargo-with-lock-toolchain.ts",
        "dylint",
        "--path",
        ".",
        "--manifest-path",
        # A package with little to compile. Its own findings are no matter of this task.
        "../../copied-functions/core-rust/Cargo.toml",
        "--",
        "--locked",
    ],
    execution_dependencies=[":sources", "//:gitignore", "//package/copied-functions/core-rust:sources"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=1200,
    log_output=True,
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(for_own_checks=["test-harness/empty-home-rust"])
check("check.clippy", "node bin/cargo-with-lock-toolchain.ts clippy --all-targets -- --deny warnings")
check_rustfmt()
check("check.test", "node bin/cargo-with-lock-toolchain.ts nextest run --all-targets")
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
