# Local build is separate from verification. All test commands run inside the
# fresh four-client image, with only loopback and no host bind mounts.
files(name="sources", sources=[
    "Cargo.toml", "Cargo.lock", "Containerfile", ".containerignore",
    "src/**/*.rs", "tests/*.rs", "tests/*.ts", "hosts/**/*.json", "hosts/**/*.ts",
    "hosts/claude/.claude-plugin/plugin.json",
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
    workspace_invalidation_sources=["Containerfile", ".containerignore", "Cargo.toml", "Cargo.lock", "src/**", "tests/**", "hosts/**", "README.md", "asset/readme/**", "LICENSES/**"],
    extra_env_vars=["PATH", "HOME", "XDG_RUNTIME_DIR"],
    log_output=True,
)

# Resource envelope used by the isolated wall verification run. No credentials,
# proxy environment, external interface or shared volume goes into the runtime.
_container = [
    "run", "--rm", "--network=none", "--http-proxy=false", "--cap-drop=ALL",
    "--security-opt=no-new-privileges", "--cpus=12", "--memory=9g",
    "--pids-limit=1024", "--blkio-weight=10", "localhost/agent-wall-test",
]

adhoc_tool(
    name="lint.types",
    runnable="//:podman",
    args=_container + [
        "bash", "-c",
        "tsc --noEmit --strict --skipLibCheck --target esnext --module preserve --moduleResolution bundler --allowImportingTsExtensions --types node hosts/*/*.ts tests/isolated.ts",
    ],
    execution_dependencies=[":test.image"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["hosts/**", "tests/isolated.ts"],
    extra_env_vars=["PATH", "HOME", "XDG_RUNTIME_DIR"],
    log_output=True,
)

adhoc_tool(
    name="lint",
    runnable="//:podman",
    args=_container + ["cargo", "clippy", "--offline", "--locked", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["src/**", "tests/**", "hosts/**"],
    extra_env_vars=["PATH", "HOME", "XDG_RUNTIME_DIR"],
    log_output=True,
)

adhoc_tool(
    name="test",
    runnable="//:podman",
    args=_container,
    execution_dependencies=[":lint.types"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["src/**", "tests/**", "hosts/**", "Containerfile"],
    extra_env_vars=["PATH", "HOME", "XDG_RUNTIME_DIR"],
    log_output=True,
)
