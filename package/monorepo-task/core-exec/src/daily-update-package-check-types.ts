/**
 The shapes of the daily update's package checks: what a check is, what it found, what an issue says, and the outside
 world the checks act on.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import type { CheckState, } from './daily-update-check-state.ts';
import type { ManifestFile, } from './ci-push-checks-manifests.ts';

/**
 The kind of package a check covers, which decides the task, the time bound and how many run side by side.
 */
export type CheckKind = 'rust' | 'typescript';

/**
 One Pants target as the task listing reads it, reduced to what the checks are found by: its task name, the command it
 runs and the other tasks it depends on.
 */
export type ListedTask = {
  /**
   Full task name, for example `//package/git-policy/cli.fuzz:lint:types`.
   */
  readonly name: string;
  /**
   What the target runs, from its runnable and arguments joined together; empty for a target that names none.
   */
  readonly command: string;
  /**
   Task references of the other package targets this target depends on, each in the same task-name form as `name`.
   */
  readonly dependencies?: readonly string[];
};

/**
 One check of one package, run through the package's own Pants target.
 */
export type PackageCheck = {
  /**
   Repository-relative package directory, for example `package/music-player/desktop-app`.
   */
  readonly package: string;
  /**
   Kind of package.
   */
  readonly kind: CheckKind;
  /**
   Task name of the package's check, for example `lint:clippy`.
   */
  readonly task: string;
  /**
   Longest the task may run before it is stopped, in milliseconds, which also bounds the build that runs before it.
   */
  readonly timeoutMs: number;
  /**
   The original packages a fork test package compares its fork with that moved in this update; present only on a unit
   test suite the update runs because one of them moved.
   */
  readonly originalPackages?: readonly string[];
  /**
   The build that runs before this check, with why it runs; absent when the check reads no file its package builds.
   */
  readonly build?: {
    /**
     Name of the task that builds what the check reads, for example `build`.
     */
    readonly task: string;
    /**
     What the check reads that only a build writes, which is why the build runs.
     */
    readonly reason: string;
    /**
     The package's own task that runs that build and then this check, read from its task listing; absent when the package
     declares none, and then the build and the check run as two commands.
     */
    readonly combinedTask?: string;
  };
};

/**
 How a check ended: `passed`, `failed` (a nonzero exit before the time bound), `timed-out` (stopped at the time bound,
 which says nothing about the package unless it printed an error first), `build-failed` (the build the check runs before
 itself failed, so the check never ran; only a check whose package declares no combined task can end this way), or
 `not-run` (the pass ran out of time before it started, or it could not start).
 */
export type CheckStatus = 'build-failed' | 'failed' | 'not-run' | 'passed' | 'timed-out';

/**
 How the build a check runs before itself ended.
 */
export type CheckBuildOutcome = 'built' | 'failed' | 'timed-out';

/**
 What a build a check runs before itself did, which a person reads to tell a build that failed from a check that
 failed.

 A check whose package declares the combined task reports none of this: the one command it runs builds and then type
 checks, so a nonzero exit of it says that one of the two failed and never which one.
 */
export type CheckBuild = {
  /**
   The command, as a person types it at the repository root.
   */
  readonly command: string;
  /**
   How it ended.
   */
  readonly outcome: CheckBuildOutcome;
  /**
   Seconds it ran.
   */
  readonly seconds: number;
  /**
   The first error the build printed, absent when no line of its output starts one.
   */
  readonly firstError?: FirstError;
  /**
   A tooling or store failure line the build command printed, absent when the tooling did not fail.
   */
  readonly toolFailure?: string;
};

/**
 The first error a failed check printed.
 */
export type FirstError = {
  /**
   Compiler error code such as `E0433` or `TS2307`, empty when the error carries none.
   */
  readonly code: string;
  /**
   The error's message without its code.
   */
  readonly message: string;
  /**
   The error's line and the lines that continue it, up to the next blank line.
   */
  readonly excerpt: string;
};

