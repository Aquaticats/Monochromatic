/**
 What a kept Google Cloud machine's command runs in, and the guest script
 that ends whatever it left running, against stand-ins for `sudo`,
 `systemd-run` and `systemctl`.
 No real user manager, scope or Google Cloud machine is reached.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  gcloudGuestCommandWords,
  gcloudKeptCommandWords,
  KEPT_SCOPE_END_BOUND_MS,
  KEPT_SCOPE_NOT_ENDED_EXIT_STATUS,
  KEPT_SCOPE_UNIT,
  RUN_COMMIT_DISK_WEIGHT,
} from '../../../dist/final/node/index.mjs';

/**
 One stand-in suite's bin and state folders.
 */
type StandIns = {
  readonly bin: string;
  readonly state: string;
};

/**
 Writes one stand-in program and makes it executable.

 @param bin - folder holding the stand-in programs

 @param name - program name

 @param body - program text after the shell line
 */
async function writeStandIn({
  bin,
  body,
  name,
}: {
  readonly bin: string;
  readonly body: string;
  readonly name: string;
},): Promise<void> {
  /**
   The stand-in's path.
   */
  const path = join(
    bin,
    name,
  );
  await writeFile(
    path,
    `#!/bin/sh\n${body}\n`,
  );
  await chmod(
    path,
    0o700,
  );
}

/**
 Writes the stand-ins for `sudo`, `systemd-run`, `systemctl` and `sleep`.

 The systemctl stand-in reads `state/active` (`active` when present),
 `state/procs` lines for the process count,
 and `state/stop_ends` (`yes` makes stop mark the scope inactive);
 `kill` marks it inactive unless `state/stays_active` exists.
 `systemd-run` logs its words, optionally marks the scope active
 (`state/leaves` holds the mode), runs the command after `--`, and
 answers its status.

 @param state - folder holding bin and state

 @returns environment settings the guest script under test reads
 */
async function installStandIns(state: StandIns,): Promise<Record<string, string>> {
  await mkdir(
    join(
      state.state,
      'state',
    ),
    { recursive: true, },
  );
  await writeStandIn({
    bin: state.bin,
    body: [
      'while [ "$#" -gt 0 ] && [ "$1" != "--" ]; do shift; done',
      'shift',
      'exec "$@"',
    ].join('\n',),
    name: 'sudo',
  },);
  await writeStandIn({
    bin: state.bin,
    body: [
      'exit 0',
    ].join('\n',),
    name: 'sleep',
  },);
  await writeStandIn({
    bin: state.bin,
    body: [
      'printf "systemd-run" >> "$FAKE_STATE/calls"',
      'for a in "$@"; do',
      '  [ "$a" = "--" ] && break',
      '  printf " %s" "$a" >> "$FAKE_STATE/calls"',
      'done',
      String.raw`printf "\n" >> "$FAKE_STATE/calls"`,
      'if [ -f "$FAKE_STATE/leaves" ]; then',
      '  : > "$FAKE_STATE/state/active"',
      'fi',
      'while [ "$#" -gt 0 ] && [ "$1" != "--" ]; do shift; done',
      'shift',
      'exec "$@"',
    ].join('\n',),
    name: 'systemd-run',
  },);
  await writeStandIn({
    bin: state.bin,
    body: [
      'printf "systemctl" >> "$FAKE_STATE/calls"',
      'for a in "$@"; do printf " %s" "$a" >> "$FAKE_STATE/calls"; done',
      String.raw`printf "\n" >> "$FAKE_STATE/calls"`,
      'command=""',
      'for a in "$@"; do',
      '  case "$a" in',
      '    is-active|show|stop|kill) [ -n "$command" ] || command="$a" ;;',
      '  esac',
      'done',
      'case "$command" in',
      '  is-active)',
      '    [ -f "$FAKE_STATE/state/active" ] && exit 0',
      '    exit 3',
      '    ;;',
      '  show)',
      String.raw`    [ -f "$FAKE_STATE/state/no_cgroup" ] || printf "/../../../../%s\n" "$FAKE_STATE"`,
      '    ;;',
      '  stop)',
      '    if [ ! -f "$FAKE_STATE/state/stays_active" ] && [ -f "$FAKE_STATE/state/stop_ends" ]; then',
      '      rm -f "$FAKE_STATE/state/active"',
      '    fi',
      '    ;;',
      '  kill)',
      '    if [ ! -f "$FAKE_STATE/state/stays_active" ]; then',
      '      rm -f "$FAKE_STATE/state/active"',
      '    fi',
      '    ;;',
      'esac',
      'exit 0',
    ].join('\n',),
    name: 'systemctl',
  },);
  return {
    FAKE_STATE: state.state,
    PATH: `${state.bin}:${process.env.PATH ?? ''}`,
  };
}

