/**
 The shapes the daily update's check fixture takes, records and hands back.

 @module
 */

import type {
  CheckEffects,
  CheckOutcome,
  DailyUpdateEffects,
  GhRequest,
  GhResult,
  PackageCheck,
  RenderedIssue,
} from '../dist/final/node/testing.mjs';
import type {
  ScriptedCheck,
  ScriptedCheckRun as FixtureCheckRun,
} from './daily-update-checks-fixture-script.ts';

/**
 The state a fixture starts with, before the update.
 */
export type FixtureCheckState =
  | {
    /**
     The packages whose checks failed in an earlier run.
     */
    readonly failedPackages: readonly string[];
    /**
     ISO 8601 time of the last full Rust pass.
     */
    readonly lastFullRustPassAt: string;
  }
    | 'missing'
    | 'unreadable';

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
   Package checks that ran, in order, each with the pass it ran in.
   */
  readonly checksRun: FixtureCheckRun[];
  /**
   Requests the stand-in `gh` received.
   */
  readonly ghCalls: GhRequest[];
  /**
   Pending issues the run persisted.
   */
  pending: readonly RenderedIssue[];
  /**
   Most package checks that were running at one moment.
   */
  maximumInFlight: number;
  /**
   Texts of tracked files at past commits: commit id, then repository-relative path.
   */
  readonly history: Map<string, ReadonlyMap<string, string>>;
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
   Checks the repository offers, as task names `//package/x/y:task`, with how each behaves.
   */
  readonly checks: Readonly<Record<string, ScriptedCheck>>;
  /**
   What each listed task runs, by task name; a task left out names no command, so its check takes its kind from the
   task's name, as every check did before the kind came from the command.
   */
  readonly commands?: Readonly<Record<string, string>>;
  /**
   Task dependencies of each listed task, by task name; a task left out depends on nothing.
   */
  readonly dependencies?: Readonly<Record<string, readonly string[]>>;
  /**
   File edits per update command label.
   */
  readonly edits?: Readonly<Record<string, Readonly<Record<string, string>>>>;
  /**
   Answers of the stand-in `gh`; the default answers an empty issue list and a created issue.
   */
  readonly gh?: (request: GhRequest,) => GhResult;
  /**
   Issues left pending by an earlier run.
   */
  readonly pending?: readonly RenderedIssue[];
  /**
   Whether listing the checks throws.
   */
  readonly listingFails?: boolean;
  /**
   Repository-relative paths that already have uncommitted changes when the run starts.
   */
  readonly dirty?: readonly string[];
  /**
   How a check is run, standing in for the package's own task; the fixture's scripted answer when absent.
   */
  readonly runCheck?: (check: PackageCheck,) => Promise<CheckOutcome>;
  /**
   The check state the run starts with; missing when absent.
   */
  readonly checkState?: FixtureCheckState;
  /**
   ISO 8601 wall-clock time the run reads; fixed when absent.
   */
  readonly wallNow?: string;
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
   Effects of the package checks.
   */
  readonly checkEffects: CheckEffects;
  /**
   What the effects recorded.
   */
  readonly world: FixtureWorld;
};
