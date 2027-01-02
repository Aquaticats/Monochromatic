# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/jsonc-edit/core-rust.fuzz:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--lib"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "README.md",
        "dictionary/**",
        "fuzz_targets/**",
        "seed/**",
        "src/**",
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
        "../core-rust/Cargo.lock",
        "../core-rust/Cargo.toml",
        "../core-rust/LICENSES/**",
        "../core-rust/README.md",
        "../core-rust/fixtures/**",
        "../core-rust/package.json",
        "../core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/jsonc-edit/core-rust.fuzz:lint:clippy
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--release", "--all-targets", "--", "-D", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "README.md",
        "dictionary/**",
        "fuzz_targets/**",
        "seed/**",
        "src/**",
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
        "../core-rust/Cargo.lock",
        "../core-rust/Cargo.toml",
        "../core-rust/LICENSES/**",
        "../core-rust/README.md",
        "../core-rust/fixtures/**",
        "../core-rust/package.json",
        "../core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/jsonc-edit/core-rust.fuzz:list
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="list",
    runnable="//:cargo",
    args=["fuzz", "list", "--fuzz-dir", "."],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "README.md",
        "dictionary/**",
        "fuzz_targets/**",
        "seed/**",
        "src/**",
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
        "../core-rust/Cargo.lock",
        "../core-rust/Cargo.toml",
        "../core-rust/LICENSES/**",
        "../core-rust/README.md",
        "../core-rust/fixtures/**",
        "../core-rust/package.json",
        "../core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/jsonc-edit/core-rust.fuzz:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=[
        "fuzz",
        "build",
        "--fuzz-dir",
        ".",
        "--sanitizer",
        "address",
        "--target",
        "x86_64-unknown-linux-gnu",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "README.md",
        "dictionary/**",
        "fuzz_targets/**",
        "seed/**",
        "src/**",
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
        "../core-rust/Cargo.lock",
        "../core-rust/Cargo.toml",
        "../core-rust/LICENSES/**",
        "../core-rust/README.md",
        "../core-rust/fixtures/**",
        "../core-rust/package.json",
        "../core-rust/src/**",
    ],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/jsonc-edit/core-rust.fuzz:smoke
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="smoke",
    runnable="//:node",
    args=[
        "--input-type=module-typescript",
        "-e",
        "\nconst { execFileSync } = await import('node:child_process')\nconst { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join } = await import('node:path')\nconst targets = execFileSync('cargo', ['fuzz', 'list', '--fuzz-dir', '.'], { encoding: 'utf8' }).split('\\n').map((line) => line.trim()).filter(Boolean)\nconst scratchParent = join(homedir(), '.cache', 'monochromatic-dev')\nmkdirSync(scratchParent, { recursive: true })\nconst scratch = mkdtempSync(join(scratchParent, 'jsonc-edit-fuzz-smoke-'))\ntry {\n  for (const target of targets) {\n    console.log(`--- ${target} ---`)\n    // Corpus scratch lives outside the checkout. Explicit corpus positionals replace\n    // cargo-fuzz's default corpus/<target>, and cargo-fuzz only auto-creates the default, so\n    // the dir is created here before the run and removed afterwards.\n    const corpus = join(scratch, 'corpus', target)\n    mkdirSync(corpus, { recursive: true })\n    // Only one corpus directory is passed to libFuzzer. With two, this libFuzzer version also wrote\n    // newly discovered units into the second one, which polluted the committed seed directory with\n    // binary blobs. Seeds are copied in instead, without overwriting existing discoveries.\n    const seedDir = `seed/${target}`\n    if (existsSync(seedDir)) {\n      for (const entry of readdirSync(seedDir)) {\n        const destination = join(corpus, entry)\n        if (!existsSync(destination)) copyFileSync(`${seedDir}/${entry}`, destination)\n      }\n    }\n    execFileSync('cargo', ['fuzz', 'run', '--fuzz-dir', '.', target, '--sanitizer', 'address', '--target', 'x86_64-unknown-linux-gnu', corpus, '--', '-max_total_time=30', '-rss_limit_mb=2048', '-dict=dictionary/jsonc-edit.dict'], { stdio: 'inherit' })\n  }\n} finally {\n  rmSync(scratch, { recursive: true, force: true })\n}",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=[
        "Cargo.lock",
        "Cargo.toml",
        "README.md",
        "dictionary/**",
        "fuzz_targets/**",
        "seed/**",
        "src/**",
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
        "../core-rust/Cargo.lock",
        "../core-rust/Cargo.toml",
        "../core-rust/LICENSES/**",
        "../core-rust/README.md",
        "../core-rust/fixtures/**",
        "../core-rust/package.json",
        "../core-rust/src/**",
    ],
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

# task //package/jsonc-edit/core-rust.fuzz:run
# Workspace: reads host session variables or host state from the workspace
run_shell_command(
    name="run",
    command="exec node ../../monorepo-task/core-exec/src/run-task-with-forwarded-arguments.ts eyJmbGFncyI6W10sInBvc2l0aW9uYWxzIjpbeyJuYW1lIjoidGFyZ2V0IiwidmFyaWFkaWMiOmZhbHNlLCJyZXF1aXJlZCI6dHJ1ZX0seyJuYW1lIjoiYXJncyIsInZhcmlhZGljIjp0cnVlLCJyZXF1aXJlZCI6ZmFsc2V9XX0= WyJub2RlIiwgIi0taW5wdXQtdHlwZT1tb2R1bGUtdHlwZXNjcmlwdCIsICItZSIsICJcblxuY29uc3QgeyBleGVjRmlsZVN5bmMgfSA9IGF3YWl0IGltcG9ydCgnbm9kZTpjaGlsZF9wcm9jZXNzJylcbmNvbnN0IHsgbWtkaXJTeW5jLCBta2R0ZW1wU3luYywgcm1TeW5jIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6ZnMnKVxuY29uc3QgeyBob21lZGlyIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6b3MnKVxuY29uc3QgeyBqb2luIH0gPSBhd2FpdCBpbXBvcnQoJ25vZGU6cGF0aCcpXG5jb25zdCBmb3J3YXJkZWRXb3JkcyA9IEpTT04ucGFyc2UocHJvY2Vzcy5lbnYudXNhZ2VfYXJnc19qc29uID8/IHByb2Nlc3MuZW52LnVzYWdlX2FyZ3NfanNvbiA/PyAnW10nKVxuY29uc3QgdGFyZ2V0ID0gcHJvY2Vzcy5lbnYudXNhZ2VfdGFyZ2V0ID8/IGZvcndhcmRlZFdvcmRzLmF0KDApID8/ICcnXG5pZiAocHJvY2Vzcy5lbnYudXNhZ2VfdGFyZ2V0ID09PSB1bmRlZmluZWQgJiYgdGFyZ2V0LnN0YXJ0c1dpdGgoJy0nKSkge1xuICBjb25zb2xlLmVycm9yKCdydW46ICcgKyB0YXJnZXQgKyAnIHdhcyBmb3J3YXJkZWQgYXMgdGhlIGZ1enogdGFyZ2V0LCB3aGljaCB0YWtlcyBhIHRhcmdldCBuYW1lOyBwcmludGluZyB0aGlzIHRhc2sgaGVscCcpXG4gIGNvbnNvbGUuZXJyb3IoJ3VzYWdlOiBydW4gPHRhcmdldD4gW2xpYkZ1enplciBmbGFnc10gW2lucHV0c10nKVxuICBwcm9jZXNzLmV4aXQoMClcbn1cbmlmICh0YXJnZXQgPT09ICcnKSB7XG4gIHRocm93IG5ldyBFcnJvcigncnVuIG5lZWRzIGEgdGFyZ2V0IG5hbWU6IHBhc3Mgb25lIGFmdGVyIC0tJylcbn1cbmNvbnN0IGV4dHJhcyA9IHByb2Nlc3MuZW52LnVzYWdlX3RhcmdldCA9PT0gdW5kZWZpbmVkID8gZm9yd2FyZGVkV29yZHMuc2xpY2UoMSkgOiBmb3J3YXJkZWRXb3Jkc1xuY29uc3Qgc2NyYXRjaFBhcmVudCA9IGpvaW4oaG9tZWRpcigpLCAnLmNhY2hlJywgJ21vbm9jaHJvbWF0aWMtZGV2Jylcbm1rZGlyU3luYyhzY3JhdGNoUGFyZW50LCB7IHJlY3Vyc2l2ZTogdHJ1ZSB9KVxuY29uc3Qgc2NyYXRjaCA9IG1rZHRlbXBTeW5jKGpvaW4oc2NyYXRjaFBhcmVudCwgJ2pzb25jLWVkaXQtZnV6ei1ydW4tJykpXG50cnkge1xuICBjb25zdCBjb3JwdXMgPSBqb2luKHNjcmF0Y2gsICdjb3JwdXMnLCB0YXJnZXQpXG4gIG1rZGlyU3luYyhjb3JwdXMsIHsgcmVjdXJzaXZlOiB0cnVlIH0pXG4gIGV4ZWNGaWxlU3luYygnY2FyZ28nLCBbJ2Z1enonLCAncnVuJywgJy0tZnV6ei1kaXInLCAnLicsICctLXNhbml0aXplcicsICdhZGRyZXNzJywgJy0tdGFyZ2V0JywgJ3g4Nl82NC11bmtub3duLWxpbnV4LWdudScsIHRhcmdldCwgY29ycHVzLCAnLS0nLCAuLi5leHRyYXNdLCB7IHN0ZGlvOiAnaW5oZXJpdCcgfSlcbn0gZmluYWxseSB7XG4gIHJtU3luYyhzY3JhdGNoLCB7IHJlY3Vyc2l2ZTogdHJ1ZSwgZm9yY2U6IHRydWUgfSlcbn0iXQ== \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# task //package/jsonc-edit/core-rust.fuzz:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:node",
    args=[
        "package/monorepo-task/core-exec/src/cargo-fmt-of-the-locked-toolchain.ts",
        "package/jsonc-edit/core-rust.fuzz",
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

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["jsonc-edit/core-rust"], for_own_checks=["test-harness/empty-home-rust"])
check_clippy()
check_rustfmt()
check("check.test", "cargo nextest run --lib")
check_script("check.smoke", r"""
const { execFileSync } = await import('node:child_process')
const { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } = await import('node:fs')
const { homedir } = await import('node:os')
const { join } = await import('node:path')
const targets = execFileSync('cargo', ['fuzz', 'list', '--fuzz-dir', '.'], { encoding: 'utf8' }).split('\n').map((line) => line.trim()).filter(Boolean)
const scratchParent = join(homedir(), '.cache', 'monochromatic-dev')
mkdirSync(scratchParent, { recursive: true })
const scratch = mkdtempSync(join(scratchParent, 'jsonc-edit-fuzz-smoke-'))
try {
  for (const target of targets) {
    console.log(`--- ${target} ---`)
    // Corpus scratch lives outside the checkout. Explicit corpus positionals replace
    // cargo-fuzz's default corpus/<target>, and cargo-fuzz only auto-creates the default, so
    // the dir is created here before the run and removed afterwards.
    const corpus = join(scratch, 'corpus', target)
    mkdirSync(corpus, { recursive: true })
    // Only one corpus directory is passed to libFuzzer. With two, this libFuzzer version also wrote
    // newly discovered units into the second one, which polluted the committed seed directory with
    // binary blobs. Seeds are copied in instead, without overwriting existing discoveries.
    const seedDir = `seed/${target}`
    if (existsSync(seedDir)) {
      for (const entry of readdirSync(seedDir)) {
        const destination = join(corpus, entry)
        if (!existsSync(destination)) copyFileSync(`${seedDir}/${entry}`, destination)
      }
    }
    execFileSync('cargo', ['fuzz', 'run', '--fuzz-dir', '.', target, '--sanitizer', 'address', '--target', 'x86_64-unknown-linux-gnu', corpus, '--', '-max_total_time=30', '-rss_limit_mb=2048', '-dict=dictionary/jsonc-edit.dict'], { stdio: 'inherit' })
  }
} finally {
  rmSync(scratch, { recursive: true, force: true })
}
""", sees=["DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME"], at_night=True)
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
