/**
 Controls for the daily update reading what GitHub's push checks say instead of building or testing any package: which
 packages get an issue, which wait, and what the owner is told.

 Every effect is a scripted stand-in, so no test touches the network, git, the desktop or the real `gh`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { mkdtempDisposable, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type CheckState,
  dailyUpdateGroups,
  decodeCheckState,
  encodeCheckState,
  FETCH_RUST_DEPENDENCIES_PROGRAM,
  type GhRequest,
  type GhResult,
  GITHUB_CHECK_IDS,
  type GithubCheckId,
  isAncestorCommit,
  issueMarker,
  KEPT_LINE_CHARACTERS,
  KEPT_LOG_LINES,
  LISTED_LANDED_COMMITS,
  packageLinesOf,
  renderIssue,
  rerunCommand,
  runUpdateWithChecks,
  RUNS_READ_LIMIT,
  type Waiting,
  WHERE_CHECKS_RUN,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
  type FixtureRun,
  NOT_SCRIPTED_ANSWER,
} from './daily-update-checks-fixture.ts';
import { recordStepOf, } from './daily-update-checks-fixture-github.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';
import { putExecutable, } from './daily-update-whole-path-repository-fixture.ts';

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
 The commit the repository was at before the earlier update.
 */
const BEFORE = 'c0';

/**
 The commit the earlier update made.
 */
const UPDATED = 'u1';

/**
 A commit somebody else pushed after the earlier update.
 */
const LATER = 'o1';

/**
 How many characters a full Git object name holds, which a carried record names a commit with.
 */
const OBJECT_NAME_CHARACTERS = 40;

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
    recordStepOf({ check: 'rust-lint', state: rust, },),
    recordStepOf({ check: 'package-tests', state: types, },),
    recordStepOf({ check: 'oxlint-packages', state: oxlint, },),
  ];
}

/**
 The red record of the crate that was red before.
 */
const OLD_RED_CRATE = `state=1:${OLD_RED}`;

/**
 The red record of the two crates.
 */
const TWO_RED_CRATES = `state=2:${BROKEN},${OLD_RED}`;

/**
 The push run of the commit before the earlier update: one crate already red.
 */
const BASELINE: FixtureRun = {
  commit: BEFORE,
  records: records({ rust: OLD_RED_CRATE, },),
};

/**
 The push run of the update's commit that finds the second crate red, with the log its job left.
 */
const BROKEN_RUN: FixtureRun = {
  commit: UPDATED,
  records: records({ rust: TWO_RED_CRATES, },),
  log: [
    `2026-12-26T02:00:00.0000000Z ##[error]${BROKEN} failed the Rust lint: clippy ended with status 101`,
    `2026-12-26T02:00:01.0000000Z ##[error]${OLD_RED} failed the Rust lint: clippy ended with status 101`,
  ].join('\n',),
};

/**
 The push run of a later commit that passed the package the update broke, with another package still red.
 */
const PASSING_RUN: FixtureRun = {
  commit: LATER,
  records: records({ rust: OLD_RED_CRATE, },),
};

/**
 The state an earlier night left: its commit waiting for every check.
 */
const WAITING: CheckState = {
  kind: 'present',
  waiting: GITHUB_CHECK_IDS.map(function waitFor(check: GithubCheckId,): Waiting {
    return {
      check,
      before: BEFORE,
      commits: [UPDATED,],
    };
  },),
};

/**
 What still waits in a written state.

 @param state - the state

 @returns the entries, none when the state is not readable
 */
function waitingOf(state: CheckState,): readonly Waiting[] {
  return state.kind === 'present' ? state.waiting : [];
}

/**
 Runs one night over a world.

 @param runs - the push runs GitHub holds, newest first

 @param checkState - what an earlier night recorded

 @param gh - answers to the calls other than `gh api`

 @param apiRefusal - what every `gh api` call is refused with

 @param api - answers to the `gh api` calls the fixture does not answer itself

 @param later - commits pushed after the earlier update, oldest first

 @param edits - files the night's update commands change

 @returns the run and the world
 */
