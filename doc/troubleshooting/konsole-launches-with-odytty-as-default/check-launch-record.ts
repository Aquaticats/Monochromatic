/**
 Run with Node as a regular user. Exercise the Konsole warning in a disposable home
 without notifying the current desktop, opening a window or touching its log.
 Konsole only prints its version here, so the command behind `-e` never runs.

 @module
 */
import { deepStrictEqual, equal, ok, } from 'node:assert/strict';
import { spawnSync, } from 'node:child_process';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  symlinkSync,
} from 'node:fs';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { test, } from 'node:test';

//region Isolate both the diagnostic destination and the notification service

/** Use the installed entry point's basename even though the source has a different name. */
function fixture() {
  ok(process.geteuid?.() !== 0, 'Run this test as an ordinary user. Root ignores HOME overrides.',);
  const scratch = join(homedir(), 'temp', 'agent',);
  mkdirSync(scratch, { recursive: true, mode: 0o700, },);
  const home = mkdtempSync(join(scratch, 'konsole-private-log-check-',),);
  chmodSync(home, 0o700,);
  const stub = join(home, 'konsole',);
  symlinkSync(new URL('./terminal-warning.ts', import.meta.url,), stub,);
  const state = join(home, '.local', 'state', 'konsole-launches',);
  const log = join(state, 'launches.jsonl',);
  const marker = join(home, 'command-executed',);
  const env = {
    DBUS_SESSION_BUS_ADDRESS: 'unix:path=' + join(home, 'no-session-bus',),
    HOME: home,
    PATH: '/usr/bin',
    QT_QPA_PLATFORM: 'offscreen',
    XDG_STATE_HOME: 'relative-state-is-ignored',
  };
  return { home, stub, state, log, marker, env, };
}

//endregion Isolate both the diagnostic destination and the notification service

//region Test serialized output, including a rejected destination

await test('starts Konsole and never serializes high-entropy or password values', t => {
  const { home, stub, state, log, marker, env, } = fixture();
  t.after(() => rmSync(home, { recursive: true, force: true, },),);
  const random = 'abcdefghijkl';
  const password = '3333x';
  const args = ['--version', '-e', '/usr/bin/touch', marker, 'arch-update', 'a'.repeat(random.length ** 2,) + random,
    '--password', password, '',];
  const result = spawnSync(process.execPath, [stub, ...args,], { cwd: home, env, encoding: 'utf8', },);
  equal(result.status, 0,);
  ok(result.stdout.startsWith('konsole ',),);
  ok(result.stderr.includes('Konsole was started',),);
  equal(existsSync(marker,), false,);
  const raw = readFileSync(log, 'utf8',);
  for (const output of [raw, result.stderr,]) {
    ok(!output.includes(random,), 'The diagnostic retained a high-entropy argument.',);
    ok(!output.includes(password,), 'The diagnostic retained an option value.',);
  }
  equal(statSync(state,).mode & 0o777, 0o700,);
  equal(statSync(log,).mode & 0o777, 0o600,);
  const record = JSON.parse(raw,);
  equal(record.event, 'konsole-start',);
  equal(record.program, 'konsole',);
  deepStrictEqual(record.args.slice(args.indexOf('arch-update',),),
    ['arch-update', '[redacted]', '--password', '[redacted]', '',],);
},);

await test('refuses a symlink destination and still warns on stderr and starts Konsole', t => {
  const { home, stub, state, log, marker, env, } = fixture();
  t.after(() => rmSync(home, { recursive: true, force: true, },),);
  mkdirSync(state, { recursive: true, mode: 0o700, },);
  const target = join(home, 'other-file',);
  symlinkSync(target, log,);
  const result = spawnSync(process.execPath, [stub, '--version', '-e', '/usr/bin/touch', marker,],
    { cwd: home, env, encoding: 'utf8', },);
  equal(result.status, 0,);
  ok(result.stdout.startsWith('konsole ',),);
  ok(result.stderr.includes('Could not record this launch',),);
  equal(existsSync(target,), false,);
  equal(existsSync(marker,), false,);
},);

//endregion Test serialized output, including a rejected destination