/**
 What one check did in one pass.
 */
export type CheckResult = {
  /**
   The check.
   */
  readonly check: PackageCheck;
  /**
   How it ended.
   */
  readonly status: CheckStatus;
  /**
   Seconds it ran.
   */
  readonly seconds: number;
  /**
   The first error a failed check printed, and the first error a check printed before its time bound stopped it; absent
   for a pass, for a check that never ran, and for a failure or a stop that printed none.
   */
  readonly firstError?: FirstError;
  /**
   The bounded last lines of the check's own output, absent when the command was given no output tail.
   */
  readonly outputTail?: string;
  /**
   The build that ran before this check, absent when the check reads no file its package builds.
   */
  readonly build?: CheckBuild;
  /**
   A tooling or store failure line the command printed, absent when the tooling did not fail.
   */
  readonly toolFailure?: string;
  /**
   Whether the command printed any output of its own, which a failure without a recognized error line still needs to
   count as a diagnostic; absent when the result was not made by the real command runner.
   */
  readonly printedOutput?: boolean;
};

/**
 What a finished check command reports.
 */
export type CheckOutcome = {
  /**
   Exit status; nonzero for a failure or a stop.
   */
  readonly exitCode: number;
  /**
   Whether the command was stopped for running past its time bound.
   */
  readonly timedOut: boolean;
  /**
   Seconds it ran.
   */
  readonly seconds: number;
  /**
   The first error the check printed, absent when no line of its output starts one.
   */
  readonly firstError?: FirstError;
  /**
   The bounded last lines of the command's own output, kept so a failure without a recognised error line still names
   what it printed.
   */
  readonly outputTail?: string;
  /**
   The build that ran before this command, absent when the command is no check of a package that needs one.
   */
  readonly build?: CheckBuild;
  /**
   A tooling or store failure line the command printed, absent when the tooling did not fail.
   */
  readonly toolFailure?: string;
  /**
   Whether the command printed any output of its own.
   */
  readonly printedOutput?: boolean;
};

/**
 What comparing the pass before the update with the pass after it says about a check.
 */
export type CheckVerdict = 'already-red' | 'newly-red' | 'recovered' | 'still-green' | 'unknown';

/**
 One check compared across the update.
 */
export type CheckComparison = {
  /**
   The check.
   */
  readonly check: PackageCheck;
  /**
   What the comparison says.
   */
  readonly verdict: CheckVerdict;
  /**
   Why the verdict is `unknown`, otherwise a short statement of what was seen.
   */
  readonly reason: string;
  /**
   Result before the update, absent when the check did not exist then.
   */
  readonly before?: CheckResult;
  /**
   Result after the update.
   */
  readonly after: CheckResult;
};

/**
 One locked version that moved.
 */
export type LockMove = {
  /**
   Crate, package or tool name.
   */
  readonly name: string;
  /**
   Version before, empty when the name is new.
   */
  readonly from: string;
  /**
   Version after, empty when the name is gone.
   */
  readonly to: string;
};

/**
 The moves found in one lock.
 */
export type MoveSource = {
  /**
   Which lock, for example `package/a/b/Cargo.lock`.
   */
  readonly source: string;
  /**
   Moves in that lock.
   */
  readonly moves: readonly LockMove[];
};

/**
 An issue ready to be opened, or kept for a later run.
 */
export type RenderedIssue = {
  /**
   Hidden line that names the package, the check and the cause, which later runs search for.
   */
  readonly marker: string;
  /**
   Issue title.
   */
  readonly title: string;
  /**
   Issue body, ending with the marker.
   */
  readonly body: string;
  /**
   Text of the comment that stands in for the issue when an open one has the same marker.
   */
  readonly comment: string;
  /**
   Labels, from `doc/agent/triage-labels.md`.
   */
  readonly labels: readonly string[];
};

/**
 A call to `gh`.
 */
