#!/usr/bin/env node
/// <reference types="node" />

/**
 Runs the crate's tests once on a rented machine under the target runner that
 gives each test a fresh home and runtime folder.
 Why:
  A measurement of which tests write into the home must not touch the real home,
  and nextest gives every test a process of its own,
  so one runner invocation measures one test.
 What:
  It gives the checkout and Cargo folder to the machine's ordinary user,
  fetches the crate's locked dependencies,
  starts cargo nextest with the runner and the crate's gate acknowledgements,
  and leaves the raw result lines and the nextest log for the caller to pull.
 */

import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  chownSync,
  existsSync,
  mkdirSync,
  readFileSync,
} from 'node:fs';
import { join, resolve } from 'node:path';

const RUNNER_RELATIVE =
  'doc/audit/which-rust-tests-of-the-git-program-write-into-the-home-of-their-runner-2026-12-30-evidence/runner-that-gives-one-rust-test-a-fresh-home.ts';
const CRATE_RELATIVE = 'package/git-policy/cli';
const LOG_TAIL_LINES = 60;
const FIXTURE_ROOT = '/f';

/**
 One shell word quoted for POSIX sh.
 */
function shellQuote(word: string): string {
  return `'${word.replaceAll("'", "'\\''")}'`;
}

/**
 Reads the command line options.
 */
function optionsOf(argv: readonly string[]): {
  readonly filter: string;
  readonly nextestLog: string;
  readonly results: string;
} {
  let filter = '';
  let nextestLog = '/root/measure/nextest.log';
  let results = '/root/measure/results.jsonl';
  for (let index = 0; index < argv.length; index += 1) {
    const argument: string | undefined = argv[index];
    const next: string | undefined = argv[index + 1];
    if (argument === '--filter') {
      if (next === undefined) throw new Error('--filter needs a filterset expression');
      filter = next;
      index += 1;
    } else if (argument === '--results') {
      if (next === undefined) throw new Error('--results needs a file path');
      results = next;
      index += 1;
    } else if (argument === '--nextest-log') {
      if (next === undefined) throw new Error('--nextest-log needs a file path');
      nextestLog = next;
      index += 1;
    } else {
      throw new Error(`unknown argument: ${argument ?? ''}`);
    }
  }
  return { filter, nextestLog, results };
}

/**
 Runs one command and answers its status.
 */
function statusOf(
  command: string,
  commandArguments: readonly string[],
  environment: NodeJS.ProcessEnv,
): number {
  const answer = spawnSync(command, [...commandArguments], {
    encoding: 'utf8',
    env: environment,
    stdio: 'inherit',
  });
  if (answer.error !== undefined) throw answer.error;
  return answer.status ?? 1;
}

/**
 The environment the nextest run and the tests inherit.
 */
function baseEnvironmentOf(): NodeJS.ProcessEnv {
  const environment: NodeJS.ProcessEnv = { ...process.env };
  const removed: readonly string[] = [
    'GIT_CONFIG_GLOBAL',
    'GIT_CONFIG_NOSYSTEM',
    'GIT_LFS_SKIP_SMUDGE',
    'CARGO_BUILD_BUILD_DIR',
    'CARGO_SHADOW_PRIVATE_CARGO_STATE',
    'CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER',
    'CLI_GIT_TEST_ROOT',
    'XDG_CACHE_HOME',
    'XDG_CONFIG_HOME',
    'XDG_DATA_HOME',
    'XDG_STATE_HOME',
    'XDG_RUNTIME_DIR',
    'DBUS_SESSION_BUS_ADDRESS',
  ];
  for (const name of removed) delete environment[name];
  for (const name of Object.keys(environment)) {
    if (name.startsWith('RUST_HOME_AUDIT_')) delete environment[name];
  }
  return environment;
}

/**
 The ordinary user the tests run as.
 */
function ordinaryAccountOf(): { readonly gid: number; readonly uid: number } {
  const uidAnswer = spawnSync('id', ['-u', 'ubuntu'], { encoding: 'utf8' });
  const gidAnswer = spawnSync('id', ['-g', 'ubuntu'], { encoding: 'utf8' });
  if (uidAnswer.status !== 0 || gidAnswer.status !== 0) {
    throw new Error('the machine has no ubuntu account for the tests');
  }
  return { gid: Number(gidAnswer.stdout.trim()), uid: Number(uidAnswer.stdout.trim()) };
}

/**
 Prepares the folders and ownership the measurement needs.
 */
