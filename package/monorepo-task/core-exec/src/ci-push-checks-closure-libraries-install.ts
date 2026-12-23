/**
 Installing the Ubuntu packages the selected Rust packages need for the closure rule check, with the download bounded
 and the runner's mirror list switched when a mirror is too slow.

 The runner image points `/etc/apt/sources.list.d/ubuntu.sources` at
 `mirror+file:/etc/apt/apt-mirrors.txt` (`actions/runner-images/images/ubuntu/scripts/build/configure-apt-sources.sh:30`,
 read 2026-12-23), and that file lists `azure.archive.ubuntu.com` at priority 1, `https://archive.ubuntu.com/ubuntu/`
 at priority 2 and `https://security.ubuntu.com/ubuntu/` at priority 3 (lines 19, 24 and 25). APT's mirror method
 leaves a mirror only when a fetch fails outright, not when it delivers slowly, so a fetch that keeps sending bytes
 never reaches the second mirror. Run 51378725186 on 2026-12-23 measured the same 225 MB of archives coming at
 74.9 MB/s in 3 seconds, at 891 kB/s in 252 seconds and at 140 kB/s in 26 minutes 42 seconds from the first mirror;
 the bytes never stopped. The download is therefore separated with `--download-only` and bounded as a whole.

 The bound follows from those numbers: 252 seconds is the slowest measured download that kept a useful pace, and
 1602 seconds is the throttled one, so {@link CLOSURE_APT_DOWNLOAD_BOUND_MILLISECONDS} is 300 seconds, above the
 former and far below the latter. When the bound is reached the step puts the second mirror first in
 `/etc/apt/apt-mirrors.txt` and runs the download again; archives already downloaded stay in
 `/var/cache/apt/archives` and are not downloaded again. When the second mirror reaches the bound too, the step ends
 red with a sentence naming the mirrors, the bound and the packages.

 @module
 */