export type GhRequest = {
  /**
   Arguments after `gh`; never a token or a body.
   */
  readonly args: readonly string[];
  /**
   Text sent on standard input, empty when none.
   */
  readonly stdin: string;
};

/**
 What `gh` answered.
 */
export type GhResult = {
  /**
   Exit status.
   */
  readonly exitCode: number;
  /**
   Standard output.
   */
  readonly stdout: string;
  /**
   Standard error.
   */
  readonly stderr: string;
};

/**
 One TypeScript file of a package, by repository-relative path, with its text.
 */
export type PackageSourceFile = {
  /**
   Repository-relative path of the file.
   */
  readonly path: string;
  /**
   Text of the file.
   */
  readonly text: string;
};

/**
 A package's own declaration and TypeScript files, which decide whether its check reads a file the package builds.
 */
export type PackageSources = {
  /**
   Text of the package's `package.json`, empty when it holds none.
   */
  readonly declaration: string;
  /**
   Repository-relative path of the package's declaration, present when it was read from a package folder.
   */
  readonly declarationPath?: string;
  /**
   Each of the package's own TypeScript files.
   */
  readonly sources: readonly PackageSourceFile[];
};

/**
 The outside world the package checks act on, beside the effects of the update itself.
 */
export type CheckEffects = {
  /**
   Every check and build target of every package, as the Pants target listing reads them (`//package/x/y:task`).
   */
  readonly listTasks: () => Promise<readonly ListedTask[]>;
  /**
   A package's own declaration and TypeScript files, read to decide whether its check reads a file it builds.
   */
  readonly readPackage: (directory: string,) => Promise<PackageSources>;
  /**
   A package's own `package.json` text, empty when it holds none; read to find the packages that compare a fork with its
   original.
   */
  readonly readDeclaration: (directory: string,) => Promise<string>;
  /**
   Runs one check within its time bound and reports how it ended.
   */
  readonly runCheck: (check: PackageCheck,) => Promise<CheckOutcome>;
  /**
   Text of a repository file at a commit; the empty string when the file does not exist there.
   */
  readonly fileAt: (request: {
    readonly commit: string;
    readonly path: string
  },) => Promise<string>;
  /**
   Repository-relative paths that differ between two commits, from the update's own commits.
   */
  readonly changedPaths: (request: {
    readonly before: string;
    readonly after: string
  },) => Promise<readonly string[]>;
  /**
   Every workspace and crate manifest one commit's tree holds, with its text, for the workspace dependency graph.
   */
  readonly manifestsAt: (commit: string,) => Promise<readonly ManifestFile[]>;
  /**
   The packages that failed in earlier runs and the time of the last full Rust pass.
   */
  readonly readCheckState: () => Promise<CheckState>;
  /**
   Replaces the check state by renaming a fresh file into place.
   */
  readonly writeCheckState: (state: {
    readonly failedPackages: readonly string[];
    readonly lastFullRustPassAt: string;
  },) => Promise<void>;
  /**
   Milliseconds since the Unix epoch, for the wall-clock time kept with the state.
   */
  readonly wallNow: () => number;
  /**
   Runs `gh` within its time bound; rejects when it cannot start.
   */
  readonly gh: (request: GhRequest,) => Promise<GhResult>;
  /**
   Issues an earlier run could not publish.
   */
  readonly readPendingIssues: () => Promise<readonly RenderedIssue[]>;
  /**
   Replaces the list of issues waiting to be published.
   */
  readonly writePendingIssues: (issues: readonly RenderedIssue[],) => Promise<void>;
  /**
   Milliseconds on a clock that never goes backwards.
   */
  readonly now: () => number;
};

/**
 What publishing one issue came to.
 */
export type PublishOutcome = {
  /**
   The issue.
   */
  readonly issue: RenderedIssue;
  /**
   `created`, `commented` (an open issue had the same marker), or `failed`.
   */
  readonly action: 'commented' | 'created' | 'failed';
  /**
   Number of the issue created or commented on, absent for a failure or when `gh` printed no address.
   */
  readonly issueNumber?: number;
  /**
   Web address of the issue `gh` created, absent for a comment, a failure, or when `gh` printed none.
   */
  readonly address?: string;
  /**
   Why it failed, empty otherwise.
   */
  readonly reason: string;
};

