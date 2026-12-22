/**
 Stand-in `systemd-run` and `systemctl` for the check runner's tests, so a test never starts or stops a unit or a scope of
 this machine.

 The stand-in `systemd-run` does what `systemd-run --scope` does to the command it is given: it runs it in its own process
 and answers with its status, so a test exercises the runner's real subprocess, its output and its exit status. It records
 every argument array it was given, so a test reads the caps and the unit name a scope was started with. The stand-in
 `systemctl` records the stop it was asked for and answers as a manager whose scope is gone.
 */
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import { environmentAFixtureChildMayInherit } from './fixture-git-environment-for-tests.ts';
import { isMissingPathError } from './native-gate-paths.ts';
import { writeStandInNodePrograms } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 Scratch parent of every fixture directory; never the system temporary directory (rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Environment variable that names the fixture directory the stand-ins write their calls to.
 */
export const scopeStandInDirectoryVariable = 'CHECK_STAND_IN_DIR';

/**
 Environment variable that, when it is `1`, makes the stand-in `systemd-run` refuse the start.
 */
export const scopeStandInFailureVariable = 'CHECK_STAND_IN_SCOPE_FAIL';

/**
 Environment variable that, when it is `1`, makes the stand-in `systemctl` refuse the stop.
 */
export const scopeStandInStopFailureVariable = 'CHECK_STAND_IN_STOP_FAIL';

/**
 The stand-in `systemd-run`: records its arguments, refuses a unit name another live scope holds, then runs the command
 after `--` in its own process group with the caller's streams and answers with its status.

 Refusing an active unit name is what the real manager does, and it is the whole reason two runs must never ask for the
 same name: `systemd-run --unit=X --scope` while `X.scope` is active answers `Unit X.scope already exists`.

 The command's process group stands in for the scope's control group: the stand-in writes the group's live process
 numbers into a fixture cgroup at the path the runner reads, and answers after the command exits while leaving the group
 and that file in place when a descendant outlived the command. A stand-in `systemctl` kills those listed processes.
 */
const standInSystemdRunProgram = `const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');
const directory = process.env.${scopeStandInDirectoryVariable};
const args = process.argv.slice(2);
fs.appendFileSync(path.join(directory, 'systemd-run.jsonl'), JSON.stringify(args) + '\\n');
if (process.env.${scopeStandInFailureVariable} === '1') {
  process.stderr.write('Failed to start transient scope unit: the stand-in was asked to refuse this start\\n');
  process.exit(1);
}
const unitArgument = args.find(function unitOf(argument) { return argument.startsWith('--unit='); });
if (unitArgument === undefined) {
  process.stderr.write('the stand-in systemd-run was given no unit name\\n');
  process.exit(2);
}
const unit = unitArgument.slice('--unit='.length);
const active = path.join(directory, 'active-units');
fs.mkdirSync(active, { recursive: true });
const lease = path.join(active, unit);
let leaseDescriptor;
try {
  leaseDescriptor = fs.openSync(lease, 'wx');
}
catch {
  process.stderr.write('Failed to start transient scope unit: Unit ' + unit + '.scope already exists.\\n');
  process.exit(1);
}
const separator = args.indexOf('--');
if (separator === -1) {
  fs.closeSync(leaseDescriptor);
  fs.rmSync(lease, { force: true });
  process.stderr.write('the stand-in systemd-run was given no command after --\\n');
  process.exit(2);
}
const [program, ...rest] = args.slice(separator + 1);
const uid = typeof process.getuid === 'function' ? process.getuid() : 0;
const cgroup = path.join(directory, 'cgroup', 'user.slice', 'user-' + String(uid) + '.slice', 'user@' + String(uid) + '.service', 'app.slice', unit + '.scope');
function processesInGroup(pgid) {
  const found = [];
  for (const entry of fs.readdirSync('/proc')) {
    if (!/^[0-9]+$/.test(entry)) continue;
    try {
      const stat = fs.readFileSync(path.join('/proc', entry, 'stat'), 'utf8');
      const close = stat.lastIndexOf(')');
      const fields = stat.slice(close + 2).split(' ');
      if (Number(fields[2]) === pgid) found.push(Number(entry));
    }
    catch {}
  }
  return found;
}
function cleanUpScope() {
  fs.rmSync(cgroup, { recursive: true, force: true });
  fs.rmSync(path.join(active, unit), { force: true });
  try { fs.closeSync(leaseDescriptor); } catch {}
}
const child = spawn(program, rest, { stdio: 'inherit', detached: true });
fs.mkdirSync(cgroup, { recursive: true });
fs.writeFileSync(path.join(cgroup, 'cgroup.procs'), String(child.pid) + '\\n');
child.once('error', function failed(error) {
  cleanUpScope();
  process.stderr.write('the stand-in systemd-run could not start ' + program + ': ' + error.message + '\\n');
  process.exit(1);
});
child.once('exit', function childEnded(code, signal) {
  const remaining = processesInGroup(child.pid).filter(function other(pid) { return pid !== child.pid; });
  if (remaining.length > 0) {
    fs.writeFileSync(path.join(cgroup, 'cgroup.procs'), remaining.map(String).join('\\n') + '\\n');
  }
  else {
    cleanUpScope();
  }
  if (code !== null) process.exit(code);
  process.exit(1);
});
`;

/**
 The stand-in `systemctl`: records the stop it was asked for, kills the processes the fixture cgroup of the named scope
 lists and answers as a manager whose scope is over. Nothing outside that list is signalled.
 */
const standInSystemctlProgram = `const fs = require('node:fs');
const path = require('node:path');
const directory = process.env.${scopeStandInDirectoryVariable};
const args = process.argv.slice(2);
fs.appendFileSync(path.join(directory, 'systemctl.jsonl'), JSON.stringify(args) + '\\n');
if (process.env.${scopeStandInStopFailureVariable} === '1') {
  process.stderr.write('Failed to stop unit: the stand-in was asked to refuse this stop\\n');
  process.exit(1);
}
const stopped = args[args.length - 1];
if (typeof stopped === 'string' && stopped.endsWith('.scope')) {
  const unit = stopped.slice(0, -'.scope'.length);
  const uid = typeof process.getuid === 'function' ? process.getuid() : 0;
  const cgroup = path.join(directory, 'cgroup', 'user.slice', 'user-' + String(uid) + '.slice', 'user@' + String(uid) + '.service', 'app.slice', unit + '.scope');
  let listed = '';
  try {
    listed = fs.readFileSync(path.join(cgroup, 'cgroup.procs'), 'utf8');
  }
  catch {}
  const pids = [];
  for (const line of listed.split('\\n')) {
    const pid = Number(line.trim());
    if (Number.isInteger(pid) && (pid > 0)) pids.push(pid);
  }
  for (const pid of pids) {
    try {
      process.kill(pid, 'SIGKILL');
    }
    catch {}
  }
  const cell = new Int32Array(new SharedArrayBuffer(4));
  const deadline = Date.now() + 5000;
  while (Date.now() < deadline) {
    let alive = false;
    for (const pid of pids) {
      try {
        process.kill(pid, 0);
        alive = true;
      }
      catch {}
    }
    if (!alive) break;
    Atomics.wait(cell, 0, 0, 10);
  }
  fs.rmSync(cgroup, { recursive: true, force: true });
  fs.rmSync(path.join(directory, 'active-units', unit), { force: true });
}
`;

/**
 A fixture holding the stand-in programs and the environment that puts them first on `PATH`.
 */
export type ScopeStandIn = AsyncDisposable & {
  /**
   The fixture's own directory, which the stand-ins write their calls into.
   */
  readonly directory: string;
  /**
   The fixture's cgroup root, at which the stand-in `systemd-run` writes each scope's `cgroup.procs`.
   */
  readonly cgroupRoot: string;
  /**
   The environment a check runs with when it should use the stand-ins.
   */
  readonly environment: Readonly<Record<string, string>>;
};

/**
 Creates the stand-in programs of one fixture.

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using standIn = await createScopeStandIn();
 ```
 */
export async function createScopeStandIn(): Promise<ScopeStandIn> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   Fresh directory for this fixture.
   */
  const directory = await mkdtemp(join(
    scratchParent,
    'git-policy-check-',
  ));
  /**
   Directory that goes first on `PATH` and holds the stand-in programs.
   */
  const programs = join(
    directory,
    'path',
  );
  await writeStandInNodePrograms({
    folder: programs,
    programs: {
      'systemd-run': standInSystemdRunProgram,
      systemctl: standInSystemctlProgram,
    },
  });
  return {
    directory,
    cgroupRoot: join(
      directory,
      'cgroup',
    ),
    environment: {
      ...environmentAFixtureChildMayInherit(),
      // The stand-ins, the running Node, and the system tools: never this repository's PATH, whose `git` is the wrapper.
      PATH: `${programs}:${dirname(process.execPath)}:/usr/bin:/bin`,
      GIT_CONFIG_NOSYSTEM: '1',
      GIT_CONFIG_GLOBAL: '/dev/null',
      [scopeStandInDirectoryVariable]: directory,
    } as Readonly<Record<string, string>>,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        directory,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Tells whether one recorded line is an argument array.

 @param value - the parsed line

 @returns true for an array whose entries are all text

 @example
 ```ts
 isArgumentArray(['--user', '--scope']);
 ```
 */
function isArgumentArray(value: unknown): value is readonly string[] {
  return Array.isArray(value) && value.every(function isText(entry: unknown) {
    return (typeof entry) === 'string';
  });
}

/**
 Reads one file a stand-in wrote, answering empty text when it never wrote it.

 @param directory - the fixture's directory

 @param fileName - the file the stand-in writes

 @returns the file's text, or empty text when it is not there

 @throws Error when the file is there and cannot be read, which is no fixture these tests make

 @example
 ```ts
 await readRecordedText({ directory: standIn.directory, fileName: 'systemctl.jsonl' });
 ```
 */
async function readRecordedText({
  directory,
  fileName,
}: {
  readonly directory: string;
  readonly fileName: string;
}): Promise<string> {
  try {
    return await readFile(
      join(
        directory,
        fileName
      ),
      'utf8'
    );
  }
  catch (error) {
    if (!isMissingPathError({ error, }))
      throw error;
    return '';
  }
}

/**
 Reads every argument array one stand-in recorded.

 @param directory - the fixture's directory

 @param fileName - the file the stand-in wrote

 @returns the recorded arrays, in the order the calls were made

 @throws Error when a recorded line is not an argument array, which is no fixture these tests make

 @example
 ```ts
 const [first] = await recordedCalls({ directory: standIn.directory, fileName: 'systemd-run.jsonl' });
 ```
 */
export async function recordedCalls({
  directory,
  fileName,
}: {
  readonly directory: string;
  readonly fileName: string;
}): Promise<readonly (readonly string[])[]> {
  /**
   The recorded text, empty when the stand-in was never called.
   */
  const text = await readRecordedText({
    directory,
    fileName,
  });
  return text.split('\n')
    .filter(function hasText(line) {
      return line !== '';
    })
    .map(function parsed(line) {
      /**
       The recorded line, parsed.
       */
      const value: unknown = JSON.parse(line);
      if (!isArgumentArray(value))
        throw new Error(`the stand-in recorded a line that is no argument array: ${line}`);
      return value;
    });
}

/**
 Reads the scope name one stand-in `systemd-run` was asked for.

 @param directory - the fixture's directory

 @returns the unit argument of the first start

 @throws Error when no start was recorded, so a test never reads an empty name as a pass

 @example
 ```ts
 await startedScope({ directory: standIn.directory });
 ```
 */
export async function startedScope({ directory }: { readonly directory: string; }): Promise<string> {
  /**
   The unit argument of the first start.
   */
  const unitArgument = (await recordedCalls({
    directory,
    fileName: 'systemd-run.jsonl',
  })).at(0)
    ?.find(function isUnit(argument) {
      return argument.startsWith('--unit=');
    });
  if (unitArgument === undefined)
    throw new Error('the stand-in systemd-run was never asked to start a scope');
  return unitArgument.slice('--unit='.length);
}