import { spawn, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';

import {
  failWith,
  requiredEnvironment,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

//region The bound and the files the step reads

/**
 The bound on one APT network command, in milliseconds.

 225 MB took 3 seconds at 74.9 MB/s, 252 seconds at 891 kB/s and 1602 seconds at 140 kB/s on three machines of run
 51378725186; 300 seconds lets the 891 kB/s download finish and cuts off the throttled one.
 */
export const CLOSURE_APT_DOWNLOAD_BOUND_MILLISECONDS: number = 300_000;

/**
 The runner file that lists the Ubuntu mirrors APT chooses from.
 */
const APT_MIRRORS_FILE = '/etc/apt/apt-mirrors.txt';

/**
 The environment variable a test sets to point the step at a disposable mirror list.
 */
const MIRRORS_FILE_VARIABLE = 'CLOSURE_APT_MIRRORS_FILE';

/**
 The environment variable a test sets to shorten the bound so a hanging stand-in ends quickly.
 */
const BOUND_VARIABLE = 'CLOSURE_APT_DOWNLOAD_BOUND_MILLISECONDS';

/**
 The environment variable the previous workflow step wrote the Ubuntu package names into.
 */
const LIBRARIES_VARIABLE = 'LIBRARIES';

/**
 How many mirrors the step tries before it ends red: the cloud mirror first and `archive.ubuntu.com` second.

 The runner image's third entry, `security.ubuntu.com`, serves only the security pocket, so it is no fallback for the
 main and universe archives this step downloads.
 */
const MAXIMUM_MIRROR_ATTEMPTS = 2;

/**
 The bound on writing the mirror list with `sudo tee`, which touches no network.
 */
const MIRRORS_WRITE_BOUND_MILLISECONDS = 30_000;

//endregion The bound and the files the step reads

//region Reading and switching the mirror list

/**
 One mirror entry of `/etc/apt/apt-mirrors.txt`.
 */
type AptMirror = {
  /**
   The archive URI, as the mirror method reads it.
   */
  readonly url: string;
  /**
   The entry's priority, lower numbers tried first.
   */
  readonly priority: number;
  /**
   The entry's position in the file, breaking equal priorities.
   */
  readonly order: number;
};

/**
 The mirrors one mirror-list text names, in the order APT tries them.

 Blank lines and lines starting with `#` are ignored, as APT's mirror method ignores them.

 @param text - the mirror list's contents

 @returns the entries, lowest priority number first and then in file order

 @example
 ```ts
 aptMirrorsOf({ text: 'http://one/ubuntu/\tpriority:2\nhttp://two/ubuntu/\tpriority:1\n' });
 // [{ url: 'http://two/ubuntu/', priority: 1, order: 1 }, { url: 'http://one/ubuntu/', priority: 2, order: 0 }]
 ```
 */
function aptMirrorsOf({ text, }: { readonly text: string; },): readonly AptMirror[] {
  /**
   The entries found so far.
   */
  const mirrors: AptMirror[] = [];
  for (const line of text.split(/\r?\n/,)) {
    /**
     The line without surrounding whitespace.
     */
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('#',)) continue;
    /**
     The line's whitespace-separated words.
     */
    const words = trimmed.split(/\s+/,);
    /**
     The mirror's archive URI.
     */
    const url = words[0];
    if ((url === undefined) || (url === '')) continue;
    /**
     The lowest priority number the line names, or the last priority when it names none.
     */
    let priority = Number.MAX_SAFE_INTEGER;
    for (const word of words.slice(1,)) {
      if (!word.startsWith('priority:',)) continue;
      /**
       The priority number after the colon.
       */
      const value = Number(word.slice('priority:'.length,),);
      if (Number.isSafeInteger(value,)) priority = value;
    }
    mirrors.push({
      url,
      priority,
      order: mirrors.length,
    },);
  }
  return [...mirrors,].toSorted(function byPriorityThenOrder(
    left: AptMirror,
    right: AptMirror,
  ): number {
    if (left.priority !== right.priority) return left.priority - right.priority;
    return left.order - right.order;
  },);
}

/**
 The mirror-list text with one mirror moved first, every entry renumbered from priority 1.

 @param mirrors - the entries in their current priority order

 @param preferredUrl - the mirror to put first

 @returns the new mirror-list text, one `<url>` and `priority:<n>` per line

 @throws {@link Error} When the preferred mirror is not one of the entries

 @example
 ```ts
 switchedMirrorTextOf({ mirrors, preferredUrl: 'https://archive.ubuntu.com/ubuntu/' });
 ```
 */
function switchedMirrorTextOf({
  mirrors,
  preferredUrl,
}: {
  readonly mirrors: readonly AptMirror[];
  readonly preferredUrl: string;
},): string {
  /**
   The entry moved to the front.
   */
  const preferred = mirrors.find(function isPreferred(mirror: AptMirror,): boolean {
    return mirror.url === preferredUrl;
  },);
  if (preferred === undefined) throw new Error(`The mirror ${preferredUrl} is not in the mirror list`,);
  /**
   The entries in the order the new file lists them.
   */
  const ordered = [preferred, ...mirrors.filter(function isNotPreferred(mirror: AptMirror,): boolean {
    return mirror !== preferred;
  },),];
  return `${ordered.map(function lineOf(mirror: AptMirror, at: number,): string {
    return `${mirror.url}\tpriority:${String(at + 1,)}`;
  },).join('\n',)}\n`;
}

/**
 The mirrors a mirror-list file names, or an empty list when the file is absent.

 @param path - the mirror-list path

 @returns the entries in APT's priority order

 @throws {@link StepExitError} With status 1 when the file cannot be read for a reason other than absence
 */
async function readMirrorsOf({ path, }: { readonly path: string; },): Promise<readonly AptMirror[]> {
  try {
    return aptMirrorsOf({ text: await readFile(path, 'utf8',), },);
  }
  catch (error) {
    // A missing mirror list leaves no mirror to switch to; every other read failure is a real one.
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    failWith({
      message: `::error::The Ubuntu mirror list ${path} could not be read (${String(error,)}), so the step cannot know which mirrors to try. Restore the runner's ${path}, or unset ${MIRRORS_FILE_VARIABLE} to use the standard path.`,
      status: 1,
    },);
  }
}

//endregion Reading and switching the mirror list

//region Running one bounded program

/**
 What a bounded program run left.
 */
type BoundedRunResult = {
  /**
   The exit status, or null when a signal ended the program or it never started.
   */
  readonly status: number | null;
  /**
   Whether the bound was reached and the program's process group was killed.
   */
  readonly timedOut: boolean;
  /**
   The error that kept the program from starting, when it never started.
   */
  readonly startError?: unknown;
};

/**
 Runs one program in its own process group and kills the whole group when the bound is reached.

 The program's standard output and error go to the step's own, so apt's progress and messages stay in the job log. The
 group is killed with `SIGKILL` so neither sudo nor apt-get can keep a download running after the bound.

 @param file - program to start, found on `PATH`

 @param args - arguments passed without a shell

 @param input - text for standard input, when the program reads one

 @param discardStdout - whether standard output is dropped, as for `tee` writing a mirror list

 @param boundMilliseconds - how long the program may run before its process group is killed

 @returns the status, whether the bound was reached, and any start error

 @example
 ```ts
 const answer = await runBoundedProgram({ file: 'sudo', args: ['apt-get', 'update'], boundMilliseconds: 300_000 });
 ```
 */
async function runBoundedProgram({
  file,
  args,
  input,
  discardStdout = false,
  boundMilliseconds,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly input?: string;
  readonly discardStdout?: boolean;
  readonly boundMilliseconds: number;
},): Promise<BoundedRunResult> {
  /**
   The child process, detached into its own process group so a timeout can kill all of it.
   */
  const child = spawn(
    file,
    [...args,],
    {
      cwd: process.cwd(),
      detached: true,
      stdio: [
        input === undefined ? 'ignore' : 'pipe',
        discardStdout ? 'ignore' : 'inherit',
        'inherit',
      ],
    },
  );
  /**
   The error that keeps the program from starting, when one arrives.
   */
  let startError: unknown;
  /**
   Whether the bound killed the process group.
   */
  let timedOut = false;
  /**
   Whether the wait has already settled, so the promise resolves once.
   */
  let settled = false;
  /**
   Settled once the child closes or fails to start.
   */
  const finished = new Promise<void>(function waitForClose(resolve,) {
    /**
     Resolves the wait the first time only.
     */
    const settle = function settle() {
      if (settled) return;
      settled = true;
      resolve();
    };
    child.once(
      'close',
      function close() {
        settle();
      },
    );
    child.once(
      'error',
      function failed(error: unknown,) {
        startError = error;
        settle();
      },
    );
  },);
  /**
   The timer that kills the process group at the bound.
   */
  const timer = setTimeout(
    function stopAtBound() {
      timedOut = true;
      if ((child.pid === undefined) || (child.exitCode !== null) || (child.signalCode !== null)) return;
      try {
        process.kill(
          -child.pid,
          'SIGKILL',
        );
      }
      catch (error) {
        sayOnStandardError(`::warning::Stopping ${file} at its ${String(boundMilliseconds,)} millisecond bound failed: ${String(error,)}`,);
      }
    },
    boundMilliseconds,
  );
  // A child that exits before reading its input closes the pipe; its own status is what the step reports.
  if (input !== undefined) {
    child.stdin?.on(
      'error',
      function reportClosedInput(error: unknown,) {
        sayOnStandardError(`::warning::Writing the input of ${file} failed because it closed its standard input: ${String(error,)}`,);
      },
    )
      .end(input,);
  }
  await finished;
  clearTimeout(timer,);
  return {
    status: child.exitCode,
    timedOut,
    ...(startError === undefined ? {} : { startError, }),
  };
}

//endregion Running one bounded program

//region Installing the libraries

/**
 What the step prints and what it installed.
 */
type AptInstallPlan = {
  /**
   The Ubuntu packages to install, `pkg-config` first.
   */
  readonly packages: readonly string[];
  /**
   The mirror list path the step reads and rewrites.
   */
  readonly mirrorsFile: string;
  /**
   The bound on one APT network command.
   */
  readonly boundMilliseconds: number;
};

/**
 The plan the step's environment asks for.

 @returns the packages, mirror list and bound

 @throws {@link StepExitError} With status 1 when `LIBRARIES` is unset or the bound is not a positive whole number
 */
function installPlanOf(): AptInstallPlan {
  /**
   The package names the previous step wrote, split on whitespace.
   */
  const libraries = requiredEnvironment(LIBRARIES_VARIABLE,)
    .split(/\s+/,)
    .filter(function hasText(name: string,): boolean {
      return name !== '';
    },);
  /**
   The bound's text from the environment, empty when unset.
   */
  const boundText = process.env[BOUND_VARIABLE] ?? '';
  /**
   The bound in milliseconds.
   */
  let boundMilliseconds = CLOSURE_APT_DOWNLOAD_BOUND_MILLISECONDS;
  if (boundText !== '') {
    /**
     The parsed bound text.
     */
    const parsed = Number(boundText,);
    if ((!Number.isSafeInteger(parsed,)) || (parsed <= 0)) {
      failWith({
        message: `::error::${BOUND_VARIABLE} must be a positive whole number of milliseconds, but it holds '${boundText}'. Set it to the number of milliseconds one APT download may take, or unset it to use the ${String(CLOSURE_APT_DOWNLOAD_BOUND_MILLISECONDS,)} millisecond bound.`,
        status: 1,
      },);
    }
    boundMilliseconds = parsed;
  }
  return {
    packages: ['pkg-config', ...libraries,],
    mirrorsFile: process.env[MIRRORS_FILE_VARIABLE] ?? APT_MIRRORS_FILE,
    boundMilliseconds,
  };
}

/**
 A sentence saying one APT command timed out and how to fix it.

 @param action - what the command was doing, as `Downloading the Ubuntu packages`

 @param packages - the package names the command installs

 @param boundMilliseconds - how long the command was allowed to run

 @param triedMirrors - the mirrors the command tried, in order

 @param mirrorsFile - the mirror-list path the step read

 @returns one `::error::` line naming the packages, the bound, the mirrors and the fix
 */
function timeoutMessageOf({
  action,
  packages,
  boundMilliseconds,
  triedMirrors,
  mirrorsFile,
}: {
  readonly action: string;
  readonly packages: readonly string[];
  readonly boundMilliseconds: number;
  readonly triedMirrors: readonly string[];
  readonly mirrorsFile: string;
},): string {
  /**
   The bound as a number of seconds, without a trailing `.0`.
   */
  const seconds = String(boundMilliseconds / 1000,);
  /**
   The packages the command was working on.
   */
  const packageText = packages.join(' ',);
  /**
   Which mirrors were tried and why there were no more.
   */
  let mirrorsText: string;
  if (triedMirrors.length === 0) {
    mirrorsText = `within ${seconds} seconds, and no mirror list could be read at ${mirrorsFile} to try another mirror`;
  }
  else if (triedMirrors.length === 1) {
    mirrorsText = `within ${seconds} seconds from ${triedMirrors[0]}, the only mirror tried from ${mirrorsFile}`;
  }
  else {
    mirrorsText = `within ${seconds} seconds from ${triedMirrors[0]} nor from ${triedMirrors[1]}, both listed in ${mirrorsFile}`;
  }
  return `::error::${action} ${packageText} did not finish ${mirrorsText}. The archives already downloaded stay in /var/cache/apt/archives. Re-run the job, or put a faster Ubuntu mirror first in ${mirrorsFile}.`;
}

/**
 Writes a switched mirror list through `sudo tee`, because the runner's mirror list belongs to root.

 @param path - the mirror-list path

 @param text - the new contents

 @throws {@link StepExitError} With status 1 when writing fails or takes longer than the write bound
 */
async function writeMirrorsFile({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  /**
   What the write left.
   */
  const result = await runBoundedProgram({
    file: 'sudo',
    args: [
      'tee',
      path,
    ],
    input: text,
    discardStdout: true,
    boundMilliseconds: MIRRORS_WRITE_BOUND_MILLISECONDS,
  },);
  if (result.startError !== undefined) {
    failWith({
      message: `::error::The step could not start sudo to write ${path} (${String(result.startError,)}). Install sudo, or run the step as a user that can write ${path}.`,
      status: 1,
    },);
  }
  if (result.timedOut) {
    failWith({
      message: `::error::Writing the Ubuntu mirror list ${path} did not finish within ${String(MIRRORS_WRITE_BOUND_MILLISECONDS / 1000,)} seconds. Re-run the job, or check whether sudo is waiting for a password.`,
      status: 1,
    },);
  }
  if (result.status !== 0) {
    failWith({
      message: `::error::Writing the Ubuntu mirror list ${path} ended with status ${String(result.status,)}; sudo's own message is above. Re-run the job, or restore ${path} from the runner image.`,
      status: result.status ?? 1,
    },);
  }
}

/**
 The mirrors tried so far and the index of the current one while one APT command runs.
 */
type MirrorProgress = {
  /**
   The index of the mirror APT currently tries first.
   */
  readonly index: number;
  /**
   Every mirror URL used so far, in the order they were tried.
   */
  readonly tried: readonly string[];
};

/**
 Runs one APT command under the bound, moving to the next mirror when the bound is reached.

 @param plan - the packages, mirror list and bound

 @param mirrors - the entries of the mirror list, in APT's priority order

 @param progress - the current mirror index and the mirrors already tried

 @param action - what the command does, as `Downloading the Ubuntu packages`

 @param args - the `apt-get` arguments

 @returns the mirror progress after the command succeeded

 @throws {@link StepExitError} With the apt status on a failure, or status 1 when every allowed mirror reached the bound
 */
async function runBoundedAptCommand({
  plan,
  mirrors,
  progress,
  action,
  args,
}: {
  readonly plan: AptInstallPlan;
  readonly mirrors: readonly AptMirror[];
  readonly progress: MirrorProgress;
  readonly action: string;
  readonly args: readonly string[];
},): Promise<MirrorProgress> {
  /**
   How many mirrors may be tried in total.
   */
  const attemptLimit = Math.max(
    1,
    Math.min(
      MAXIMUM_MIRROR_ATTEMPTS,
      mirrors.length,
    ),
  );
  /**
   The mirror index this command starts with.
   */
  let index = progress.index;
  /**
   Every mirror URL tried so far.
   */
  const tried = [...progress.tried,];
  /* oxlint-disable eslint/no-await-in-loop -- one mirror is tried to its bound before the next, because the mirror list is rewritten between attempts. */
  while (index < attemptLimit) {
    /**
     The mirror entry APT tries first, when the list has one.
     */
    const current = mirrors[index];
    if ((current !== undefined) && (!tried.includes(current.url,))) tried.push(current.url,);
    /**
     What this apt-get run left.
     */
    const result = await runBoundedProgram({
      file: 'sudo',
      args: [
        'apt-get',
        ...args,
      ],
      boundMilliseconds: plan.boundMilliseconds,
    },);
    if (result.startError !== undefined) {
      failWith({
        message: `::error::The step could not start sudo to run apt-get (${String(result.startError,)}). Install sudo, or run the step where sudo is on PATH.`,
        status: 1,
      },);
    }
    if (!result.timedOut) {
      if (result.status !== 0) {
        failWith({
          message: `::error::${action} ${plan.packages.join(' ',)} ended with status ${String(result.status,)}; apt's own message is above. Re-run the job after fixing what apt reports.`,
          status: result.status ?? 1,
        },);
      }
      return {
        index,
        tried,
      };
    }
    /**
     The next mirror to try, when one of the allowed mirrors remains.
     */
    const next = mirrors[index + 1];
    if ((index + 1 < attemptLimit) && (next !== undefined)) {
      await writeMirrorsFile({
        path: plan.mirrorsFile,
        text: switchedMirrorTextOf({
          mirrors,
          preferredUrl: next.url,
        },),
      },);
      say(`The Ubuntu command '${action}' reached its ${String(plan.boundMilliseconds / 1000,)} second bound on ${current?.url ?? 'the first mirror'}, so the mirror list now puts ${next.url} first; the archives already downloaded stay in /var/cache/apt/archives.`,);
      index += 1;
      continue;
    }
    failWith({
      message: timeoutMessageOf({
        action,
        packages: plan.packages,
        boundMilliseconds: plan.boundMilliseconds,
        triedMirrors: tried,
        mirrorsFile: plan.mirrorsFile,
      },),
      status: 1,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(`The mirror index ${String(index,)} is outside the ${String(attemptLimit,)} allowed attempts`,);
}

/**
 Installs the Ubuntu packages the closure job needs: updates the package lists, downloads every package archive under
 the bound, switching the mirror when the bound is reached, then installs the archives already downloaded.

 @throws {@link StepExitError} With status 1 or apt's own status when the install fails; the message names the packages, bound and mirrors on a timeout
 */
export async function installClosureSystemLibraries(): Promise<void> {
  /**
   The packages, mirror list and bound the environment asks for.
   */
  const plan = installPlanOf();
  /**
   The mirrors in APT's priority order.
   */
  const mirrors = await readMirrorsOf({ path: plan.mirrorsFile, },);
  /**
   The mirror index and mirrors tried as the commands run.
   */
  let progress: MirrorProgress = {
    index: 0,
    tried: [],
  };
  progress = await runBoundedAptCommand({
    plan,
    mirrors,
    progress,
    action: 'Updating the Ubuntu package lists for',
    args: ['update',],
  },);
  progress = await runBoundedAptCommand({
    plan,
    mirrors,
    progress,
    action: 'Downloading the Ubuntu packages',
    args: [
      'install',
      '-y',
      '--no-install-recommends',
      '--download-only',
      ...plan.packages,
    ],
  },);
  await runBoundedAptCommand({
    plan,
    mirrors,
    progress,
    action: 'Installing the Ubuntu packages',
    args: [
      'install',
      '-y',
      '--no-install-recommends',
      ...plan.packages,
    ],
  },);
  say(`Installed the Ubuntu packages ${plan.packages.join(' ',)} from the mirror list ${plan.mirrorsFile}`,);
}

//endregion Installing the libraries