async function night({
  runs,
  checkState = WAITING,
  gh,
  apiRefusal,
  api,
  later = [],
  edits,
}: {
  readonly runs: readonly FixtureRun[];
  readonly checkState?: CheckState;
  readonly gh?: (request: GhRequest,) => GhResult;
  readonly apiRefusal?: string;
  readonly api?: Parameters<typeof fixture>[0]['api'];
  readonly later?: readonly string[];
  readonly edits?: Readonly<Record<string, Readonly<Record<string, string>>>>;
},) {
  const { effects, checkEffects, world, } = fixture({
    tracked: { [`${BROKEN}/Cargo.lock`]: cargoLock('6.2.1',), },
    earlierCommits: [UPDATED, ...later,],
    runs,
    checkState,
    ...(gh === undefined ? {} : { gh, }),
    ...(apiRefusal === undefined ? {} : { apiRefusal, }),
    ...(api === undefined ? {} : { api, }),
    ...(edits === undefined ? {} : { edits, }),
  },);
  world.history
    .set(
    BEFORE,
    new Map([[`${BROKEN}/Cargo.lock`, cargoLock('5.19.0',),],],),
    );
  // Built once, because two of its commands carry the instant the plan was built.
  const groups = dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },);
  const result = await runUpdateWithChecks({
    effects,
    checkEffects,
    groups,
  },);
  return { groups, result, world, };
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

/**
 A long list of pushes that all hold the update's commit, so that asking about them at once would show.
 */
const MANY_HOLDING_RUNS: readonly FixtureRun[] = [
  ...Array.from({ length: RUNS_READ_LIMIT, }, () => BROKEN_RUN,),
  BASELINE,
];

/**
 How many of the calls read the jobs of one run.

 @param calls - the `gh api` calls

 @returns the count
 */
function jobReads(calls: readonly GhRequest[],): number {
  return calls.filter(function readsJobs(call,) {
    /**
     The API path asked for.
     */
    const path = call.args.at(-1,) ?? '';
    return path.includes('/actions/runs/',) && path.includes('/jobs',);
  },)
    .length;
}

//endregion The nights

await describe({
  name: isAncestorCommit.name,
  children: [
    it({
      name: 'reads a status of 0 as yes and of 1 as no',
      fn: async () => {
        /**
         The question, asked of a stand-in that only exits.
         */
        const question = { repository: '.', ancestor: 'a', descendant: 'b', };
        expect(await isAncestorCommit({ ...question, program: 'true', },),).toBe(true,);
        expect(await isAncestorCommit({ ...question, program: 'false', },),).toBe(false,);
      },
    },),
    it({
      name: 'throws when git exits otherwise or does not start, which says nothing about the commit',
      fn: async () => {
        /**
         Where the stand-in that exits with a status of its own lies.
         */
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'ancestry-',),);
        await putExecutable({ directory: folder.path, name: 'git', content: '#!/bin/sh\nexit 2\n', },);
        /**
         One program that exits otherwise than `git` answers with, and one that is not there.
         */
        const programs = [join(folder.path, 'git',), join(folder.path, 'no-such-git',),];
        /**
         What each question came to.
         */
        const answers = await Promise.allSettled(programs.map(program =>
          isAncestorCommit({ repository: '.', ancestor: 'a', descendant: 'b', program, })),);
        expect(answers.map(answer => answer.status),).toEqual(['rejected', 'rejected',],);
      },
    },),
  ],
},);

