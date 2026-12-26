/**
 Installing the Ubuntu packages the Rust packages of a job need, with the download bounded
 and the runner's mirror list switched when a mirror is too slow.

 The runner image points `/etc/apt/sources.list.d/ubuntu.sources` at `mirror+file:/etc/apt/apt-mirrors.txt`, and that
 file lists `azure.archive.ubuntu.com` at priority 1, `https://archive.ubuntu.com/ubuntu/` at priority 2 and
 `https://security.ubuntu.com/ubuntu/` at priority 3 (`actions/runner-images`,
 `images/ubuntu/scripts/build/configure-apt-sources.sh:19`, `:24` and `:25`, read 2026-12-23). APT's mirror method
 leaves a mirror only when a fetch fails outright, not when it delivers slowly, so a fetch that keeps sending bytes
 never reaches the second mirror. Run 51378725186 on 2026-12-23 measured the same 225 MB of archives coming at
 74.9 MB/s in 3 seconds, at 891 kB/s in 252 seconds and at 140 kB/s in 26 minutes 42 seconds from the first mirror;
 the bytes never stopped.

 The bound follows from those numbers: 252 seconds is the slowest measured download that kept a useful pace, and
 1602 seconds is the throttled one, so {@link APT_DOWNLOAD_BOUND_MILLISECONDS} is 300 seconds, above the
 former and far below the latter. When the bound is reached the step puts the second mirror first in the runner's
 mirror list and runs the download again; archives already downloaded stay in `/var/cache/apt/archives` and are not
 downloaded again. When the second mirror reaches the bound too, the step ends red with a sentence naming the mirrors,
 the bound and the packages.

 @module
 */

