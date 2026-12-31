/**
 The driver's bin against a stand-in `pi`: how a run takes its start and its prompts, what it reports on its feed and in its
 summary, and the ways it ends, including Pi's own leaving and the limits the run is given. Each test uses its own disposable
 folder and waits for what the feed or the stand-in's log shows instead of for a length of time, and a driver a test leaves
 running is ended before its folder goes.

 @module
 */

import {
  once,
} from 'node:events';
import {
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  setTimeout as wait,
} from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  FEED_PREVIEW_CHARACTERS,
  POLL_MILLISECONDS,
  PROCESSES_RECORD_KIND,
  recordsIn,
  scratchFolderLineOf,
  START_ATTEMPTS,
} from '../dist/final/node/index.mjs';
import {
  ENDS_BY_A_SIGNAL_SCENARIO,
  MESSAGE_BEFORE_SETTLE,
} from './stand-in-pi-prompt-plays-fixture.ts';
import {
  PLANTED_PAUSE_SCENARIO,
} from './stand-in-pi-work-plays-fixture.ts';
import {
  REPORTED_PROCESS_ID,
} from './stand-in-pi-scenario-plays-fixture.ts';
import {
  IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO,
} from './stand-in-pi-ending-with-output-held-fixture.ts';
import {
  INBOX_MEETS_ITS_OWN_TURN_SCENARIO,
  OWN_TURN_REPLY,
  WAKES_ITSELF_SCENARIO,
} from './stand-in-pi-own-turn-plays-fixture.ts';
import {
  COMPACTION_REFUSAL_TEXT,
  LONG_REPLY,
  REPORT_BEFORE_A_NOTICE,
  REPORT_THEN_A_NOTICE_ANSWER_SCENARIO,
  SHORT_ANSWER_TO_A_NOTICE,
  START_FAILURE_ADVICE,
  START_FAILURE_TEXT,
} from './stand-in-pi-records-fixture.ts';
import {
  CLEAN_STATUS,
  COMPACTION_INBOX_MESSAGE,
  FAILED_STATUS,
  FIRST_WALL_CLOCK_SECONDS,
  INBOX_MESSAGE,
  LONG_IDLE_SECONDS,
  LOOKS_THAT_READ_A_FAILING_SCAN,
  MILLISECONDS_PER_SECOND,
  SHORT_START_UP_ANSWER_MILLISECONDS,
  SHORT_WALL_SECONDS,
  START_PAUSE_MILLISECONDS,
  START_PAUSE_SECONDS,
  START_UP_ANSWER_MILLISECONDS_VARIABLE,
  TIMER_TICK_MILLISECONDS,
  dropInInbox,
  endTheWorkLeftRunning,
  makePipe,
  runDriver,
  runUntilItsFeedShowsItsLineBeforeItsClockEnds,
  startWithoutARunOf,
  waitForFeed,
  waitForLine,
} from './drive-pi-subagent-fixture.ts';

