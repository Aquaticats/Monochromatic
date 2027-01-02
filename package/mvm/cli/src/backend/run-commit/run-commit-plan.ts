/**
 The local preflight and guest script of one `run-commit` call: which pushed
 commit is run, the derived template and ephemeral machine names, what the
 guest preparation installs, and the files to bring back.

 The preflight refuses a dirty worktree or an unpushed commit before any
 provider is asked anything, for every port and every virtual chain step.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runCommitScriptOf, } from './commit-checkout.ts';
import {
  RUN_COMMIT_FRESH_TEMPORARY_FOLDER,
  runCommitCommandScriptOf,
  runCommitSetupScriptOf,
} from './run-commit-phase-scripts.ts';
import {
  runFlushesGuestDisk,
  type RunCommitPort,
} from './port.ts';
import {
  commitSourceOf,
  type CommitSource,
} from './commit-source.ts';
import { legacyWorktreeMachineNameOf, } from './run-commit-machine-name.ts';
import type { RunCommitLockHolder, } from './run-commit-locks.ts';
import { runCommitWordsOf, } from './run-commit-name-thinning.ts';
import {
  machineNameFor,
  namedTemplateNameFor,
  templateNameFor,
  worktreeDigestOf,
  wordsOf,
} from './run-commit-name-words.ts';
import { nameLimitsOfProvider, } from './place-name-limits.ts';
import {
  resultTargetsForOs,
  type RunCommitResultTarget,
} from './run-commit-results.ts';
import {
  pushTargetsOf,
  type RunCommitPushTarget,
} from './run-commit-pushes.ts';
import type { DevToolsArchitecture, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { folderGitReadsRunIn, } from '../../folder-git-reads-run-in.ts';
import { pinnedToolsAskedForByName, } from './run-commit-need-reasons.ts';
import { runCommitNeedsOf, } from './run-commit-work-needs.ts';
import { linesOfMachineCarries, } from './what-a-run-commit-machine-carries.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { RentalKind, } from '../rental-kind.ts';

/**
 Logger root of the mvm run-commit plan.
 */
const l = tagged({ tag: 'mvm', },);

//region Shapes

/**
 The parsed arguments one `run-commit` call carries.
 */
export type RunCommitArguments = {
  readonly againWhenTakenAway?: boolean;
  readonly asNormalUser?: boolean;
  readonly commit?: string;
  readonly image?: string;
  readonly keepNoDisk?: boolean;
  readonly name?: string;
  readonly location?: string;
  readonly prefix?: string;
  readonly quotaWaitSeconds?: number;
  readonly rental?: RentalKind;
  readonly vcpus?: number;
  readonly memoryGiB?: number;
  readonly diskGiB?: number;
  readonly addedNeeds?: readonly string[];
  readonly needs?: readonly VirtualMachineNeed[];
  readonly pull?: readonly string[];
  readonly push?: readonly string[];
  readonly quietReport?: boolean;
  readonly words: readonly string[];
};

/**
 One offer passed over, with why, and the reason kind when it matters.
 */
export type Passover = string | {
  readonly kind: 'listing-failed';
  readonly reason: string;
};

/**
 Sentence text of one passover record.

 @param passover - passover record or sentence

 @returns the sentence a person reads

 @example
 ```ts
 passoverReasonOf('the beam provider: no port');
 ```
 */
export function passoverReasonOf(passover: Passover,): string {
  return (typeof passover) === 'string' ? passover : passover.reason;
}

/**
 Inputs that produce the ordered provider attempts for one preflight.
 */
export type RunCommitAttemptsInput = {
  /**
   Holder of the lock names this run holds while it asks or creates a machine.
   */
  readonly lockHolder: RunCommitLockHolder;
  /**
   Records one offer that cannot run the job, with why it was passed over and
   whether its provider's listing could not be read.
   */
  readonly notePassover: (passover: Passover,) => void;
  readonly plan: {
    readonly digest: string;
    readonly explicitTemplateName?: string;
    readonly legacyTemplateName?: string;
    readonly machineName: string;
    readonly root: string;
    readonly words: string;
  };
  readonly args: RunCommitArguments;
  /**
   Place of the last machine a provider took away, to try after every other place.
   */
  readonly lostPlace?: string;
};

