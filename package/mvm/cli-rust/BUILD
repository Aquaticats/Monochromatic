# Pants task definitions for this package.

files(name="sources", sources=["**/*", "!dist/**", "!target/**"])

# Files outside this package that its Cargo tasks read.
rust_reads = [
    "Cargo.lock",
    "Cargo.toml",
    "LICENSES/**",
    "README.md",
    "src/**",
    "tests/**",
    "../command-and-machine-rust/Cargo.lock",
    "../command-and-machine-rust/Cargo.toml",
    "../command-and-machine-rust/LICENSES/**",
    "../command-and-machine-rust/README.md",
    "../command-and-machine-rust/src/**",
    "../../connection-between-a-client-and-its-server/core-rust/Cargo.lock",
    "../../connection-between-a-client-and-its-server/core-rust/Cargo.toml",
    "../../connection-between-a-client-and-its-server/core-rust/LICENSES/**",
    "../../connection-between-a-client-and-its-server/core-rust/README.md",
    "../../connection-between-a-client-and-its-server/core-rust/src/**",
    "../../machine-traces-in-text/core-rust/Cargo.lock",
    "../../machine-traces-in-text/core-rust/Cargo.toml",
    "../../machine-traces-in-text/core-rust/LICENSES/**",
    "../../machine-traces-in-text/core-rust/README.md",
    "../../machine-traces-in-text/core-rust/src/**",
    "../../quoting-a-word-for-every-shell/core-rust/Cargo.lock",
    "../../quoting-a-word-for-every-shell/core-rust/Cargo.toml",
    "../../quoting-a-word-for-every-shell/core-rust/LICENSES/**",
    "../../quoting-a-word-for-every-shell/core-rust/README.md",
    "../../quoting-a-word-for-every-shell/core-rust/src/**",
    "../../server-life/core-rust/Cargo.lock",
    "../../server-life/core-rust/Cargo.toml",
    "../../server-life/core-rust/LICENSES/**",
    "../../server-life/core-rust/README.md",
    "../../server-life/core-rust/src/**",
    "../../speed-comparison-in-turns/core-rust/Cargo.lock",
    "../../speed-comparison-in-turns/core-rust/Cargo.toml",
    "../../speed-comparison-in-turns/core-rust/LICENSES/**",
    "../../speed-comparison-in-turns/core-rust/README.md",
    "../../speed-comparison-in-turns/core-rust/src/**",
    "../../test-harness/empty-home-rust/Cargo.lock",
    "../../test-harness/empty-home-rust/Cargo.toml",
    "../../test-harness/empty-home-rust/LICENSES/**",
    "../../test-harness/empty-home-rust/README.md",
    "../../test-harness/empty-home-rust/src/**",
    "../../who-asked-for-a-command/core-rust/Cargo.lock",
    "../../who-asked-for-a-command/core-rust/Cargo.toml",
    "../../who-asked-for-a-command/core-rust/LICENSES/**",
    "../../who-asked-for-a-command/core-rust/README.md",
    "../../who-asked-for-a-command/core-rust/src/**",
    "../cli/src/**",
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
    "../../config/oxlint/package.json",
    "../../config/oxlint/rolldown.node.config.ts",
    "../../config/oxlint/src/**",
    "../../config/oxlint/tsconfig.json",
    "../../oxlint-plugin/*/package.json",
    "../../oxlint-plugin/*/rolldown.node.config.ts",
    "../../oxlint-plugin/*/src/**",
    "../../oxlint-plugin/*/tsconfig.json",
]

