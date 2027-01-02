/**
 The provider port the provider-neutral `run-commit` core drives: one provider's
 template store, machine create, command streaming, file pull and destroy.

 The Beam backend, the Google Cloud backend and the virtual provider each
 implement this port, so the preflight, guest script, lock, teardown and exit
 status rules live once in {@link runCommitWithPorts}.

 @module
 */

import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { RentalKind, } from '../rental-kind.ts';
import type {
  CreatedMachine,
} from '../types.ts';
import type { GuestCommandOutcome, } from './connection-lost.ts';
import type { CommitSource, } from './commit-source.ts';
import type {
  MACHINE_STILL_STANDS,
  RunCommitMachineGoneReason,
} from './machine-gone.ts';

//region Shapes

/**
 What one provider is asked to create for one `run-commit` run.

 @example
 ```ts
 const request: RunCommitCreateRequest = { name: 'wt-e1a2b3c4', templateName: 'wt-0123456789ab', templatePresent: false };
 ```
 */
export type RunCommitCreateRequest = {
  /**
   Machine name without mvm's prefix.
   */
  readonly name: string;
  /**
   Worktree template name the machine may boot from.
   */
  readonly templateName: string;
  /**
   Whether the worktree template already exists on this provider.
   */
  readonly templatePresent: boolean;
  /**
   Fewest virtual CPUs the machine may have.
   */
  readonly vcpus?: number;
  /**
   Least memory the machine may have, in gibibytes.
   */
  readonly memoryGiB?: number;
  /**
   Least disk the machine may have, in gibibytes.
   */
  readonly diskGiB?: number;
  /**
   Needs the job declared that only some of the provider's machines meet.
   */
  readonly needs?: readonly VirtualMachineNeed[];
  /**
   Whether this run keeps no disk, snapshot or template of its own, so it
   starts from a fresh boot disk whatever template stands.
   */
  readonly keepNoDisk?: boolean;
  /**
   Words naming the worktree that made the machine, for the provider record.
   */
  readonly worktree?: string;
  /**
   Longest a quota wait may last, in seconds, or omitted for the provider's default.
   */
  readonly quotaWaitSeconds?: number;
  /**
   Whether only spot or only non-spot machines may be rented, or absent to let
   the provider keep its own order.
   */
  readonly rental?: RentalKind;
  /**
   Beam capacity tier pinned by an offer, when the virtual provider chose one.
   */
  readonly cpuTier?: 'performance' | 'shared' | 'spot';
  /**
   Zone or region an offer pinned.
   */
  readonly location?: string;
  /**
   Zone or region of the machine last taken away, to try after every other place.
   */
  readonly lostPlace?: string;
  /**
   Machine type an offer pinned.
   */
  readonly serverType?: string;
  /**
   Google Cloud provisioning model an offer pinned.
   */
  readonly provisioningModel?: 'SPOT' | 'STANDARD';
  /**
   AWS market pinned by an offer, when the virtual provider chose one.
   */
  readonly awsMarket?: 'on-demand' | 'spot';
};

/**
 What one provider port supplies to {@link runCommitWithPorts}.

 @example
 ```ts
 const port: RunCommitPort = beamRunCommitPort;
 ```
 */