/**
 One check the run selected, with the plain reasons it was selected.
 */
export type SelectedCheckReport = {
  /**
   Repository-relative package directory.
   */
  readonly package: string;
  /**
   Task name of the check.
   */
  readonly task: string;
  /**
   Kind of check.
   */
  readonly kind: CheckKind;
  /**
   Plain reasons the check was selected.
   */
  readonly reasons: readonly string[];
};

/**
 One check the run skipped, with the plain reason it was skipped.
 */
export type SkippedCheckReport = {
  /**
   Repository-relative package directory.
   */
  readonly package: string;
  /**
   Task name of the check.
   */
  readonly task: string;
  /**
   Plain reason the check was skipped.
   */
  readonly reason: string;
};

/**
 What the package checks found, after the update.
 */
export type CheckReport = {
  /**
   Whether the second pass ran: it runs when at least one check is selected.
   */
  readonly ran: boolean;
  /**
   Whether the run selected every check to rebuild a missing or unreadable state.
   */
  readonly fullPass: boolean;
  /**
   The checks the run selected, with why each was selected.
   */
  readonly selected: readonly SelectedCheckReport[];
  /**
   The checks the run skipped, with why each was skipped.
   */
  readonly skipped: readonly SkippedCheckReport[];
  /**
   Whether this run ran every Rust check because the weekly full Rust pass was due.
   */
  readonly rustFullPass: boolean;
  /**
   ISO 8601 time of the last full Rust pass before this run, empty when none was recorded.
   */
  readonly lastFullRustPassAtBefore: string;
  /**
   ISO 8601 time of the last full Rust pass the run keeps with the state.
   */
  readonly lastFullRustPassAt: string;
  /**
   The plain-language notice telling what the run selected and skipped and when the last full Rust pass ran.
   */
  readonly notice: string;
  /**
   Every check compared across the update.
   */
  readonly comparisons: readonly CheckComparison[];
  /**
   Checks that passed before the update and fail after it.
   */
  readonly newlyRed: readonly CheckComparison[];
  /**
   Checks that failed before the update and still fail.
   */
  readonly alreadyRed: readonly CheckComparison[];
  /**
   Checks whose result is not a clear pass or fail on one side.
   */
  readonly unknown: readonly CheckComparison[];
  /**
   Checks that failed before the update and pass after it.
   */
  readonly recovered: readonly CheckComparison[];
  /**
   What came of publishing the issues for the newly red checks.
   */
  readonly outcomes: readonly PublishOutcome[];
};

/**
 What is taken before the update and read after it.
 */
export type BeforeUpdate = {
  /**
   Commit the repository was at.
   */
  readonly headBefore: string;
  /**
   Texts of the files outside the repository that the update may change, by absolute path.
   */
  readonly externalBefore: ReadonlyMap<string, string>;
  /**
   The checks.
   */
  readonly checks: readonly PackageCheck[];
  /**
   Packages whose task listing declares a unit test suite, read for forks that compare with a moved original.
   */
  readonly unitTestPackages: readonly string[];
  /**
   Packages whose task listing declares `lint:oxlint`, run when the update moves the linter.
   */
  readonly oxlintPackages: readonly string[];
  /**
   Text of `pnpm-lock.yaml` before the update, compared with its text after the update for originals that moved.
   */
  readonly pnpmLockBefore: string;
  /**
   The check state read before the update: the failed packages and the time of the last full Rust pass.
   */
  readonly checkState: CheckState;
};

/**
 What a step that may fail came to: it failed, or it returned a value.
 */
export type Attempt<Value,> =
  | {
    readonly failed: false;
    readonly value: Value
  }
    | { readonly failed: true; };
