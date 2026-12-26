/**
 The daily update on a night the toolchain update holds a tool: what lands, what the owner reads, where the first night
 is kept, and the nights that are still failures.

 Every effect is a scripted stand-in fed the lines a real run of the `chromapm` built from `main` printed (see
 `daily-update-toolchain-hold-fixture.ts`), so no test touches the network, git, the desktop or the real `gh`, and none
 waits on a clock.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GITHUB_CHECK_IDS,
  dailyUpdateGroups,
  type DailyUpdateEffects,
  type CommandOutcome,
  type GhRequest,
  type GhResult,
  type GroupReport,
  pantsLoggedStandardOutputOf,
  runUpdateWithChecks,
  THE_UPDATE_HELD_TOOLS_EXIT_CODE,
  type UpdateCommand,
  type UpdateWithChecksResult,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
  type FixtureWorld,
} from './daily-update-checks-fixture.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';
import {
  INSTALL_REFUSED_PLAN_AHEAD,
  INSTALL_ROW_FAILED,
  PANTS_LOG_COMPLETED_UPDATE,
  PANTS_LOG_START_OF_THE_UPDATE,
  PANTS_LOG_WRITING_GENERATED_FILES,
  REPORT_LOOKUPS_FAILED,
  REPORT_NOTHING_LOOKED_UP,
  REPORT_NOTHING_MOVED_ONE_HELD,
  REPORT_ONE_HELD_REST_MOVED,
} from './daily-update-toolchain-hold-fixture.ts';

//region The repository a night runs in

/**
 The lock as the night found it.
 */
const LOCK_BEFORE = '{"tools":{}}';

/**
 The lock a night that moved one tool leaves behind; the check phase reads both for the moves that bear on a check.
 */
const LOCK_AFTER = '{"tools":{"node":{"version":"26.14.0"}}}';

/**
 The tracked files of the night's repository, before the update.
 */
const TRACKED: Readonly<Record<string, string>> = {
  'chromapm.lock.json': LOCK_BEFORE,
  'chromapm.plan.jsonc': 'plan',
};

/**
 The reason the captured report gives for the held tool.
 */
const NODE_REASON = 'SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz';

/**
 The label of the command that holds tools.
 */
const UPDATE = 'pants --no-pantsd run //:chromapm.update';

/**
 The label of the install step of the same group.
 */
const INSTALL = 'pants --no-pantsd run //:chromapm.install';

/**
 The hidden marker the issue for a held tool carries, as `heldToolMarker` in `daily-update-held-tool-issue.ts` renders
 it: a night's stand-in tracker answers with the marker the previous night wrote, and
 `daily-update-update-report.unit.test.ts` holds this text to the function.
 */
const NODE_MARKER = '<!-- toolchain-daily-update held=node -->';

/**
 What one scripted command answers.
 */
type Scripted = {
  /**
   Exit status.
   */
  readonly exitCode: number;
  /**
   What the command printed, both streams together as the update reads them.
   */
  readonly output: string;
  /**
   What it printed on standard output alone, which is where a report it prints goes and what the step's reading reads;
   empty for a command whose every word went to standard error.
   */
  readonly standardOutput: string;
};

/**
 What one night is told to answer, and what it reads.
 */
type NightOptions = {
  /**
   What the commands of the night answer; a command left out succeeds and changes nothing.
   */
  readonly answers?: Readonly<Record<string, Scripted>>;
  /**
   File edits per command label, as the fixture applies them.
   */
  readonly edits?: Readonly<Record<string, Readonly<Record<string, string>>>>;
  /**
   What the stand-in `gh` answers, which is an empty tracker by default.
   */
  readonly gh?: (request: GhRequest,) => GhResult;
};

/**
 One scripted night: the effects, the world they act on, the journal and the run itself.
 */
type Night = {
  /**
   The effects of the update.
   */
  readonly effects: DailyUpdateEffects;
  /**
   What the effects recorded.
   */
  readonly world: FixtureWorld;
  /**
   Lines the run wrote to the pretend journal.
   */
  readonly logLines: readonly string[];
  /**
   Runs the whole daily update, its report of GitHub's checks included.
   */
  readonly run: () => Promise<UpdateWithChecksResult>;
};

