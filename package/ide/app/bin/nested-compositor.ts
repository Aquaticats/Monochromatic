/* oxlint-disable eslint/no-await-in-loop -- The sweep walks /proc one process at a time and removes a directory only after stopping the processes it matched. */
// The nested compositor every IDE check hosts the application in.
// What: the name to spawn (resolved through PATH, where `pants --no-pantsd run //:chromapm.install` installs the
// `cargo:monochromatic-nested-wayland-session` tool), a check that the resolved build is current, and how a check
// ends the session it started.
// Why: a build inside each worktree's target directory goes stale. A 0.1.1 copy kept running in several worktrees
// after 0.1.2 made the window launch minimized, and every check run through it opened a visible window on the user's
// desktop. The synced tool is one copy that `pants --no-pantsd run //:chromapm.install` keeps current. Ending a session is the other
// half of starting one: a compositor that ignores its quit request must not hang a check, and a compositor that is
// already going away closes its socket instead of replying, so every wait on it states a bound.
import { spawnProcess } from './async-child-process.ts';
import {
  readFile,
  readdir,
  readlink,
  realpath,
  rm
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import {
  join,
  resolve,
  sep
} from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { isProcessNumberName } from './process-number-name.ts';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';

/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The VALUE_48 value used by this script.
 */
const VALUE_48 = 48;
/**
 The VALUE_57 value used by this script.
 */
const VALUE_57 = 57;
/**
 The VALUE_160 value used by this script.
 */
const VALUE_160 = 160;

/**
 Milliseconds a compositor gets to end after its quit request before a check stops it by force.
 */
export const SESSION_END_PATIENCE_MS = 10_000;

/**
 Name of the executable every check spawns, resolved through PATH.
 */
export const compositor = 'monochromatic-nested-wayland-session';

/**
 The oldest version these checks have run against that launches the window minimized (0.4.0).
 */
export const oldestCompositor: readonly [
  number,
  number,
  number
] = [
  0,
  VALUE_4,
  0
];

/**
 Sentinel returned when the text holds no version triple.
 A unique symbol; callers narrow with `=== NO_VERSION`.
 */
export const NO_VERSION: unique symbol = Symbol('text holds no version triple');
/**
 The first `major.minor.patch` run of ASCII digits in `text` as three numbers, or NO_VERSION when there is none.

 What: a cursor scan with no regular expression. A candidate starts at the first digit of a digit run, the run must be
 followed by `.`, a second run, `.`, and a third run; a failed candidate resumes at the end of its first run, because a
 start inside the same run sees the same tail and fails the same way.

 Why: the unanchored leftmost match of `(\d+)\.(\d+)\.(\d+)` is what a `--version` line needs, and the scan answers it in
 one linear pass. `\d` is ASCII only there, so the scan accepts only the characters 0 to 9 and not other Unicode digits.

 
 @returns the three numbers, or null when the text holds no such run
 
 @param text - the output of `--version`
 
 @internal
 */
export function readVersion(text: string): [
  number,
  number,
  number
] | typeof NO_VERSION {
  /**
   The isDigit function.
  
   @param index - The index argument.
  
   @returns The isDigit result.
   */
  function isDigit(index: number): boolean {
    return (index < text.length) && ((text.codePointAt(index) ?? Number.NaN) >= VALUE_48)
      && ((text.codePointAt(index) ?? Number.NaN) <= VALUE_57);
  }
  /**
   The runEnd function.
  
   @param from - The from argument.
  
   @returns The runEnd result.
   */
  function runEnd(from: number): number {
    /**
     The end value.
     */
    let end = from;
    while (isDigit(end)) end += 1;
    return end;
  }
  /**
   The start value.
   */
  for (let start = 0; start < text.length;) {
    if (!isDigit(start)) {
      start += 1;
      continue;
    }
    /**
     The major end value.
     */
    const majorEnd = runEnd(start);
    /**
     The minor start value.
     */
    const minorStart = majorEnd + 1;
    /**
     The minor end value.
     */
    const minorEnd = runEnd(minorStart);
    /**
     The patch start value.
     */
    const patchStart = minorEnd + 1;
    /**
     The patch end value.
     */
    const patchEnd = runEnd(patchStart);
    if ((text[majorEnd] === '.') && (minorEnd > minorStart)
      && (text[minorEnd] === '.')
      && (patchEnd > patchStart)) {
      return [
        Number(text.slice(
          start,
          majorEnd
        )),
        Number(text.slice(
          minorStart,
          minorEnd
        )),
        Number(text.slice(
          patchStart,
          patchEnd
        ))
      ];
    }
    start = majorEnd;
  }
  return NO_VERSION;
}

/**
 Checks that a compositor of the current version is on PATH.

 @throws when no compositor is on PATH or the one found is older than `oldestCompositor`
 
 @internal
 */
export async function demandCurrentCompositor(): Promise<void> {
  /**
   The result value.
   */
  const result = (await spawnProcess({
    program: compositor,
    args: ['--version'],
    options: { encoding: 'utf8' }
  }));
  if (result.error) {
    throw new Error(`The nested compositor is not on PATH (${
       result.error
         .message
       }). Run \`pants --no-pantsd run //:chromapm.install\``
      + ` so the cargo:monochromatic-nested-wayland-session tool is installed, and start the check through its `
      + `\`pants --no-pantsd export-codegen //package/ide/app:<task>\` target.`);
  }
  /**
   The version value.
   */
  const version = readVersion(result.stdout);
  if (version === NO_VERSION) throw new Error(`Could not read a version from \`${  compositor
     } --version\` (status ${
     result.status
     }): ${
     result.stdout
     }${result.stderr}`);
  if (versionIsOlder(version)) {
    throw new Error(`The nested compositor on PATH is ${  version.join('.')
       }, older than ${
       oldestCompositor.join('.')
       }. Older builds open a visible window on the host desktop. Run \`pants --no-pantsd run //:chromapm.install\` to provision the locked tool version.`);
  }
}

/**
 Whether one version triple sorts before the oldest accepted compositor version.
 
 @param version - the compositor version to check
 
 @returns true when the version is older than oldestCompositor
 */
function versionIsOlder(version: readonly [
  number,
  number,
  number
]): boolean {
  for (let index = 0; index < oldestCompositor.length; index++) {
    /**
     The candidate part value.
     */
    const part = version[index] ?? 0;
    /**
     The oldest part value.
     */
    const oldestPart = oldestCompositor[index] ?? 0;
    if (part !== oldestPart) return part < oldestPart;
  }
  return false;
}

/**
 What: nothing, after `ms` milliseconds.

 Why: a wait raced against a request or an exit needs a value of the same type to settle with.

 
 @returns a promise no value resolves
 
 @param ms - milliseconds to wait
 
 @internal
 */
export async function silentFor(ms: number): Promise<undefined> {
  await delay(ms);
  return undefined;
}

/**
 What: whether the session ended within `ms` of this call.

 Why: a compositor that ignores its quit request must not hang a check, and every check states the same question with
      its own patience.

 
 
 @returns true when the session ended first
 
 @param exited - the session's own exit promise
 
 @param ms - how long the session gets to end
 
 @internal
 */
export async function endedWithin({
  exited,
  ms
}: {
  readonly exited: Promise<unknown>;
  readonly ms: number
}): Promise<boolean> {
  /**
   What: the switch of the clock this race runs against.
   */
  const clock = new AbortController();
  /**
   What: stops the clock once the race is decided.

   Why: a clock left running keeps the program alive for the rest of `ms`, a minute for a session that ended at once.
   */
  using _clockStops = {
    [Symbol.dispose](): void {
      clock.abort();
    }
  };
  return await Promise.race([
    endedNow(exited),
    stillRunningAfter({
      ms,
      signal: clock.signal
    })
  ]);
}

/**
 What: true once `exited` settles.

 @param exited - the session's own exit promise
 
 @returns a promise resolving true
 */
async function endedNow(exited: Promise<unknown>): Promise<boolean> {
  await exited;
  return true;
}

/**
 What: false after `ms` milliseconds, unless the clock is stopped first.

 @param ms - milliseconds to wait

 @param signal - stops the clock

 @returns a promise resolving false, or rejecting when the clock was stopped
 */
async function stillRunningAfter({
  ms,
  signal
}: {
  readonly ms: number;
  readonly signal: AbortSignal
}): Promise<boolean> {
  return await delay(
    ms,
    false,
    { signal }
  );
}

/**
 What: the reply to one control request, or `undefined` when the request fails.

 Why: a compositor that is going away closes its socket instead of replying, and that failure must not reject the
      race that ends a session.

 
 @returns the reply, or nothing when the request failed
 
 @param ask - sends one control line
 
 @internal
 */
export async function quietReply(ask: () => Promise<string>): Promise<string | typeof NO_REPLY> {
  try {
    return await ask();
  } catch (error) {
    console.error(`the compositor did not reply: ${  caughtValueText(error)}`);
    return NO_REPLY;
  }
}

/**
 Sentinel returned when a control request failed without a reply.
 A unique symbol; callers narrow with `=== NO_REPLY`.
 */
export const NO_REPLY: unique symbol = Symbol('control request failed without a reply');
/**
 The session a sweep may leave behind: its compositor process, its hosted application, its project, and its runtime
 directory.

 - compositorProcess - the compositor's process number, which names its private bus directory
 
 - application - the hosted application's executable path
 
 - project - the disposable project the hosted application opened, when known
 
 - runtimeDirectory - where the compositor keeps its private bus directory; defaults to XDG_RUNTIME_DIR
 */
export type SessionLeftovers = {
  readonly compositorProcess?: number;
  readonly application: string;
  readonly project?: string;
  readonly runtimeDirectory?: string;
};

/**
 Stop and remove what a session stopped by signal may leave behind.
 
 A compositor that ends by a signal leaves its hosted application, its private bus daemon, and that daemon's
 directory, which carries the compositor's process id; a compositor that ends on `quit` leaves none of them.
 A process matches only by this session's bus directory in its command line, or by this session's application
 executable together with this session's project path.
 
 
 @returns the command lines and paths of what was found and stopped
 
 @throws when no runtime directory is set, because the bus directory lives there
 
 @param compositorProcess - the session to sweep
 
 @param application - The application field of the options.
 
 @param project - The project field of the options.
 
 @param runtimeDirectory - The runtimeDirectory field of the options.
 
 @internal
 */
export async function sweepSessionLeftovers({
  compositorProcess,
  application,
  project,
  runtimeDirectory = process.env
    .XDG_RUNTIME_DIR,
}: SessionLeftovers): Promise<string[]> {
  if ((runtimeDirectory === undefined) || (runtimeDirectory === '')) throw new Error('XDG_RUNTIME_DIR is not set; the compositor bus directory lives there');
  /**
   The prefix value.
   */
  const prefix = compositorProcess === undefined ? undefined : `monochromatic-nested-wayland-session-${  String(compositorProcess)
     }-`;
  /**
   The directories value.
   */
  const directories = (prefix === undefined) || (!(await pathExists(runtimeDirectory)))
    ? []
    : (await readdir(runtimeDirectory))
      .filter(function filterName(name) { return name.startsWith(prefix); })
      .map(function mapName(name) { return join(
        runtimeDirectory,
        name
      ); });
  /**
   The canonical application value.
   */
  const canonicalApplication = (await pathExists(application)) ? (await realpath(application)) : application;
  /**
   The canonical project value.
   */
  const canonicalProject = project === undefined ? undefined : ((await pathExists(project)) ? (await realpath(project)) : resolve(project));
  /**
   The found value.
   */
  const found: string[] = [];
  for (const entry of (await readdir('/proc'))) {
    if (!isProcessNumberName(entry)) continue;
/**
     A process may end between the listing and these reads; that is not a leftover.
     */
    let exe = '';
    /**
     The command value.
     */
    let command: string[] = [];
    try {
      exe = (await readlink(`/proc/${  entry
         }/exe`));
      command = (await readFile(
        `/proc/${  entry  }/cmdline`,
        'utf8'
      ))
        .split('\0');
    } catch (error) { continue; }
    /**
     The parts value.
     */
    const parts = command.filter(Boolean);
    /**
     The bus process value.
     */
    const busProcess = directories.some(function someDirectory(directory) {
      return parts.some(function somePart(part) {
        return part.includes(directory + sep); 
      }); 
    });
    /**
     The hosted application value.
     */
    const hostedApplication = (exe === canonicalApplication)
      && ((canonicalProject === undefined) || parts.some(function somePart(part) { return (part === canonicalProject) || part.startsWith(canonicalProject + sep); }));
    if ((!busProcess) && (!hostedApplication)) continue;
    found.push(parts.join(' ')
      .slice(
      0,
      VALUE_160
      ));
    try {
      process.kill(
        Number(entry),
        'SIGKILL'
      );
    } catch (error) { continue; }
  }
  for (const directory of directories) {
    if ((await pathExists(directory))) {
      found.push(directory);
      (await rm(
        directory,
        {
          recursive: true,
          force: true
        }
      ));
    }
  }
  return found;
}

/**
 What: end a session: ask it to quit, then stop it by signal when it does not end, and sweep what it left behind.

 Why: every check ends a compositor the same way, and one spelling keeps the order, the signals, the patience, and
      the leftover sweep in one place.
 
 @param ask - sends the quit request
 
 @param exited - the session's own exit promise
 
 @param kill - sends a signal to the session's own process
 
 @param patienceMs - how long the session gets to end after the quit request
 
 @param leftovers - the session's processes and bus directory to sweep after it ends, when known
 
 @internal
 */
export async function endSession({
  ask,
  exited,
  kill,
  patienceMs = SESSION_END_PATIENCE_MS,
  leftovers
}: {
  readonly ask: () => Promise<string>;
  readonly exited: Promise<unknown>;
  readonly kill: (signal: NodeJS.Signals) => void;
  readonly patienceMs?: number;
  readonly leftovers?: SessionLeftovers;
}): Promise<void> {
  try {
    await ask();
  } catch (error) {
    // The session cannot be asked to quit; a signal is the only way to end it.
    console.error(`the session did not accept its quit request: ${  caughtValueText(error)}`);
    kill('SIGTERM');
  }
  if (!(await endedWithin({
    exited,
    ms: patienceMs
  }))) kill('SIGKILL');
  if (leftovers !== undefined) (await sweepSessionLeftovers(leftovers));
}
/* oxlint-enable eslint/no-await-in-loop */