export type RunCommitPort = {
  /**
   Concrete provider behind this port, for the answer.
   */
  readonly kind: string;
  /**
   Full provider machine name of one unprefixed name.
   */
  readonly fullNameOf: (name: string,) => string;
  /**
   Whether a create refusal says a machine of that name already stands, so
   another random name can be asked for.
   */
  readonly nameIsTaken?: (error: unknown,) => boolean;
  /**
   Validates one machine or template name for this provider.
   */
  readonly validateName: (name: string,) => void;
  /**
   Whether this port runs the caller's command as root, which
   `--as-normal-user` turns into the normal account.
   */
  readonly runsCommandsAsRoot?: boolean;
  /**
   Why `--as-normal-user` cannot work on this port, said in one sentence.
   */
  readonly normalUserRefusal?: string;
  /**
   Validates one template name for this provider, defaulting to {@link validateName}.
   */
  readonly validateTemplateName?: (name: string,) => void;
  /**
   Lists the worktree templates this provider holds.
   */
  readonly listTemplates: () => Promise<readonly string[]>;
  /**
   Saves the machine as the named worktree template.
   */
  readonly createTemplate: (input: {
    readonly machineName: string;
    readonly templateName: string;
    readonly templatePresent: boolean;
    /**
     Words naming the worktree, for a provider field that holds a description.
     */
    readonly worktree?: string;
    /**
     Aborted when the run is interrupted, before its machine is destroyed.
     */
    readonly signal?: AbortSignal;
  },) => Promise<void>;
  /**
   Whether the worktree template is saved from the state after setup and
   before the caller's command starts, through two streamed guest phases.
   Providers that omit it keep the one-script flow.
   */
  readonly templateBeforeCommand?: boolean;
  /**
   Whether a run saves its state only over a template that stood before it.
   The run then saves none before the command either, and does not take a save
   that was left out for a template that stands.
   */
  readonly keepsNoNewTemplate?: boolean;
  /**
   Why this port keeps no new template for this run, in plain words, or absent
   when it keeps one.
   */
  readonly noKeptTemplateReason?: string;
  /**
   Plain words saying how long a kept template stands until it goes, and how a
   person removes it sooner, or absent when this port keeps none.
   */
  readonly keptTemplateLifetimeOf?: (templateName: string,) => string;
  /**
   Why a template this run would keep was not kept, when the provider decided
   that without an error, or undefined when it kept it.
   */
  readonly templateNotKeptReason?: (machineName: string,) => { readonly reason?: string };
  /**
   Whether a machine made from the worktree template restores a snapshot of a
   running machine without booting, so its temporary folder is not emptied by
   boot and this run must give the command a fresh folder instead.
   */
  readonly templateIsSnapshotOfRunningMachine?: boolean;
  /**
   Whether createTemplate stages the template and destroyMachine publishes it
   only when templateSaved is true; a staged template never becomes visible
   from an interrupted or connection-lost run.
   */
  readonly templateIsStaged?: boolean;
  /**
   Whether each guest phase makes an exclusive start claim in the machine and
   the port may send an unstarted phase again without running it twice.
   */
  readonly claimsGuestPhaseStart?: boolean;
  /**
   Streams one guest command line and tells a command's own exit from a lost
   connection; when omitted, streamCommand answers only an exit status.
   */
  readonly streamCommandOutcome?: (input: {
    readonly name: string;
    readonly phase?: 'setup' | 'command' | 'single';
    readonly signal?: AbortSignal;
    readonly startClaimPath?: string;
    readonly words: readonly string[];
  },) => Promise<GuestCommandOutcome>;
  /**
   Removes the named worktree template, on providers that replace it by removing.
   */
  readonly removeTemplate: (input: {
    readonly templateName: string;
  },) => Promise<void>;
  /**
   Whether the template is the machine's own boot disk and is updated in place.
   */
  readonly templateIsTheMachineDisk?: boolean;
  /**
   Whether save publishes the template atomically under the same name, so the
   old template stays whole until the new one is renamed into place and the core
   must not remove it first.
   */
  readonly templateIsReplacedAtomically?: boolean;
  /**
   Whether the guest must flush its written pages to disk before the template
   is saved: a kept boot disk holds only flushed writes, while Beam's snapshot
   of a running machine also holds unflushed files.
   */
  readonly guestFlushesDiskBeforeTemplateSave?: boolean;
  /**
   Creates the ephemeral machine, optionally from the worktree template.
   */
  readonly createMachine: (request: RunCommitCreateRequest,) => Promise<CreatedMachine>;
  /**
   Streams one guest command line and answers its exit code.
   */
  readonly streamCommand: (input: {
    readonly name: string;
    readonly phase?: 'setup' | 'command' | 'single';
    readonly signal?: AbortSignal;
    readonly startClaimPath?: string;
    readonly words: readonly string[];
  },) => Promise<number>;
  /**
   Pushes one file into the machine, as `mvm push` does for this provider.
   */
  readonly pushFile?: (input: {
    readonly name: string;
    readonly hostPath: string;
    readonly guestPath: string;
  },) => Promise<string>;
  /**
   Pulls one file out of the machine.
   */
  readonly pullFile: (input: {
    readonly name: string;
    readonly guestPath: string;
  },) => Promise<Buffer>;
  /**
   Asks the provider whether the machine still exists after a named result
   file failed to come back, answering why it is gone when it is, and nothing
   while it stands or the provider cannot say. Absent for ports whose machines
   nobody takes away.
   */
  readonly machineGoneAfterPull?: (name: string,) => Promise<RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS>;
  /**
   Destroys the ephemeral machine and answers once the provider ended it or, where
   the provider accepts its end as its own operation, once the provider accepted
   that request, or throws.
   */
  readonly destroyMachine: (input: {
    readonly name: string;
    readonly templatePresent: boolean;
    readonly templateSaved: boolean;
  },) => Promise<void>;
  /**
   The sentence naming a machine a failed destroy may have left standing.
   */
  readonly mayStillStandSentence: (name: string,) => string;
  /**
   Whether one create failure may move the run to the next priced offer.
   */
  readonly isRecoverableCreateFailure: (error: unknown,) => boolean;
  /**
   Whether this port writes the run-owned provider record itself, so the core
   must not write a second one for it.
   */
  readonly recordsOwnMachine?: boolean;
  /**
   Whether this port itself removes a machine a killed run left on the next
   run of its worktree, so a run-owned record sweep would race it.
   */
  readonly removesLeftMachinesItself?: boolean;
  /**
   Path style the guest uses when resolving a relative result path and its
   caller-facing file name, posix when omitted.
   */
  readonly guestPathStyle?: 'posix' | 'windows';
  /**
   Folder inside the guest a relative result path starts in.
   */
  readonly guestCheckoutDir?: string;
  /**
   Whether the guest writes the run metrics file; false skips the metrics pull.
   */
  readonly writesGuestMetrics?: boolean;
  /**
   Bytes per second below which this machine's checkout fetch counts as
   stalled; omitted for a rented data-centre machine, whose script takes the
   rented GitHub-workflow value, and set to the lower value for a machine
   behind the owner's own line.
   */
  readonly checkoutFetchLowSpeedLimitBytesPerSecond?: number;
  /**
   Guest setup and command scripts this port builds itself instead of the
   shared POSIX scripts.
   */
  readonly guestScriptsOf?: (input: {
    readonly source: CommitSource;
    readonly words: readonly string[];
  },) => {
    readonly script: string;
    readonly setupScript: string;
    readonly commandScript: string;
  };
  /**
   Words that stream one guest script through this port's own interpreter.
   */
  readonly guestScriptWordsOf?: (script: string,) => readonly string[];
  /**
   Writes a guest script to a file of the machine, runs it from that file,
   and removes it afterwards; absent for ports that hand the script to the shell.
   */
  readonly scriptFile?: {
    /**
     Writes one script's text to a file only its user may read.
     */
    readonly write: (input: {
      readonly content: string;
      readonly guestPath: string;
      readonly name: string;
    },) => Promise<void>;
    /**
     Removes the script file, also after the script failed.
     */
    readonly remove: (input: {
      readonly guestPath: string;
      readonly name: string;
    },) => Promise<void>;
    /**
     Wraps the script text written to the file, when the port's stream needs it.
     */
    readonly textOf?: (script: string,) => string;
  };
};