/**
 Builds one scripted night over the package's own fixture.

 @param options - what the commands answer, which files they change, and what `gh` answers

 @returns the night

 @example
 ```ts
 const night = scriptedNight({ answers: { [UPDATE]: updateAnswer({ report: REPORT_ONE_HELD_REST_MOVED, }), }, },);
 ```
 */
function scriptedNight({
  answers = {},
  edits = {},
  gh,
}: NightOptions,): Night {
  /**
   The package's fixture: the repository in memory and the stand-in for `gh`.
   */
  const packageFixture = fixture({
    tracked: TRACKED,
    edits,
    ...(gh === undefined ? {} : { gh, }),
  },);
  /**
   Lines the run writes to the journal, which the fixture keeps none of.
   */
  const logLines: string[] = [];
  /**
   The effects of the update, with the scripted answers and a journal.
   */
  const effects: DailyUpdateEffects = {
    ...packageFixture.effects,
    runCommand: async function runScripted(command: UpdateCommand,): Promise<CommandOutcome> {
      // The fixture's own runner first, which applies this command's edits.
      /**
       What the fixture answers for this command.
       */
      const answered = await packageFixture.effects.runCommand(command,);
      /**
       What this night answers for it instead.
       */
      const script = answers[command.label];
      return (script === undefined) ? answered : {
        ...answered,
        exitCode: script.exitCode,
        outputScan: script.output,
        outputScanStandardOutput: script.standardOutput,
        outputTail: script.output,
      };
    },
    log: function log(line,) {
      logLines.push(line,);
    },
  };
  return {
    effects,
    world: packageFixture.world,
    logLines,
    run: function run() {
      return runUpdateWithChecks({
        effects,
        checkEffects: packageFixture.checkEffects,
        groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
      },);
    },
  };
}

/**
 What a night answers for the command that holds tools: the report it printed on standard output, and, when the test says
 so, the whole capture both streams together.

 @param options - the report, the whole capture when a task runner wrote lines around it, and the status

 @returns the answer the night's stand-in command gives

 @example
 ```ts
 updateAnswer({ report: REPORT_ONE_HELD_REST_MOVED, },);
 ```
 */
function updateAnswer({
  report,
  captured,
  exitCode = THE_UPDATE_HELD_TOOLS_EXIT_CODE,
}: {
  readonly report: string;
  readonly captured?: string;
  readonly exitCode?: number;
},): Scripted {
  return {
    exitCode,
    output: captured ?? report,
    standardOutput: captured === undefined ? report : pantsLoggedStandardOutputOf(captured,),
  };
}

/**
 The repository toolchain group's report out of a night's reports.

 @param reports - the reports, in group order

 @returns the first one

 @example
 ```ts
 const report = repositoryGroupOf(result.reports,);
 ```
 */
function repositoryGroupOf(reports: readonly GroupReport[],): GroupReport {
  const [report,] = reports;
  if (report === undefined)
    throw new Error('the run reported no group',);
  return report;
}

/**
 Everything the owner was told of a night: its one notification and its journal lines.

 @param night - the night

 @returns the texts joined

 @example
 ```ts
 const told = toldOf(night,);
 ```
 */
function toldOf(night: Night,): string {
  return [
    notifiedOf(night,),
    loggedOf(night,),
  ].join('\n',);
}

/**
 What the night's one desktop notification said, empty for a night that sent none.

 @param night - the night

 @returns the body, or the empty string

 @example
 ```ts
 const shown = notifiedOf(night,);
 ```
 */
function notifiedOf(night: Night,): string {
  return night.world.notifications
    .map(function body(request,) {
      return request.body;
    },)
    .join('\n',);
}

/**
 The journalled lines of a night, joined.

 @param night - the night

 @returns the lines

 @example
 ```ts
 const logged = loggedOf(night,);
 ```
 */
function loggedOf(night: Night,): string {
  return night.logLines.join('\n',);
}

/**
 How many times a text occurs in another.

 @param haystack - the text to search

 @param needle - the text to count

 @returns the number of occurrences

 @example
 ```ts
 occurrencesOf('a b a', 'a',); // 2
 ```
 */
function occurrencesOf(haystack: string, needle: string,): number {
  return haystack.split(needle,).length - 1;
}

/**
 The `gh` calls a night made, as `issue <verb>` words.

 @param night - the night

 @returns the calls, in the order the stand-in received them

 @example
 ```ts
 callsOf(night,); // ['issue list', 'issue create']
 ```
 */
