/**
 * Exercise aw and the four installed clients on private loopback.
 * Each host owns a fresh home and a separate, empty wall.
 */
import { strict as assert } from 'node:assert';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync } from 'node:fs';
import { networkInterfaces } from 'node:os';
import { unpackRelease } from './release.ts';

//region Keep the runner away from a real session

assert.equal(process.cwd(), '/work');
assert.equal(process.env.AW_INTEGRATION_TEST, '1');
assert.ok(Object.values(networkInterfaces()).flat().every(entry => entry?.internal));
const path = process.env.PATH;
assert.ok(path);

function run(command: string, args: string[], env: NodeJS.ProcessEnv, timeout?: number) {
  const result = spawnSync(command, args, { stdio: 'inherit', env, timeout, killSignal: 'SIGKILL' });
  if (result.error)
    throw result.error;
  assert.equal(result.status, 0, command + ' ' + args.join(' ') + ' failed: ' + String(result.signal));
}

//endregion

//region Standalone fixture homes and mock providers

const clean = {
  PATH: path,
  HOME: '/home/wall',
  CARGO_HOME: '/build/cargo',
  CARGO_TARGET_DIR: '/build',
  CARGO_NET_OFFLINE: 'true',
  AW_INTEGRATION_TEST: '1',
};

function client({ agent, hosts, bin }: { agent: string; hosts: string; bin: string }) {
  const home = mkdtempSync('/build/' + agent + '-');
  const env = {
    ...clean, HOME: home, PATH: bin + ':' + clean.PATH,
    ...(hosts === 'hosts' ? { AW_CODEX_WAKE: '/work/hosts/codex/wake.ts' } : {}),
    AW_STATE_DIR: home + '/state', AW_RUNTIME_DIR: home + '/run',
    XDG_RUNTIME_DIR: home + '/xdg', XDG_STATE_HOME: home + '/data',
    XDG_CACHE_HOME: home + '/cache', XDG_CONFIG_HOME: home + '/config',
    XDG_DATA_HOME: home + '/share', TMPDIR: home + '/tmp',
  };
  for (const dir of [env.XDG_RUNTIME_DIR, env.TMPDIR])
    mkdirSync(dir, { mode: 0o700 });
  run(agent, ['--version'], env);
  try {
    // Each adapter already has a private Node process. Keep failure details on the
    // current stream even when a client fails before it establishes a connection.
    run('node', [
      '--test', '--test-isolation=none', '--test-reporter=tap', hosts + '/' + agent + '/test.ts',
    ], env, 120_000);
  }
  finally {
    run('aw', ['shutdown'], env);
  }
}

//endregion

//region Validate the package that was copied into this image

// The formatting is checked by the task format.rust.check, with the rustfmt.toml of the repository's root, which this image does not hold.
run('cargo', ['clippy', '--locked', '--offline', '--all-targets', '--', '--deny', 'warnings'], clean);
const release = process.argv.includes('--release');
const profile = release ? ['--release'] : [];
run('cargo', ['build', '--locked', '--offline', ...profile], clean);
const cargoAt = process.argv.indexOf('--cargo');
const nextest = cargoAt === -1
  ? ['cargo', 'nextest', 'run', '--locked', '--offline', ...profile, '--no-fail-fast', '--status-level', 'pass']
  : process.argv.slice(cargoAt + 1);
const [nextestProgram = 'cargo', ...nextestArguments] = nextest;
run(nextestProgram, nextestArguments, clean);
const installation = release ? unpackRelease(clean) : { bin: '/build/debug', hosts: 'hosts' };
for (const agent of ['claude', 'pi', 'codex', 'agy'])
  client({ agent, ...installation });

//endregion