function prepareFolders(runner: string): { readonly gid: number; readonly uid: number } {
  const account = ordinaryAccountOf();
  mkdirSync('/h', { mode: 0o755, recursive: true });
  mkdirSync('/r', { mode: 0o755, recursive: true });
  mkdirSync(FIXTURE_ROOT, { mode: 0o755, recursive: true });
  mkdirSync('/root/measure', { mode: 0o755, recursive: true });
  mkdirSync('/root/.cargo', { mode: 0o755, recursive: true });
  mkdirSync('/home/ubuntu', { mode: 0o755, recursive: true });
  mkdirSync('/home/ubuntu/temp/agent', { mode: 0o755, recursive: true });
  chmodSync('/root', 0o755);
  chmodSync(FIXTURE_ROOT, 0o755);
  chmodSync('/home/ubuntu/temp', 0o755);
  chmodSync('/home/ubuntu/temp/agent', 0o755);
  chownSync('/h', account.uid, account.gid);
  chownSync('/r', account.uid, account.gid);
  chownSync(FIXTURE_ROOT, account.uid, account.gid);
  chownSync('/root/measure', account.uid, account.gid);
  chownSync('/home/ubuntu', account.uid, account.gid);
  chownSync('/home/ubuntu/temp', account.uid, account.gid);
  chownSync('/home/ubuntu/temp/agent', account.uid, account.gid);
  chmodSync(runner, 0o755);
  const chownStatus: number = statusOf(
    'chown',
    ['-R', `${account.uid}:${account.gid}`, '/root/mvm-run-commit', '/root/.cargo'],
    process.env,
  );
  if (chownStatus !== 0) throw new Error('could not give the checkout and Cargo folder to ubuntu');
  return account;
}

const options = optionsOf(process.argv.slice(2));
const root: string = process.cwd();
const crate: string = resolve(root, CRATE_RELATIVE);
const runner: string = resolve(root, RUNNER_RELATIVE);
if (!existsSync(runner)) throw new Error(`the runner is not at ${runner}`);
prepareFolders(runner);
const baseEnvironment: NodeJS.ProcessEnv = baseEnvironmentOf();
const environmentWords: readonly string[] = [
  'HOME=/home/ubuntu',
  `PATH=${baseEnvironment.PATH ?? '/usr/local/bin:/usr/bin:/bin'}`,
  'CARGO_HOME=/root/.cargo',
  'RUSTUP_HOME=/opt/mvm-dev-tools/rustup',
  `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER=${runner}`,
  `RUST_HOME_AUDIT_RESULTS=${options.results}`,
  'RUST_HOME_AUDIT_ORDINARY_HOME=/home/ubuntu',
  `CLI_GIT_TEST_ROOT=${FIXTURE_ROOT}`,
  'CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1',
  'CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1',
  'CLI_GIT_REQUIRE_REAL_GIT_LFS=1',
  'CLI_GIT_OPENSSH_DIRECTORY=/opt/mvm-dev-tools/openssh',
];
const fetchLine: string = `cd ${shellQuote(crate)} && exec timeout 900 cargo fetch --locked`;
const fetchStatus: number = statusOf(
  'runuser',
  ['-u', 'ubuntu', '--', 'env', ...environmentWords, 'bash', '-c', fetchLine],
  baseEnvironment,
);
if (fetchStatus !== 0) throw new Error(`cargo fetch ended ${fetchStatus}`);
let nextestLine: string =
  `cd ${shellQuote(crate)} && exec timeout 10800 cargo nextest run --locked ` +
  '--features test-only-switches --all-targets --no-fail-fast --no-tests=fail ' +
  '--status-level fail --final-status-level fail --failure-output final --color never';
if (options.filter !== '') nextestLine += ` -E ${shellQuote(options.filter)}`;
nextestLine += ` > ${shellQuote(options.nextestLog)} 2>&1`;
const nextestStatus: number = statusOf(
  'runuser',
  ['-u', 'ubuntu', '--', 'env', ...environmentWords, 'bash', '-c', nextestLine],
  baseEnvironment,
);
let resultLines = 0;
if (existsSync(options.results)) {
  resultLines = readFileSync(options.results, 'utf8')
    .split('\n')
    .filter((line) => line !== '').length;
}
console.log(
  `MEASURE_STATUS=done NEXTEST_STATUS=${nextestStatus} RESULT_LINES=${resultLines} ` +
    `RESULTS=${options.results} LOG=${options.nextestLog}`,
);
if (existsSync(options.nextestLog)) {
  const lines: string[] = readFileSync(options.nextestLog, 'utf8').split('\n');
  const tail: string = lines.slice(-LOG_TAIL_LINES).join('\n');
  console.log(`NEXTEST_LOG_TAIL_BEGIN\n${tail}\nNEXTEST_LOG_TAIL_END`);
}
