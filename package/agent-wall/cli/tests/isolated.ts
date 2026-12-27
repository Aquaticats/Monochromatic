/**
 * Exercise aw and the four installed clients on private loopback.
 * Each host owns a fresh home and a separate, empty wall.
 */
import { strict as assert } from 'node:assert';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync } from 'node:fs';
import { networkInterfaces } from 'node:os';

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
  AW_CODEX_WAKE: '/work/hosts/codex/wake.ts',
};

function client(agent: string) {
  const home = mkdtempSync('/build/' + agent + '-');
  const env = {
    ...clean, HOME: home,
    AW_STATE_DIR: home + '/state', AW_RUNTIME_DIR: home + '/run',
    XDG_RUNTIME_DIR: home + '/xdg', XDG_STATE_HOME: home + '/data',
    XDG_CACHE_HOME: home + '/cache', XDG_CONFIG_HOME: home + '/config',
    XDG_DATA_HOME: home + '/share', TMPDIR: home + '/tmp',
  };
  for (const dir of [env.XDG_RUNTIME_DIR, env.TMPDIR])
    mkdirSync(dir, { mode: 0o700 });
  run(agent, ['--version'], env);
  try {
    // The host fixtures have their own deadlines. This bound also covers a hung test runner.
    run('node', ['--test', '--test-reporter=spec', 'hosts/' + agent + '/test.ts'], env, 120_000);
  }
  finally {
    run('aw', ['shutdown'], env);
  }
}

//endregion

//region Validate the package that was copied into this image

run('cargo', ['fmt', '--all', '--check'], clean);
run('cargo', ['clippy', '--locked', '--offline', '--all-targets', '--', '--deny', 'warnings'], clean);
run('cargo', ['build', '--locked', '--offline'], clean);
run('cargo', ['nextest', 'run', '--locked', '--offline', '--no-fail-fast', '--status-level', 'pass'], clean);
for (const agent of ['claude', 'pi', 'codex', 'agy'])
  client(agent);

//endregion