# task //package/mvm/cli-rust:lock:generate
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="lock.generate",
    runnable="//:cargo",
    args=["generate-lockfile", "--offline"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:build
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--locked", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:lint
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_lint_step_0",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":sources", "//:gitignore", ":lint.types", ":_lint_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:lint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="lint.types",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:buildAndLint:types
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="_buildAndLint.types_step_0",
    runnable="//:cargo",
    args=["build", "--locked", "--release"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

adhoc_tool(
    name="_buildAndLint.types_step_1",
    runnable="//:cargo",
    args=["clippy", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources", "//:gitignore", ":_buildAndLint.types_step_0"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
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
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:format:rust
# Workspace: formats or generates files in the checkout, so it is never cached or replayed
adhoc_tool(
    name="format.rust",
    runnable="//:cargo",
    args=["fmt"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:format:rust:check
# Workspace: Cargo reads the package in the checkout; it changes no file
adhoc_tool(
    name="format.rust.check",
    runnable="//:cargo",
    args=["fmt", "--check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:test
# Workspace: Cargo reads and writes its target folder and records it in the checkout
adhoc_tool(
    name="test",
    runnable="//:cargo",
    args=["nextest", "run", "--locked", "--success-output=final", "--filterset", "not binary(/^how_fast_/)"],
    # The speed test runs with these until builds of this program are handed out and check its speed.
    execution_dependencies=[":sources", "//:gitignore", ":test.speed"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:test:speed
# Workspace: Cargo reads and writes its target folder and records it in the checkout
# This test measures what a user gets, so it is the only one compiled for release.
adhoc_tool(
    name="test.speed",
    runnable="//:cargo",
    args=["nextest", "run", "--release", "--locked", "--success-output=final", "--filterset", "binary(/^how_fast_/)"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=rust_reads,
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"],
    timeout=900,
    log_output=True,
)

# task //package/mvm/cli-rust:install
# Workspace: installs a program handed in as a file into the account data folder and links this checkout's .cache/mvm-bin at it; --back removes only that link
run_shell_command(
    name="install",
    command="exec node --input-type=module-typescript -e \"import { execFileSync } from 'node:child_process';\nimport { chmodSync, copyFileSync, lstatSync, mkdirSync, readdirSync, renameSync, rmSync, statSync, symlinkSync } from 'node:fs';\nimport { homedir } from 'node:os';\nimport { join, resolve } from 'node:path';\nconst argv = process.argv;\nconst root = resolve('..', '..', '..');\nconst dataProgramDir = join(process.env.HOME ?? homedir(), '.local', 'share', 'mvm', 'program');\nconst cacheLink = join(root, '.cache', 'mvm-bin', 'mvm');\nif (argv.includes('--back')) { rmSync(cacheLink, { force: true }); console.log('back: removed ' + cacheLink + '; in this checkout mvm is the TypeScript program again; the installed Rust program stays unused in ' + dataProgramDir); process.exit(0); }\nconst flag = (name) => { const at = argv.indexOf(name); return at >= 0 ? argv[at + 1] : undefined; };\nconst programFile = flag('--program');\nconst commit = flag('--commit');\nif (!programFile || !commit || !/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(commit) || commit.includes('..')) { console.error('usage: install --program <file> --commit <hash>, or install --back'); process.exit(2); }\nfor (const check of ['--version', '--help']) { try { const out = execFileSync(programFile, [check], { stdio: 'pipe' }); const firstLine = String(out).split(String.fromCharCode(10))[0]; if (check === '--help' && !firstLine.startsWith('mvm ')) { console.error('mvm install: ' + programFile + ' --help answered ' + firstLine + ', not this program; nothing was switched'); process.exit(1); } console.log(programFile + ' ' + check + ' answered: ' + firstLine); } catch (error) { const text = String(error.stdout ?? '') + String(error.stderr ?? ''); const line = text.split(String.fromCharCode(10)).find((each) => each.includes(check)); if (check === '--help' || !line) { console.error('mvm install: ' + programFile + ' ' + check + ' failed; nothing was switched'); process.exit(1); } console.log(programFile + ' ' + check + ' refused in its own words (this mvm names no version): ' + line); } }\nmkdirSync(dataProgramDir, { recursive: true });\nconst destDir = join(dataProgramDir, commit);\nmkdirSync(destDir, { recursive: true });\nconst staged = join(destDir, '.mvm-staged');\ncopyFileSync(programFile, staged);\nchmodSync(staged, 0o755);\nrenameSync(staged, join(destDir, 'mvm'));\nconst currentDir = join(dataProgramDir, 'current');\nif (lstatSync(currentDir, { throwIfNoEntry: false })?.isSymbolicLink()) rmSync(currentDir);\nmkdirSync(currentDir, { recursive: true });\nconst running = join(currentDir, 'mvm');\nconst stagedRunning = join(currentDir, '.mvm-' + process.pid);\ncopyFileSync(join(destDir, 'mvm'), stagedRunning);\nchmodSync(stagedRunning, 0o755);\nrenameSync(stagedRunning, running);\nmkdirSync(join(root, '.cache', 'mvm-bin'), { recursive: true });\nconst tmpCache = join(root, '.cache', 'mvm-bin', '.mvm-' + process.pid);\nsymlinkSync(join(dataProgramDir, 'current', 'mvm'), tmpCache);\nrenameSync(tmpCache, cacheLink);\nconst keep = new Set([commit]);\nconst versions = readdirSync(dataProgramDir, { withFileTypes: true }).filter((entry) => entry.isDirectory() && entry.name !== 'current').sort((a, b) => statSync(join(dataProgramDir, b.name)).mtimeMs - statSync(join(dataProgramDir, a.name)).mtimeMs);\nfor (const version of versions.slice(2)) { if (!keep.has(version.name)) { rmSync(join(dataProgramDir, version.name), { recursive: true, force: true }); } }\nconsole.log('installed ' + programFile + ' as the Rust mvm at ' + running + ', the same path for every build, so a firewall asks about it once; kept beside it at ' + join(destDir, 'mvm'));\nconsole.log('in this checkout, mvm now runs that Rust program (through ' + cacheLink + ', before node_modules/.bin on PATH)');\nconsole.log('to go back: pants --no-pantsd run //package/mvm/cli-rust:install -- --back');\n\" install \"$@\"",
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(packages=["connection-between-a-client-and-its-server/core-rust", "javascript-text/core-rust", "jsonc-edit/core-rust", "machine-traces-in-text/core-rust", "mvm/command-and-machine-rust", "quoting-a-word-for-every-shell/core-rust", "server-life/core-rust", "starting-and-watching-programs/core-rust", "who-asked-for-a-command/core-rust"], for_own_checks=["speed-comparison-in-turns/core-rust", "test-harness/empty-home-rust"], files_of=["mvm/cli"])
check_clippy()
check_rustfmt()
check_nextest("--filterset 'not binary(/^how_fast_/)'", sees=["RUSTUP_TOOLCHAIN"])
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
