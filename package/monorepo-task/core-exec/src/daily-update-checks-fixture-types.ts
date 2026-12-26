/**
 The shapes the daily update's fixture takes, records and hands back.

 @module
 */

import type {
  CheckEffects,
  CheckState,
  DailyUpdateEffects,
  GhRequest,
  GhResult,
  RenderedIssue,
} from '../dist/final/node/testing.mjs';

/**
 The answer of a scripted `gh api` callback that leaves the call to the fixture's own answer.
 */
export const NOT_SCRIPTED_ANSWER: unique symbol = Symbol('the test did not script this gh api answer');

/**
 One push run of `push-checks.yml` as the stand-in `gh` answers it.
 */
export type FixtureRun = {
  /**
   Commit the run was started for.
   */
  readonly commit: string;
  /**
   Names of the record steps its jobs hold, each succeeded.
   */
  readonly records: readonly string[];
  /**
   The log of its jobs.
   */
  readonly log?: string;
};

/**
 A commit made by the fixture, with the paths it holds.
 */
export type FixtureCommit = {
  /**
   Commit id.
   */
  readonly id: string;
  /**
   Commit message.
   */
  readonly message: string;
  /**
   Repository-relative paths committed.
   */
  readonly paths: readonly string[];
};

/**
 A notification the fixture received.
 */
export type FixtureNotification = {
  /**
   Title.
   */
  readonly title: string;
  /**
   Body.
   */
  readonly body: string;
};

/**
 What the fixture recorded.
 */
export type FixtureWorld = {
  /**
   Labels of the update commands that ran, in order.
   */
  readonly ran: string[];
  /**
   File texts by absolute path.
   */
  readonly files: Map<string, string>;
  /**
   Commits made.
   */
  readonly commits: FixtureCommit[];
  /**
   Notifications sent.
   */
  readonly notifications: FixtureNotification[];
  /**
   Lines written to the pretend journal.
   */
  readonly logs: string[];
  /**
   Requests the stand-in `gh` received.
   */
  readonly ghCalls: GhRequest[];
  /**
   The `gh api` reads the report made, kept apart from the issue calls.
   */
  readonly apiCalls: GhRequest[];
  /**
   Pending issues the run persisted.
   */
  pending: readonly RenderedIssue[];
  /**
   The check state as it was last written, or as the run found it.
   */
  checkState: CheckState;
  /**
   Texts of tracked files at past commits: commit id, then repository-relative path.
   */
  readonly history: Map<string, ReadonlyMap<string, string>>;
  /**
   The commit the repository is at.
   */
  head: string;
};

/**
 Options of the fixture.
 */
export type FixtureOptions = {
  /**
   Tracked file texts by repository-relative path.
   */
  readonly tracked: Readonly<Record<string, string>>;
  /**
   File edits per update command label.
   */
  readonly edits?: Readonly<Record<string, Readonly<Record<string, string>>>>;
  /**
   Answers of the stand-in `gh` to calls other than `gh api`; the default answers like a repository with no open issues.
   */
  readonly gh?: (
    request: GhRequest,
    world?: FixtureWorld,
  ) => GhResult | Promise<GhResult>;
  /**
   Scripted answers to `gh api` calls, by request; the default answers the push-check store from `runs`.
   */
  readonly api?: (
    request: GhRequest,
    world: FixtureWorld,
  ) => GhResult | typeof NOT_SCRIPTED_ANSWER;
  /**
   Folder the temporary artifact download is extracted into.
   */
  readonly temporaryRoot?: string;
  /**
   Push runs the stand-in `gh api` answers, newest first; none when absent.
   */
  readonly runs?: readonly FixtureRun[];
  /**
   What every `gh api` call is refused with; none are refused when absent.
   */
  readonly apiRefusal?: string;
  /**
   Commits that are in history before the run, oldest first, after `c0`.
   */
  readonly earlierCommits?: readonly string[];
  /**
   Issues left pending by an earlier run.
   */
  readonly pending?: readonly RenderedIssue[];
  /**
   Repository-relative paths that already have uncommitted changes when the run starts.
   */
  readonly dirty?: readonly string[];
  /**
   The check state the run starts with; missing when absent.
   */
  readonly checkState?: CheckState;
};

/**
 What the fixture hands to a test.
 */
export type Fixture = {
  /**
   Effects of the update.
   */
  readonly effects: DailyUpdateEffects;
  /**
   Effects of the report of GitHub's checks.
   */
  readonly checkEffects: CheckEffects;
  /**
   What the effects recorded.
   */
  readonly world: FixtureWorld;
};
