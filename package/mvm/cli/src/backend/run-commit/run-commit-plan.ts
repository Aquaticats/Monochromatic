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
import {
  ephemeralRunCommitMachineNameOf,
  worktreeMachineNameOf,
} from './run-commit-machine-name.ts';
import {
  resultTargetsOf,
  type RunCommitResultTarget,
} from './run-commit-results.ts';
import { runCommitPreparationScriptOf, } from './run-commit-toolchain.ts';
import { runCommitNeedsOf, } from './run-commit-work-needs.ts';
import { linesOfToolsLeftOut, } from './tools-left-out-of-a-run.ts';
import { readToolchainPins, } from './toolchain-pins.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';

/**
 Logger root of the mvm run-commit plan.
 */
const l = tagged({ tag: 'mvm', },);

//region Shapes

/**
 The parsed arguments one `run-commit` call carries.
 */
export type RunCommitArguments = {
  readonly name?: string;
  readonly location?: string;
  readonly prefix?: string;
  readonly quotaWaitSeconds?: number;
  readonly vcpus?: number;
  readonly memoryGiB?: number;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly pull?: readonly string[];
  readonly quietReport?: boolean;
  readonly words: readonly string[];
};

/**
 Inputs that produce the ordered provider attempts for one preflight.
 */
export type RunCommitAttemptsInput = {
  /**
   Records one offer that cannot run the job, with why it was passed over.
   */
  readonly notePassover: (reason: string,) => void;
  readonly plan: {
    readonly machineName: string;
    readonly templateName: string;
    readonly root: string;
  };
  readonly args: RunCommitArguments;
};

/**
 Everything the local preflight decides before a provider is chosen.
 */
export type RunCommitPlan = {
  /**
   Worktree root the run starts in.
   */
  readonly root: string;
  /**
   Pushed commit the guest checks out and its anonymous remote URL.
   */
  readonly source: CommitSource;
  /**
   Name of the worktree template and lock key.
   */
  readonly templateName: string;
  /**
   Ephemeral machine name this run uses.
   */
  readonly machineName: string;
  /**
   Named result files and their host paths.
   */
  readonly results: readonly RunCommitResultTarget[];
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
  readonly words: readonly string[];
};

//endregion Shapes

//region Plan

/**
 Reads the worktree preflight, derives both names and builds the guest script.

 @param args - parsed run-commit arguments

 @param root - worktree folder the run starts in

 @param validateName - validates one template or machine name for the chosen provider

 @returns the template name, machine name, result targets and guest script

 @throws Error when the worktree is dirty, the commit is unpushed, or a name is invalid

 @example
 ```ts
 const plan = await prepareRunCommitPlan({ args: { words: ['true'] }, root: process.cwd(), validateName: validateBeamName });
 ```
 */
export async function prepareRunCommitPlan({
  args,
  root,
  validateName,
}: {
  readonly args: RunCommitArguments;
  readonly root: string;
  readonly validateName: (name: string,) => void;
},): Promise<RunCommitPlan> {
  /**
   Named result files and the host paths they are copied to.
   */
  const results = resultTargetsOf(args.pull ?? [],);
  /**
   Worktree whose HEAD is run.
   */
  const source = await commitSourceOf({ root, },);
  /**
   Name of the worktree's persistent template and lock key.
   */
  const templateName = args.name ?? await worktreeMachineNameOf({
    root,
    ...(args.prefix === undefined ? {} : { prefix: args.prefix, }),
  },);
  validateName(templateName,);
  /**
   Ephemeral machine name this run uses, never reused.
   */
  const machineName = ephemeralRunCommitMachineNameOf(
    (args.prefix === undefined) ? {} : { prefix: args.prefix, },
  );
  validateName(machineName,);
  /**
   What the command line asks the guest preparation for.
   */
  const needs = await runCommitNeedsOf({
    root,
    words: args.words,
  },);
  for (const line of linesOfToolsLeftOut(needs,)) {
    tagged({
      l,
      tag: prepareRunCommitPlan.name,
    },)
      .info(line,);
  }
  /**
   Prepared toolchain lines, or none when the command needs no toolchain.
   */
  const preparationLines = await (async function toolchainLinesOf(): Promise<readonly string[]> {
    if ((!needs.needsToolchain) || (needs.lockRoot === undefined))
      return [];
    /**
     Pins and digest read from the worktree's lock file.
     */
    const {
      androidDigest,
      pins,
    } = await readToolchainPins({ root: needs.lockRoot, },);
    return await runCommitPreparationScriptOf({
      androidDigest,
      needsAndroidSdk: needs.needsAndroidSdk,
      needsWorkspace: needs.needsWorkspace,
      pins,
      root: needs.lockRoot,
    },);
  })();
  /**
   Guest script checking out that commit, preparing the toolchain and running the command line.
   */
  const script = runCommitScriptOf({
    preparation: preparationLines,
    source,
    words: args.words,
  },);
  return {
    commandScript: runCommitCommandScriptOf({ words: args.words, },),
    machineName,
    preparation: preparationLines,
    results,
    root,
    script,
    setupScript: runCommitSetupScriptOf({
      preparation: preparationLines,
      source,
    },),
    source,
    templateName,
    words: args.words,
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
  readonly plan: Pick<RunCommitPlan, 'preparation' | 'source'>;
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
    ...(snapshotTemplate ? { freshTemporary: RUN_COMMIT_FRESH_TEMPORARY_FOLDER, } : {}),
    earlyWriteback: flush,
    preparation: plan.preparation,
    source: plan.source,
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
  readonly plan: Pick<RunCommitPlan, 'words'> & {
    readonly home?: string;
    readonly repositoryDir?: string;
  };
  readonly port: RunCommitPort;
  readonly templatePresent: boolean;
},): string {
  return runCommitCommandScriptOf({
    flush: runFlushesGuestDisk({
      port,
      templatePresent,
    },),
    ...(plan.home === undefined ? {} : { home: plan.home, }),
    ...(plan.repositoryDir === undefined ? {} : { repositoryDir: plan.repositoryDir, }),
    words: plan.words,
  },);
}

//endregion Plan