await describe({
  name: 'the daily update reads GitHub\'s checks',
  children: [
    it({
      name: 'opens one issue for the package that turned red on the update, with what moved and what the job said',
      fn: async () => {
        const { result, world, } = await night({ runs: [BROKEN_RUN, BASELINE,], },);
        const bodies = createdBodies(world.ghCalls,);
        expect(bodies.length,).toBe(1,);
        expect(bodies[0],).toContain(BROKEN,);
        expect(bodies[0],).not.toContain(OLD_RED,);
        expect(bodies[0],).toContain(`passed the package at \`${BEFORE}\``,);
        expect(bodies[0],).toContain(`found it red at \`${UPDATED}\``,);
        expect(bodies[0],).toContain('`zbus` 5.19.0 to 6.2.1',);
        expect(bodies[0],).toContain('clippy ended with status 101',);
        expect(bodies[0],).toContain(rerunCommand({ check: 'rust-lint', package: BROKEN, },),);
        expect(result.checks.newlyRed,).toEqual([{ check: 'rust-lint', package: BROKEN, },],);
        expect(waitingOf(world.checkState,),).toEqual([],);
        expect(world.notifications[0]?.body,).toContain(WHERE_CHECKS_RUN,);
        expect(world.notifications[0]?.body,).toContain('issue opened',);
        expect(result.exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'opens the issue with a sentence that no later finished run recorded the check, naming the command that runs it again',
      fn: async () => {
        const { world, } = await night({ runs: [BROKEN_RUN, BASELINE,], },);
        const [body = '',] = createdBodies(world.ghCalls,);
        expect(body,).toContain('No later finished run on `main` recorded this check for this package',);
        expect(body,).toContain(rerunCommand({ check: 'rust-lint', package: BROKEN, },),);
      },
    },),
    it({
      name: 'opens no issue for a package a later finished run passed, and names both runs in the journal',
      fn: async () => {
        const { result, world, } = await night({
          runs: [PASSING_RUN, BROKEN_RUN, BASELINE,],
          later: [LATER,],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(world.ghCalls
          .filter(call => ['close', 'comment', 'create',].includes(call.args[1] ?? '',)),).toEqual([],);
        /**
         The night's journal lines, joined.
         */
        const journal = world.logs.join('\n',);
        expect(journal,).toContain(
          `package ${BROKEN} (rust-lint): red at ${UPDATED}, green again at ${LATER}, so no issue is opened.`,
        );
        expect(result.checks.newlyRed,).toEqual([],);
        expect(waitingOf(world.checkState,),).toEqual([],);
      },
    },),
    it({
      name: 'names a package a later finished run passed in the report as red at one commit and green again at another',
      fn: async () => {
        const { result, world, } = await night({
          runs: [PASSING_RUN, BROKEN_RUN, BASELINE,],
          later: [LATER,],
        },);
        const line = `red at ${UPDATED}, green again at ${LATER}`;
        expect(result.checks.notice,).toContain(line,);
        expect(world.logs.join('\n',),).toContain(line,);
      },
    },),
    it({
      name: 'counts a later record that cannot be read as still red and opens the issue',
      fn: async () => {
        const { world, } = await night({
          runs: [PASSING_RUN, BROKEN_RUN, BASELINE,],
          later: [LATER,],
          api: (request,) => {
            const path = request.args.at(-1,) ?? '';
            if (path.includes('/actions/runs/1/jobs',))
              return { exitCode: 1, stdout: '', stderr: 'HTTP 502', };
            return NOT_SCRIPTED_ANSWER;
          },
        },);
        const bodies = createdBodies(world.ghCalls,);
        expect(bodies.length,).toBe(1,);
        expect(bodies[0],).toContain(BROKEN,);
        expect(bodies[0],).not.toContain('No later finished run on `main`',);
        expect(world.notifications[0]?.body,).toContain('could not be read',);
      },
    },),
    it({
      name: 'comments on and closes an open report whose package and check a newer record passes, without a second comment',
      fn: async () => {
        const openBody = `an earlier report\n${issueMarker({ package: BROKEN, task: 'rust-lint', cause: 'red-on-github', },)}`;
        const { world, } = await night({
          runs: [PASSING_RUN, BROKEN_RUN, BASELINE,],
          later: [LATER,],
          gh: request => request.args[1] === 'list'
            ? {
              exitCode: 0,
              stdout: JSON.stringify([{ number: 42, body: openBody, },],),
              stderr: '',
            }
            : answerLikeAnEmptyTracker(request,),
        },);
        expect(world.ghCalls.map(call => call.args[1]),).toEqual(['list', 'comment', 'close',],);
        const comment = world.ghCalls.find(call => call.args[1] === 'comment',);
        expect(comment?.args,).toEqual(['issue', 'comment', '42', '--body-file', '-',],);
        expect(comment?.stdin,).toContain(BROKEN,);
        expect(comment?.stdin,).toContain(`run 1 at \`${LATER}\``,);
        expect(world.ghCalls.find(call => call.args[1] === 'close',)?.args,).toEqual(['issue', 'close', '42',],);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
      },
    },),
    it({
      name: 'comments on an open report instead of opening another when no later record passes the package',
      fn: async () => {
        const openBody = `an earlier report\n${issueMarker({ package: BROKEN, task: 'rust-lint', cause: 'red-on-github', },)}`;
        const { world, } = await night({
          runs: [BROKEN_RUN, BASELINE,],
          gh: request => request.args[1] === 'list'
            ? {
              exitCode: 0,
              stdout: JSON.stringify([{ number: 42, body: openBody, },],),
              stderr: '',
            }
            : answerLikeAnEmptyTracker(request,),
        },);
        expect(world.ghCalls.map(call => call.args[1]),).toEqual(['list', 'comment',],);
        const comment = world.ghCalls.find(call => call.args[1] === 'comment',);
        expect(comment?.args,).toEqual(['issue', 'comment', '42', '--body-file', '-',],);
        expect(comment?.stdin,).toContain('turned red again after a daily update',);
        expect(comment?.stdin,).toContain('No later finished run on `main` recorded this check for this package',);
        expect(comment?.stdin,).toContain(rerunCommand({ check: 'rust-lint', package: BROKEN, },),);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
      },
    },),
    it({
      name: 'closes only an open report with the update\'s marker for the check that marker names',
      fn: async () => {
        const mixedRun: FixtureRun = {
          commit: LATER,
          records: records({ rust: OLD_RED_CRATE, types: TWO_RED_CRATES, },),
        };
        const reports = [
          { number: 10, body: '<!-- toolchain-daily-update failed-step group=x step=y -->', },
          {
            number: 11,
            body: `earlier\n${issueMarker({ package: BROKEN, task: 'rust-lint', cause: 'red-on-github', },)}`,
          },
          {
            number: 12,
            body: `earlier\n${issueMarker({ package: BROKEN, task: 'package-tests', cause: 'red-on-github', },)}`,
          },
          {
            number: 13,
            body: `earlier\n${issueMarker({ package: BROKEN, task: 'review', cause: 'red-on-github', },)}`,
          },
        ];
        const { world, } = await night({
          runs: [mixedRun, BROKEN_RUN, BASELINE,],
          later: [LATER,],
          gh: request => request.args[1] === 'list'
            ? {
              exitCode: 0,
              stdout: JSON.stringify(reports,),
              stderr: '',
            }
            : answerLikeAnEmptyTracker(request,),
        },);
        expect(world.ghCalls.map(call => [call.args[1], call.args[2],]),).toEqual([
          ['list', '--state',],
          ['comment', '11',],
          ['close', '11',],
        ],);
      },
    },),
    it({
      name: 'runs no command that builds or tests a package: every command is one of the update\'s own steps',
      fn: async () => {
        const { groups, world, } = await night({ runs: [BROKEN_RUN, BASELINE,], },);
        const planned = new Set(groups.flatMap(group => group.steps
          .flatMap(step => step.commands
            .map(command => command.label))),);
        expect(world.ran.length,).toBeGreaterThan(0,);
        // A command that asks for a fixed reference time gets it as its last argument when its step starts, so the plan's
        // label is the part before it.
        const unplanned = world.ran.filter(label => (!planned.has(label.split(' --config.referenceTime=',)[0] ?? label,))
          && (!label.includes(FETCH_RUST_DEPENDENCIES_PROGRAM,))
          && (label !== 'chromapm install --help'));
        expect(unplanned,).toEqual([],);
        expect(world.ran.filter(label => label.includes(':lint',) || label.includes(':test',)),).toEqual([],);
      },
    },),
    it({
      name: 'records the commits it made, each waiting for every check',
      fn: async () => {
        const { world, } = await night({
          runs: [],
          checkState: { kind: 'missing', },
          edits: { 'cargo-shadow update': { [`${BROKEN}/Cargo.lock`]: cargoLock('7.0.0',), }, },
        },);
        expect(world.commits.length,).toBeGreaterThan(0,);
        expect(waitingOf(world.checkState,),).toEqual(GITHUB_CHECK_IDS.map(check => ({
          check,
          before: UPDATED,
          commits: world.commits.map(commit => commit.id),
        })),);
        expect(world.apiCalls,).toEqual([],);
        expect(world.notifications,).toEqual([],);
      },
    },),
    it({
      name: 'says nothing on a night nothing turned red',
      fn: async () => {
        const { world, result, } = await night({
          runs: [{ commit: UPDATED, records: records({ rust: OLD_RED_CRATE, },), }, BASELINE,],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(world.notifications,).toEqual([],);
        expect(result.checks.unsettled,).toEqual([],);
        expect(result.checks.notice,).toContain(`rust-lint of the update's commit ${UPDATED}: 0 newly red`,);
        expect(waitingOf(world.checkState,),).toEqual([],);
      },
    },),
    it({
      name: 'judges the first push that holds the update, not a later one that somebody else turned red',
      fn: async () => {
        const { world, } = await night({
          runs: [
            { commit: LATER, records: records({ rust: TWO_RED_CRATES, },), },
            { commit: UPDATED, records: records({ rust: OLD_RED_CRATE, },), },
            BASELINE,
          ],
          later: [LATER,],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(waitingOf(world.checkState,),).toEqual([],);
      },
    },),
    it({
      name: 'takes the next push when the job of the first one left no result of its own, and names the others in it',
      fn: async () => {
        /**
         The record a run holds when the job did not record: the pass carried from an earlier commit.
         */
        const carried = records({ rust: `state=0 passed=${'c'.repeat(OBJECT_NAME_CHARACTERS,)}`, },);
        const { world, } = await night({
          runs: [
            { ...BROKEN_RUN, commit: LATER, },
            { commit: UPDATED, records: carried, },
            BASELINE,
          ],
          later: [LATER,],
        },);
        const [body = '',] = createdBodies(world.ghCalls,);
        expect(body,).toContain(`found it red at \`${LATER}\``,);
        expect(body,).toContain(`not made by the update: \`${LATER}\``,);
        expect(body,).not.toContain(`not made by the update: \`${UPDATED}\``,);
      },
    },),
    it({
      name: 'waits, and keeps the commit, when GitHub has no result that includes the update',
      fn: async () => {
        const { world, result, } = await night({ runs: [BASELINE,], },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(result.checks.unsettled,).toEqual([...GITHUB_CHECK_IDS,],);
        expect(world.notifications[0]?.body,).toContain('GitHub has no full result yet',);
        expect(world.checkState,).toEqual(WAITING,);
      },
    },),
    it({
      name: 'asks git about one push at a time for each waiting commit',
      fn: async () => {
        const { effects, checkEffects, } = fixture({
          tracked: {},
          earlierCommits: [UPDATED,],
          runs: MANY_HOLDING_RUNS,
          checkState: WAITING,
        },);
        /**
         How many questions are open now, and the most that ever were.
         */
        const asking = { now: 0, most: 0, };
        await runUpdateWithChecks({
          effects,
          checkEffects: {
            ...checkEffects,
            isAncestor: async request => {
              asking.now += 1;
              asking.most = Math.max(asking.most, asking.now,);
              const answer = await checkEffects.isAncestor(request,);
              asking.now -= 1;
              return answer;
            },
          },
          groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
        },);
        expect(asking.most,).toBeLessThanOrEqual(GITHUB_CHECK_IDS.length,);
      },
    },),
    it({
      name: 'keeps the commit waiting when git cannot answer, rather than reading that as no',
      fn: async () => {
        const { effects, checkEffects, world, } = fixture({
          tracked: {},
          earlierCommits: [UPDATED,],
          runs: [BROKEN_RUN, BASELINE,],
          checkState: WAITING,
        },);
        await runUpdateWithChecks({
          effects,
          checkEffects: {
            ...checkEffects,
            isAncestor: () => Promise.reject(new Error('fork: resource temporarily unavailable',),),
          },
          groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(world.checkState,).toEqual(WAITING,);
        expect(world.notifications[0]?.body,).toContain('could not be judged',);
      },
    },),
    it({
      name: 'reads no more runs from before the update than the push checks read when none holds a record',
      fn: async () => {
        /**
         More pushes from before the update than are read, none with a record.
         */
        const without = Array.from({ length: RUNS_READ_LIMIT * 2, }, () => ({ commit: BEFORE, records: [], }),);
        const { world, } = await night({ runs: [BROKEN_RUN, ...without,], },);
        expect(jobReads(world.apiCalls,),).toBe(RUNS_READ_LIMIT + 1,);
      },
    },),
    it({
      name: 'keeps everything for the next run when the push runs cannot be listed',
      fn: async () => {
        const { world, result, } = await night({
          runs: [BROKEN_RUN, BASELINE,],
          apiRefusal: 'error connecting to api.github.com',
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(world.checkState,).toEqual(WAITING,);
        expect(world.notifications[0]?.body,).toContain('could not be listed',);
        expect(world.notifications[0]?.body,).toContain('error connecting to api.github.com',);
        expect(result.exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'says that nothing can be told when no listed push is from before the update',
      fn: async () => {
        const { world, } = await night({ runs: [BROKEN_RUN,], },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(world.notifications[0]?.body,).toContain('nothing tells what the update broke',);
        expect(waitingOf(world.checkState,),).toEqual([],);
      },
    },),
    it({
      name: 'opens no issue for a package the job had no time left to look at, and judges it again',
      fn: async () => {
        const { world, result, } = await night({
          runs: [
            {
              ...BROKEN_RUN,
              log: `##[error]${BROKEN} was not looked at: the shard's time ran out before it started`,
            },
            BASELINE,
          ],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(result.checks.unsettled,).toEqual(['rust-lint',],);
        expect(waitingOf(world.checkState,),).toEqual([{
          check: 'rust-lint',
          before: BEFORE,
          commits: [UPDATED,],
          packages: [BROKEN,],
          passedCommit: BEFORE,
        },],);
      },
    },),
    it({
      name: 'opens the issue from the next push for a package the first one had no time left to look at',
      fn: async () => {
        const { world, } = await night({
          runs: [
            { ...BROKEN_RUN, commit: LATER, },
            {
              ...BROKEN_RUN,
              log: `##[error]${BROKEN} was not looked at: the shard's time ran out before it started`,
            },
            BASELINE,
          ],
          later: [LATER,],
        },);
        const bodies = createdBodies(world.ghCalls,);
        expect(bodies.length,).toBe(1,);
        expect(bodies[0],).toContain(`found it red at \`${LATER}\``,);
        expect(waitingOf(world.checkState,),).toEqual([],);
      },
    },),
    it({
      name: 'lets go of a package whose build cannot run on GitHub',
      fn: async () => {
        const { world, result, } = await night({
          runs: [
            {
              commit: UPDATED,
              records: records({ oxlint: `state=1:${BROKEN}`, },),
              log: `##[error]${BROKEN} was not looked at: its build cannot run on this CI runner (it needs a display); that is neither a pass nor a finding of the package`,
            },
            BASELINE,
          ],
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(result.checks.unsettled,).toEqual([],);
      },
    },),
    it({
      name: 'keeps the record until the issues are published, so a run that dies in between judges them again',
      fn: async () => {
        /**
         What the record held each time an issue was created.
         */
        const heldAtCreation: CheckState[] = [];
        /**
         The night's world, read while the night runs.
         */
        const held: { state?: () => CheckState; } = {};
        const { effects, checkEffects, world, } = fixture({
          tracked: {},
          earlierCommits: [UPDATED,],
          runs: [BROKEN_RUN, BASELINE,],
          checkState: WAITING,
          gh: request => {
            if ((request.args[1] === 'create') && (held.state !== undefined))
              heldAtCreation.push(held.state(),);
            return answerLikeAnEmptyTracker(request,);
          },
        },);
        held.state = () => world.checkState;
        await runUpdateWithChecks({
          effects,
          checkEffects,
          groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
        },);
        expect(heldAtCreation,).toEqual([WAITING,],);
      },
    },),
    it({
      name: 'asks for a job log with the flag `gh` needs to print terminal colors, and drops the colors',
      fn: async () => {
        const { world, } = await night({
          runs: [
            {
              ...BROKEN_RUN,
              log: `##[error]${BROKEN} failed the Rust lint: \u001B[31mclippy\u001B[0m ended with status 101`,
            },
            BASELINE,
          ],
        },);
        expect(createdBodies(world.ghCalls,)[0],).toContain('failed the Rust lint: clippy ended with status 101',);
        expect(world.apiCalls
          .filter(call => call.args.at(-1,)?.endsWith('/logs',) === true)
          .every(call => call.args.includes('--allow-escape-sequences',)),).toBe(true,);
      },
    },),
    it({
      name: 'keeps the first lines of a long log entry, each cut, inside a fence no line of them can close',
      fn: async () => {
        /**
         More lines than are kept, the first of them longer than one is kept and one opening a code fence.
         */
        const log = [
          `red ${BROKEN}: its tests failed`,
          `    ${'x'.repeat(KEPT_LINE_CHARACTERS * 2,)}`,
          '    ```',
          ...Array.from({ length: KEPT_LOG_LINES, }, (_, index,) => `    line ${String(index,)}`,),
        ].join('\n',);
        const answer = packageLinesOf({ log, folder: BROKEN, },);
        expect(answer.lines.length,).toBe(KEPT_LOG_LINES,);
        const lengths = answer.lines.map(line => line.length);
        expect(Math.max(...lengths,),).toBe(KEPT_LINE_CHARACTERS,);
        const { world, } = await night({ runs: [{ ...BROKEN_RUN, log, }, BASELINE,], },);
        const [body = '',] = createdBodies(world.ghCalls,);
        expect(body,).toContain('\n````text\n',);
        expect(body,).toContain('\n    ```\n',);
        expect(body.length,).toBeLessThan(KEPT_LOG_LINES * KEPT_LINE_CHARACTERS * 2,);
      },
    },),
    it({
      name: 'names only the newest of many other commits in an issue, and says how to list the rest',
      fn: async () => {
        /**
         How many commits are left unnamed.
         */
        const unnamed = 3;
        /**
         More commits than an issue names.
         */
        const many = Array.from({ length: LISTED_LANDED_COMMITS + unnamed, }, (_, index,) => ({
          commit: `commit-${String(index,).padStart(unnamed, '0',)}`,
          subject: 'a change',
        }),);
        const issue = renderIssue({
          check: 'rust-lint',
          package: BROKEN,
          passedCommit: 'ccc',
          resultCommit: 'ddd',
          logLines: [],
          updateCommits: [UPDATED,],
          moves: [],
          otherCommits: many,
        },);
        expect(issue.body.split('a change',).length - 1,).toBe(LISTED_LANDED_COMMITS,);
        expect(issue.body,).toContain(`and ${String(unnamed,)} older ones, which \`git log ccc..ddd\` lists`,);
      },
    },),
    it({
      name: 'tells the owner when the record cannot be read, and opens no issue from it',
      fn: async () => {
        const { world, } = await night({
          runs: [BROKEN_RUN, BASELINE,],
          checkState: { kind: 'unreadable', reason: 'it is not JSON', },
        },);
        expect(createdBodies(world.ghCalls,),).toEqual([],);
        expect(world.notifications[0]?.body,).toContain('could not be read (it is not JSON)',);
      },
    },),
    it({
      name: 'keeps the issue for the next run when gh cannot create it, and exits as the update did',
      fn: async () => {
        const { world, result, } = await night({
          runs: [BROKEN_RUN, BASELINE,],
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
          outOfTime: false,
          cannotBuild: false,
          lines: ['red package/a/broken: its tests failed', '    error TS2307: missing',],
        },);
      },
    },),
    it({
      name: 'writes a state it reads back, and calls another shape unreadable',
      fn: async () => {
        /**
         A state with an entry narrowed to packages still to be judged.
         */
        const narrowed: CheckState = {
          kind: 'present',
          waiting: [{
            check: 'rust-lint',
            before: BEFORE,
            commits: [UPDATED,],
            packages: [BROKEN,],
            passedCommit: BEFORE,
          },],
        };
        for (const state of [WAITING, narrowed,]) {
          if (state.kind === 'present') {
            /**
             The text the state is written as.
             */
            const written = encodeCheckState(state,);
            expect(decodeCheckState(written,),).toEqual(state,);
          }
        }
        for (const other of [
          '{"failedPackages":[],"lastFullRustPassAt":"x"}',
          '{"waiting":[1]}',
          '{"waiting":[{"check":"rust-lint","before":"c0","commits":[]}]}',
          '{"waiting":[{"check":"rust-lint","before":"c0","commits":["u1"],"packages":["a"]}]}',
          'not JSON',
        ])
          expect(decodeCheckState(other,).kind,).toBe('unreadable',);
      },
    },),
  ],
},);
