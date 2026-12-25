/**
 Controls for the daily update reading what GitHub's push checks say instead of building or testing any package: which
 red packages get an issue, which wait, and what the owner is told.

 Every effect is a scripted stand-in, so no test touches the network, git, the desktop or the real `gh`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type CheckState,
  dailyUpdateGroups,
  decodeCheckState,
  encodeCheckState,
  FETCH_RUST_DEPENDENCIES_PROGRAM,
  type GhRequest,
  type GhResult,
  packageLinesOf,
  rerunCommand,
  runUpdateWithChecks,
  WHERE_CHECKS_RUN,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
  type FixtureRun,
} from './daily-update-checks-fixture.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';

//region The nights

/**
 A package the night's update breaks.
 */
const BROKEN = 'package/a/broken';

/**
 A package that was red before the update.
 */
const OLD_RED = 'package/c/old';

/**
 The commit the earlier update made, after `c0`.
 */
const UPDATED = 'u1';

/**
 The lock before and after the earlier update.
 */
function cargoLock(version: string,): string {
  return `[[package]]\nname = "zbus"\nversion = "${version}"\n`;
}

/**
 The record steps of a run of the three checks.

 @param rust - the red crates of the Rust lint record

 @param types - the red packages of the package tests record

 @param oxlint - the red packages of the Oxlint record

 @returns the step names
 */
function records({
  rust = 'state=0',
  types = 'state=0',
  oxlint = 'state=0',
}: {
  readonly rust?: string;
  readonly types?: string;
  readonly oxlint?: string;
},): readonly string[] {
  return [
    `record rust-lint ci-push-checks-rust-lint-v1 ${rust}`,
    `record package-tests ci-push-checks-package-tests-v2 ${types}`,
    `record oxlint-packages ci-push-checks-oxlint-packages-v5 ${oxlint}`,
  ];
}

/**
 The state an earlier night left: one crate already red, and its commit waiting for results.
 */
const WAITING: CheckState = {
  kind: 'present',
  redPackages: {
    'rust-lint': [OLD_RED,],
    'package-tests': [],
    'oxlint-packages': [],
  },
  awaiting: {
    before: 'c0',
    commits: [UPDATED,],
  },
};

/**
 The red record of the two crates.
 */
const TWO_RED_CRATES = `state=2:${BROKEN},${OLD_RED}`;

/**
 Runs one night over a world.

 @param runs - the push runs GitHub holds

 @param checkState - what an earlier night recorded

 @param gh - answers to the calls other than `gh api`

 @returns the run and the world
 */
async function night({
  runs,
  checkState = WAITING,
  gh,
}: {
  readonly runs: readonly FixtureRun[];
  readonly checkState?: CheckState;
  readonly gh?: (request: GhRequest,) => GhResult;
},) {
  const { effects, checkEffects, world, } = fixture({
    tracked: { [`${BROKEN}/Cargo.lock`]: cargoLock('6.2.1',), },
    earlierCommits: [UPDATED,],
    runs,
    checkState,
    ...(gh === undefined ? {} : { gh, }),
  },);
  world.history
    .set(
    'c0',
    new Map([[`${BROKEN}/Cargo.lock`, cargoLock('5.19.0',),],],),
    );
  const result = await runUpdateWithChecks({
    effects,
    checkEffects,
    groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
  },);
  return { result, world, };
}

/**
 The bodies of the issues a night created.

 @param calls - the calls of the stand-in

 @returns the bodies
 */
function createdBodies(calls: readonly GhRequest[],): readonly string[] {
  return calls.filter(function isCreate(call,) {
    return call.args[1] === 'create';
  },)
    .map(function bodyOf(call,) {
      return call.stdin;
    },);
}

//endregion The nights

