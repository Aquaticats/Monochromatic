/**
 The shapes the daily update's runner and its real effects share: what a command reports, the outside world the runner
 acts on, and what a group did.

 @module
 */

import type { HeldAtVersion, } from './daily-update-catalog-hold.ts';
import type { FileText, } from './daily-update-file-absence.ts';
import type { MergeTexts, } from './daily-update-merge-text.ts';
import type { PeerConflict, } from './daily-update-peer-conflict.ts';
import type { UpdateCommand, } from './daily-update-plan.ts';
import type { HeldTool, } from './daily-update-update-report.ts';

/**
 What a finished command reports.
 */
export type CommandOutcome = {
  /**
   Exit status; any nonzero value, including the one of a command that was stopped, is a failure.
   */
  readonly exitCode: number;
  /**
   Whether the command was stopped for running past its time bound.
   */
  readonly timedOut: boolean;
  /**
   Last lines of the command's output, for the notification.
   */
  readonly outputTail: string;
  /**
   The last part of the command's output kept for reading it, which is longer than the tail a notification shows so a
   package manager's whole diagnostic block can be read out of it. It holds both streams together, which is what a
   diagnostic a package manager writes to standard error needs, and a report a command prints is read from
   `outputScanStandardOutput` instead.
   */
  readonly outputScan: string;
  /**
   The last part of the command's standard output kept for reading it, as wide as `outputScan` and never holding a word
   of standard error.

   A command's report goes to standard output (`notices::report` in `package/chromapm/cli/src/notices.rs`), while a task
   runner writes the lines it says about the task around it, the echoed command and its sentence that the task failed, to
   standard error: a report read is read from here, so those lines are never taken for lines of it.
   */
  readonly outputScanStandardOutput: string;
};

/**
 The tools one command of a step held apart, with the lines of its report the run could not read.
 */
export type HeldTools = {
  /**
   The command that held them, as the run logs it.
   */
  readonly commandLabel: string;
  /**
   The tools it held, in the order its report named them.
   */
  readonly tools: readonly HeldTool[];
  /**
   Lines of its report this run could not read, empty when it read all of them.
   */
  readonly unread: readonly string[];
};

/**
 One daily update step that failed on a command, with what its issue names.
 */
export type FailedStep = {
  /**
   The group whose step failed.
   */
  readonly groupName: string;
  /**
   The failed step's name.
   */
  readonly stepName: string;
  /**
   The command that failed, as the run logs it.
   */
  readonly commandLabel: string;
  /**
   Exit status the command ended with.
   */
  readonly exitCode: number;
  /**
   Whether the command was stopped for running past its time bound.
   */
  readonly timedOut: boolean;
  /**
   Last lines of the command's output, bounded.
   */
  readonly outputTail: string;
};

/**
 What one command of a group's step did, and what it held apart.
 */
export type CommandRun = {
  /**
   The problem the owner reads, empty when the command succeeded and nothing failed.
   */
  readonly problem: string;
  /**
   The command and outcome that failed, absent when the command succeeded.
   */
  readonly failure?: {
    readonly command: UpdateCommand;
    readonly outcome: CommandOutcome;
  };
  /**
   The family this command held back, when a peer conflict had it put one back and the command then went through; a
   retry that is refused too is a failure and leaves this absent.
   */
  readonly hold?: {
    /**
     The packages put back, with the version each was kept at.
     */
    readonly held: readonly HeldAtVersion[];
    /**
     The sentence the owner reads, which the journal, the notification and the commit all carry.
     */
    readonly sentence: string;
    /**
     What pnpm printed, which the record keeps so a person can read the whole of it later; absent for a hold that a
     patch entry's exact version made before pnpm ran.
     */
    readonly conflict?: PeerConflict;
  };
  /**
   Sentences the owner reads about a tool or a family this command held, which fail nothing.
   */
  readonly told?: readonly string[];
  /**
   What this command held apart, absent when it held nothing.
   */
  readonly held?: readonly HeldTools[];
  /**
   Whether a command of the step that lays the dependency tree down had started before the step ended, so the machine's
   install may name a lock the files a restore writes back do not. Absent when no such command ran.
   */
  readonly installed?: boolean;
};

