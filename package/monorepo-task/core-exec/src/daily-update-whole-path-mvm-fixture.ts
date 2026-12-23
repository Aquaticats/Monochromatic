/**
 The recording stand-ins for `mvm` and `systemd-run` in the whole-path fixture,
 and the readers for the calls they recorded.

 The stand-in `systemd-run` runs the unit's command in the same process tree and
 exits with that command's status, so the fixture sees the calls the daily update
 would make through a real user manager without starting a unit or calling a
 cloud. The stand-in `mvm` fails the backends the fixture names and records every
 call with the checkout state a later assertion needs.

 @module
 */

import { join, } from 'node:path';

import {
  put,
  putExecutable,
} from './daily-update-whole-path-repository-fixture.ts';
import type {
  RecordedMvmCall,
  RecordedSystemdRunCall,
} from './daily-update-whole-path-fixture-types.ts';

/**
 Name of the environment variable naming the stand-in `mvm` log file in the
 fixture's environment.
 */
export const MVM_LOG_VARIABLE = 'FIXTURE_MVM_LOG';

/**
 Name of the environment variable naming the comma-separated backends whose
 stand-in `mvm` update fails.
 */
export const MVM_FAIL_BACKENDS_VARIABLE = 'FIXTURE_MVM_FAIL_BACKENDS';

/**
 Name of the environment variable naming the stand-in `systemd-run` log file.
 */
export const SYSTEMD_RUN_LOG_VARIABLE = 'FIXTURE_SYSTEMD_RUN_LOG';

/**
 The stand-in `mvm`: records each call as one JSON line and exits nonzero for
 the backends the fixture names.
 */
export const FAKE_MVM: string = `#!/usr/bin/env node
const { appendFileSync, existsSync, readFileSync } = require('node:fs');
const args = process.argv.slice(2);
const backendAt = args.indexOf('--backend');
const backend = backendAt === -1 ? '' : (args[backendAt + 1] ?? '');
const lockExists = existsSync('.cache/chromapm-daily-update.lock');
const lockText = existsSync('chromapm.lock.json') ? readFileSync('chromapm.lock.json', 'utf8') : '';
appendFileSync(process.env.${MVM_LOG_VARIABLE}, JSON.stringify({
  args,
  backend,
  cwd: process.cwd(),
  lockExists,
  lockText,
}) + '\\n');
const failing = (process.env.${MVM_FAIL_BACKENDS_VARIABLE} ?? '').split(',').map((word) => word.trim()).filter((word) => word !== '');
if (failing.includes(backend)) {
  process.stderr.write('mvm: the ' + backend + ' update failed in the fixture\\n');
  process.exit(1);
}
`;

/**
 The stand-in `systemd-run`: records its options, applies the unit's
 `--setenv=` and `--working-directory=` words, and runs its command to its end.
 */
export const FAKE_SYSTEMD_RUN: string = `#!/usr/bin/env node
const { appendFileSync } = require('node:fs');
const { spawnSync } = require('node:child_process');
const args = process.argv.slice(2);
const environment = { ...process.env };
let cwd = process.cwd();
const command = [];
for (let index = 0; index < args.length; index += 1) {
  const word = args[index];
  if (word === '--') {
    command.push(...args.slice(index + 1));
    break;
  }
  if (word.startsWith('--setenv=')) {
    const assignment = word.slice('--setenv='.length);
    const equals = assignment.indexOf('=');
    if (equals > 0)
      environment[assignment.slice(0, equals)] = assignment.slice(equals + 1);
    continue;
  }
  if (word.startsWith('--working-directory=')) {
    cwd = word.slice('--working-directory='.length);
    continue;
  }
  if (word.startsWith('--')) continue;
  command.push(...args.slice(index));
  break;
}
appendFileSync(process.env.${SYSTEMD_RUN_LOG_VARIABLE}, JSON.stringify({ args, cwd }) + '\\n');
if (command.length === 0) process.exit(1);
const result = spawnSync(command[0], command.slice(1), {
  cwd,
  env: environment,
  stdio: 'inherit',
});
// Like systemd-run without --wait: the start succeeded once the unit ran, and
// the unit's own failure is recorded beside the daily update's state files.
process.exit(result.error === undefined ? 0 : 1);
`;

/**
 The stand-in mvm programs and files the whole-path fixture lays out.
 */
export type MvmFixtureLayout = {
  /**
   Environment entries the fixture adds for the stand-ins and unusable backends.
   */
  readonly environment: Readonly<Record<string, string>>;
  /**
   File the stand-in `mvm` appends its calls to.
   */
  readonly mvmLog: string;
  /**
   File the stand-in `systemd-run` appends its calls to.
   */
  readonly systemdRunLog: string;
};

/**
 Writes the stand-in `mvm`, `systemd-run` and backend commands, their logs and
 the fixture's cloud credential files.

 @param bin - fixture program folder

 @param home - fixture home folder

 @param mvmFailBackends - backends whose stand-in `mvm` update fails

 @param mvmUnusableBackends - backends left without a command or credential store

 @param base - fixture root

 @returns environment entries and the two log paths

 @example
 ```ts
 await layOutMvmFixture({ base: '/t', bin: '/t/bin', home: '/t/home', mvmFailBackends: [], mvmUnusableBackends: [], },);
 ```
 */
