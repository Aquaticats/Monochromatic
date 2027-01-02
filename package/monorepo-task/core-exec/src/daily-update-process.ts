/**
 The daily update's process: options, the run lock and the real effects around {@link runDailyUpdate}.
 The entry that calls {@link main} is `daily-update.ts`.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { parseArgs, } from 'node:util';

import { searchPathWithCheckoutFolders, } from '@monochromatic-dev/environment-checkout-folders-on-search-path/ts';

import {
  realCheckEffects,
  runGh,
} from './daily-update-check-effects.ts';
import { runUpdateWithChecks, } from './daily-update-check-phase.ts';
import { realEffects, } from './daily-update-effects.ts';
import { updateMvmImages, } from './daily-update-image-updates.ts';
import { throwAwayLargePantsStore, } from './daily-update-large-pants-store.ts';
import { renewMeasuredTimesForUpdate, } from './daily-update-renew-measured-times.ts';
import { takeRunLock, } from './daily-update-lock.ts';
import { DAILY_UPDATE_LOCK_FILE, } from './cache-folder-paths.ts';
import { dailyUpdateGroups, } from './daily-update-plan.ts';

/**
 Ask the same GitHub client that files the issues while the checkout is still available.
 A later local Git failure should affect only the evidence that requires that checkout.
 The query runs alongside the update. Only issue calls consume its answer.

 @param repository - checkout whose GitHub selection to honor for this run

 @param log - journal receiving a failed early lookup

 @returns host and repository chosen by gh, or an empty string to use ordinary resolution at filing time
 */
async function issueDestination({
  repository,
  log,
}: {
  readonly repository: string;
  readonly log: (message: string,) => void;
},): Promise<string> {
  /**
   A supplied GitHub repository already avoids discovery.
   */
  const { GH_REPO: selected, } = process.env;
  if ((selected !== undefined) && (selected !== ''))
    return selected;
  try {
    /**
     Use gh's own choice of default remote and host, including enterprise installations.
     */
    const {
      exitCode,
      stdout,
    } = await runGh({
      directory: repository,
      request: {
        args: [
          'repo',
          'view',
          '--json',
          'url',
          '--jq',
          '.url | ltrimstr("https://")',
        ],
        stdin: '',
      },
    },);
    /**
     A command emitting no repository must never supply a partial destination.
     */
    const target = stdout.trim();
    /**
     gh's URL without the scheme must contain the host, owner and repository name.
     */
    const [
      host = '',
      owner = '',
      project = '',
      ...extra
    ] = target.split('/',);
    /**
     Only a successful single-line answer can replace local discovery.
     */
    const resolved = (exitCode === 0) && (!target.includes('\n',));
    /**
     Empty path components and extra segments would change what gh receives.
     */
    const parts = [
      host,
      owner,
      project,
    ];
    if (resolved && (extra.length === 0)
      && (!parts.includes('',)))
      return target;
    log(`gh repo view did not identify the repository before the update (exit ${String(exitCode,)}). Issue filing will ask gh in the checkout again.`,);
  }
  catch (error) {
    log(`gh repo view could not run before the update. Issue filing will ask gh in the checkout again. ${String(error,)}`,);
  }
  return '';
}

/**
 Runs the daily update with the real effects.

 @param argv - command-line arguments after the program name

 @returns the process exit code: 1 when a group failed or another run holds the lock, otherwise 0

 @example
 ```ts
 process.exitCode = await main(process.argv.slice(2,),);
 ```
 */
export async function main(argv: readonly string[],): Promise<number> {
  /**
   Options after `--repository` and `--global-lock`.
   */
  const { values, } = parseArgs({
    args: [...argv,],
    options: {
      repository: { type: 'string', },
      'global-lock': { type: 'string', },
    },
    strict: true,
  },);
  /**
   Absolute path of the repository, the working directory by default.
   */
  const repository = values.repository ?? process.cwd();
  // Every step runs with the checkout's own folders before the search path this process inherited.
  // Read once before any step, so a list chromapm rewrites during the run changes no step's PATH.
  /**
   Search path this process inherited.
   */
  const inheritedSearchPath = process.env
    .PATH
    ?? '';
  process.env
    .PATH = await searchPathWithCheckoutFolders({
      checkout: repository,
      searchPath: inheritedSearchPath,
    },);
  /**
   Path of the machine-global lock the global group restores on failure.
   */
  const globalLock = values['global-lock']
    ?? join(
      process.env
        .XDG_CONFIG_HOME
        ?? join(
          homedir(),
          '.config',
        ),
      'monochromatic-dev',
      'toolchain',
      'chromapm.lock.json',
    );
  /**
   The run lock, released when this function ends; it is kept only so two updates never run at once and no run waits for
   another, and the Git wrapper does not read it.
   */
  await using lock = await takeRunLock(join(
    repository,
    DAILY_UPDATE_LOCK_FILE,
  ),);
  if (!lock.acquired) {
    process.stderr
      .write('daily-update: another run holds the lock; this one does nothing.\n',);
    return 1;
  }
  /**
   The journal and update effects for this checkout.
   */
  const effects = realEffects(repository,);
  /**
   Start the optional lookup concurrently. Updating packages never needs the issue destination.
   */
  const destination = issueDestination({
    repository,
    log: effects.log,
  },);
  /**
   What the groups did and what GitHub's checks say; only the groups decide the exit code.
   */
  const result = await runUpdateWithChecks({
    effects,
    checkEffects: {
      ...realCheckEffects(repository,),
      gh: async function issue(request,) {
        return await runGh({
          directory: repository,
          request,
          destination: await destination,
        },);
      },
    },
    groups: dailyUpdateGroups({ globalLockPath: globalLock, },),
    releaseRunLock: lock.release,
    renewMeasuredTimes: renewMeasuredTimesForUpdate,
    updateImages: function images({
      checkEffects,
      effects: imageEffects,
      problems,
      releaseRunLock,
    },) {
      return updateMvmImages({
        checkEffects,
        effects: imageEffects,
        problems,
        ...(releaseRunLock === undefined ? {} : { releaseRunLock, }),
        repository,
      },);
    },
  },);
  try {
    effects.log(await throwAwayLargePantsStore({ store: join(
      homedir(),
      '.cache',
      'pants',
      'lmdb_store',
    ), },),);
  }
  catch (error) {
    // The store only takes room, so the update's own outcome stands.
    effects.log(`Pants store: ${String(error,)}`,);
  }
  return result.exitCode;
}