/**
 One commit that landed on the branch during the daily update's run, not made by the update.
 */
export type LandedCommit = {
  /**
   Full commit object name.
   */
  readonly commit: string;
  /**
   Commit subject line.
   */
  readonly subject: string;
};

/**
 The outside world the runner acts on.
 */
export type DailyUpdateEffects = {
  /**
   Runs one command in the repository and waits for it, within its own time bound.
   */
  readonly runCommand: (command: UpdateCommand,) => Promise<CommandOutcome>;
  /**
   Repository-relative paths of tracked files whose contents differ from `HEAD`, plus untracked files.
   */
  readonly dirtyPaths: () => Promise<readonly string[]>;
  /**
   Repository-relative paths of every tracked file.
   */
  readonly trackedPaths: () => Promise<readonly string[]>;
  /**
   Reads a file's text; the argument is an absolute path. A file that is not there is a state, not a failure: the answer
   is `FILE_NOT_THERE`, and only a file that exists but cannot be read rejects.
   */
  readonly readText: (absolutePath: string,) => Promise<FileText>;
  /**
   Replaces a file's text.
   */
  readonly writeText: (request: {
    readonly absolutePath: string;
    readonly text: string
  },) => Promise<void>;
  /**
   Removes a file, putting back the state of a file that was not there before the group began. A file that is already
   absent is not an error.
   */
  readonly removeFile: (absolutePath: string,) => Promise<void>;
  /**
   Commits exactly the given repository-relative paths; rejects when the commit fails.
   */
  readonly commit: (request: {
    readonly message: string;
    readonly paths: readonly string[]
  },) => Promise<void>;
  /**
   Commit `HEAD` names now, as a full object name.
   */
  readonly headCommit: () => Promise<string>;
  /**
   Reads a repository-relative path's text at a commit, or `FILE_NOT_THERE` when the commit does not carry it.
   */
  readonly textAtCommit?: (request: {
    readonly commit: string;
    readonly path: string
  },) => Promise<FileText>;
  /**
   Makes one text of a base, the branch's head and the update's work in a three-way merge.
   */
  readonly mergeTexts?: MergeTexts;
  /**
   Lists the commits `HEAD` carries beyond a commit, newest first, so a report can name what landed during the run.
   */
  readonly commitsLandedSince?: (startHead: string,) => Promise<readonly LandedCommit[]>;
  /**
   Tells the owner something, on the desktop and in the journal.
   */
  readonly notify: (request: {
    readonly title: string;
    readonly body: string
  },) => Promise<void>;
  /**
   Writes one line to the journal.
   */
  readonly log: (line: string,) => void;
  /**
   Absolute path of the repository.
   */
  readonly repository: string;
};

/**
 What one group did.
 */
export type GroupReport = {
  /**
   Group name.
   */
  readonly name: string;
  /**
   What came of the group: `landed` (committed), `unchanged` (nothing moved), `failed` or `skipped` (files were dirty).
   */
  readonly outcome: 'failed' | 'landed' | 'skipped' | 'unchanged';
  /**
   Repository-relative paths committed, empty unless the outcome is `landed`.
   */
  readonly committed: readonly string[];
  /**
   The commit the group made, empty unless the outcome is `landed`.
   */
  readonly commit: string;
  /**
   Plain-language problems the owner is told about, empty when nothing went wrong.
   */
  readonly problems: readonly string[];
  /**
   The tools the group's steps held apart, one entry per command that held any; the tracker keeps the first night of
   each, and a night that holds nothing leaves no trace here.
   */
  readonly heldTools: readonly HeldTools[];
  /**
   Every step of the group that failed on a command, in the order the steps ran.
   */
  readonly failedSteps: readonly FailedStep[];
};