/**
 Everything the local preflight decides before a provider is chosen.
 */
export type RunCommitPlan = {
  /**
   Whether the caller's command runs as the normal account instead of root.
   */
  readonly asNormalUser?: boolean;
  /**
   Folder inside the worktree the run starts in.
   */
  readonly root: string;
  /**
   Pushed commit the guest checks out and its anonymous remote URL.
   */
  readonly source: CommitSource;
  /**
   Worktree words this run's names are built from.
   */
  readonly words: string;
  /**
   Worktree digest keeping two worktrees apart.
   */
  readonly digest: string;
  /**
   Caller's explicit template name, when one was given.
   */
  readonly explicitTemplateName?: string;
  /**
   Machine name this run uses at Google Cloud's limit, kept for the run record only.
   */
  readonly machineName: string;
  /**
   Template name this run uses at Google Cloud's limit, kept for the lock and record only.
   */
  readonly templateName: string;
  /**
   Template name an older mvm gives this worktree, when the caller named no template.
   */
  readonly legacyTemplateName?: string;
  /**
   Named result files and their host paths.
   */
  readonly results: readonly RunCommitResultTarget[];
  /**
   Local files to put on the machine and their guest targets.
   */
  readonly pushes: readonly RunCommitPushTarget[];
  /**
   Guest script checking out the commit, preparing the toolchain and running the command.
   */
  readonly script: string;
  /**
   Toolchain preparation lines the setup script runs after the checkout.
   */
  readonly preparation: readonly string[];
  /**
   Setup phase script for providers that save the template before the command.
   */
  readonly setupScript: string;
  /**
   Command phase script for providers that save the template before the command.
   */
  readonly commandScript: string;
  /**
   Caller's command words, for building a script for the chosen port.
   */
  readonly commandWords: readonly string[];
};

//endregion Shapes

//region Plan

/**
 Reads the worktree preflight, derives both names and builds the guest script.

 @param args - parsed run-commit arguments

 @param root - worktree folder the run starts in

 @returns the template name, machine name, result targets and guest script

 @throws Error when the worktree is dirty, the commit is unpushed, or a name is invalid

 @example
 ```ts
 const plan = await prepareRunCommitPlan({ args: { words: ['true'] }, root: process.cwd(), validateName: validateBeamName });
 ```
 */
