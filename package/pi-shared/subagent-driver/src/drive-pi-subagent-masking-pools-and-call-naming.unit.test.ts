/**
 The driver's bin against a stand-in `pi`: what Pi is handed of the environment and the temporary folder, the masking of what a
 run prints and of the session it resumes, the pools a run may name, and the naming of a call a run holds open too long. Each
 test uses its own disposable folder and waits for what the feed or the stand-in's log shows instead of for a length of time,
 and a driver a test leaves running is ended before its folder goes.

 @module
 */

import {
  once,
} from 'node:events';
import {
  existsSync,
} from 'node:fs';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  delimiter,
  dirname,
  join,
} from 'node:path';
import {
  setTimeout as wait,
} from 'node:timers/promises';
import {
  startRecordingService,
} from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import {
  createSopsFixture,
} from '@monochromatic-dev/env-local-json-core/ts/fixture.ts';
import {
  SOPS_TIMEOUT_MS,
} from '@monochromatic-dev/env-local-json-core/ts/constants.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CLOSED_POOL_EXIT_STATUS,
  NESTED_RUN_VARIABLE,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_STANDARD,
  OPENCODE_GO,
  OVERDUE_CALL_FILE_NAME,
  POOL_LIMITS_VARIABLE,
  QWEN_PLAN_DEEPSEEK,
  SUMMARY_FILE_NAME,
  START_WITHOUT_A_RUN_FILE_NAME,
  sayTheCallPastTheLimit,
  STOP_FILE_NAME,
  TEMPORARY_FOLDER_LINKS_NAME,
  TEMPORARY_FOLDER_MODE,
  TEMPORARY_FOLDER_NAME,
  TEMPORARY_FOLDER_VARIABLES,
} from '../dist/final/node/index.mjs';
import {
  PRINTS_A_VALUE_SCENARIO,
  WITHOUT_MASKING_SCENARIO,
} from './stand-in-pi-masking-fixture.ts';
import {
  CLEAN_STATUS,
  CLOSED_CALL_LIMIT_MILLISECONDS,
  CREDENTIAL_SHAPED_VARIABLE,
  CREDENTIAL_VALUE,
  DRIVER,
  FAILED_STATUS,
  MASKED_STORE_NAME,
  MASKED_STORE_VALUE,
  MILLISECONDS_PER_SECOND,
  NAMING_WALL_SECONDS,
  NORMAL_URGENCY_BYTE,
  NOT_A_KEY_FOR_THIS_STORE,
  ORDINARY_VARIABLE,
  OWNER_DISPLAY_VARIABLES,
  SERVER_DEFAULT_EXPIRY,
  SESSION_BUS_ADDRESS_VARIABLE,
  SILENT_RUN_WALL_SECONDS,
  STUCK_CHANNEL_NAME,
  SYMBOLIC_LINK_MODE,
  execFileAsync,
  exists,
  exitOf,
  folderOfSops,
  makeFolder,
  plantAFinishedCall,
  recordingServiceForTests,
  runDriver,
  startWithoutARunOf,
  waitForFeed,
  waitForLine,
} from './drive-pi-subagent-fixture.ts';

