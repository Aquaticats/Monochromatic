# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# task //package/jsonc-edit/core-rust.fuzz:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--lib", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "README.md", "artifacts/**", "dictionary/**", "fuzz_targets/**", "seed/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/LICENSES/**", "../core-rust/README.md", "../core-rust/fixtures/**", "../core-rust/package.json", "../core-rust/src/**"],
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
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "README.md", "artifacts/**", "dictionary/**", "fuzz_targets/**", "seed/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/LICENSES/**", "../core-rust/README.md", "../core-rust/fixtures/**", "../core-rust/package.json", "../core-rust/src/**"],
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
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "README.md", "artifacts/**", "dictionary/**", "fuzz_targets/**", "seed/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/LICENSES/**", "../core-rust/README.md", "../core-rust/fixtures/**", "../core-rust/package.json", "../core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/jsonc-edit/core-rust.fuzz:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["fuzz", "build", "--fuzz-dir", ".", "--sanitizer", "address", "--target", "x86_64-unknown-linux-gnu"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "README.md", "artifacts/**", "dictionary/**", "fuzz_targets/**", "seed/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/LICENSES/**", "../core-rust/README.md", "../core-rust/fixtures/**", "../core-rust/package.json", "../core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/jsonc-edit/core-rust.fuzz:smoke
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="smoke",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "\nconst { execFileSync } = await import('node:child_process')\nconst { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join } = await import('node:path')\nconst targets = execFileSync('cargo', ['fuzz', 'list', '--fuzz-dir', '.'], { encoding: 'utf8' }).split('\\n').map((line) => line.trim()).filter(Boolean)\nconst scratchParent = join(homedir(), '.cache', 'monochromatic-dev')\nmkdirSync(scratchParent, { recursive: true })\nconst scratch = mkdtempSync(join(scratchParent, 'jsonc-edit-fuzz-smoke-'))\ntry {\n  for (const target of targets) {\n    console.log(`--- ${target} ---`)\n    // Corpus scratch lives outside the checkout. Explicit corpus positionals replace\n    // cargo-fuzz's default corpus/<target>, and cargo-fuzz only auto-creates the default, so\n    // the dir is created here before the run and removed afterwards.\n    const corpus = join(scratch, 'corpus', target)\n    mkdirSync(corpus, { recursive: true })\n    // Only one corpus directory is passed to libFuzzer. With two, this libFuzzer version also wrote\n    // newly discovered units into the second one, which polluted the committed seed directory with\n    // binary blobs. Seeds are copied in instead, without overwriting existing discoveries.\n    const seedDir = `seed/${target}`\n    if (existsSync(seedDir)) {\n      for (const entry of readdirSync(seedDir)) {\n        const destination = join(corpus, entry)\n        if (!existsSync(destination)) copyFileSync(`${seedDir}/${entry}`, destination)\n      }\n    }\n    execFileSync('cargo', ['fuzz', 'run', '--fuzz-dir', '.', target, '--sanitizer', 'address', '--target', 'x86_64-unknown-linux-gnu', corpus, '--', '-max_total_time=30', '-rss_limit_mb=2048', '-dict=dictionary/jsonc-edit.dict'], { stdio: 'inherit' })\n  }\n} finally {\n  rmSync(scratch, { recursive: true, force: true })\n}"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.lock", "Cargo.toml", "README.md", "artifacts/**", "dictionary/**", "fuzz_targets/**", "seed/**", "src/**", "../../../.gitignore", "../../../oxlint.config.ts", "../../../unit_test_exempt_packages.json", "../../../pnpm-lock.yaml", "../../../pnpm-workspace.yaml", "../../../.browserslistrc", "../../../browserslist-data.lock.json", "../../../chromapm.lock.json", "../../../chromapm.plan.jsonc", "../../../pants.toml", "../../config/oxlint/src/**", "../../config/oxlint/package.json", "../../config/oxlint/tsconfig.json", "../../config/oxlint/rolldown.node.config.ts", "../../oxlint-plugin/*/src/**", "../../oxlint-plugin/*/package.json", "../../oxlint-plugin/*/tsconfig.json", "../../oxlint-plugin/*/rolldown.node.config.ts", "../core-rust/Cargo.lock", "../core-rust/Cargo.toml", "../core-rust/LICENSES/**", "../core-rust/README.md", "../core-rust/fixtures/**", "../core-rust/package.json", "../core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/jsonc-edit/core-rust.fuzz:run
# Workspace: reads host session variables or host state from the workspace
adhoc_tool(
    name="run",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "const parseUsageArgs = (raw) => {\n  const argv = []\n  let current = null\n  let index = 0\n  while (index < raw.length) {\n    const char = raw[index]\n    if (current === null) {\n      if (char === ' ') { index += 1; continue }\n      current = ''\n    }\n    if (char === '\\\\') { current += raw[index + 1] ?? ''; index += 2; continue }\n    if (char === \"'\" || char === '\"') {\n      index += 1\n      while (index < raw.length && raw[index] !== char) { current += raw[index]; index += 1 }\n      index += 1\n      continue\n    }\n    if (char === ' ') { argv.push(current); current = null; index += 1; continue }\n    current += char\n    index += 1\n  }\n  if (current !== null) { argv.push(current) }\n  return argv\n}\nconst usageArgWords = () => process.env.usage_args ?? ''\n\nconst { execFileSync } = await import('node:child_process')\nconst { mkdirSync, mkdtempSync, rmSync } = await import('node:fs')\nconst { homedir } = await import('node:os')\nconst { join } = await import('node:path')\nconst forwardedWords = parseUsageArgs(usageArgWords())\nconst target = process.env.usage_target ?? forwardedWords.at(0) ?? ''\nif (process.env.usage_target === undefined && target.startsWith('-')) {\n  console.error('run: ' + target + ' was forwarded as the fuzz target, which takes a target name; printing this task help')\n  execFileSync('mise', ['run', 'run', '--help'], { stdio: 'inherit' })\n  process.exit(0)\n}\nif (target === '') {\n  throw new Error('run needs a target name: pass one after --')\n}\nconst extras = process.env.usage_target === undefined ? forwardedWords.slice(1) : forwardedWords\nconst scratchParent = join(homedir(), '.cache', 'monochromatic-dev')\nmkdirSync(scratchParent, { recursive: true })\nconst scratch = mkdtempSync(join(scratchParent, 'jsonc-edit-fuzz-run-'))\ntry {\n  const corpus = join(scratch, 'corpus', target)\n  mkdirSync(corpus, { recursive: true })\n  execFileSync('cargo', ['fuzz', 'run', '--fuzz-dir', '.', '--sanitizer', 'address', '--target', 'x86_64-unknown-linux-gnu', target, corpus, '--', ...extras], { stdio: 'inherit' })\n} finally {\n  rmSync(scratch, { recursive: true, force: true })\n}"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "DBUS_SESSION_BUS_ADDRESS", "USER", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"],
    timeout=900,
    log_output=True,
)
