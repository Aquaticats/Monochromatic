/**
 Shapes of what the daily update reads from GitHub's push checks and reports from them.

 The update builds and tests no package on this computer: GitHub's push checks run on the push of each commit to `main`,
 and a later run of the update reads what they recorded.

 @module
 */

import type { CheckState, } from './daily-update-check-state.ts';
import type { LandedCommit, } from './daily-update-run-types.ts';

/**
 The push checks the update reads: each one keeps, in its record step, the packages it found red.
 */
export type GithubCheckId = 'oxlint-packages' | 'package-tests' | 'rust-lint';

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
  /**
   Whether the answer is binary and must be returned as bytes.
   */
  readonly binary?: boolean;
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
   Standard output as bytes, when the call asked for a binary answer.
   */
  readonly stdoutBytes?: Uint8Array;
  /**
   Standard error.
   */
  readonly stderr: string;
};

/**
 The outside world the report of GitHub's checks acts on, beside the effects of the update itself.
 No member runs a package's task.
 */
export type CheckEffects = {
  /**
   Text of a repository file at a commit; the empty string when the file does not exist there.
   */
  readonly fileAt: (request: {
    readonly commit: string;
    readonly path: string
  },) => Promise<string>;
  /**
   Whether one commit is in the history of another, or is that commit.
   */
  readonly isAncestor: (request: {
    readonly ancestor: string;
    readonly descendant: string
  },) => Promise<boolean>;
  /**
   The commits one commit's history holds that another's does not, newest first.
   */
  readonly commitsBetween: (request: {
    readonly from: string;
    readonly to: string
  },) => Promise<readonly LandedCommit[]>;
  /**
   Every repository-relative path two commits differ in.
   */
  readonly changedPathsBetween: (request: {
    readonly from: string;
    readonly to: string
  },) => Promise<readonly string[]>;
  /**
   Every repository-relative path one commit changed against its parent.
   */
  readonly changedPathsOfCommit: (request: {
    readonly commit: string
  },) => Promise<readonly string[]>;
  /**
   Folder the temporary artifact download is extracted into.
   */
  readonly temporaryRoot: string;
  /**
   What an earlier run recorded as waiting for GitHub.
   */
  readonly readCheckState: () => Promise<CheckState>;
  /**
   Replaces the record by renaming a fresh file into place.
   */
  readonly writeCheckState: (state: Extract<CheckState, { readonly kind: 'present' }>,) => Promise<void>;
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
 One package one check of GitHub's found red.
 */
export type RedPackage = {
  /**
   The check.
   */
  readonly check: GithubCheckId;
  /**
   Repository-relative package folder.
   */
  readonly package: string;
};

/**
 What the run found on GitHub.
 */
export type CheckReport = {
  /**
   Packages an issue was written for: they turned red after the update's commits.
   */
  readonly newlyRed: readonly RedPackage[];
  /**
   Checks with no result that includes the commits an earlier run made.
   */
  readonly unsettled: readonly GithubCheckId[];
  /**
   What came of publishing the issues.
   */
  readonly outcomes: readonly PublishOutcome[];
  /**
   Where the checks ran and what their newest results say, for the journal and the notification.
   */
  readonly notice: string;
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