await describe({
  name: 'the daily update reads GitHub\'s checks',
  children: [
    it({
      name: 'opens one issue for the package that turned red on the update, with what moved and what the job said',
      fn: async () => {
        const { result, world, } = await night({
          runs: [{
            commit: UPDATED,
            records: records({ rust: TWO_RED_CRATES, },),
            log: [
              `2026-12-26T02:00:00.0000000Z ##[error]${BROKEN} failed the Rust lint: clippy ended with status 101`,
              `2026-12-26T02:00:01.0000000Z ##[error]${OLD_RED} failed the Rust lint: clippy ended with status 101`,
            ].join('\n',),
          },],
        },);
        const bodies = createdBodies(world.ghCalls,);
        expect(bodies.length,).toBe(1,);
        expect(bodies[0],).toContain(BROKEN,);
        expect(bodies[0],).not.toContain(OLD_RED,);
        expect(bodies[0],).toContain('`zbus` 5.19.0 to 6.2.1',);
        expect(bodies[0],).toContain('clippy ended with status 101',);
        expect(bodies[0],).toContain(rerunCommand({ check: 'rust-lint', package: BROKEN, },),);
        expect(result.checks.newlyRed,).toEqual([{ check: 'rust-lint', package: BROKEN, },],);
        expect(world.checkState,).toEqual({
          kind: 'present',
          redPackages: {
            'package-tests': [],
            'rust-lint': [BROKEN, OLD_RED,],
            'oxlint-packages': [],
          },
        },);
        expect(world.notifications[0]?.body,).toContain(WHERE_CHECKS_RUN,);
        expect(world.notifications[0]?.body,).toContain('issue opened',);
        expect(result.exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'runs no command that builds or tests a package: every command is one of the update\'s own steps',
      fn: async () => {
        const { world, } = await night({
          runs: [{ commit: UPDATED, records: records({ rust: TWO_RED_CRATES, },), },],
        },);
        const groups = dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },);
        const planned = new Set(groups.flatMap(group => group.steps
          .flatMap(step => step.commands
            .map(command => command.label)),),);
        expect(world.ran.length,).toBeGreaterThan(0,);
        expect(world.ran.filter(label => !planned.has(label,) && !label.includes(FETCH_RUST_DEPENDENCIES_PROGRAM,),),)
          .toEqual([],);
      },
    },),
    it({
      name: 'says nothing on a night nothing turned red',
      fn: async () => {
        const { world, result, } = await night({
          runs: [{ commit: UPDATED, records: records({ rust: `state=1:${OLD_RED}`, },), },],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(world.notifications,).toEqual([],);
        expect(result.checks.unsettled,).toEqual([],);
        expect(result.checks.notice,).toContain('rust-lint: 1 red',);
      },
    },),
    it({
      name: 'records the red packages and opens no issue when there is no earlier record',
      fn: async () => {
        const { world, } = await night({
          runs: [{ commit: UPDATED, records: records({ rust: TWO_RED_CRATES, },), },],
          checkState: { kind: 'missing', },
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(world.checkState.kind,).toBe('present',);
      },
    },),
    it({
      name: 'waits, and keeps the commit, when GitHub has no result that includes the update',
      fn: async () => {
        const { world, result, } = await night({
          runs: [{ commit: 'c0', records: records({ rust: TWO_RED_CRATES, },), },],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(result.checks.unsettled,).toEqual(['package-tests', 'rust-lint', 'oxlint-packages',],);
        expect(world.notifications[0]?.body,).toContain('GitHub has no full result yet',);
        expect(world.checkState.kind === 'present' ? world.checkState.awaiting : undefined,).toEqual({
          before: 'c0',
          commits: [UPDATED,],
        },);
      },
    },),
    it({
      name: 'opens no issue for a package the job had no time left to look at, and judges it again',
      fn: async () => {
        const { world, result, } = await night({
          runs: [{
            commit: UPDATED,
            records: records({ rust: TWO_RED_CRATES, },),
            log: `##[error]${BROKEN} was not looked at: the shard's time ran out before it started`,
          },],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(result.checks.unsettled,).toEqual(['rust-lint',],);
        expect(world.checkState.kind === 'present' ? world.checkState.redPackages['rust-lint'] : undefined,)
          .toEqual([OLD_RED,],);
      },
    },),
    it({
      name: 'opens no issue for a package on the known-red Oxlint list',
      fn: async () => {
        const { world, } = await night({
          runs: [{ commit: UPDATED, records: records({ rust: `state=1:${OLD_RED}`, oxlint: 'state=1:package/config/oxlint', },), },],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
      },
    },),
    it({
      name: 'keeps the issue for the next run when gh cannot create it, and exits as the update did',
      fn: async () => {
        const { world, result, } = await night({
          runs: [{ commit: UPDATED, records: records({ rust: TWO_RED_CRATES, },), },],
          gh: request => request.args[1] === 'create'
            ? { exitCode: 1, stdout: '', stderr: 'error connecting to api.github.com', }
            : answerLikeAnEmptyTracker(request,),
        },);
        expect(world.pending.map(issue => issue.marker,),).toEqual([
          `<!-- toolchain-daily-update package=${BROKEN} task=rust-lint cause=red-on-github -->`,
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(world.notifications[0]?.body,).toContain('error connecting to api.github.com',);
      },
    },),
    it({
      name: 'reads only the lines of one package, and not of one whose path starts the same',
      fn: async () => {
        const log = [
          '2026-12-26T02:00:00.0000000Z ##[error]package/a/broken-too is red: its tests failed',
          '2026-12-26T02:00:00.0000000Z red package/a/broken: its tests failed',
          '2026-12-26T02:00:00.0000000Z     error TS2307: missing',
          '2026-12-26T02:00:00.0000000Z done',
        ].join('\n',);
        expect(packageLinesOf({ log, folder: BROKEN, },),).toEqual({
          notLookedAt: false,
          lines: ['red package/a/broken: its tests failed', '    error TS2307: missing',],
        },);
      },
    },),
    it({
      name: 'writes a state it reads back, and calls another shape unreadable',
      fn: async () => {
        if (WAITING.kind !== 'present')
          throw new Error('the waiting state is present',);
        expect(decodeCheckState(encodeCheckState(WAITING,),),).toEqual(WAITING,);
        expect(decodeCheckState('{"failedPackages":[],"lastFullRustPassAt":"x"}',).kind,).toBe('unreadable',);
      },
    },),
  ],
},);