export async function prepareRunCommitPlan({
  architecture,
  args,
  guestOs = 'linux',
  root,
}: {
  readonly architecture?: DevToolsArchitecture;
  readonly args: RunCommitArguments;
  readonly guestOs?: 'linux' | 'windows';
  readonly root: string;
},): Promise<RunCommitPlan> {
  /**
   Named result files and the host paths they are copied to.
   */
  const results = resultTargetsForOs({
    guestPaths: args.pull ?? [],
    style: guestOs === 'windows' ? 'windows' : 'posix',
  },);
  /**
   Local files to put on the machine and their guest targets.
   */
  const pushes = await pushTargetsOf({
    root,
    specs: args.push ?? [],
  },);
  /**
   Top of the checkout the run starts in, found without asking Git, which the
   wrapper refuses below the top: every later Git question names this folder.
   */
  const gitRoot = await folderGitReadsRunIn({ folder: root, },);
  /**
   Commit the guest checks out, the named revision or the worktree's HEAD.
   */
  const source = await commitSourceOf({
    ...(args.commit === undefined ? {} : { commit: args.commit, }),
    root: gitRoot,
  },);
  /**
   Folded words the worktree or caller's prefix gives, shared by every place.
   */
  const worktreeWords = await runCommitWordsOf({
    root: gitRoot,
    ...(args.prefix === undefined ? {} : { prefix: args.prefix, }),
  },);
  /**
   Words the machine carries: caller's `--prefix` wins, then `--name` words, then the worktree's.
   */
  const words = ((args.prefix === undefined) && (args.name !== undefined))
    ? wordsOf(args.name,)
    : worktreeWords;
  /**
   Digest keeping two worktrees apart at every place.
   */
  const digest = await worktreeDigestOf({ root: gitRoot, },);
  /**
   Template name at Google Cloud's limit, used as the lock key and run record.
   */
  const templateName = (args.name === undefined)
    ? templateNameFor({
      digest,
      limits: nameLimitsOfProvider('gcloud',),
      words,
    },)
    : namedTemplateNameFor({
      limits: nameLimitsOfProvider('gcloud',),
      name: args.name,
    },);
  /**
   Template name of yesterday's mvm for this same worktree, found so a warm template still serves it.
   */
  const legacyTemplateName = (args.name === undefined)
    ? await legacyWorktreeMachineNameOf({
      root: gitRoot,
      ...(args.prefix === undefined ? {} : { prefix: args.prefix, }),
    },)
    : undefined;
  /**
   Machine name at Google Cloud's limit, used in the lock and run record.
   */
  const machineName = machineNameFor({
    limits: nameLimitsOfProvider('gcloud',),
    words,
  },);
  /**
   What the command line asks the guest preparation for.
   */
  const needs = (guestOs === 'windows')
    ? undefined
    : await runCommitNeedsOf({
      ...(args.addedNeeds === undefined ? {} : { addedNeeds: args.addedNeeds, }),
      root,
      words: args.words,
    },);
  if (needs !== undefined) {
    for (const line of linesOfMachineCarries(needs,)) {
      tagged({
        l,
        tag: prepareRunCommitPlan.name,
      },)
        .info(line,);
    }
  }
  /**
   Prepared toolchain lines, or none when the command needs no toolchain or
   the Windows base already carries it.
   */
  const preparationLines = await (async function toolchainLinesOf(): Promise<readonly string[]> {
    if (needs === undefined)
      return [];
    if (!needs.needsToolchain)
      return [];
    if (needs.lockRoot === undefined)
      return [];
    /**
     Toolchain preparation, loaded only for a command that needs a toolchain.
     */
    const [{ readToolchainPins, }, { runCommitPreparationScriptOf, },] = await Promise.all([
      import('@monochromatic-dev/mvm-dev-tools-recipe/ts/toolchain-pins.ts'),
      import('./run-commit-toolchain.ts'),
    ],);
    /**
     Pins read from the worktree's lock file.
     */
    const { pins, } = await readToolchainPins({ root: needs.lockRoot, },);
    /**
     What the command asked for in the repository's pinned tools.
     */
    const { pinnedTools, } = needs.reasons;
    return await runCommitPreparationScriptOf({
      ...(architecture === undefined ? {} : { architecture, }),
      needsAndroidNdk: needs.needsAndroidNdk,
      needsAndroidSdk: needs.needsAndroidSdk,
      needsDesktop: needs.needsDesktop,
      needsJava: needs.needsJava,
      needsQmlRuntime: needs.needsQmlRuntime,
      needsWindowsTarget: needs.needsWindowsTarget,
      needsPinnedTools: pinnedToolsAskedForByName(pinnedTools,),
      needsWorkspace: needs.needsWorkspace,
      pins,
      root: needs.lockRoot,
    },);
  })();
  /**
   Whether the caller's command runs as the normal account instead of root.
   */
  const asNormalUser = args.asNormalUser === true;
  return {
    asNormalUser,
    commandScript: runCommitCommandScriptOf({
      asNormalUser,
      words: args.words,
    },),
    digest,
    ...((args.name === undefined) ? {} : { explicitTemplateName: args.name, }),
    ...((legacyTemplateName === undefined) ? {} : { legacyTemplateName, }),
    machineName,
    preparation: preparationLines,
    pushes,
    results,
    root,
    script: runCommitScriptOf({
      asNormalUser,
      preparation: preparationLines,
      source,
      words: args.words,
    },),
    setupScript: runCommitSetupScriptOf({
      asNormalUser,
      preparation: preparationLines,
      source,
    },),
    source,
    templateName,
    commandWords: args.words,
    words,
  };
}

