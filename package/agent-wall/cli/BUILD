# Local build is separate from verification. All test commands run inside the
# fresh four-client image, with only loopback and no host bind mounts.
files(name="sources", sources=[
    "Cargo.toml", "Cargo.lock", "Containerfile", ".containerignore",
    "src/**/*.rs", "tests/*.rs", "tests/*.ts", "hosts/**/*.json", "hosts/**/*.ts",
    "hosts/claude/.claude-plugin/plugin.json", "tsconfig.json",
    "hosts/**/*.md", "README.md", "LICENSES/*.txt",
    "asset/readme/*.cast", "asset/readme/*.svg",
])

adhoc_tool(
    name="build",
    runnable="//:cargo",
    args=["build", "--release", "--locked"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.toml", "Cargo.lock", "src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

# The anonymous registry file and restricted build context keep the browser,
# tool configuration, real journal and agent homes outside the image.
adhoc_tool(
    name="test.image",
    runnable="//:node",
    args=[
        "--input-type=module-typescript", "-e",
        """
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { cachyosBuildArguments } from '../../cachyos-image/core/src/cachyos-image.ts';
const base = await cachyosBuildArguments({imageName:'agent-wall', alpineVariant:false});
// Keep anonymous registry metadata outside the watched source and build context.
const parent = join(homedir(), 'temp', 'agent');
mkdirSync(parent, {recursive:true, mode:0o700});
const temporary = mkdtempSync(join(parent, 'agent-wall-build-'));
try {
  const auth = join(temporary, 'auth.json');
  writeFileSync(auth, '{"auths":{}}');
  execFileSync('podman', ['build', '--authfile', auth, '--http-proxy=false', '--no-cache',
    '--build-context', 'time-growth=../../time-growth-with-input-size/core-rust/src',
    '--tag', 'localhost/agent-wall-test', ...base, '.'], {stdio:'inherit'});
} finally {
  rmSync(temporary, {recursive:true, force:true});
}
""",
    ],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Containerfile", ".containerignore", "Cargo.toml", "Cargo.lock", "src/**", "tests/**", "hosts/**", "README.md", "asset/readme/**", "LICENSES/**", "../../time-growth-with-input-size/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "XDG_RUNTIME_DIR"],
    log_output=True,
)

adhoc_tool(
    name="lint.types",
    runnable="//:tsrs",
    args=["--build"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["hosts/**", "tests/**/*.ts", "tsconfig.json"],
    extra_env_vars=["PATH", "HOME"],
    log_output=True,
)

# The combined target runs the package's build before its type check; the type check itself builds nothing.
adhoc_tool(
    name="buildAndLint.types",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":build", ":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME"],
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:cargo",
    args=["check"],
    execution_dependencies=[":sources", "//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["Cargo.toml", "Cargo.lock", "src/**", "tests/**", "../../time-growth-with-input-size/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    log_output=True,
)

adhoc_tool(
    name="lint.clippy",
    runnable="//:node",
    args=[
        "--input-type=module-typescript", "-e",
        """
import { execFileSync } from 'node:child_process';
const { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href);
// Resource envelope used by the isolated wall verification run. No credentials,
// proxy environment, external interface or shared volume goes into the runtime.
// The shared helper adds the lowest disk weight on a machine that carries it and leaves it out where the
// control groups do not offer io.weight (hosted runners refuse it: run 52113516464).
const container = [
  'run', '--rm', '--network=none', '--http-proxy=false', '--cap-drop=ALL',
  '--security-opt=no-new-privileges', ...containerLimitArguments({ memory: '9g', cpus: 12, pidsLimit: 1024 }),
  'localhost/agent-wall-test',
];
execFileSync('podman', [...container, 'cargo', 'clippy', '--offline', '--locked', '--all-targets', '--', '--deny', 'warnings'], { stdio: 'inherit' });
""",
    ],
    execution_dependencies=[":test.image", ":lint.types"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["src/**", "tests/**", "hosts/**", "../../container-limit/core/src/**", "../../time-growth-with-input-size/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "XDG_RUNTIME_DIR", "CONTAINER_LIMIT_DISK_WEIGHT"],
    log_output=True,
)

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
    log_output=True,
)

adhoc_tool(
    name="test",
    runnable="//:node",
    args=[
        "--input-type=module-typescript", "-e",
        "import { execFileSync } from 'node:child_process';\nconst { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href);\n// Resource envelope used by the isolated wall verification run. No credentials,\n// proxy environment, external interface or shared volume goes into the runtime.\n// The shared helper adds the lowest disk weight on a machine that carries it and leaves it out where the\n// control groups do not offer io.weight (hosted runners refuse it: run 52113516464).\nconst container = [\n  'run', '--rm', '--network=none', '--http-proxy=false', '--cap-drop=ALL',\n  '--security-opt=no-new-privileges', ...containerLimitArguments({ memory: '9g', cpus: 12, pidsLimit: 1024 }),\n  'localhost/agent-wall-test',\n];\n// The Rust test run inside the image is named here so the package test kinds check reads it from this target: it\n// compiles every crate test root instead of starting the image's default command alone.\nconst nextest = ['cargo', 'nextest', 'run', '--locked', '--offline', '--no-fail-fast', '--status-level', 'pass'];\nexecFileSync('podman', [...container, 'node', 'tests/isolated.ts', '--cargo', ...nextest], { stdio: 'inherit' });",
    ],
    execution_dependencies=[":test.image", ":lint.types"],
    workdir=".",
    runnable_dependencies=["//:podman"],
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["src/**", "tests/**", "hosts/**", "Containerfile", "../../container-limit/core/src/**", "../../time-growth-with-input-size/core-rust/src/**"],
    extra_env_vars=["PATH", "HOME", "XDG_RUNTIME_DIR", "CONTAINER_LIMIT_DISK_WEIGHT"],
    log_output=True,
)

# What the checks of this package read, and the checks `pants test` runs. What each call means:
# package/monorepo-task/pants-build/src/what-a-check-is.py
package_reads(files_of=["container-limit/core", "time-growth-with-input-size/core-rust"])
check_types(needs=[":build"])
check_script("check.clippy", """
import { execFileSync } from 'node:child_process';
const { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href);
// Resource envelope used by the isolated wall verification run. No credentials,
// proxy environment, external interface or shared volume goes into the runtime.
// The shared helper adds the lowest disk weight on a machine that carries it and leaves it out where the
// control groups do not offer io.weight (hosted runners refuse it: run 52113516464).
const container = [
  'run', '--rm', '--network=none', '--http-proxy=false', '--cap-drop=ALL',
  '--security-opt=no-new-privileges', ...containerLimitArguments({ memory: '9g', cpus: 12, pidsLimit: 1024 }),
  'localhost/agent-wall-test',
];
execFileSync('podman', [...container, 'cargo', 'clippy', '--offline', '--locked', '--all-targets', '--', '--deny', 'warnings'], { stdio: 'inherit' });
""", needs=[":test.image"])
check_rustfmt()
check_script("check.test", """
import { execFileSync } from 'node:child_process';
const { containerLimitArguments } = await import(process.getBuiltinModule('node:url').pathToFileURL(process.getBuiltinModule('node:path').resolve(process.cwd(), '../../container-limit/core/src/index.ts')).href);
// Resource envelope used by the isolated wall verification run. No credentials,
// proxy environment, external interface or shared volume goes into the runtime.
// The shared helper adds the lowest disk weight on a machine that carries it and leaves it out where the
// control groups do not offer io.weight (hosted runners refuse it: run 52113516464).
const container = [
  'run', '--rm', '--network=none', '--http-proxy=false', '--cap-drop=ALL',
  '--security-opt=no-new-privileges', ...containerLimitArguments({ memory: '9g', cpus: 12, pidsLimit: 1024 }),
  'localhost/agent-wall-test',
];
// The Rust test run inside the image is named here so the package test kinds check reads it from this target: it
// compiles every crate test root instead of starting the image's default command alone.
const nextest = ['cargo', 'nextest', 'run', '--locked', '--offline', '--no-fail-fast', '--status-level', 'pass'];
execFileSync('podman', [...container, 'node', 'tests/isolated.ts', '--cargo', ...nextest], { stdio: 'inherit' });
""", needs=[":test.image"])
check_script("check.test.image", """
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { cachyosBuildArguments } from '../../cachyos-image/core/src/cachyos-image.ts';
const base = await cachyosBuildArguments({imageName:'agent-wall', alpineVariant:false});
// Keep anonymous registry metadata outside the watched source and build context.
const parent = join(homedir(), 'temp', 'agent');
mkdirSync(parent, {recursive:true, mode:0o700});
const temporary = mkdtempSync(join(parent, 'agent-wall-build-'));
try {
  const auth = join(temporary, 'auth.json');
  writeFileSync(auth, '{"auths":{}}');
  execFileSync('podman', ['build', '--authfile', auth, '--http-proxy=false', '--no-cache',
    '--build-context', 'time-growth=../../time-growth-with-input-size/core-rust/src',
    '--tag', 'localhost/agent-wall-test', ...base, '.'], {stdio:'inherit'});
} finally {
  rmSync(temporary, {recursive:true, force:true});
}
""", needs=[":build"])
check("check.lint", "cargo check")
check_repository_lint(needs=["//package/linter/monochromatic-lint-closure:driver"])