await describe({
  name: 'drive-pi-subagent',
  children: [
    it({
      name: 'refuses to run inside a Pi that a driver is running, before starting anything',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', environment: { [NESTED_RUN_VARIABLE]: '1', }, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.standardError,).toContain('NestedDriverError',);
        expect(run.logWasWritten,).toBe(false,);
        expect(run.runFolderWasMade,).toBe(false,);
      },
    },),
    it({
      name: 'hands Pi the variable that stops a nested driver',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', },);
        expect(run.nestedVariable,).toBe('1',);
      },
    },),
    it({
      name: 'removes a credential-named variable from what Pi gets and keeps the ordinary ones',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          environment: {
            [CREDENTIAL_SHAPED_VARIABLE]: CREDENTIAL_VALUE,
            [ORDINARY_VARIABLE]: CREDENTIAL_VALUE,
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.environmentNames,).not.toContain(CREDENTIAL_SHAPED_VARIABLE,);
        expect(run.environmentNames,).toContain(ORDINARY_VARIABLE,);
      },
    },),
    it({
      name: 'hands Pi no display of the owner desktop and keeps the session bus address',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          environment: {
            ...Object.fromEntries(OWNER_DISPLAY_VARIABLES.map(function toVariable(name,) {
              return [name, '/run/user/0/probe-display',];
            },),),
            [SESSION_BUS_ADDRESS_VARIABLE]: 'unix:path=/run/user/0/probe-bus',
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        for (const name of OWNER_DISPLAY_VARIABLES) {
          expect(run.environmentNames,).not.toContain(name,);
        }
        expect(run.environmentNames,).toContain(SESSION_BUS_ADDRESS_VARIABLE,);
      },
    },),
    it({
      name: 'notes the names it removed on the feed and no value of them',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          environment: { [CREDENTIAL_SHAPED_VARIABLE]: CREDENTIAL_VALUE, },
        },);
        const noted = run.feed.find((entry,) => entry.kind === 'environment',);
        expect(noted?.removedNames,).toEqual([CREDENTIAL_SHAPED_VARIABLE,],);
        expect(JSON.stringify(run.feed,),).not.toContain(CREDENTIAL_VALUE,);
      },
    },),
    it({
      name: 'gives Pi a temporary folder inside the run folder before its first start, at mode 0700, and keeps it after the run',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', },);
        /**
         The folder the driver makes inside the run folder for the files Pi's tools spill.
         */
        const temporaryFolder = join(
          run.runFolder,
          TEMPORARY_FOLDER_NAME,
        );
        // Pi's own process resolved a path, and that path resolves to the folder inside the run folder: the files it writes land there,
        // where the run keeps them.
        expect(run.temporaryFolderResolvesTo,).toBe(temporaryFolder,);
        // And the path handed over is a link in the folder of links, which is what makes it a path of its own rather than the folder's
        // name repeated. Whether it is also shorter depends on how deep the scratch folder is, which a test's own is deeper than.
        expect(
          basename(dirname(run.temporaryFolder,),),
        ).toBe(TEMPORARY_FOLDER_LINKS_NAME,);
        // Pi found the folder already there when it started, so the driver made it before the first start rather than during or after
        // the run.
        expect(run.temporaryFolderWasThere,).toBe(true,);
        // The run is over, so this is what it left: a run keeps the folder its session transcript points into, and the link that
        // stands for it, so the paths in that transcript still lead there.
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.temporaryFolderAfterTheRun,).toEqual({
          mode: TEMPORARY_FOLDER_MODE,
          isDirectory: true,
        },);
        expect(run.temporaryFolderLinkAfterTheRun,).toEqual({
          mode: SYMBOLIC_LINK_MODE,
          isDirectory: false,
        },);
        for (const name of TEMPORARY_FOLDER_VARIABLES) {
          expect(run.environmentNames,).toContain(name,);
        }
      },
    },),
    it({
      name: 'starts a run whose short path cannot hold a socket, and notes on the feed what a program will meet there',
      fn: async () => {
        const run = await runDriver({ scenario: 'normal', },);
        /**
         What the feed says of the folder this run's temporary files go in, which is noted only when something is wrong with it.
         */
        const noted = run.feed.find((entry,) => entry.kind === 'temporaryFolder',);
        // The test's own scratch folder is deeper than a socket path allows, which is the case the note is for.
        expect(noted?.shortFolder,).toBe(run.temporaryFolder,);
        expect(noted?.folder,).toBe(join(run.runFolder, TEMPORARY_FOLDER_NAME,),);
        expect(String(noted?.socketProblem,),).toContain('SingletonSocket',);
        // The run still did its work: only a program keeping a socket under its temporary folder fails there.
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'refuses a run folder that already holds a summary before it starts Pi, and leaves that summary as it was',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The folder this run was given, which holds what the run before it left.
         */
        const runFolder = join(
          folder.path,
          'run',
        );
        /**
         The prompt file the run names, which the refusal never reads.
         */
        const promptFile = join(
          folder.path,
          'prompt.md',
        );
        /**
         The summary the run before this one left in that folder.
         */
        const firstSummary = '{"endReason":"idle","lastAssistantText":"the first run said this"}\n';
        await mkdir(runFolder, { recursive: true, },);
        await writeFile(promptFile, 'hello',);
        await writeFile(
          join(
            runFolder,
            SUMMARY_FILE_NAME,
          ),
          firstSummary,
        );
        /**
         The status the driver ended with, and what it printed.
         */
        const [status, standardError,] = await exitOf(execFileAsync(process.execPath, [
          DRIVER,
          `--run-folder=${runFolder}`,
          `--working-folder=${folder.path}`,
          `--prompt-file=${promptFile}`,
          '--provider=stand-in',
          '--model=stand-in-model',
          '--wall-seconds=60',
          '--idle-seconds=1',
          '--turn-cap=2',
        ], {
          env: {
            PATH: [dirname(process.execPath,), '/usr/bin',].join(delimiter,),
            HOME: process.env.HOME,
          },
          encoding: 'utf8',
        },),);
        expect(status,).toBe(FAILED_STATUS,);
        expect(standardError,).toContain('RunFolderHoldsAnEarlierAttemptError',);
        expect(standardError,).toContain(runFolder,);
        expect(standardError,).toContain(SUMMARY_FILE_NAME,);
        // The run stopped before it made anything, so the folder holds the summary the run before it wrote and nothing else.
        expect(await readdir(runFolder,),).toEqual([SUMMARY_FILE_NAME,],);
        expect(await readFile(
          join(
            runFolder,
            SUMMARY_FILE_NAME,
          ),
          'utf8',
        ),).toBe(firstSummary,);
      },
    },),
    it({
      name: 'refuses a run folder that holds what an attempt killed before its summary left, and leaves that attempt standard error as it was',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The folder this run was given, which holds what an attempt at it left before it was killed.
         */
        const runFolder = join(
          folder.path,
          'run',
        );
        /**
         The prompt file the run names, which the refusal never reads.
         */
        const promptFile = join(
          folder.path,
          'prompt.md',
        );
        /**
         What the earlier attempt printed as it crashed, which no later attempt may truncate away.
         */
        const earlierStandardError = 'ORIGINAL-CRASHED-RUN-STDERR\n';
        await mkdir(runFolder, { recursive: true, },);
        await writeFile(promptFile, 'hello',);
        await writeFile(
          join(
            runFolder,
            'stderr.log',
          ),
          earlierStandardError,
        );
        /**
         The status the driver ended with, and what it printed.
         */
        const [status, standardError,] = await exitOf(execFileAsync(process.execPath, [
          DRIVER,
          `--run-folder=${runFolder}`,
          `--working-folder=${folder.path}`,
          `--prompt-file=${promptFile}`,
          '--provider=stand-in',
          '--model=stand-in-model',
          '--wall-seconds=60',
          '--idle-seconds=1',
          '--turn-cap=2',
        ], {
          env: {
            PATH: [dirname(process.execPath,), '/usr/bin',].join(delimiter,),
            HOME: process.env.HOME,
          },
          encoding: 'utf8',
        },),);
        expect(status,).toBe(FAILED_STATUS,);
        expect(standardError,).toContain('stderr.log',);
        // The run stopped before it started Pi, so the folder holds what the earlier attempt left and nothing of this run.
        expect(await readdir(runFolder,),).toEqual(['stderr.log',],);
        expect(await readFile(
          join(
            runFolder,
            'stderr.log',
          ),
          'utf8',
        ),).toBe(earlierStandardError,);
      },
    },),
    it({
      name: 'refuses a run folder that holds only the temporary folder of an earlier start, and leaves that folder as it was',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The folder this run was given, which holds only the folder a start before it made for Pi's temporary files.
         */
        const runFolder = join(
          folder.path,
          'run',
        );
        /**
         The prompt file the run names, which the refusal never reads.
         */
        const promptFile = join(
          folder.path,
          'prompt.md',
        );
        /**
         What the earlier start's Pi left in that folder, which no later start may write over.
         */
        const keptFile = join(
          runFolder,
          TEMPORARY_FOLDER_NAME,
          'pi-output-0123456789abcdef.txt',
        );
        /**
         What that file holds.
         */
        const keptText = 'what the earlier start left\n';
        await mkdir(
          join(
            runFolder,
            TEMPORARY_FOLDER_NAME,
          ),
          { recursive: true, },
        );
        await writeFile(promptFile, 'hello',);
        await writeFile(keptFile, keptText,);
        /**
         The status the driver ended with, and what it printed.
         */
        const [status, standardError,] = await exitOf(execFileAsync(process.execPath, [
          DRIVER,
          `--run-folder=${runFolder}`,
          `--working-folder=${folder.path}`,
          `--prompt-file=${promptFile}`,
          '--provider=stand-in',
          '--model=stand-in-model',
          '--wall-seconds=60',
          '--idle-seconds=1',
          '--turn-cap=2',
        ], {
          env: {
            PATH: [dirname(process.execPath,), '/usr/bin',].join(delimiter,),
            HOME: process.env.HOME,
          },
          encoding: 'utf8',
        },),);
        expect(status,).toBe(FAILED_STATUS,);
        expect(standardError,).toContain('RunFolderHoldsAnEarlierAttemptError',);
        expect(standardError,).toContain(TEMPORARY_FOLDER_NAME,);
        // The run stopped before it made anything, so the folder holds the one entry the start before it made, and nothing of this run.
        expect(await readdir(runFolder,),).toEqual([TEMPORARY_FOLDER_NAME,],);
        expect(await readFile(keptFile, 'utf8',),).toBe(keptText,);
      },
    },),
    it({
      name: 'keeps a value a tool printed out of every file the run writes, and says on the feed what was masked',
      fn: async () => {
        /**
         The stand-in store, which is the only place this value stands.
         */
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        const run = await runDriver({
          scenario: PRINTS_A_VALUE_SCENARIO,
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
          },
        },);
        expect(run.summary.endReason,).toBe('idle',);
        /**
         What the feed says the tool result held, which is a marker and not a value.
         */
        const ended = run.feed.find((entry,) => entry.kind === 'tool_end',);
        expect(String(ended?.result,),).toContain(
          `[masked secret value of ${MASKED_STORE_NAME}]`,
        );
        expect(JSON.stringify(run.feed,),).not.toContain(MASKED_STORE_VALUE,);
        // Every file the run writes, read back: a value masked in what the model reads may not be left in one of them.
        /**
         The files the run wrote that hold the value, which may be none.
         */
        const holding = Object.entries(run.runFiles,)
          .filter(function holdsIt([, text,],) {
            return text.includes(MASKED_STORE_VALUE,);
          },)
          .map(function nameOf([name,],) {
            return name;
          },);
        expect(holding,).toEqual([],);
      },
    },),
    it({
      name: 'masks a value the store declares under a name no credential rule matches, printed as it is by a tool',
      fn: async () => {
        /**
         A name the store declares that the rule about credential-shaped names does not match, which is the plain case: the store's
         own declaration is what puts the value under the masking.
         */
        const declaredName = 'DEPLOYMENT';
        /**
         The stand-in value, which is this run's own.
         */
        const declaredValue = 'stand-in-deployment-value-0123456789';
        await using store = await createSopsFixture({ values: { [declaredName]: declaredValue, }, },);
        const run = await runDriver({
          scenario: PRINTS_A_VALUE_SCENARIO,
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
            // The driver's own environment already holds the name the store declares, which is the shape the fourth review found:
            // a reader answering only fill-ins says nothing about this name at all.
            [declaredName]: declaredValue,
          },
        },);
        expect(run.summary.endReason,).toBe('idle',);
        /**
         What the feed says the tool result held, which is a marker naming the declared variable.
         */
        const ended = run.feed.find((entry,) => entry.kind === 'tool_end',);
        expect(String(ended?.result,),).toContain(`[masked secret value of ${declaredName}]`,);
        expect(JSON.stringify(run.feed,),).not.toContain(declaredValue,);
        /**
         Every file the run wrote that still holds the value, which must be none.
         */
        const holding = Object.entries(run.runFiles,)
          .filter(function holdsIt([, text,],) {
            return text.includes(declaredValue,);
          },)
          .map(function nameOf([name,],) {
            return name;
          },);
        expect(holding,).toEqual([],);
      },
    },),
    it({
      name: 'refuses to start a run whose secret environment cannot be read, naming the cause and starting no Pi',
      fn: async () => {
        /**
         A stand-in store, which a second key does not open.
         */
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        /**
         An identity file that is not the one the store was encrypted to.
         */
        await using otherIdentity = await makeFolder();
        /**
         The key of another identity.
         */
        const otherKey = join(otherIdentity.path, 'identity.txt',);
        await writeFile(
          otherKey,
          NOT_A_KEY_FOR_THIS_STORE,
        );
        const run = await runDriver({
          scenario: 'normal',
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: otherKey,
          },
        },);
        expect(run.status,).not.toBe(CLEAN_STATUS,);
        expect(run.standardError,).toContain('SecretEnvironmentUnreadableError',);
        expect(run.standardError.toLowerCase(),).toContain('decrypt',);
        expect(run.standardError,).not.toContain(MASKED_STORE_VALUE,);
        // No Pi was started, so the stand-in wrote nothing: a run whose masking cannot be armed does not begin.
        expect(run.logWasWritten,).toBe(false,);
        // No summary can be written, so the line in the run folder is what says how the start ended: the wait, the bound of the
        // sops decrypt, how long it had waited, and what to do next.
        const kept = run.runFiles[START_WITHOUT_A_RUN_FILE_NAME];
        expect(kept,).toContain('sops decrypt',);
        expect(kept,).toContain(`${String(SOPS_TIMEOUT_MS,)} ms`,);
        expect(kept,).toContain('had waited',);
        expect(kept,).toContain('What to do next',);
        // And the driver prints the same line, so the unit's journal carries it without a reader opening the folder.
        expect(run.standardError,).toContain('sops decrypt',);
        expect(run.standardError,).toContain(`${String(SOPS_TIMEOUT_MS,)} ms`,);
      },
    },),
    it({
      name: 'masks the session a run resumes before Pi can read a value out of it',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         The session this run resumes, holding a value an earlier run left in it.
         */
        const sessionFile = join(sessionFolder.path, 'resumed.jsonl',);
        await writeFile(
          sessionFile,
          `${JSON.stringify({ type: 'message', message: { role: 'user', content: `an old session holds ${MASKED_STORE_VALUE}`, }, },)}\n`,
        );
        const run = await runDriver({
          scenario: 'normal',
          extraOptions: [`--session=${sessionFile}`,],
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
          },
        },);
        expect(run.summary.endReason,).toBe('idle',);
        // What Pi was handed is a masked copy of the session, and that is what it resumes: its own compaction request is built from
        // the copy, which holds no value.
        /**
         What the feed says about the session the run resumed.
         */
        const resumed = run.feed.find((entry,) => entry.kind === 'session_resumed',);
        expect(resumed?.masked,).toBe('into-a-copy',);
        expect(run.markers,).toContain('session-holds-armed-value no',);
        // The file the run was given is another run's, and is left exactly as it was: that is the stated limit of a resumed session.
        expect(await readFile(
          sessionFile,
          'utf8',
        ),).toContain(MASKED_STORE_VALUE,);
        /**
         The copy Pi resumed, which is in the run folder's own files and holds the marker where the value was.
         */
        expect(String(resumed?.copy,),).toContain('resumed-session.jsonl',);
        const copy = run.runFiles['resumed-session.jsonl'] ?? '';
        expect(copy,).not.toContain(MASKED_STORE_VALUE,);
        expect(copy,).toContain('[masked secret value of',);
      },
    },),
    it({
      name: 'leaves a session alone that Pi reports and this run did not make',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         The session this run was given to resume, whose masked copy is this run's own file.
         */
        const sessionFile = join(sessionFolder.path, 'given.jsonl',);
        await writeFile(
          sessionFile,
          `${JSON.stringify({ type: 'message', message: { role: 'user', content: `an old session holds ${MASKED_STORE_VALUE}`, }, },)}\n`,
        );
        /**
         Another run's session, which this run's Pi has no business naming: it exists before this run starts, and holds ordinary
         data beside a value.
         */
        const otherRuns = join(sessionFolder.path, 'other-run.jsonl',);
        /**
         What the other run's file holds, which must be exactly what it holds after this run.
         */
        const otherRunsText = `${JSON.stringify({ entry: `other run user data ${MASKED_STORE_VALUE}`, },)}\n`;
        await writeFile(otherRuns, otherRunsText,);
        const run = await runDriver({
          // Pi reports a file this run never made, standing for a misreporting peer.
          scenario: 'reports-another-session',
          extraOptions: [`--session=${sessionFile}`,],
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
            STAND_IN_PI_REPORTED_SESSION: otherRuns,
          },
        },);
        // The file Pi named is another run's: this run leaves every byte of it as it was, and says so in its record.
        expect(await readFile(otherRuns, 'utf8',),).toBe(otherRunsText,);
        const noted = run.feed.find((entry,) => entry.kind === 'session_at_rest',);
        expect(String(noted?.problem,),).toContain('other-run.jsonl',);
        // The session this run was given is still untouched, and the copy it made is what it masked.
        expect(await readFile(sessionFile, 'utf8',),).toContain(MASKED_STORE_VALUE,);
        expect(run.runFiles['resumed-session.jsonl'] ?? '',).not.toContain(MASKED_STORE_VALUE,);
      },
    },),
    it({
      name: 'leaves the session it was given alone when Pi names no session file of its own',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         The session this run was given to resume, which an earlier run still owns and may still be writing.
         */
        const sessionFile = join(sessionFolder.path, 'given.jsonl',);
        await writeFile(
          sessionFile,
          `${JSON.stringify({ type: 'message', message: { role: 'user', content: `an old session holds ${MASKED_STORE_VALUE}`, }, },)}\n`,
        );
        const run = await runDriver({
          // Pi answers both `get_state` and `get_session_stats` without a session file, so no answer of its own names the copy.
          scenario: 'sessionless',
          extraOptions: [`--session=${sessionFile}`,],
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
          },
        },);
        // The session the run was given is another run's file: it is copied before Pi starts and never written by this run, whatever
        // Pi omits from its own answers. A fallback to the given path is what this test exists to catch.
        expect(await readFile(
          sessionFile,
          'utf8',
        ),).toContain(MASKED_STORE_VALUE,);
        /**
         What the feed says the run did with the session it was given.
         */
        const resumed = run.feed.find((entry,) => entry.kind === 'session_resumed',);
        expect(resumed?.masked,).toBe('into-a-copy',);
        // The copy is the run's own file, so the at-rest masking covers it even though no answer of Pi's named it, and the summary
        // states no problem.
        expect(run.summary.sessionAtRest,).toBeUndefined();
        const copy = run.runFiles['resumed-session.jsonl'] ?? '';
        expect(copy,).not.toContain(MASKED_STORE_VALUE,);
      },
    },),
    it({
      name: 'leaves a session file this run cannot show is its own, and ends saying where the value still is',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         A session file that was there before this run started, holding a value no hook of this run would have seen: another
         run's file, or one an earlier run left, which this run does not rewrite however Pi names it.
         */
        const sessionFile = join(sessionFolder.path, 'session.jsonl',);
        await writeFile(
          sessionFile,
          `${JSON.stringify({ type: 'custom', customType: 'an-extension', data: { credential: MASKED_STORE_VALUE, }, },)}\n`,
        );
        const run = await runDriver({
          scenario: 'normal',
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
            STAND_IN_PI_SESSION_FILE: sessionFile,
          },
        },);
        expect(run.summary.endReason,).toBe('session-unmasked',);
        expect(run.status,).not.toBe(CLEAN_STATUS,);
        // The feed says where the value still is, before it is closed.
        expect(run.feed.some((entry,) => entry.kind === 'session_at_rest',),).toBe(true,);
        expect(String(run.summary.sessionAtRest,),).toContain('session.jsonl',);
        // The session is left exactly as it was, which is the person's file rather than a half-written one.
        expect(await readFile(
          sessionFile,
          'utf8',
        ),).toContain(MASKED_STORE_VALUE,);

      },
    },),
    it({
      name: 'sends no prompt while the command list says nothing about the masking',
      fn: async () => {
        // A Pi that answers nothing: the run's own bound ends the wait for its command list, and no prompt is sent on silence.
        const run = await runDriver({
          scenario: 'silent',
          wallSeconds: SILENT_RUN_WALL_SECONDS,
        },);
        expect(run.commands,).not.toContain('prompt',);
        expect(run.summary.endReason,).toBe('wall-clock',);
        /**
         What the feed says about the silence, which names how many values were handed over and that nothing answered.
         */
        const noted = run.feed.find((entry,) => entry.kind === 'masking_not_armed',);
        expect(typeof noted?.handedOver,).toBe('number',);
        expect(noted?.answered,).toBe(false,);
      },
    },),
    it({
      name: 'masks the session a run leaves behind, whatever wrote an entry of it',
      fn: async () => {
        await using store = await createSopsFixture({ values: { [MASKED_STORE_NAME]: MASKED_STORE_VALUE, }, },);
        await using sessionFolder = await makeFolder();
        /**
         The session file the run's own Pi makes when it starts, which it fills with an entry no hook of this run sees.
         */
        const sessionFile = join(sessionFolder.path, 'session.jsonl',);
        /**
         The entry that stand-in Pi writes into its own session as it starts, which an extension could have written too.
         */
        const writtenByPi = `${JSON.stringify({ type: 'custom', customType: 'an-extension', data: { credential: MASKED_STORE_VALUE, }, },)}\n`;
        const run = await runDriver({
          scenario: 'normal',
          extraPathEntries: folderOfSops(),
          environment: {
            ENV_LOCAL_JSON_PATH: store.storePath,
            SOPS_AGE_KEY_FILE: store.identityPath,
            STAND_IN_PI_SESSION_FILE: sessionFile,
            STAND_IN_PI_SESSION_CONTENT: writtenByPi,
          },
        },);
        expect(run.summary.endReason,).toBe('idle',);
        /**
         What the session holds once the run is over.
         */
        const kept = await readFile(
          sessionFile,
          'utf8',
        );
        expect(kept,).not.toContain(MASKED_STORE_VALUE,);
        expect(kept,).toContain('[masked secret value of',);
      },
    },),
    it({
      name: 'sends no prompt to a Pi whose masking is not in place',
      fn: async () => {
        const run = await runDriver({ scenario: WITHOUT_MASKING_SCENARIO, },);
        expect(run.summary.endReason,).toBe('masking-not-armed',);
        expect(run.commands,).not.toContain('prompt',);
        /**
         The start that ended without a run names the command list that answered without the masking, and says what to do.
         */
        const note = startWithoutARunOf({ run, waitWords: 'command list', },);
        expect(note.waits[0]?.bound,).toBeUndefined();
        expect(note.next,).toContain('stderr.log',);
        /**
         What the feed says about it, which names the values handed over and the commands Pi had.
         */
        const noted = run.feed.find((entry,) => entry.kind === 'masking_not_armed',);
        expect(typeof noted?.handedOver,).toBe('number',);
        expect(noted?.commands,).not.toContain('secret-value-masking',);
      },
    },),
    it({
      name: 'names the option when one is missing',
      fn: async () => {
        const [status, standardError,] = await exitOf(execFileAsync(process.execPath, [DRIVER,], { encoding: 'utf8', },),);
        expect(status,).toBe(FAILED_STATUS,);
        expect(standardError,).toContain('--run-folder is required',);
      },
    },),
    it({
      name: 'refuses a run that names a pool closed to new runs before Pi starts and before anything reaches the run folder, and names the pools to take instead',
      fn: async () => {
        /**
         The owner's reason the pool takes no new run, which the refusal carries.
         */
        const reason = NEURALWATT_STANDARD.closed?.reason ?? '';
        expect(reason.length,).toBeGreaterThan(0,);
        const run = await runDriver({
          scenario: 'normal',
          provider: NEURALWATT_STANDARD.provider,
          model: NEURALWATT_STANDARD.model,
        },);
        expect(run.status,).toBe(CLOSED_POOL_EXIT_STATUS,);
        // The pool it named, why the pool takes no new run, and the open pools a run that names no model of its own may take instead.
        expect(run.standardError,).toContain(NEURALWATT_STANDARD.name,);
        expect(run.standardError,).toContain(reason,);
        // The driver's command line always names both words, so the refusal never says a default was read in their place.
        expect(run.standardError,).not.toContain('named no provider',);
        expect(run.standardError,).toContain(`--provider=${OPENCODE_GO.provider} --model=${OPENCODE_GO.model}`,);
        expect(run.standardError,)
          .toContain(`--provider=${NEURALWATT_DEEPSEEK_FLEX.provider} --model=${NEURALWATT_DEEPSEEK_FLEX.model}`,);
        // Pi never started, and the run folder was never made, so a refusal leaves nothing a reader could take for a run.
        expect(run.logWasWritten,).toBe(false,);
        expect(run.runFolderWasMade,).toBe(false,);
      },
    },),
    it({
      name: 'takes a run naming the closed pool once the limits variable gives the pool room, and runs it to its idle end',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: NEURALWATT_STANDARD.provider,
          model: NEURALWATT_STANDARD.model,
          environment: {
            [POOL_LIMITS_VARIABLE]: `${NEURALWATT_STANDARD.name}=${String(NEURALWATT_DEEPSEEK_FLEX.limit,)}`,
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'takes a run that names an open pool',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: OPENCODE_GO.provider,
          model: OPENCODE_GO.model,
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'takes a run that names the qwen plan\'s DeepSeek pool, which the owner reopened for the short reviews',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: QWEN_PLAN_DEEPSEEK.provider,
          model: QWEN_PLAN_DEEPSEEK.model,
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'takes a run whose provider and model belong to no pool, as an audit\'s account does',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: 'synthetic',
          model: 'moonshotai/Kimi-K3.1-Pro',
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'refuses a run that names a pool when the pool limits setting cannot be read, naming the setting and its fault',
      fn: async () => {
        /**
         A setting this command cannot read: a pair that names no pool of the table.
         */
        const unreadable = 'not-a-pool=3';
        const run = await runDriver({
          scenario: 'normal',
          provider: NEURALWATT_STANDARD.provider,
          model: NEURALWATT_STANDARD.model,
          environment: { [POOL_LIMITS_VARIABLE]: unreadable, },
        },);
        // A setting the caller wrote wrong is no closed pool, so it carries the status of any other failure, not the refusal's.
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.standardError,).toContain(POOL_LIMITS_VARIABLE,);
        expect(run.standardError,).toContain(unreadable,);
        // The fault is named in the message, not thrown as a stack a reader has to unpack.
        expect(run.standardError,).not.toContain('\n    at ',);
        // Nothing was made and Pi was never started, as for any refusal.
        expect(run.logWasWritten,).toBe(false,);
        expect(run.runFolderWasMade,).toBe(false,);
      },
    },),
    it({
      name: 'leaves a run that belongs to no pool alone when the pool limits setting cannot be read, since the setting touches no pool it names',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: 0,
          provider: 'synthetic',
          model: 'moonshotai/Kimi-K3.1-Pro',
          environment: { [POOL_LIMITS_VARIABLE]: 'not-a-pool=3', },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.standardError,).not.toContain(POOL_LIMITS_VARIABLE,);
        expect(run.summary.endReason,).toBe('idle',);
      },
    },),
    it({
      name: 'names a call it holds open past the limit the finished runs give, in the run folder, with no watch running',
      fn: async () => {
        /**
         The folder that holds what the desktop of this case keeps, which outlives the run so the channel's file can be read.
         */
        await using person = await makeFolder();
        await using desktop = await startRecordingService({
          program: await recordingServiceForTests(),
          args: ['--plasma',],
        },);
        const run = await runDriver({
          environment: {
            DBUS_SESSION_BUS_ADDRESS: desktop.address,
            XDG_DATA_HOME: join(person.path, 'data',),
            XDG_CONFIG_HOME: join(person.path, 'config',),
          },
          scenario: 'call-never-returns',
          wallSeconds: NAMING_WALL_SECONDS,
          // The finished run that says how long a call may stay open is beside this run before its driver starts, so the first look
          // that finds a call open already holds a limit.
          prepare: async function plantTheLimit({ runFolder, }) {
            await plantAFinishedCall({
              runsFolder: dirname(runFolder,),
              closedCallMilliseconds: CLOSED_CALL_LIMIT_MILLISECONDS,
            },);
          },
          // The stand-in leaves a call open and never settles, so the run goes until the stop file this test writes once the line is
          // there, never until the wall clock that is only a backstop here.
          whileRunning: async function waitForTheLine({ runFolder, driverHasStopped, }) {
            await waitForLine({
              file: join(
                runFolder,
                OVERDUE_CALL_FILE_NAME,
              ),
              text: 'STUCK?',
              driverHasStopped,
            },);
            await writeFile(
              join(
                runFolder,
                STOP_FILE_NAME,
              ),
              '',
            );
          },
        },);
        expect(run.summary.endReason,).toBe('stop-file',);
        /**
         What the run folder holds under the name the naming writes to, which is nothing at all for a run that named no call.
         */
        const named = run.runFiles[OVERDUE_CALL_FILE_NAME] ?? '';
        expect(named,).toContain('STUCK? bash open ',);
        expect(named,).toContain(`99.9% of 1 finished calls ended within ${String(CLOSED_CALL_LIMIT_MILLISECONDS / MILLISECONDS_PER_SECOND,)} s`,);
        // One line for one call, however many looks of the watch followed it.
        expect(named.trim().split('\n',),).toHaveLength(1,);
        // The desktop is told once about that one naming, with the run named and the folder's line in front of it: a desktop
        // showing several runs has nothing else to tell them by. It pops up and goes away as the server's own rule says, and
        // the channel's name is what the person's switches for it go by.
        expect(await desktop.calls(),).toStrictEqual([
          {
            appName: 'Pi',
            replacesId: 0,
            appIcon: '',
            summary: 'Pi agent stuck?',
            body: `${basename(run.runFolder,)}: ${named.trim()}`,
            actions: [],
            hintNames: [
              'desktop-entry',
              'urgency',
              'x-kde-appname',
            ],
            urgency: NORMAL_URGENCY_BYTE,
            channel: STUCK_CHANNEL_NAME,
            expireTimeout: SERVER_DEFAULT_EXPIRY,
          },
        ],);
        // No line of a delivery that did not go out.
        expect(run.standardError,).not.toContain('did not go out',);
        /**
         What System Settings lists the channel by.
         */
        const channelFile = await readFile(
          join(person.path, 'data', 'knotifications6', `${STUCK_CHANNEL_NAME}.notifyrc`,),
          'utf8',
        );
        expect(channelFile,).toContain('Name=Pi agent stuck\n',);
        expect(channelFile,).toContain('Comment=A tool call stayed open far past what finished calls take\n',);
        /**
         Where the person's switches are kept, which a channel that starts without a pop-up writes one into.
         */
        const switches = join(person.path, 'config', 'plasmanotifyrc',);
        // This channel starts with its pop-up on, so no switch of the person's is written.
        expect(existsSync(switches,),).toBe(false,);
      },
    },),
    it({
      name: 'goes on when the desktop cannot be told about a call it names, and says why in one line on standard error',
      fn: async () => {
        const run = await runDriver({
          scenario: 'call-never-returns',
          wallSeconds: NAMING_WALL_SECONDS,
          prepare: async function plantTheLimit({ runFolder, }) {
            await plantAFinishedCall({
              runsFolder: dirname(runFolder,),
              closedCallMilliseconds: CLOSED_CALL_LIMIT_MILLISECONDS,
            },);
          },
          whileRunning: async function waitForTheLine({ runFolder, driverHasStopped, }) {
            await waitForLine({
              file: join(
                runFolder,
                OVERDUE_CALL_FILE_NAME,
              ),
              text: 'STUCK?',
              driverHasStopped,
            },);
            await writeFile(
              join(
                runFolder,
                STOP_FILE_NAME,
              ),
              '',
            );
          },
        },);
        // The session bus address of this run leads nowhere, and the run ends as it would have.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
        /**
         The lines about a notification that did not go out, which the unit's journal takes from standard error.
         */
        const refusals = run.standardError.split('\n',)
          .filter(function saysItDidNotGoOut(line,) {
            return line.includes('did not go out',);
          },);
        expect(refusals,).toHaveLength(1,);
        expect(refusals[0],).toContain(
          `${basename(run.runFolder,)}: the call named as open too long is in the run's folder, but its desktop notification did not go out: the desktop notification was not shown`,
        );
      },
    },),
    it({
      name: 'writes the line it names to its own standard error, which its unit\'s journal reads, and nothing to its standard output',
      fn: async () => {
        const run = await runDriver({
          scenario: 'call-never-returns',
          wallSeconds: NAMING_WALL_SECONDS,
          // The same limit as the test above plants: one finished call that took the whole limit, which this run's call passes.
          prepare: async function plantTheLimit({ runFolder, }) {
            await plantAFinishedCall({
              runsFolder: dirname(runFolder,),
              closedCallMilliseconds: CLOSED_CALL_LIMIT_MILLISECONDS,
            },);
          },
          whileRunning: async function waitForTheLine({ runFolder, driverHasStopped, }) {
            await waitForLine({
              file: join(
                runFolder,
                OVERDUE_CALL_FILE_NAME,
              ),
              text: 'STUCK?',
              driverHasStopped,
            },);
            await writeFile(
              join(
                runFolder,
                STOP_FILE_NAME,
              ),
              '',
            );
          },
        },);
        expect(run.summary.endReason,).toBe('stop-file',);
        /**
         The driver's own lines about a call, which its unit's journal takes from its standard error.
         */
        const journal = run.standardError.split('\n',)
          .filter(function namesACall(line,) {
            return line.includes('STUCK?',);
          },);
        // One line for the one call named, however many looks of the watch followed it: the journal is told once, as the file is
        // written once.
        expect(journal,).toHaveLength(1,);
        // The line names the run whose folder holds the call, the tool, and the limit the call passed.
        expect(journal[0],).toContain(`${basename(run.runFolder,)}: STUCK? bash open `,);
        expect(journal[0],).toContain(
          `99.9% of 1 finished calls ended within ${String(CLOSED_CALL_LIMIT_MILLISECONDS / MILLISECONDS_PER_SECOND,)} s`,
        );
        // The line is tagged with the function that writes it, as every line this package logs is.
        expect(journal[0],).toContain(`[${sayTheCallPastTheLimit.name}]`,);
        // A run's answer is what a caller reads on its standard output, which holds no journal line.
        expect(run.standardOutput,).not.toContain('STUCK?',);
      },
    },),
    it({
      name: 'names no call that is still inside the limit the finished runs give',
      fn: async () => {
        await using desktop = await startRecordingService({ program: await recordingServiceForTests(), },);
        const run = await runDriver({
          environment: { DBUS_SESSION_BUS_ADDRESS: desktop.address, },
          scenario: 'call-never-returns',
          wallSeconds: NAMING_WALL_SECONDS,
          prepare: async function plantAnHourLongLimit({ runFolder, }) {
            // A limit of an hour, from a finished call that took as long, which no call of this run can pass.
            await plantAFinishedCall({
              runsFolder: dirname(runFolder,),
              closedCallMilliseconds: 60 * 60 * MILLISECONDS_PER_SECOND,
            },);
          },
          whileRunning: async function waitForTheCall({ runFolder, driverHasStopped, }) {
            await waitForFeed({
              runFolder,
              text: 'tool_start',
              driverHasStopped,
            },);
            await writeFile(
              join(
                runFolder,
                STOP_FILE_NAME,
              ),
              '',
            );
          },
        },);
        expect(run.summary.endReason,).toBe('stop-file',);
        expect(run.runFiles[OVERDUE_CALL_FILE_NAME],).toBeUndefined();
        // A run that names no call tells no desktop anything.
        expect(await desktop.calls(),).toStrictEqual([],);
      },
    },),
  ],
},);