await describe({
  name: 'drive-pi-subagent',
  children: [
    it({
      name: 'a run that settles with a zero idle window ends idle, exits 0 and keeps the reply whole',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', idleSeconds: 0, },);
        expect(run.standardError,).toBe('',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe('done',);
        expect(run.summary.settled,).toBe(1,);
        expect(run.summary.turns,).toBe(1,);
        expect(run.summary.piExit?.code,).toBe(0,);
        expect(run.commands,).toContain('get_session_stats',);
      },
    },),
    it({
      name: 'keeps the whole report in the summary when a later short answer to a notice replaced it as the last message',
      fn: async () => {
        const run = await runDriver({
          scenario: REPORT_THEN_A_NOTICE_ANSWER_SCENARIO,
          idleSeconds: 0,
        },);
        expect(run.standardError,).toBe('',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(SHORT_ANSWER_TO_A_NOTICE,);
        expect(run.summary.longestAssistantText,).toBe(REPORT_BEFORE_A_NOTICE,);
      },
    },),
    it({
      name: 'says on its feed which scratch folder its launcher made, and sends that folder\'s path above the brief',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          withAScratchFolder: true,
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        /**
         The feed's own line about the folder, which is where a reader of a run that left a build folder behind looks.
         */
        const noted = run.feed.find((entry,) => entry.kind === 'scratch-folder',);
        expect(noted?.folder,).toBe(run.scratchFolder,);
        /**
         The first prompt Pi was sent.
         */
        const first = run.sentCommands.find((command,) => command.type === 'prompt',);
        expect(first?.message,).toBe(`${scratchFolderLineOf({ folder: run.scratchFolder },)}\n\nhello`,);
      },
    },),
    it({
      name: 'sends the brief alone and says nothing about a scratch folder when no launcher named one',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', idleSeconds: 0, },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.feed.find((entry,) => entry.kind === 'scratch-folder',),).toBeUndefined();
        /**
         The first prompt Pi was sent.
         */
        const first = run.sentCommands.find((command,) => command.type === 'prompt',);
        expect(first?.message,).toBe('hello',);
      },
    },),
    it({
      name: 'a run whose wake meets a turn the agent started itself is kept until that turn ends, and ends with that turn reply',
      fn: async () => {
        const run = await runDriver({ scenario: WAKES_ITSELF_SCENARIO, idleSeconds: 0, },);
        expect(run.standardError,).toBe('',);
        // The agent was awake in a turn of its own before the wake went, so nothing was refused: the run ends on that turn.
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.lastAssistantText,).toBe(OWN_TURN_REPLY,);
        expect(run.markers,).toContain('message-met-an-open-turn',);
        /**
         The messages the driver sent Pi, of which the wake is the last.
         */
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',);
        expect(prompts.length,).toBe(2,);
        // The wake names the streaming behaviour that queues it into the running turn, which is what keeps Pi from refusing it.
        expect(prompts.at(-1)?.streamingBehavior,).toBe('steer',);
        expect(run.markers,).toContain('message-queued steer',);
        /**
         The wake's place in the feed, and the last turn that started before it.
         */
        const woke = run.feed.findIndex((entry,) => entry.kind === 'wake',);
        const turnsStarted = run.feed.map((entry, at,) => ({ at, entry, }),)
          .filter(({ entry, }) => entry.kind === 'turn_start',);
        expect(woke,).toBeGreaterThanOrEqual(0,);
        // The turn the agent started of its own accord was already open when the wake went, and its reply is the run's last.
        expect(turnsStarted.at(-1)?.at,).toBeLessThan(woke,);
        expect(run.feed[woke]?.success,).toBe(true,);
        expect(run.feed[woke]?.disposition,).toBe('queued',);
        expect(run.summary.turns,).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'an inbox message a turn the agent started after the driver read it meets is delivered, not kept aside as refused',
      fn: async () => {
        const run = await runDriver({
          scenario: INBOX_MEETS_ITS_OWN_TURN_SCENARIO,
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            // The agent's own turn ends before the message is published, so the driver's read of the feed says Pi rests.
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: INBOX_MESSAGE, },);
            await waitForFeed({ ...running, text: '"kind":"inbox"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
        // The turn opened as the message went, so the message belongs to it: kept aside, it would never be delivered.
        expect(run.inbox,).toEqual([],);
        /**
         What the feed says about the delivery.
         */
        const delivered = run.feed.find((entry,) => entry.kind === 'inbox',);
        expect(delivered?.success,).toBe(true,);
        // The driver's own read said Pi rested, so it meant the message as a new prompt; the named steering is what a turn that opened
        // after that read took it with.
        expect(delivered?.sentAs,).toBe('prompt',);
        expect(run.markers,).toContain('message-met-an-open-turn',);
        expect(run.markers,).toContain('message-queued steer',);
        /**
         The command the message went as.
         */
        const sent = run.sentCommands.find((command,) => command.message === INBOX_MESSAGE,);
        expect(sent?.type,).toBe('prompt',);
        expect(sent?.streamingBehavior,).toBe('steer',);
      },
    },),
    // This holds the end-to-end delivery path; the race of a settle read between the inbox
    // scan and the decision is held by `checks the inbox again when Pi settled after the watch
    // read it` in `watch-pi-run.unit.test.ts`.
    it({
      name: 'an inbox message Pi refused while a manual compaction ran is delivered on the next look, not kept aside',
      fn: async () => {
        const run = await runDriver({
          scenario: 'compaction-refuses-the-inbox-message',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: COMPACTION_INBOX_MESSAGE, },);
            // Pi answers the message as a session that is compacting, which refuses the moment rather than the message.
            await waitForLine({ ...running, file: running.log, text: 'marker prompt-refused-while-compacting', },);
            // The message went back to the inbox, and the look after the refusal sends it again.
            await waitForLine({ ...running, file: running.log, text: 'marker message-taken-after-compacting', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
        // A compaction is not a refusal of the message: nothing of it was kept aside, and the message reached Pi.
        expect(run.inbox,).toEqual([],);
        /**
         What the feed says about the two sends.
         */
        const attempts = run.feed.filter((entry,) => entry.kind === 'inbox',);
        expect(attempts.map((entry,) => entry.success,),).toEqual([false, true,],);
        expect(attempts[0]?.error,).toBe(COMPACTION_REFUSAL_TEXT,);
        /**
         The commands the message went as, which are one per attempt.
         */
        const sends = run.sentCommands.filter((command,) => command.message === COMPACTION_INBOX_MESSAGE,);
        expect(sends.map((command,) => command.type,),).toEqual(['prompt', 'prompt',],);
        expect(sends.map((command,) => command.streamingBehavior,),).toEqual(['steer', 'steer',],);
        expect(run.markers,).toContain('prompt-refused-while-compacting',);
        expect(run.markers,).toContain('message-taken-after-compacting',);
      },
    },),
    it({
      name: 'a zero idle window still lets Pi answer a message already queued when it settles',
      fn: async () => {
        const run = await runDriver({ scenario: 'inbox-before-settle', idleSeconds: 0, },);
        expect(run.standardError,).toBe('',);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.inbox,).toEqual([],);
        expect(run.sentCommands.some((command,) => (command.type === 'prompt') && (command.message === MESSAGE_BEFORE_SETTLE)),)
          .toBe(true,);
        // A prompt rather than a steer shows that the first settle came before delivery.
        expect(run.feed.find((entry,) => entry.kind === 'inbox')?.sentAs,).toBe('prompt',);
        expect(run.summary.settled,).toBe(2,);
      },
    },),
    it({
      name: 'keeps the whole reply in the summary and only a preview on the feed',
      fn: async () => {
        const run = await runDriver({ scenario: 'long-reply', },);
        expect(run.summary.lastAssistantText,).toBe(LONG_REPLY,);
        const assistant = run.feed.filter((entry,) => entry.kind === 'assistant',).at(-1,);
        const preview = String(assistant?.text,);
        expect(preview.length,).toBeLessThan(LONG_REPLY.length,);
        expect(
          preview.startsWith(LONG_REPLY.slice(0, FEED_PREVIEW_CHARACTERS.assistantText,),),
        ).toBe(true,);
      },
    },),
    it({
      name: 'passes the provider, the model and each extra word to Pi as whole arguments',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          extraOptions: ['--session=/a folder/with spaces.jsonl', '--pi-argument=--extension', '--pi-argument=/a folder/x.ts',],
        },);
        // The masking extension's own words come first, then the main-checkout guard's, so the words a caller adds are read after
        // them.
        expect(run.piArguments.slice(0, 2,),).toEqual(['--mode', 'rpc',],);
        expect(run.piArguments[2],).toBe('--extension',);
        expect(run.piArguments[3],).toContain('secret-value-masking-extension',);
        expect(run.piArguments[4],).toBe('--extension',);
        expect(run.piArguments[5],).toContain('main-checkout-guard-extension',);
        expect(run.piArguments[6],).toBe('--extension',);
        expect(run.piArguments[7],).toContain('ended-command-notice-extension',);
        expect(run.piArguments.slice(8,),).toEqual([
          '--provider',
          'stand-in',
          '--model',
          'stand-in-model',
          '--session',
          '/a folder/with spaces.jsonl',
          '--extension',
          '/a folder/x.ts',
        ],);
      },
    },),
    it({
      name: 'sends the prompt file and each inbox message whole to Pi',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          promptText: 'the prompt from the file',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'a steering message', },);
            await waitForFeed({ ...running, text: '"preview":"a steering message"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).map((command,) => command.message),)
          .toEqual(['the prompt from the file', 'a steering message',],);
      },
    },),
    it({
      name: 'reads the state, the commands and the statistics Pi starts with',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', },);
        expect(run.feed.find((entry,) => entry.kind === 'state',),).toMatchObject({
          model: 'stand-in-model',
          thinkingLevel: 'xhigh',
        },);
        expect(run.feed.find((entry,) => entry.kind === 'commands',)?.names,).toEqual([
          'bash',
          'edit',
          'secret-value-masking',
        ],);
        // The stand-in makes a session file of its own at its start, as Pi does for a fresh run, so the statistics name that file.
        expect(run.summary.sessionStats,).toMatchObject({ cost: 0.5, },);
        expect(String((run.summary.sessionStats as { readonly sessionFile?: string }).sessionFile,),).toContain('stand-in-session-',);
      },
    },),
    it({
      name: 'leaves the statistics empty when Pi answers with neither data nor an error',
      fn: async () => {
        const run = await runDriver({ scenario: 'statless', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.sessionStats,).toBeNull();
      },
    },),
    it({
      name: 'with a zero idle window, keeps a run until its build ends, sends the agent back and reads its reply',
      fn: async () => {
        const run = await runDriver({ scenario: 'leaves-work-running', idleSeconds: 0, },);
        expect(run.standardError,).toBe('',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        // The agent was woken, and its reply is what the run ended with rather than the turn it had already finished.
        expect(run.summary.lastAssistantText,).toBe('the build finished and the task goes on',);
        /**
         The messages the driver sent Pi, in order.
         */
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',)
          .map((command,) => String(command.message,),);
        expect(prompts.length,).toBe(2,);
        expect(prompts[1],).toContain('The work you left running when your turn ended has ended:',);
        expect(prompts[1],).toContain('native-build',);
        /**
         The feed's own record of the wait and of the wake, in the order the driver wrote them.
         */
        const waiting = run.feed.findIndex((entry,) => entry.kind === 'waiting',);
        const woke = run.feed.findIndex((entry,) => entry.kind === 'wake',);
        expect(waiting,).toBeGreaterThanOrEqual(0,);
        expect(String(run.feed[waiting]?.problem,),).toContain('native-build',);
        expect(woke,).toBeGreaterThan(waiting,);
        expect(run.feed[woke]?.success,).toBe(true,);
      },
    },),
    it({
      name: 'a run whose tool answered with more than a feed line keeps of it ends idle, with the answer whole on the feed',
      fn: async () => {
        const run = await runDriver({ scenario: 'process-answer-longer-than-a-line', },);
        // The end reason is the subject: the tool's answer was longer than a feed line keeps, and the run still did its work.
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.piExit?.code,).toBe(0,);
        // Nothing was read badly: the whole answer sits on the feed as a record of its own, which is what the driver reads to
        // tell whether work of the run's still runs.
        expect(run.summary.workProblem,).toBeUndefined();
        /**
         The record that keeps the tool's answer whole.
         */
        const answered = run.feed.find((entry,) => entry.kind === PROCESSES_RECORD_KIND,);
        expect(answered,).toBeDefined();
        expect(recordsIn(answered?.processes,).map((process,) => process.id,),).toEqual([REPORTED_PROCESS_ID,],);
      },
    },),
    it({
      name: 'a run that settled and whose Pi exited 0 is kept when the read of its work fails, and the failure sits beside its ending',
      fn: async () => {
        // The process folder is a file, so the driver's read of it fails as a damaged process table would. That read is the last
        // thing between a settled run and its end, and it fails after the agent did its work and Pi exited 0: nothing says whether
        // the work the run left running ended, so the run must not read as one that finished, and a single failed read must not end
        // it either. The stop file ends the run here, because a read that never answers is answered by the span in
        // `watch-pi-run.unit.test.ts`, where a clock a control moves reaches it without waiting.
        const run = await runDriver({
          scenario: 'normal',
          environment: { PI_RUNS_PROCESS_FOLDER: '/dev/null', },
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"work-unreadable"', },);
            // The read is asked again on every look, so a driver that ended a settled run on its first failed read would be gone
            // before these looks are spent.
            await wait(POLL_MILLISECONDS * LOOKS_THAT_READ_A_FAILING_SCAN,);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.summary.endReason,).toBe('stop-file',);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.piExit?.code,).toBe(0,);
        expect(run.summary.settled,).toBe(1,);
        // The summary says what could not be read, and never that the driver failed: one failed read is no driver failure.
        expect(String(run.summary.workProblem,),).toContain('ENOTDIR',);
        expect(run.summary.driverError,).toBeUndefined();
        /**
         The feed's own line for that failure, written once although the read is asked on every look.
         */
        const unreadable = run.feed.filter((entry,) => entry.kind === 'work-unreadable',);
        expect(unreadable.length,).toBe(1,);
        expect(String(unreadable[0]?.failure,),).toContain('ENOTDIR',);
      },
    },),
    it({
      name: 'ends a run at its wall clock while the build it left still runs, and says on the feed what it waited for',
      fn: async () => {
        /**
         The first run that reached the wait for its own work before its wall clock ended, with the work it left behind living
         longer than every clock the run was given.
         */
        const { run } = await runUntilItsFeedShowsItsLineBeforeItsClockEnds({
          scenario: 'leaves-work-running-past-its-wall-clock',
          kind: 'waiting',
          // The last-stretch message goes out in the last fifth of the clock, which a slow machine can spend before it is sent.
          alsoReached: {
            by: (reached,) => reached.sentCommands.filter((command,) => command.type === 'prompt').length > 1,
            what: 'the prompt of its last stretch',
          },
          // The work this run leaves behind outlasts the clock it was given, so only that clock can end the run.
          workOutlastsTheClock: true,
          idleSeconds: 0,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        // The first prompt is the brief; the only later prompt is the last-stretch steering message, which asks the run to commit,
        // end its machines and write its report as its last message, and never asks the agent to go on working while its work runs.
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',);
        expect(prompts,).toHaveLength(2,);
        expect(prompts[0]?.message,).toBe('hello',);
        const steering = String(prompts[1]?.message,);
        expect(steering,).toContain('left of this run\'s wall clock',);
        expect(steering,).toContain('write your report as your last message',);
        expect(steering,).toContain('The run ends at whichever of its wall clock and its turn cap is reached first',);
        expect(steering,).not.toContain('still working',);
        expect(run.feed.some((entry,) => entry.kind === 'last_stretch',),).toBe(true,);
        /**
         The feed's own record of the wait, and of why the run ended while it waited.
         */
        const waiting = run.feed.find((entry,) => entry.kind === 'waiting',);
        expect(waiting,).toBeDefined();
        expect(String(waiting?.problem,),).toContain('native-build',);
        expect(run.feed.some((entry,) => String(entry.problem,).includes('waited for the work it left running',)),)
          .toBe(true,);
      },
    },),
    it({
      name: 'reaches its wait behind a planted pause on a longer clock whose work still outlasts it',
      fn: async () => {
        /**
         The first run that showed the wait, from a run whose own turn the stand-in held past the life the work it started ships
         with. The planted pause is longer than the first wall clock, so the first run ends at its clock before the line and the
         helper gives a longer clock, whose work outlasts that clock too.
         */
        const { run, clocksTriedMilliseconds } = await runUntilItsFeedShowsItsLineBeforeItsClockEnds({
          scenario: PLANTED_PAUSE_SCENARIO,
          kind: 'waiting',
          workOutlastsTheClock: true,
          idleSeconds: 0,
        },);
        /**
         The first wall clock every run here is given.
         */
        const firstClockMilliseconds = FIRST_WALL_CLOCK_SECONDS * MILLISECONDS_PER_SECOND;
        expect(clocksTriedMilliseconds[0],).toBe(firstClockMilliseconds,);
        expect(clocksTriedMilliseconds.length,).toBeGreaterThan(1,);
        expect(clocksTriedMilliseconds.slice(1).every((clock) => clock > firstClockMilliseconds),).toBe(true,);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        /**
         The feed's own record of the wait this longer clock reached.
         */
        const waiting = run.feed.find((entry,) => entry.kind === 'waiting',);
        expect(waiting,).toBeDefined();
        expect(String(waiting?.problem,),).toContain('native-build',);
      },
    },),
    it({
      name: 'a rejected first prompt fails at once instead of waiting for the wall clock',
      fn: async () => {
        const run = await runDriver({ scenario: 'reject', },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('prompt-rejected',);
        expect(run.standardError,).toContain('prompt-rejected',);
      },
    },),
    it({
      name: 'a Pi whose compaction outlives the run ends at the wall clock, and the summary and the message name the compaction',
      fn: async () => {
        const { run } = await runUntilItsFeedShowsItsLineBeforeItsClockEnds({
          scenario: 'compaction-never-ends',
          kind: 'compaction_start',
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        expect(run.feed.some((entry,) => entry.kind === 'compaction_start'),).toBe(true,);
        expect(String(run.summary.compactionProblem,),).toContain('compacting',);
        expect(run.standardError,).toContain('compacting',);
      },
    },),
    it({
      name: 'a Pi that crashes at start is started again until its tries are spent, and the run ends as pi-exited-before-prompt',
      fn: async () => {
        const run = await runDriver({
          scenario: 'crash',
          extraOptions: [`--start-pause-seconds=${String(START_PAUSE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited-before-prompt',);
        expect(run.summary.piExit?.code,).toBe(3,);
        expect(run.summary.piStartAttempts,).toBe(START_ATTEMPTS,);
        expect(run.summary.piStartStoppedBy,).toBe('tries-spent',);
        expect(run.standInStarts,).toBe(START_ATTEMPTS,);
      },
    },),
    it({
      name: 'a start that exits before it takes the prompt once is started again, and the run ends as the run it was',
      fn: async () => {
        const run = await runDriver({
          scenario: 'exits-before-prompt-once',
          extraOptions: [`--start-pause-seconds=${String(START_PAUSE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe('done',);
        // Two starts made, and the run went on after the second of them.
        expect(run.summary.piStartAttempts,).toBe(2,);
        expect(run.standInStarts,).toBe(2,);
        expect(run.summary.piStartStoppedBy,).toBeUndefined();
        /**
         The start that failed, as the summary carries it.
         */
        const failed = run.summary.piStartFailures ?? [];
        expect(failed,).toHaveLength(1,);
        expect(failed[0]?.attempt,).toBe(1,);
        expect(failed[0]?.exit.code,).toBe(1,);
        expect(failed[0]?.pauseMilliseconds,).toBe(START_PAUSE_MILLISECONDS,);
        // Pi's own words, in the summary, so a reader needs no log for why the first start did not go on.
        expect(failed[0]?.standardErrorLines,).toEqual([START_FAILURE_TEXT, START_FAILURE_ADVICE,],);
        expect(failed[0]?.reason,).toBe(START_FAILURE_TEXT,);
        // Both starts are in the run's record, in the order they happened.
        expect(run.feed.filter((entry,) => entry.kind === 'start_exited',).map((entry,) => entry.attempt,),)
          .toEqual([1,],);
        /**
         The feed's own record of the start the driver made after that one.
         */
        const again = run.feed.filter((entry,) => entry.kind === 'start_again',);
        expect(again,).toHaveLength(1,);
        expect(again[0]?.attempt,).toBe(2,);
        expect(again[0]?.of,).toBe(START_ATTEMPTS,);
        expect(again[0]?.pauseMilliseconds,).toBe(START_PAUSE_MILLISECONDS,);
        // The prompt was taken by the second start, which is what the run's own record says.
        expect(run.feed.filter((entry,) => entry.kind === 'prompt_sent',).at(-1,)?.success,).toBe(true,);
      },
    },),
    it({
      name: 'a start that exits before its prompt on every try ends the run at once, with the cause in its summary',
      fn: async () => {
        const run = await runDriver({
          scenario: 'exits-before-prompt-always',
          extraOptions: [`--start-pause-seconds=${String(START_PAUSE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        // Told apart, by its own reason, from a Pi that left a run which had taken the prompt.
        expect(run.summary.endReason,).toBe('pi-exited-before-prompt',);
        // Every start the driver allows was made, and the run did not wait its wall clock out.
        expect(run.summary.piStartAttempts,).toBe(START_ATTEMPTS,);
        expect(run.standInStarts,).toBe(START_ATTEMPTS,);
        expect(run.summary.piStartStoppedBy,).toBe('tries-spent',);
        /**
         Every start that failed, which is one per start made.
         */
        const failed = run.summary.piStartFailures ?? [];
        expect(failed,).toHaveLength(START_ATTEMPTS,);
        expect(failed.map((start,) => start.attempt,),).toEqual([1, 2, 3,],);
        expect(failed.map((start,) => start.pauseMilliseconds,),)
          .toEqual([START_PAUSE_MILLISECONDS, START_PAUSE_MILLISECONDS, 0,],);
        for (const start of failed) {
          expect(start.exit.code,).toBe(1,);
          expect(start.standardErrorLines,).toEqual([START_FAILURE_TEXT, START_FAILURE_ADVICE,],);
          expect(start.reason,).toBe(START_FAILURE_TEXT,);
        }
        // The reason the driver prints names the cause, so nobody has to open a log to read it.
        expect(run.standardError,).toContain('pi-exited-before-prompt',);
        expect(run.standardError,).toContain(`each of its ${String(START_ATTEMPTS,)} starts`,);
        expect(run.standardError,).toContain(START_FAILURE_TEXT,);
        /**
         What the summary and the run folder say of the start that ended without a run: both waits that ended it, the bound of
         the one that refused another start, and what to do next.
         */
        const note = startWithoutARunOf({ run, waitWords: 'which ended when Pi went', },);
        expect(note.waits.map(function waitInWords(one,) {
          return one.wait;
        },).join(' ',),).toContain('not started again',);
        expect(note.waits.at(-1,)?.bound,).toBe(`${String(START_ATTEMPTS,)} starts`,);
        expect(note.next,).toContain('standard error',);
        // Nothing of the run happened: no turn, and no prompt Pi took.
        expect(run.summary.turns,).toBe(0,);
        expect(run.feed.some((entry,) => (entry.kind === 'prompt_sent') && (entry.success === true)),).toBe(false,);
      },
    },),
    it({
      name: 'a Pi that takes the prompt and then exits is not started again',
      fn: async () => {
        const run = await runDriver({
          scenario: 'exits-after-prompt',
          extraOptions: [`--start-pause-seconds=${String(START_PAUSE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        // One start: the prompt was taken, so work may have begun and no second Pi is made.
        expect(run.standInStarts,).toBe(1,);
        expect(run.summary.piStartAttempts,).toBe(1,);
        expect(run.summary.piStartFailures,).toBeUndefined();
        expect(run.feed.some((entry,) => entry.kind === 'start_again'),).toBe(false,);
        expect(run.feed.some((entry,) => entry.kind === 'start_exited'),).toBe(false,);
      },
    },),
    it({
      name: 'a Pi that cannot be started ends the run as pi-exited and says why',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', withoutPi: true, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        expect(String(run.summary.piExit?.processError,),).toContain('ENOENT',);
      },
    },),
    it({
      name: 'a Pi that exits while the watch runs ends it as pi-exited',
      fn: async () => {
        const run = await runDriver({
          scenario: 'crash-on-inbox-message',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForLine({ ...running, file: running.log, text: '"message":"hello"', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'leave now', },);
          },
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        expect(run.feed.find((entry,) => entry.kind === 'inbox',)?.error,).toBe('pi exited',);
      },
    },),
    it({
      name: 'a Pi ended by a signal in the middle ends the run as pi-exited and carries the signal',
      fn: async () => {
        /**
         The run, whose Pi ends itself by `SIGKILL` once its turn is on the feed: the kernel's own way of ending the process it
         picks for memory, which leaves no exit code for anything to read.
         */
        const run = await runDriver({
          scenario: ENDS_BY_A_SIGNAL_SCENARIO,
          idleSeconds: LONG_IDLE_SECONDS,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        // The signal is the whole record of how Pi went, and a killed process has no code beside it.
        expect(run.summary.piExit?.signal,).toBe('SIGKILL',);
        expect(run.summary.piExit?.code,).toBeUndefined();
        // The prompt was taken and its turn started before Pi went, so the run was under way, and no second Pi is made.
        expect(run.summary.turns,).toBe(1,);
        expect(run.standInStarts,).toBe(1,);
      },
    },),
    it({
      name: 'a Pi whose output a tool holds after SIGKILL is recorded gone, not pi-not-stopped',
      fn: async () => {
        const run = await runDriver({
          scenario: IGNORES_ENDING_WITH_OUTPUT_HELD_SCENARIO,
          idleSeconds: 0,
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        // The summary says what was seen: Pi left by the driver's SIGKILL, and no problem claims it was still running.
        expect(run.summary.piExit?.signal,).toBe('SIGKILL',);
        expect(run.feed.some((entry,) => String(entry.problem,).includes('still running')),).toBe(false,);
        await endTheWorkLeftRunning(run.markers,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'a run whose start-up stalls ends at the wall clock instead of on a rejected prompt',
      fn: async () => {
        const run = await runDriver({ scenario: 'silent', wallSeconds: SHORT_WALL_SECONDS, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        // The statistics ask after the wall clock ends by the teardown's own bound, not by Pi answering it.
        expect(String(run.summary.sessionStats,),).toContain('no answer',);
      },
    },),
    it({
      name: 'a run whose Pi never answers its state says which wait ended it, at what bound, and for how long',
      fn: async () => {
        const run = await runDriver({
          scenario: 'silent',
          environment: { [START_UP_ANSWER_MILLISECONDS_VARIABLE]: String(SHORT_START_UP_ANSWER_MILLISECONDS,), },
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('prompt-rejected',);
        // One start: a Pi that answered nothing is not a Pi that left, so no start is made again after it.
        expect(run.summary.piStartAttempts,).toBe(1,);
        /**
         The note the start left, checked against the file in the run folder and the words the driver printed.
         */
        const note = startWithoutARunOf({ run, waitWords: 'get_state', },);
        // Both asks that went unanswered are named, which is the two the recorded runs of 2026-11-26 spent 120 s each on.
        expect(note.waits.map(function waitInWords(one,) {
          return one.wait;
        },).join('; ',),).toContain('get_commands',);
        expect(note.waits[0]?.bound,).toBe(`${String(SHORT_START_UP_ANSWER_MILLISECONDS,)} ms`,);
        expect(note.waits[0]?.waitedMilliseconds,).toBeGreaterThanOrEqual(SHORT_START_UP_ANSWER_MILLISECONDS - TIMER_TICK_MILLISECONDS,);
        expect(note.what,).toContain('sent no prompt',);
        expect(note.next.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'a run that never settles ends at the wall clock, and Pi is stopped with it',
      fn: async () => {
        const run = await runDriver({ scenario: 'never-settles', wallSeconds: SHORT_WALL_SECONDS, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('wall-clock',);
        // The teardown asks a Pi the record still holds at work to abort, which is shown without a clock at all in "a message
        // dropped between agent_end and agent_settled goes as a steer". Here the run may reach its wall clock before Pi has
        // started a turn, so no abort is owed; what a run over its wall clock always ends with is Pi stopped and recorded.
        expect(run.summary.piExit,).toBeDefined();
      },
    },),
    it({
      name: 'a Pi that fails while it is asked for its statistics leaves the run pi-exited, not idle',
      fn: async () => {
        const run = await runDriver({ scenario: 'crash-on-stats', },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('pi-exited',);
        expect(run.summary.piExit?.code,).toBe(3,);
      },
    },),
    it({
      name: 'a run over its turn cap ends as turn-cap',
      fn: async () => {
        const run = await runDriver({ scenario: 'many-turns', },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('turn-cap',);
      },
    },),
    it({
      name: 'a stop file ends the run cleanly',
      fn: async () => {
        const run = await runDriver({
          scenario: 'never-settles',
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"prompt_sent"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
      },
    },),
    it({
      name: 'a failure in the driver itself still stops Pi and writes a summary that names it',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          withoutPrompt: true,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('driver-failed',);
        expect(String(run.summary.driverError,),).toContain('ENOENT',);
        expect(run.summary.piExit?.code,).toBe(0,);
      },
    },),
    it({
      name: 'a prompt file that is a named pipe fails the run instead of waiting for a writer',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          withoutPrompt: true,
          prepare: async ({ promptFile, },) => {
            await makePipe(promptFile,);
          },
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('driver-failed',);
        expect(String(run.summary.driverError,),).toContain('not an ordinary file',);
      },
    },),
  ],
},);