export async function layOutMvmFixture({
  base,
  bin,
  home,
  mvmFailBackends,
  mvmUnusableBackends,
}: {
  readonly base: string;
  readonly bin: string;
  readonly home: string;
  readonly mvmFailBackends: readonly string[];
  readonly mvmUnusableBackends: readonly string[];
},): Promise<MvmFixtureLayout> {
  /**
   File the stand-in `mvm` appends its calls to.
   */
  const mvmLog = join(
    base,
    'mvm-calls.jsonl',
  );
  /**
   File the stand-in `systemd-run` appends its calls to.
   */
  const systemdRunLog = join(
    base,
    'systemd-run-calls.jsonl',
  );
  /**
   Backends whose stand-in command or credential store is left out.
   */
  const unusable = new Set(mvmUnusableBackends,);
  await putExecutable({
    directory: bin,
    content: FAKE_MVM,
    name: 'mvm',
  },);
  await putExecutable({
    directory: bin,
    content: FAKE_SYSTEMD_RUN,
    name: 'systemd-run',
  },);
  for (const name of [
    'virsh',
    'qemu-img',
    'podman',
    'gcloud',
    'beam',
  ]) {
    // oxlint-disable-next-line no-await-in-loop -- one stand-in command written after the other
    await putExecutable({
      directory: bin,
      content: '#!/bin/sh\nexit 0\n',
      name,
    },);
  }
  await put({
    content: '',
    path: mvmLog,
  },);
  await put({
    content: '',
    path: systemdRunLog,
  },);
  if (!unusable.has('gcloud',)) {
    await put({
      content: 'fixture credentials\n',
      path: join(
        home,
        '.config',
        'gcloud',
        'credentials.db',
      ),
    },);
    await put({
      content: 'default\n',
      path: join(
        home,
        '.config',
        'gcloud',
        'active_config',
      ),
    },);
    await put({
      content: '[core]\nproject = fixture-project\n',
      path: join(
        home,
        '.config',
        'gcloud',
        'configurations',
        'config_default',
      ),
    },);
  }
  if (!unusable.has('beam',)) {
    await put({
      content: '[fixture]\ntoken = stand-in\n',
      path: join(
        home,
        '.beam',
        'config.ini',
      ),
    },);
  }
  return {
    environment: {
      [MVM_FAIL_BACKENDS_VARIABLE]: [...mvmFailBackends,].join(',',),
      [MVM_LOG_VARIABLE]: mvmLog,
      [SYSTEMD_RUN_LOG_VARIABLE]: systemdRunLog,
      ...unusable.has('libvirt',)
        ? { MVM_VIRSH_COMMAND: '["/nonexistent/virsh"]', }
        : {},
      ...unusable.has('podman',)
        ? { MVM_PODMAN_COMMAND: '["/nonexistent/podman"]', }
        : {},
    },
    mvmLog,
    systemdRunLog,
  };
}

/**
 Reads the stand-in `mvm`'s JSON lines.

 @param log - the stand-in's log text

 @returns the calls in the order they were recorded

 @throws Error when a line is not a recorded call

 @example
 ```ts
 parseMvmCalls('',);
 ```
 */
export function parseMvmCalls(log: string,): readonly RecordedMvmCall[] {
  return log.split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function parseCall(line,) {
      /**
       The parsed line.
       */
      const parsed: unknown = JSON.parse(line,);
      if (
        ((typeof parsed) !== 'object') || (parsed === null)
          || (!('args' in parsed))
          || (!Array.isArray(parsed.args))
          || (!('backend' in parsed))
          || ((typeof parsed.backend) !== 'string')
          || (!('cwd' in parsed))
          || ((typeof parsed.cwd) !== 'string')
          || (!('lockExists' in parsed))
          || ((typeof parsed.lockExists) !== 'boolean')
          || (!('lockText' in parsed))
          || ((typeof parsed.lockText) !== 'string')
      ) {
        throw new Error(`the stand-in mvm recorded a line that is not a call: ${line}`,);
      }
      return {
        args: parsed.args
          .map(String,),
        backend: parsed.backend,
        cwd: parsed.cwd,
        lockExists: parsed.lockExists,
        lockText: parsed.lockText,
      };
    },);
}

/**
 Reads the stand-in `systemd-run`'s JSON lines.

 @param log - the stand-in's log text

 @returns the calls in the order they were recorded

 @throws Error when a line is not a recorded call

 @example
 ```ts
 parseSystemdRunCalls('',);
 ```
 */
export function parseSystemdRunCalls(log: string,): readonly RecordedSystemdRunCall[] {
  return log.split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function parseCall(line,) {
      /**
       The parsed line.
       */
      const parsed: unknown = JSON.parse(line,);
      if (
        ((typeof parsed) !== 'object') || (parsed === null)
          || (!('args' in parsed))
          || (!Array.isArray(parsed.args))
          || (!('cwd' in parsed))
          || ((typeof parsed.cwd) !== 'string')
      ) {
        throw new Error(`the stand-in systemd-run recorded a line that is not a call: ${line}`,);
      }
      return {
        args: parsed.args
          .map(String,),
        cwd: parsed.cwd,
      };
    },);
}