import {
  aptGetUpdateArgumentsForUbuntuPackageLists,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
import {
  type AptMirror,
  readMirrorsOf,
  switchedMirrorTextOf,
  whitespaceSeparatedWordsOf,
} from './ci-push-checks-apt-mirrors.ts';
import {
  type BoundedRunResult,
  errorTextOf,
  MILLISECONDS_PER_SECOND,
  runBoundedProgram,
} from './ci-push-checks-bounded-program.ts';
import {
  failWith,
  requiredEnvironment,
  say,
} from './github-actions-step-support.ts';
import { syncWatchedSystemFolderTime, } from './namespace-machine-setup-system-folder-time.ts';

//region The bound and the files the step reads

/**
 The bound on one APT network command, in milliseconds.

 225 MB took 3 seconds at 74.9 MB/s, 252 seconds at 891 kB/s and 1602 seconds at 140 kB/s on three machines of run
 51378725186; 300 seconds lets the 891 kB/s download finish and cuts off the throttled one.
 */
export const APT_DOWNLOAD_BOUND_MILLISECONDS: number = 300_000;

/**
 The runner file that lists the Ubuntu mirrors APT chooses from.
 */
const APT_MIRRORS_FILE = '/etc/apt/apt-mirrors.txt';

/**
 The environment variable a test sets to point the step at a disposable mirror list.
 */
const MIRRORS_FILE_VARIABLE = 'APT_MIRRORS_FILE';

/**
 The environment variable a test sets to shorten the bound so a hanging stand-in ends quickly.
 */
const BOUND_VARIABLE = 'APT_DOWNLOAD_BOUND_MILLISECONDS';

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

/**
 How long an APT command may go on after it was asked to end at its bound, before it is killed.
 */
const APT_KILL_AFTER_SECONDS = 10;

/**
 How much longer than APT's own bound and its last grace the whole `sudo` command may take before the step gives up on it.
 */
const SUDO_MARGIN_MILLISECONDS = 30_000;

//endregion The bound and the files the step reads

//region The plan and its messages

/**
 What the step reads from its environment.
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
 The bound an environment variable names, or the production bound when it is unset.

 @param text - the environment variable's text

 @returns the bound in milliseconds

 @throws {@link StepExitError} With status 1 when the text is not a positive whole number
 */
function boundMillisecondsOf({ text, }: { readonly text: string; },): number {
  if (text === '') return APT_DOWNLOAD_BOUND_MILLISECONDS;
  /**
   The parsed bound text.
   */
  const parsed = Number(text,);
  if ((!Number.isSafeInteger(parsed,)) || (parsed <= 0)) {
    failWith({
      message: `::error::${BOUND_VARIABLE} must be a positive whole number of milliseconds, but it holds '${text}'. Set it to the number of milliseconds one APT download may take, or unset it to use the ${String(APT_DOWNLOAD_BOUND_MILLISECONDS,)} millisecond bound.`,
      status: 1,
    },);
  }
  return parsed;
}

/**
 The plan the step's environment asks for.

 @returns the packages, mirror list and bound

 @throws {@link StepExitError} With status 1 when `LIBRARIES` is unset or the bound is not a positive whole number

 @example
 ```ts
 const plan = installPlanOf();
 ```
 */
function installPlanOf(): AptInstallPlan {
  /**
   The package names the previous step wrote.
   */
  const libraries = whitespaceSeparatedWordsOf({ text: requiredEnvironment(LIBRARIES_VARIABLE,), },);
  return {
    packages: [
      'pkg-config',
      ...libraries,
    ],
    mirrorsFile: process.env[MIRRORS_FILE_VARIABLE] ?? APT_MIRRORS_FILE,
    boundMilliseconds: boundMillisecondsOf({ text: process.env[BOUND_VARIABLE] ?? '', },),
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

 @example
 ```ts
 timeoutMessageOf({ action: 'Downloading the Ubuntu packages', packages: ['pkg-config'], boundMilliseconds: 300_000, triedMirrors: ['a', 'b'], mirrorsFile: '/etc/apt/apt-mirrors.txt' });
 ```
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
   The bound as a number of seconds.
   */
  const seconds = String(boundMilliseconds / MILLISECONDS_PER_SECOND,);
  /**
   The packages the command was working on.
   */
  const packageText = packages.join(' ',);
  /**
   Which mirrors were tried and why there were no more.
   */
  const mirrorsText = triedMirrors.length === 0
    ? `within ${seconds} seconds, and no mirror list could be read at ${mirrorsFile} to try another mirror`
    : triedMirrors.length === 1
      ? `within ${seconds} seconds from ${triedMirrors[0]}, the only mirror tried from ${mirrorsFile}`
      : `within ${seconds} seconds from ${triedMirrors[0]} nor from ${triedMirrors[1]}, both listed in ${mirrorsFile}`;
  return `::error::${action} ${packageText} did not finish ${mirrorsText}. The archives already downloaded stay in /var/cache/apt/archives. Re-run the job, or put a faster Ubuntu mirror first in ${mirrorsFile}.`;
}

//endregion The plan and its messages

//region Writing the mirror list and running APT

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
    cwd: process.cwd(),
    boundMilliseconds: MIRRORS_WRITE_BOUND_MILLISECONDS,
  },);
  if (result.kind === 'not-started') {
    failWith({
      message: `::error::The step could not start sudo to write ${path} (${errorTextOf(result.error,)}). Install sudo, or run the step as a user that can write ${path}.`,
      status: 1,
    },);
  }
  if (result.timedOut) {
    failWith({
      message: `::error::Writing the Ubuntu mirror list ${path} did not finish within ${String(MIRRORS_WRITE_BOUND_MILLISECONDS / MILLISECONDS_PER_SECOND,)} seconds. Re-run the job, or check whether sudo is waiting for a password.`,
      status: 1,
    },);
  }
  if ((result.kind !== 'exited') || (result.status !== 0)) {
    /**
     The status text for the message: the exit status or that a signal ended the write.
     */
    const statusText = result.kind === 'exited' ? String(result.status,) : 'a signal';
    failWith({
      message: `::error::Writing the Ubuntu mirror list ${path} ended with ${statusText}; sudo's own message is above. Re-run the job, or restore ${path} from the runner image.`,
      status: result.kind === 'exited' ? result.status : 1,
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
 The message a failed APT command ends with.

 @param action - what the command was doing

 @param plan - the packages, mirror list and bound

 @param result - what the APT command left

 @returns the `::error::` line naming what failed

 @example
 ```ts
 aptFailureMessageOf({ action: 'Updating the Ubuntu package lists for', plan, result });
 ```
 */
function aptFailureMessageOf({
  action,
  plan,
  result,
}: {
  readonly action: string;
  readonly plan: AptInstallPlan;
  readonly result: BoundedRunResult;
},): string {
  /**
   The packages the command was working on.
   */
  const packageText = plan.packages
    .join(' ',);
  if (result.kind === 'not-started') {
    return `::error::The step could not start sudo to run apt-get (${errorTextOf(result.error,)}). Install sudo, or run the step where sudo is on PATH.`;
  }
  if (result.kind === 'signalled') {
    return `::error::${action} ${packageText} was ended by a signal before reaching its bound; apt's own message is above. Re-run the job after fixing what apt reports.`;
  }
  return `::error::${action} ${packageText} ended with status ${String(result.status,)}; apt's own message is above. Re-run the job after fixing what apt reports.`;
}

/**
 The exit status a failed APT command ends with.

 @param result - what the APT command left

 @returns zero for success, apt's status for an exit failure, and one for a start failure or a signal

 @example
 ```ts
 aptStatusOf({ kind: 'exited', status: 100, timedOut: false }); // 100
 ```
 */
function aptStatusOf({ result, }: { readonly result: BoundedRunResult; },): number {
  if ((result.kind === 'exited') && (result.status !== 0)) return result.status;
  return 1;
}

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
   Every mirror URL tried so far.
   */
  const tried = [...progress.tried,];
  /**
   The mirror index this command starts with.
   */
  const { index: startingIndex, } = progress;
  /**
   When the step gives up on a `sudo` that does not come back: after APT's own bound, its last grace and the margin.
   */
  const sudoBoundMilliseconds = plan.boundMilliseconds
    + (APT_KILL_AFTER_SECONDS * MILLISECONDS_PER_SECOND)
    + SUDO_MARGIN_MILLISECONDS;
  /* oxlint-disable eslint/no-await-in-loop -- one mirror is tried to its bound before the next, because the mirror list is rewritten between attempts. */
  for (let index = startingIndex; index < attemptLimit; index += 1) {
    /**
     The mirror entry APT tries first, when the list has one.
     */
    const current = mirrors[index];
    if ((current !== undefined) && (!tried.includes(current.url,))) tried.push(current.url,);
    /**
     When this apt-get run started.
     */
    const startedAt = performance.now();
    // The bound stands behind `sudo`, because only root may end what `sudo` started: a signal this step sends ends
    // `sudo` and leaves apt-get running with its lock on /var/cache/apt/archives, and the next attempt then fails on it.
    /**
     What this apt-get run left.
     */
    const result = await runBoundedProgram({
      file: 'sudo',
      args: [
        'timeout',
        `--kill-after=${String(APT_KILL_AFTER_SECONDS,)}s`,
        `${String(plan.boundMilliseconds / MILLISECONDS_PER_SECOND,)}s`,
        'apt-get',
        ...args,
      ],
      cwd: process.cwd(),
      boundMilliseconds: sudoBoundMilliseconds,
    },);
    /**
     Whether apt-get did all it was asked to.
     */
    const succeeded = (result.kind === 'exited') && (result.status === 0);
    /**
     Whether the bound ended the run: `timeout` counts from after its own start, so a run it ended took at least the bound.
     */
    const reachedBound = result.timedOut
      || ((!succeeded) && ((performance.now() - startedAt) >= plan.boundMilliseconds));
    if (!reachedBound) {
      if ((result.kind !== 'exited') || (result.status !== 0)) {
        failWith({
          message: aptFailureMessageOf({
            action,
            plan,
            result,
          },),
          status: aptStatusOf({ result, },),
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
    if (((index + 1) < attemptLimit) && (next !== undefined)) {
      await writeMirrorsFile({
        path: plan.mirrorsFile,
        text: switchedMirrorTextOf({
          mirrors,
          preferredUrl: next.url,
        },),
      },);
      /**
       The bound as a number of seconds.
       */
      const seconds = String(plan.boundMilliseconds / MILLISECONDS_PER_SECOND,);
      say(`The Ubuntu command '${action}' reached its ${seconds} second bound on ${current?.url ?? 'the first mirror'}, so the mirror list now puts ${next.url} first; the archives already downloaded stay in /var/cache/apt/archives.`,);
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
  throw new Error(`The mirror index ${String(progress.index,)} is outside the ${String(attemptLimit,)} allowed attempts`,);
}

/**
 Installs the Ubuntu packages a job needs: updates the package lists, downloads every package archive under
 the bound, switching the mirror when the bound is reached, then installs the archives already downloaded.

 @throws {@link StepExitError} With status 1 or apt's own status when the install fails; the message names the packages, bound and mirrors on a timeout

 @example
 ```ts
 await installSystemLibraries();
 ```
 */
export async function installSystemLibraries(): Promise<void> {
  /**
   The packages, mirror list and bound the environment asks for.
   */
  const plan = installPlanOf();
  /**
   The mirrors in APT's priority order.
   */
  const mirrors = await readMirrorsOf({ path: plan.mirrorsFile, },);
  /**
   The mirror progress before any command runs.
   */
  const initial: MirrorProgress = {
    index: 0,
    tried: [],
  };
  /**
   The mirror progress after the package lists were updated.
   */
  const afterUpdate = await runBoundedAptCommand({
    plan,
    mirrors,
    progress: initial,
    action: 'Updating the Ubuntu package lists for',
    args: aptGetUpdateArgumentsForUbuntuPackageLists(),
  },);
  /**
   The mirror progress after the archives were downloaded.
   */
  const afterDownload = await runBoundedAptCommand({
    plan,
    mirrors,
    progress: afterUpdate,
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
    progress: afterDownload,
    action: 'Installing the Ubuntu packages',
    args: [
      'install',
      '-y',
      '--no-install-recommends',
      ...plan.packages,
    ],
  },);
  /**
   The installed package list.
   */
  const packageText = plan.packages
    .join(' ',);
  say(`Installed the Ubuntu packages ${packageText} from the mirror list ${plan.mirrorsFile}`,);
  await syncWatchedSystemFolderTime({
    home: requiredEnvironment('HOME',),
    cwd: process.cwd(),
  },);
}

//endregion Writing the mirror list and running APT
