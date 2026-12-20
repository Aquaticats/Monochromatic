/**
 Runs one command of a dependency group under the peer-conflict hold and the exact-version patch hold.

 The peer hold puts a family pnpm refused over peers back to the version the lock held for one retry; the patch hold
 keeps a package whose exact version a `patchedDependencies` entry names at that version for the command, so the rest of
 the group's update goes on. Both use the update's hold record and report.

 @module
 */

import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import type {
  UpdateCommand,
  UpdateGroup,
} from './daily-update-plan.ts';
import { planHold, } from './daily-update-catalog-hold.ts';
import {
  NO_PEER_CONFLICT,
  PEER_ISSUES_CODE,
  peerConflictOf,
} from './daily-update-peer-conflict.ts';
import { holdSentence, } from './daily-update-hold-words.ts';
import {
  firstHeldAtOf,
  type HoldRecord,
  NO_FIRST_HELD_AT,
} from './daily-update-hold-record.ts';
import {
  commandFailureText,
  currentTextOf,
  liftHold,
  type CommandRun,
} from './daily-update-peer-hold.ts';
import {
  NO_PATCH_RESULT,
  patchResultFromState,
  type PatchHoldState,
  preparePatchHold,
  releasePatchHold,
  writePeerHoldPlan,
} from './daily-update-patch-hold-run.ts';

//region Running one command with a hold behind it

/**
 Runs one command of a group's step, and answers with the family it held back when pnpm refused a resolution over peers.

 @param effects - the outside world

 @param group - the group that names its hold

 @param command - the command to run

 @param record - what the machine held back on earlier nights

 @returns the problem to report, empty when the command went through, the sentence about the family it held back, which
   fails nothing, and that family

 @example
 ```ts
 const run = await runWithHold({ effects, group, command, record, },);
 ```
 */