function callsOf(night: Night,): readonly string[] {
  return night.world.ghCalls.map(function kindOf(call,) {
    return call.args.slice(
      0,
      2,
    )
      .join(' ',);
  },);
}

/**
 One captured night's whole output as Pants logs it on standard error: its lifecycle lines around the report chunk,
 whose first line carries Pants's prefix and whose continuation lines stand raw.

 @param report - the report the command printed, on standard output

 @returns what a real Pants capture holds on standard error

 @example
 ```ts
 const captured = capturedAroundPants(REPORT_ONE_HELD_REST_MOVED,);
 ```
 */
function capturedAroundPants(report: string,): string {
  /**
   Report lines split so only the first carries Pants's prefix, as a real capture shows.
   */
  const [first = '', ...rest] = report.split('\n',);
  return [
    PANTS_LOG_START_OF_THE_UPDATE,
    PANTS_LOG_COMPLETED_UPDATE,
    `11:02:55.41 [INFO] ${first}`,
    ...rest,
    PANTS_LOG_WRITING_GENERATED_FILES,
  ].join('\n',);
}

//endregion The repository a night runs in

await describe({
  name: 'the daily update on a night the toolchain update holds a tool',
  children: [
    //region The night that lands
    it({
      name: 'lands the lock the held step wrote, reads GitHub after it, and counts the night as landed',
      fn: async () => {
        const night = scriptedNight({
          answers: { [UPDATE]: updateAnswer({ report: REPORT_ONE_HELD_REST_MOVED, }), },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        // The step's own commands all ran: the update, the install and the file the rust toolchain moves with it.
        expect(night.world.ran,).toContain(INSTALL,);
        expect(night.world.ran,).toContain('pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file',);
        // The lock the update wrote is what the group commits.
        const group = repositoryGroupOf(result.reports,);
        expect(group.outcome,).toBe('landed',);
        expect(group.committed,).toEqual(['chromapm.lock.json',],);
        expect(night.world.commits.length,).toBe(1,);
        // The night is not a failure: nothing is counted failed and the exit status is the clean one.
        expect(result.exitCode,).toBe(0,);
        expect(result.reports.filter((report,) => report.outcome === 'failed',),).toEqual([],);
        // The commit waits for GitHub's checks, whose results a later night reads.
        expect(night.world.checkState.kind === 'present' ? night.world.checkState.waiting.map(entry => entry.check) : [],)
          .toEqual([...GITHUB_CHECK_IDS,],);
      },
    },),
    //endregion The night that lands
    //region Naming what was held

    it({
      name: 'names the held tool and the reason the command printed to the owner, once, and opens one issue for it',
      fn: async () => {
        const night = scriptedNight({
          answers: { [UPDATE]: updateAnswer({ report: REPORT_ONE_HELD_REST_MOVED, }), },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        await night.run();
        /**
         What the desktop was told, and what the journal holds.
         */
        const notified = notifiedOf(night,);
        const logged = loggedOf(night,);
        // The id and the command's own reason, where the update names a failure: on the desktop once, on the night the
        // tool's first issue is opened.
        expect(notified,).toContain('`node` is held: SHASUMS256.txt of Node.js 26.14.0 has no row for '
          + 'node-v26.14.0-linux-arm64-musl.tar.gz',);
        expect(occurrencesOf(notified, '`node` is held:',),).toBe(1,);
        expect(notified,).toContain('issue opened',);
        // The journal holds the night whole, and names the reason once.
        expect(logged,).toContain('`node` is held: SHASUMS256.txt of Node.js 26.14.0 has no row for '
          + 'node-v26.14.0-linux-arm64-musl.tar.gz',);
        expect(occurrencesOf(logged, '`node` is held:',),).toBe(1,);
        // One notification for the night, and one issue opened for the held tool.
        expect(night.world.notifications,).toHaveLength(1,);
        /**
         The calls the stand-in `gh` received.
         */
        const calls = night.world.ghCalls.map(function kindOf(call,) {
          return call.args.slice(
            0,
            2,
          )
            .join(' ',);
        },);
        expect(calls,).toEqual([
          'issue list',
          'issue create',
          'issue list',
        ],);
        /**
         The create call, with the title and the body it sent.
         */
        const created = night.world.ghCalls.findLast(function isCreate(call,) {
          return call.args[1] === 'create';
        },);
        expect(created?.args,).toContain('toolchain update held node',);
        expect(created?.stdin,).toContain(NODE_MARKER,);
        expect(created?.stdin,).toContain('toolchain daily update report',);
        expect(created?.stdin,).toContain('SHASUMS256.txt of Node.js 26.14.0 has no row for '
          + 'node-v26.14.0-linux-arm64-musl.tar.gz',);
      },
    },),
    it({
      name: 'opens no second issue for a tool held again, and comments on the issue that keeps its first night',
      fn: async () => {
        const night = scriptedNight({
          answers: { [UPDATE]: updateAnswer({ report: REPORT_NOTHING_MOVED_ONE_HELD, }), },
          // The tracker the first night left: the open issue whose body carries the held tool's marker.
          gh: function trackerWithTheFirstNight(request,) {
            if (request.args[1] === 'list') {
              return {
                exitCode: 0,
                stdout: JSON.stringify([{ number: 501, body: NODE_MARKER, },],),
                stderr: '',
              };
            }
            return answerLikeAnEmptyTracker(request,);
          },
        },);
        await night.run();
        /**
         The calls the stand-in `gh` received.
         */
        const calls = night.world.ghCalls.map(function kindOf(call,) {
          return call.args.slice(
            0,
            2,
          )
            .join(' ',);
        },);
        // The open issue is found by the search and commented on, so the first night stays the only one.
        expect(calls,).toEqual([
          'issue list',
          'issue comment',
          'issue list',
        ],);
        expect(night.world.ghCalls.findLast(function isComment(call,) {
          return call.args[1] === 'comment';
        },)?.args,).toEqual([
          'issue',
          'comment',
          '501',
          '--body-file',
          '-',
        ],);
        /**
         What the journal says, and what the desktop was told.
         */
        const logged = loggedOf(night,);
        expect(logged,).toContain('held tool issue toolchain update held node: commented #501',);
        expect(logged,).not.toContain('issue opened',);
        // The comment says the night is not a new hold, so the issue tells the first night from the rest.
        expect(night.world.ghCalls.findLast(function isComment(call,) {
          return call.args[1] === 'comment';
        },)?.stdin,).toContain('This is the first night\'s issue',);
        expect(night.world.ghCalls.findLast(function isComment(call,) {
          return call.args[1] === 'comment';
        },)?.stdin,).toContain('still held by the daily update',);
        // The tool was named on its first night, so the desktop stays quiet and the journal carries this one.
        expect(notifiedOf(night,),).toBe('',);
        expect(logged,).toContain('`node` is held:');
      },
    },),
    //endregion Naming what was held
    //region The install step's refusal
    it({
      name: 'does not fail the night for the install step refusing a plan the hold left ahead of the lock',
      fn: async () => {
        const night = scriptedNight({
          answers: {
            [UPDATE]: updateAnswer({ report: REPORT_ONE_HELD_REST_MOVED, }),
            [INSTALL]: { exitCode: 1, output: INSTALL_REFUSED_PLAN_AHEAD, standardOutput: '', },
          },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        const group = repositoryGroupOf(result.reports,);
        // The lock the update wrote still lands, which is what the night lost before this reading existed.
        expect(group.outcome,).toBe('landed',);
        expect(group.committed,).toEqual(['chromapm.lock.json',],);
        expect(result.exitCode,).toBe(0,);
        /**
         Everything the owner was told.
         */
        const told = toldOf(night,);
        expect(told,).toContain('refused because this run held a tool whose plan entry the lock keeps no row for',);
        expect(told,).toContain('`node`',);
        expect(told,).not.toContain('nothing from this group was landed',);
      },
    },),
    it({
      name: 'still fails the night when the install step fails for rows of its own',
      fn: async () => {
        const night = scriptedNight({
          answers: {
            [UPDATE]: updateAnswer({ report: REPORT_ONE_HELD_REST_MOVED, }),
            [INSTALL]: { exitCode: 1, output: INSTALL_ROW_FAILED, standardOutput: '', },
          },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        const group = repositoryGroupOf(result.reports,);
        expect(group.outcome,).toBe('failed',);
        expect(group.committed,).toEqual([],);
        expect(result.exitCode,).toBe(1,);
        expect(toldOf(night,),).toContain('nothing from this group was landed',);
      },
    },),
    //endregion The install step's refusal
    //region The nights that are still failures
    it({
      name: 'lands nothing from the group and tells the owner as before when the lookups failed',
      fn: async () => {
        const night = scriptedNight({
          answers: { [UPDATE]: updateAnswer({ exitCode: 1, report: REPORT_LOOKUPS_FAILED, }), },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        const group = repositoryGroupOf(result.reports,);
        expect(group.outcome,).toBe('failed',);
        expect(group.committed,).toEqual([],);
        expect(result.exitCode,).toBe(1,);
        expect(night.world.commits,).toEqual([],);
        /**
         Everything the owner was told.
         */
        const told = toldOf(night,);
        expect(told,).toContain('`pants --no-pantsd run //:chromapm.update` exited with status 1',);
        expect(told,).toContain('chromapm update: 1 lookups failed; chromapm.lock.json was not written',);
        // Nothing is named as held; the failed step opens one issue naming the step.
        expect(callsOf(night,),).toEqual([
          'issue list',
          'issue create',
          'issue list',
        ],);
        expect(night.world.ghCalls.findLast(function isCreate(call,) {
          return call.args[1] === 'create';
        },)?.stdin,).toContain(
          'failed-step group=repository toolchain step=update and install the repository toolchain',
        );
      },
    },),
    it({
      name: 'counts a status the update does not know as a failure',
      fn: async () => {
        const night = scriptedNight({
          answers: { [UPDATE]: updateAnswer({ exitCode: 4, report: REPORT_ONE_HELD_REST_MOVED, }), },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        expect(repositoryGroupOf(result.reports,).outcome,).toBe('failed',);
        expect(result.exitCode,).toBe(1,);
        expect(toldOf(night,),).toContain('`pants --no-pantsd run //:chromapm.update` exited with status 4',);
        expect(callsOf(night,),).toEqual([
          'issue list',
          'issue create',
          'issue list',
        ],);
        expect(night.world.ghCalls.findLast(function isCreate(call,) {
          return call.args[1] === 'create';
        },)?.stdin,).toContain(
          'failed-step group=repository toolchain step=update and install the repository toolchain',
        );
      },
    },),
    it({
      name: 'tells a night whose lookups all failed as one failure of the step and names no tool as held',
      fn: async () => {
        const night = scriptedNight({
          answers: { [UPDATE]: updateAnswer({ report: REPORT_NOTHING_LOOKED_UP, }), },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        expect(repositoryGroupOf(result.reports,).outcome,).toBe('failed',);
        expect(result.exitCode,).toBe(1,);
        /**
         Everything the owner was told.
         */
        const told = toldOf(night,);
        // One event, with why no tool is named for it, and no tool named as held.
        expect(told,).toContain('no tool is named as held here',);
        expect(told,).toContain('A night with no network ends exactly this way',);
        expect(told,).not.toContain('is held:');
        // The failed step opens one issue, so a night the network was down leaves no issue per tool behind.
        expect(callsOf(night,),).toEqual([
          'issue list',
          'issue create',
          'issue list',
        ],);
        expect(night.world.ghCalls.findLast(function isCreate(call,) {
          return call.args[1] === 'create';
        },)?.stdin,).toContain(
          'failed-step group=repository toolchain step=update and install the repository toolchain',
        );
        expect(night.world.ghCalls.findLast(function isCreate(call,) {
          return call.args[1] === 'create';
        },)?.stdin,).not.toContain('held=');
      },
    },),
    //endregion The nights that are still failures
    //region The nights nothing was held
    it({
      name: 'lands what moved and tells nobody on a night nothing was held',
      fn: async () => {
        const night = scriptedNight({
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        expect(repositoryGroupOf(result.reports,).outcome,).toBe('landed',);
        expect(result.exitCode,).toBe(0,);
        expect(night.world.notifications,).toEqual([],);
        expect(callsOf(night,),).toEqual(['issue list',],);
        // The commit still waits for GitHub's checks.
        expect(night.world.checkState.kind === 'present' ? night.world.checkState.waiting.map(entry => entry.check) : [],)
          .toEqual([...GITHUB_CHECK_IDS,],);
      },
    },),
    //endregion The nights nothing was held
    //region The report this reading can only read in part
    it({
      name: 'names a line it cannot read whole and never counts the night clean',
      fn: async () => {
        const night = scriptedNight({
          answers: {
            [UPDATE]: updateAnswer({
              report: `${REPORT_ONE_HELD_REST_MOVED}\nchanged every tool of the plan`,
            },),
          },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        // The night still lands the lock, and the owner reads the line the run could not read.
        expect(repositoryGroupOf(result.reports,).outcome,).toBe('landed',);
        /**
         Everything the owner was told.
         */
        const told = toldOf(night,);
        expect(told,).toContain('this night is not counted clean',);
        expect(told,).toContain('changed every tool of the plan',);
        // The held tool is still named beside it.
        expect(told,).toContain('`node` is held:',);
      },
    },),
    //endregion The report this reading can only read in part
    //region The lines Pants writes around the report
    it({
      name: 'reads the kept night whole when Pants writes its own lines around the report',
      fn: async () => {
        const night = scriptedNight({
          answers: {
            [UPDATE]: updateAnswer({
              report: REPORT_ONE_HELD_REST_MOVED,
              captured: capturedAroundPants(REPORT_ONE_HELD_REST_MOVED,),
            },),
          },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        // The night lands what moved, as it does when nothing is printed beside the report.
        expect(repositoryGroupOf(result.reports,).outcome,).toBe('landed',);
        expect(result.exitCode,).toBe(0,);
        /**
         What the group says it held apart.
         */
        const [held,] = repositoryGroupOf(result.reports,).heldTools;
        // The one held tool, named with the reason the command printed.
        expect(held?.tools.map((tool,) => tool.id,),).toEqual(['node',],);
        expect(held?.tools.map((tool,) => tool.reason,),).toEqual([NODE_REASON,],);
        // Not one line of the report was left unread, so Pants's own lifecycle lines are counted as none of them.
        expect(held?.unread,).toEqual([],);
        /**
         Everything the owner was told.
         */
        const told = toldOf(night,);
        expect(told,).toContain(`\`node\` is held: ${NODE_REASON}`,);
        expect(told,).not.toContain('could not read',);
        expect(told,).not.toContain('not counted clean',);
      },
    },),
    it({
      name: 'tells a night whose lookups all failed as one event when Pants writes its own lines around the report',
      fn: async () => {
        const night = scriptedNight({
          answers: {
            [UPDATE]: updateAnswer({
              report: REPORT_NOTHING_LOOKED_UP,
              captured: capturedAroundPants(REPORT_NOTHING_LOOKED_UP,),
            },),
          },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        expect(repositoryGroupOf(result.reports,).outcome,).toBe('failed',);
        expect(result.exitCode,).toBe(1,);
        /**
         Everything the owner was told.
         */
        const told = toldOf(night,);
        // The one event of a night with no network, which Pants's own lines kept this reading from reaching.
        expect(told,).toContain('no tool is named as held here',);
        expect(told,).not.toContain('could not read',);
        expect(callsOf(night,),).toEqual([
          'issue list',
          'issue create',
          'issue list',
        ],);
        expect(night.world.ghCalls.findLast(function isCreate(call,) {
          return call.args[1] === 'create';
        },)?.stdin,).toContain(
          'failed-step group=repository toolchain step=update and install the repository toolchain',
        );
      },
    },),
    it({
      name: 'still names whole a line that is neither the update\'s nor Pants\'s',
      fn: async () => {
        /**
         A line no command of this night printed, at the end of the report the command printed.
         */
        const invented = 'changed every tool of the plan';
        const report = [REPORT_ONE_HELD_REST_MOVED, invented,].join('\n',);
        const night = scriptedNight({
          answers: {
            [UPDATE]: updateAnswer({
              report,
              captured: capturedAroundPants(report,),
            },),
          },
          edits: { [UPDATE]: { 'chromapm.lock.json': LOCK_AFTER, }, },
        },);
        const result = await night.run();
        expect(repositoryGroupOf(result.reports,).outcome,).toBe('landed',);
        /**
         What the group says it held apart.
         */
        const [held,] = repositoryGroupOf(result.reports,).heldTools;
        // The invented line alone: Pants's own lifecycle lines are no lines of the report, and the held tool is still read.
        expect(held?.unread,).toEqual([invented,],);
        expect(held?.tools.map((tool,) => tool.id,),).toEqual(['node',],);
        /**
         Everything the owner was told.
         */
        const told = toldOf(night,);
        expect(told,).toContain('not counted clean',);
        expect(told,).toContain(`  ${invented}`,);
      },
    },),
    //endregion The lines Pants writes around the report
  ],
},);