/**
 One provider attempt, its create arguments and the line naming its answer.

 @example
 ```ts
 const attempt: RunCommitAttempt = { create: { vcpus: 4 }, port: beamRunCommitPort, provider: 'beam' };
 ```
 */
export type RunCommitAttempt = {
  /**
   Machine name the chain built for this place, or absent for the core to build.
   */
  readonly machineName?: string;
  /**
   Template name the chain built for this place, or absent for the core to build.
   */
  readonly templateName?: string;
  /**
   Caller's `--name` this place shortened, named in one log line when the template is kept.
   */
  readonly templateNameShortenedFrom?: string;
  /**
   Template name an older mvm gave this worktree, when one may stand there.
   */
  readonly legacyTemplateName?: string;
  /**
   Names a chain already made its machine under, so the core does not create it again.
   */
  readonly named?: {
    readonly created: CreatedMachine;
    readonly machineName: string;
    readonly templateName: string;
    readonly templatePresent: boolean;
  };
  /**
   Port to create and drive the machine through.
   */
  readonly port: RunCommitPort;
  /**
   Provider word named in the answer.
   */
  readonly provider: string;
  /**
   Create arguments beyond the name and template.
   */
  readonly create: Omit<RunCommitCreateRequest, 'name' | 'templateName' | 'templatePresent'>;
  /**
   Line naming the offer the answer prints when this attempt wins.
   */
  readonly answerLine?: string;
};

//endregion Shapes

//region Flush policy

/**
 Whether one chosen run flushes the guest's written pages before it saves a
 template. A run that keeps no template flushes nothing.

 @param port - chosen provider port

 @param templatePresent - whether a template stood before this run

 @returns whether a guest flush is needed before the template save

 @example
 ```ts
 const flush = runFlushesGuestDisk({ port: gcloudRunCommitPort, templatePresent: true });
 ```
 */
export function runFlushesGuestDisk({
  port,
  templatePresent,
}: {
  readonly port: RunCommitPort;
  readonly templatePresent: boolean;
},): boolean {
  /**
   Whether this run saves a template it or its provider keeps.
   */
  const keepsTemplate = templatePresent || (port.keepsNoNewTemplate !== true);
  return (port.guestFlushesDiskBeforeTemplateSave === true) && keepsTemplate;
}

//endregion Flush policy