export async function runWithHold({
  effects,
  group,
  command,
  record,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly command: UpdateCommand;
  readonly record: HoldRecord;
},): Promise<CommandRun> {
  effects.log(`running: ${command.label}`,);
  /**
   The workspace file, the lock file and the command that re-records the declarations, all named by the group.
   */
  const { peerHold, } = group;
  /**
   The workspace as it stands just before the command, which names the patch entries a dependency update must hold; a
   file the group does not track is treated as absent here, and the peer hold later reports a missing file.
   */
  const workspaceBefore = peerHold === undefined
    ? FILE_NOT_THERE
    : await currentTextOf({
      effects,
      repositoryPath: peerHold.declarations,
    },);
  /**
   The lock as it stands just before the command runs, which says which version the family last resolved to; the command
   itself may rewrite the lock before it fails.
   */
  const lockBefore = peerHold === undefined
    ? FILE_NOT_THERE
    : await currentTextOf({
      effects,
      repositoryPath: peerHold.lock,
    },);
  /**
   The command's patch hold state.
   */
  const patchState: PatchHoldState = {};
  await preparePatchHold({
    effects,
    command,
    workspaceBefore,
    ...peerHold === undefined ? {} : { peerHold, },
    patchState,
  },);
  /**
   Releases the patch pins when this command ends by any path, so no temporary override reaches the commit.
   */
  await using patchRelease = {
    [Symbol.asyncDispose]: async function release(): Promise<void> {
      if (peerHold !== undefined) {
        await releasePatchHold({
          effects,
          repositoryPath: peerHold.declarations,
          patchState,
        },);
      }
    },
  };
  /**
   What the command answered the first time.
   */
  const first = await effects.runCommand(command,);
  if (first.exitCode === 0) {
    /**
     What the patch hold reports, or {@link NO_PATCH_RESULT} when this command had none.
     */
    const patch = patchResultFromState({
      patchState,
      groupName: group.name,
      commandLabel: command.label,
      record,
      log: effects.log,
    },);
    if (patch === NO_PATCH_RESULT)
      return { problem: '', };
    return {
      problem: '',
      told: [patch.sentence,],
      hold: patch,
    };
  }
  /**
   The family a hold could name, when the command's output carries pnpm's block.
   */
  const conflict = peerConflictOf(first.outputScan,);
  if (conflict === NO_PEER_CONFLICT) {
    return {
      problem: commandFailureText({
        command,
        outcome: first,
      },),
      failure: {
        command,
        outcome: first,
      },
    };
  }
  if (peerHold === undefined) {
    return {
      problem: commandFailureText({
        command,
        outcome: first,
      },),
      failure: {
        command,
        outcome: first,
      },
    };
  }
  /**
   What the conflict became, read from the lock before the command ran and the workspace just before the hold writes,
   so an entry a merge added since the group began is carried into the hold's text.
   */
  /**
   The lock as it stood before the command ran, which says which version the family last resolved to.
   */
  const lockText = lockBefore;
  /**
   The declarations as they stand now, which say what the family's floor is.
   */
  const workspaceText = await currentTextOf({
    effects,
    repositoryPath: peerHold.declarations,
  },);
  if ((lockText === FILE_NOT_THERE) || (workspaceText === FILE_NOT_THERE)) {
    return {
      problem: `${commandFailureText({
        command,
        outcome: first,
      },)}\n${
        PEER_ISSUES_CODE
      }: the family this conflict names could not be held: ${
        (lockText === FILE_NOT_THERE) ? peerHold.lock : peerHold.declarations
      } was not there when the group began, so nothing says which version to put back or where to say it. Nothing was `
        + 'held back, so the group fails as it did before any run held anything.',
    };
  }
  /**
   What the conflict became: the family to put back, or the reason none can be.
   */
  const plan = planHold({
    conflict,
    lockText,
    workspaceText,
  },);
  if ('cannot' in plan) {
    return {
      problem: `${commandFailureText({
        command,
        outcome: first,
      },)}\n${
        PEER_ISSUES_CODE
      }: the family this conflict names could not be held: ${plan.cannot}. Nothing was held back, so the group fails as it `
        + 'did before any run held anything.',
      failure: {
        command,
        outcome: first,
      },
    };
  }

  await writePeerHoldPlan({
    effects,
    repositoryPath: peerHold.declarations,
    plan,
    patchState,
  },);
  effects.log(
    `holding ${plan.held
      .map(function names(entry,) {
      return `${entry.name} at ${entry.kept}`;
    },)
      .join(', ',)} for one retry of ${command.label}`,
  );
  /**
   What the command answered with the family put back.
   */
  const retry = await effects.runCommand(command,);
  await liftHold({
    effects,
    repositoryPath: peerHold.declarations,
    held: plan.held,
  },);
  if (retry.exitCode !== 0) {
    return {
      problem: `${commandFailureText({
        command,
        outcome: first,
      },)}\nPutting ${
        plan.held
          .map(function names(entry,) {
          return `\`${entry.name}\` back to ${entry.kept}`;
        },)
          .join(', ',)
      } did not let it through either: ${commandFailureText({
        command,
        outcome: retry,
      },)}`,
      failure: {
        command,
        outcome: retry,
      },
    };
  }
  /**
   Whether the retried command was a stricter form of the group's own re-recording command, such as the frozen install
   whose proof the hold's catalog value would otherwise make hollow.
   */
  const stricterThanRefresh = (command.argv
    .length
    > peerHold.refresh
      .argv
      .length)
    && peerHold.refresh
      .argv
      .every(function sameWord(
        word,
        position,
      ) {
        return command.argv[position] === word;
      },);
  if (stricterThanRefresh) {
    effects.log(`re-recording the declarations with: ${peerHold.refresh
      .label}`,);
    /**
     The re-recording as it answers with the hold lifted.
     */
    const refresh = await effects.runCommand(peerHold.refresh,);
    if (refresh.exitCode !== 0) {
      return {
        problem: `The hold let \`${command.label}\` through, and re-recording the declarations did not: ${
          commandFailureText({
            command: peerHold.refresh,
            outcome: refresh,
          },)
        }`,
        failure: {
          command: peerHold.refresh,
          outcome: refresh,
        },
      };
    }
    /**
     The command run once more, now that the lock records the declarations the commit carries.
     */
    const proof = await effects.runCommand(command,);
    if (proof.exitCode !== 0) {
      return {
        problem: `The hold let \`${command.label}\` through once, and it refused the tree again after the declarations `
          + `were re-recorded: ${commandFailureText({
            command,
            outcome: proof,
          },)}`,
        failure: {
          command,
          outcome: proof,
        },
      };
    }
  }
  /**
   The night an earlier record gave this family, when one did.
   */
  const recordedFirstHeldAt = firstHeldAtOf({
    record,
    names: plan.held
      .map(function names(entry,) {
        return entry.name;
      },),
  },);
  /**
   The sentence the owner reads, which keeps the night an earlier record gave this family.
   */
  const sentence = holdSentence({
    groupName: group.name,
    commandLabel: command.label,
    held: plan.held,
    conflict,
    ...(recordedFirstHeldAt === NO_FIRST_HELD_AT ? {} : { firstHeldAt: recordedFirstHeldAt, }),
  },);
  effects.log(sentence,);
  /**
   What a patch hold on the same command reports, or {@link NO_PATCH_RESULT} when there was none.
   */
  const patch = patchResultFromState({
    patchState,
    groupName: group.name,
    commandLabel: command.label,
    record,
    log: effects.log,
  },);
  if (patch === NO_PATCH_RESULT) {
    // The retry went through, so this command failed nothing: the family's sentence is news the owner reads, and a
    // step that failed nothing has no file put back for it.
    return {
      problem: '',
      told: [sentence,],
      hold: {
        held: plan.held,
        sentence,
        conflict,
      },
    };
  }
  /**
   Both holds said as one paragraph, so an earlier night that said them filters both.
   */
  const combinedSentence = `${sentence}\n${patch.sentence}`;
  /**
   Every family both holds kept for this command.
   */
  const combinedHeld = [
    ...plan.held,
    ...patch.held,
  ];
  return {
    problem: '',
    told: [combinedSentence,],
    hold: {
      held: combinedHeld,
      sentence: combinedSentence,
      conflict,
    },
  };
}

//endregion Running one command with a hold behind it