/**
 The setup script one provider attempt runs: the plan's own script, or one
 giving the command a fresh temporary folder when that provider's template is a
 snapshot of a running machine.

 @param plan - local preflight of this run

 @param port - chosen provider port

 @returns the setup phase script

 @example
 ```ts
 const setup = setupScriptForPortOf({ plan, port: beamRunCommitPort });
 ```
 */
export function setupScriptForPortOf({
  plan,
  port,
  templatePresent,
}: {
  readonly plan: Pick<RunCommitPlan, 'preparation' | 'source'> & { readonly asNormalUser?: boolean; };
  readonly port: RunCommitPort;
  readonly templatePresent: boolean;
},): string {
  /**
   Whether this provider's template restores a running machine rather than
   booting afresh.
   */
  const snapshotTemplate = port.templateIsSnapshotOfRunningMachine === true;
  /**
   Whether this run flushes written pages to the disk its template keeps.
   */
  const flush = runFlushesGuestDisk({
    port,
    templatePresent,
  },);
  return runCommitSetupScriptOf({
    asNormalUser: plan.asNormalUser === true,
    ...(snapshotTemplate ? { freshTemporary: RUN_COMMIT_FRESH_TEMPORARY_FOLDER, } : {}),
    earlyWriteback: flush,
    ...((port.checkoutFetchLowSpeedLimitBytesPerSecond === undefined)
      ? {}
      : { fetchLowSpeedLimitBytesPerSecond: port.checkoutFetchLowSpeedLimitBytesPerSecond, }),
    preparation: plan.preparation,
    source: plan.source,
  },);
}

/**
 The one-script guest script for one chosen provider port, taking that port's
 fetch low-speed limit when it names a lower one for a machine behind the
 owner's own line.

 @param plan - local preflight of this run

 @param port - chosen provider port

 @returns the one-script guest script

 @example
 ```ts
 const script = scriptForPortOf({ plan, port: hyperVRunCommitPort });
 ```
 */
export function scriptForPortOf({
  plan,
  port,
}: {
  readonly plan: Pick<RunCommitPlan, 'commandWords' | 'preparation' | 'source'> & { readonly asNormalUser?: boolean; };
  readonly port: Pick<RunCommitPort, 'checkoutFetchLowSpeedLimitBytesPerSecond'>;
},): string {
  return runCommitScriptOf({
    asNormalUser: plan.asNormalUser === true,
    ...((port.checkoutFetchLowSpeedLimitBytesPerSecond === undefined)
      ? {}
      : { fetchLowSpeedLimitBytesPerSecond: port.checkoutFetchLowSpeedLimitBytesPerSecond, }),
    preparation: plan.preparation,
    source: plan.source,
    words: plan.commandWords,
  },);
}

/**
 The command phase script one chosen provider port runs: same as the plan's
 command script, flushing the guest disk only where the kept template needs it.

 @param plan - local preflight of this run

 @param port - chosen provider port

 @param templatePresent - whether a template stood before this run

 @returns the command phase script

 @example
 ```ts
 const script = commandScriptForPortOf({ plan, port: beamRunCommitPort, templatePresent: true });
 ```
 */
export function commandScriptForPortOf({
  plan,
  port,
  templatePresent,
}: {
  readonly plan: Pick<RunCommitPlan, 'commandWords'> & {
    readonly asNormalUser?: boolean;
    readonly gitConfigPath?: string;
    readonly home?: string;
    readonly repositoryDir?: string;
  };
  readonly port: RunCommitPort;
  readonly templatePresent: boolean;
},): string {
  return runCommitCommandScriptOf({
    asNormalUser: plan.asNormalUser === true,
    flush: runFlushesGuestDisk({
      port,
      templatePresent,
    },),
    ...(plan.gitConfigPath === undefined ? {} : { gitConfigPath: plan.gitConfigPath, }),
    ...(plan.home === undefined ? {} : { home: plan.home, }),
    ...(plan.repositoryDir === undefined ? {} : { repositoryDir: plan.repositoryDir, }),
    words: plan.commandWords,
  },);
}

//endregion Plan
