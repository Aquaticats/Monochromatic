/**
 The guided runner of the move to the 860 drive: `prepare`, `cutover`, `thaw`, `rollback` and `status`. The coordinator
 runs it (the owner's decision of 2026-11-07); it replaced the guided bash script. Each stage shows its command, runs
 it, checks it, and stops at the first failure with what completed and how to resume. Root steps go through `sudo` with
 the absolute path of node; this module never runs `sudo` itself, and a dry run runs nothing.

 @module
 */

import { join, } from 'node:path';
import { pathExists, } from './completion-records.ts';
import { requireKnownStages, } from './guided-flags.ts';
import { runPhase, } from './guided-engine.ts';
import {
  compactTimestamp,
  requirePreconditions,
} from './guided-preconditions.ts';
import {
  printStatus,
  reportStop,
  stagesFor,
} from './guided-runner-stages.ts';
import { renameCutoverStateAside, } from './guided-state.ts';
import {
  EXIT_PRECONDITION,
  GuidedStopError,
} from './guided-stop.ts';
import type {
  GuidedConfig,
  GuidedFlags,
} from './guided-types.ts';

/**
 Prints what the thaw left behind for the owner to delete before another attempt, and renames the cut-over progress
 and the window clock aside.

 @param config - the configuration
 
 @param out - the output
 */
async function thawAftermath(
  {
    config,
    out,
  }: {
    readonly config: GuidedConfig;
    readonly out: (text: string,) => void;
  },
): Promise<void> {
  /**
   The suffix of the renamed state.
   */
  const suffix = compactTimestamp();
  await renameCutoverStateAside({
    config,
    suffix,
  },);
  out(
    `Nothing was deleted. The cut-over progress and window clock were renamed aside (suffix .aborted-${suffix}).\n`
      + 'If a timeout stopped the final pass, its systemd scope may still run until its own deadline: wait for '
      + '\'systemctl list-units run-*.scope\' to show no btrfs send before deleting a partial receive.\n'
      + 'Before another cut-over attempt, remove the leftovers of this one yourself, because the copy tool refuses to reuse them: '
      + `the f### snapshots in ${config.snapshots}, the f### received copies in ${config.received}, the placed copy ${config.finalPath} `
      + `(nested subvolumes first, then the root: sudo btrfs subvolume delete), and move ${config.moveState}/f*.json aside.\n`,
  );
}

/**
 Runs one command of the runner.

 @param config - the configuration
 
 @param flags - the flags
 
 @param out - the output
 
 @returns the exit status

 @example
 ```ts
 import { runGuided, } from '\@monochromatic-dev/repository-move-cli';
 
 const result = await runGuided({ config, flags, out, },);
 ```
 */
export async function runGuided(
  {
    config,
    flags,
    out,
  }: {
    readonly config: GuidedConfig;
    readonly flags: GuidedFlags;
    readonly out: (text: string,) => void;
  },
): Promise<number> {
  try {
    if (flags.command === 'status') {
      await printStatus({
        config,
        out,
      },);
      return 0;
    }
    /**
     The stages of the command, built before anything runs so a flag naming a stage that does not exist is refused.
     */
    const stages = await stagesFor({
      config,
      flags,
    },);
    requireKnownStages({
      stages,
      flags,
    },);
    if (!flags.dryRun) {
      await requirePreconditions({
        config,
        flags,
      },);
      if ((flags.command === 'rollback') && (!await pathExists(join(
        config.wiz,
        'swap-timestamp',
      ),))) {
        throw new GuidedStopError({
          status: EXIT_PRECONDITION,
          message: 'No swap was recorded. Use the thaw command instead.',
        },);
      }
    }
    await runPhase({
      config,
      flags,
      phase: flags.command,
      stages,
      restage: async function restage() {
        return await stagesFor({
          config,
          flags,
        },);
      },
      out,
    },);
    if ((!flags.dryRun) && ((flags.command === 'thaw') || (flags.command === 'rollback'))) {
      await thawAftermath({
        config,
        out,
      },);
    }
    out(`\n${flags.command} finished${flags.dryRun ? ' (dry run: nothing was executed or recorded)' : ''}.\n`,);
    return 0;
  }
  catch (error) {
    if (error instanceof GuidedStopError) {
      await reportStop({
        error,
        config,
        flags,
        out,
      },);
      return error.status;
    }
    throw error;
  }
}