/**
 Runs guest words in a stand-in environment and reads what they printed.

 @param words - guest words to run

 @param env - environment naming the stand-ins

 @returns status, standard error and the recorded calls
 */
async function runWords({
  env,
  state,
  words,
}: {
  readonly env: Record<string, string>;
  readonly state: StandIns;
  readonly words: readonly string[];
},): Promise<{
  readonly calls: readonly string[];
  readonly status: number;
  readonly stderr: string;
}> {
  /**
   First word of the command.
   */
  const [program, ...args] = words;
  if (program === undefined)
    throw new Error('the words hold no command',);
  /**
   What the guest words answered.
   */
  const result = spawnSync(
    program,
    args,
    {
      encoding: 'utf8',
      env: {
        ...process.env,
        ...env,
      },
    },
  );
  /**
   Every stand-in call, oldest first.
   */
  const calls = (await readFile(
    join(
      state.state,
      'calls',
    ),
    'utf8',
  )).trim()
    .split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },);
  if (result.status === null)
    throw new Error('the stand-in words did not exit with a status',);
  return {
    calls,
    status: result.status,
    stderr: result.stderr,
  };
}

await describe({
  name: 'kept machine command scope',
  children: [
    it({
      name: 'keeps every other run\'s guest words byte for byte as today',
      fn: async () => {
        expect(gcloudGuestCommandWords({ words: ['sh', '-c', 'true',], },),).toEqual([
          'sudo',
          '--non-interactive',
          '--',
          'systemd-run',
          '--scope',
          '--expand-environment=no',
          '--slice=workload.slice',
          `--property=IOWeight=${String(RUN_COMMIT_DISK_WEIGHT,)}`,
          '--',
          'sh',
          '-c',
          'true',
        ],);
      },
    },),
    it({
      name: 'answers no-scope and says so in one line when the machine offers no io.weight',
      fn: async () => {
        /**
         Stderr chunks the absence branch wrote.
         */
        const notes: string[] = [];
        /**
         What the kept words answered without io.weight.
         */
        const answer = gcloudKeptCommandWords({
          ioWeightAvailable: false,
          stderr: {
            write(chunk: string,) {
              notes.push(chunk,);
              return true;
            },
          },
          words: ['sh', '-c', 'true',],
        },);
        expect(answer,).toEqual({ kind: 'no-scope', },);
        expect(notes,).toHaveLength(1,);
        expect(notes[0],).toContain('io.weight',);
        expect(notes[0],).toContain('not kept',);
      },
    },),
    it({
      name: 'names the kept scope with the disk weight and ends it after the command',
      fn: async () => {
        /**
         What the kept words answered with io.weight.
         */
        const answer = gcloudKeptCommandWords({ words: ['sh', '-c', 'exit 7',], },);
        expect(answer.kind,).toBe('scoped',);
        if (answer.kind !== 'scoped')
          return;
        expect(answer.words.slice(0, 5,),).toEqual(['sudo', '--non-interactive', '--', 'sh', '-c',],);
        /**
         The script words after `sh -c`.
         */
        const script = answer.words.at(-1,);
        expect(script,).toContain('systemd-run --scope --collect --expand-environment=no');
        expect(script,).toContain('--slice=workload.slice');
        expect(script,).toContain(`--property=IOWeight=${String(RUN_COMMIT_DISK_WEIGHT,)}`);
        expect(script,).toContain(`--property=TimeoutStopSec=5s`);
        expect(script,).toContain(`mvm_kept_unit='mvm-kept-command.scope'`);
        expect(script,).toContain('--unit="$mvm_kept_unit"');
        expect(script,).toContain(`'sh' '-c' 'exit 7'`);
        expect(script,).toContain('mvm_kept_end_scope');
        expect(script,).toContain('systemctl stop --no-block --no-ask-password');
        expect(script,).toContain('systemctl kill --signal=KILL --no-ask-password');
        expect(script,).toContain('exit "$mvm_kept_status"');
        expect(KEPT_SCOPE_END_BOUND_MS,).toBe(10_000,);
        expect(KEPT_SCOPE_UNIT,).toBe('mvm-kept-command.scope',);
      },
    },),
    it({
      name: 'keeps the command status 7 and prints no ending line when the scope already ended',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-kept-scope-7-', },);
        /**
         Stand-in bin and state folders.
         */
        const state: StandIns = {
          bin: join(
            folder.path,
            'bin',
          ),
          state: join(
            folder.path,
            'state',
          ),
        };
        await mkdir(
          state.bin,
          { recursive: true, },
        );
        /**
         Environment the guest words run in.
         */
        const env = await installStandIns(state,);
        /**
         What the kept words answered.
         */
        const answer = gcloudKeptCommandWords({ words: ['sh', '-c', 'exit 7',], },);
        expect(answer.kind,).toBe('scoped',);
        if (answer.kind !== 'scoped')
          return;
        /**
         What the stand-in run answered.
         */
        const result = await runWords({
          env,
          state,
          words: answer.words,
        },);
        expect(result.status,).toBe(7,);
        expect(result.stderr,).toBe('',);
        expect(result.calls.some(function stop(line,) {
          return line.includes('systemd-run');
        },),).toBe(true,);
        expect(result.calls.some(function stop(line,) {
          return line.includes(' stop ');
        },),).toBe(false,);
      },
    },),
    it({
      name: 'ends a scope that systemctl stop ends and prints how many processes it ended',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-kept-scope-stop-', },);
        /**
         Stand-in bin and state folders.
         */
        const state: StandIns = {
          bin: join(
            folder.path,
            'bin',
          ),
          state: join(
            folder.path,
            'state',
          ),
        };
        await mkdir(
          state.bin,
          { recursive: true, },
        );
        /**
         Environment the guest words run in.
         */
        const env = await installStandIns(state,);
        await writeFile(
          join(
            state.state,
            'state',
            'active',
          ),
          '',
        );
        await writeFile(
          join(
            state.state,
            'state',
            'stop_ends',
          ),
          '',
        );
        await writeFile(
          join(
            state.state,
            'cgroup.procs',
          ),
          '1\n2\n',
        );
        /**
         What the kept words answered.
         */
        const answer = gcloudKeptCommandWords({ words: ['sh', '-c', 'true',], },);
        expect(answer.kind,).toBe('scoped',);
        if (answer.kind !== 'scoped')
          return;
        /**
         What the stand-in run answered.
         */
        const result = await runWords({
          env,
          state,
          words: answer.words,
        },);
        expect(result.status,).toBe(0,);
        expect(result.stderr,).toContain('mvm: ended 2 processes the last command left running',);
        expect(result.calls.some(function stop(line,) {
          return line.includes(' stop --no-block --no-ask-password mvm-kept-command.scope');
        },),).toBe(true,);
        expect(result.calls.some(function kill(line,) {
          return line.includes(' kill ');
        },),).toBe(false,);
      },
    },),
    it({
      name: 'sends KILL when a process ignores SIGTERM and still ends the scope',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-kept-scope-kill-', },);
        /**
         Stand-in bin and state folders.
         */
        const state: StandIns = {
          bin: join(
            folder.path,
            'bin',
          ),
          state: join(
            folder.path,
            'state',
          ),
        };
        await mkdir(
          state.bin,
          { recursive: true, },
        );
        /**
         Environment the guest words run in.
         */
        const env = await installStandIns(state,);
        await writeFile(
          join(
            state.state,
            'state',
            'active',
          ),
          '',
        );
        await writeFile(
          join(
            state.state,
            'cgroup.procs',
          ),
          '1\n',
        );
        /**
         What the kept words answered.
         */
        const answer = gcloudKeptCommandWords({ words: ['sh', '-c', 'true',], },);
        expect(answer.kind,).toBe('scoped',);
        if (answer.kind !== 'scoped')
          return;
        /**
         What the stand-in run answered.
         */
        const result = await runWords({
          env,
          state,
          words: answer.words,
        },);
        expect(result.status,).toBe(0,);
        expect(result.stderr,).toContain('mvm: ended 1 processes the last command left running',);
        expect(result.calls.some(function stop(line,) {
          return line.includes(' stop --no-block --no-ask-password mvm-kept-command.scope');
        },),).toBe(true,);
        expect(result.calls.some(function kill(line,) {
          return line.includes(' kill --signal=KILL --no-ask-password mvm-kept-command.scope');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'answers the not-ended status before the command when a leftover scope survives KILL and names how many processes remained',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-kept-scope-stuck-', },);
        /**
         Stand-in bin and state folders.
         */
        const state: StandIns = {
          bin: join(
            folder.path,
            'bin',
          ),
          state: join(
            folder.path,
            'state',
          ),
        };
        await mkdir(
          state.bin,
          { recursive: true, },
        );
        /**
         Environment the guest words run in.
         */
        const env = await installStandIns(state,);
        await writeFile(
          join(
            state.state,
            'state',
            'stays_active',
          ),
          '',
        );
        /**
         What the kept words answered.
         */
        const answer = gcloudKeptCommandWords({ words: ['sh', '-c', 'true',], },);
        expect(answer.kind,).toBe('scoped',);
        if (answer.kind !== 'scoped')
          return;
        await mkdir(
          join(
            state.state,
            'state',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            state.state,
            'state',
            'active',
          ),
          '',
        );
        /**
         What the stand-in run answered.
         */
        const result = await runWords({
          env,
          state,
          words: answer.words,
        },);
        expect(result.status,).toBe(KEPT_SCOPE_NOT_ENDED_EXIT_STATUS,);
        expect(result.stderr,).toContain(`could not end 0 processes of the last command within ${String(KEPT_SCOPE_END_BOUND_MS / 1_000,)} seconds`,);
        expect(result.calls.some(function run(line,) {
          return line.includes('systemd-run');
        },),).toBe(false,);
      },
    },),
    it({
      name: 'counts no processes when the scope shows no control group, instead of the machine root',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-kept-scope-nocgroup-', },);
        /**
         Stand-in bin and state folders.
         */
        const state: StandIns = {
          bin: join(
            folder.path,
            'bin',
          ),
          state: join(
            folder.path,
            'state',
          ),
        };
        await mkdir(
          state.bin,
          { recursive: true, },
        );
        /**
         Environment the guest words run in.
         */
        const env = await installStandIns(state,);
        await writeFile(
          join(
            state.state,
            'state',
            'active',
          ),
          '',
        );
        await writeFile(
          join(
            state.state,
            'state',
            'stop_ends',
          ),
          '',
        );
        await writeFile(
          join(
            state.state,
            'state',
            'no_cgroup',
          ),
          '',
        );
        /**
         What the kept words answered.
         */
        const answer = gcloudKeptCommandWords({ words: ['sh', '-c', 'true',], },);
        expect(answer.kind,).toBe('scoped',);
        if (answer.kind !== 'scoped')
          return;
        /**
         What the stand-in run answered.
         */
        const result = await runWords({
          env,
          state,
          words: answer.words,
        },);
        expect(result.status,).toBe(0,);
        expect(result.stderr,).toContain('mvm: ended 0 processes the last command left running',);
      },
    },),
    it({
      name: 'ends the scope a broken connection left before the next command, then keeps the next status',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-kept-scope-before-', },);
        /**
         Stand-in bin and state folders.
         */
        const state: StandIns = {
          bin: join(
            folder.path,
            'bin',
          ),
          state: join(
            folder.path,
            'state',
          ),
        };
        await mkdir(
          state.bin,
          { recursive: true, },
        );
        /**
         Environment the guest words run in.
         */
        const env = await installStandIns(state,);
        await writeFile(
          join(
            state.state,
            'state',
            'active',
          ),
          '',
        );
        await writeFile(
          join(
            state.state,
            'state',
            'stop_ends',
          ),
          '',
        );
        await writeFile(
          join(
            state.state,
            'cgroup.procs',
          ),
          '1\n',
        );
        /**
         What the kept words answered.
         */
        const answer = gcloudKeptCommandWords({ words: ['sh', '-c', 'exit 7',], },);
        expect(answer.kind,).toBe('scoped',);
        if (answer.kind !== 'scoped')
          return;
        /**
         What the stand-in run answered.
         */
        const result = await runWords({
          env,
          state,
          words: answer.words,
        },);
        expect(result.status,).toBe(7,);
        expect(result.stderr,).toContain('mvm: ended 1 processes the last command left running',);
        /**
         Index of the stop call, or -1 when absent.
         */
        const stopped = result.calls.findIndex(function stop(line,) {
          return line.includes(' stop ');
        },);
        /**
         Index of the systemd-run call, or -1 when absent.
         */
        const started = result.calls.findIndex(function run(line,) {
          return line.includes('systemd-run');
        },);
        expect(stopped,).toBeGreaterThanOrEqual(0,);
        expect(started,).toBeGreaterThan(stopped,);
      },
    },),
  ],
},);
