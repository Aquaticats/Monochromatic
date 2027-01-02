/**
 The daily update on a night `chromapm install` could not install every tool its update moved: the lock keeps the new
 version of each tool that installed and goes back to the old one of each tool whose install failed, the step names the
 tools it held back and why, one issue opens for each of them, and the next night moves them again.

 Every effect is a scripted stand-in, so no test touches the network, git, the desktop or the real `gh`.

 @module
 */

import {
  createHash,
} from 'node:crypto';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  dailyUpdateGroups,
  type CommandOutcome,
  type DailyUpdateEffects,
  type GhRequest,
  type GhResult,
  type GroupReport,
  runUpdateWithChecks,
  type UpdateCommand,
  type UpdateWithChecksResult,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
  FIXTURE_REPOSITORY,
  type FixtureWorld,
} from './daily-update-checks-fixture.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';

//region The repository a night runs in

/**
 The lock's schema version.
 */
const SCHEMA_VERSION = 1;

/**
 The plan name the lock records it came from.
 */
const GENERATED_FROM = 'chromapm.plan.jsonc';

/**
 The request every tool of the fixture holds.
 */
const LATEST_REQUEST = '@latest';

/**
 The version all four tools held before the night.
 */
const OLD_VERSION = '1.0.0';

/**
 The version all four tools moved to on the night.
 */
const NEW_VERSION = '2.0.0';

/**
 The version the failed tool reaches on the next night.
 */
const NEXT_VERSION = '3.0.0';

/**
 The four tool ids of the fixture.
 */
const TOOLS = [
  'alpha',
  'beta',
  'gamma',
  'delta',
] as const;

/**
 The tool whose install fails on the night.
 */
const FAILED_TOOL = 'delta';

/**
 The reason the install report gives for the failed tool.
 */
const FAILED_REASON = 'bin install (i) failed for delta: the archive holds a link where a program was';

/**
 The label of the command that resolves the repository lock.
 */
const UPDATE = 'pants --no-pantsd run //:chromapm.update';

/**
 The label of the command that installs the repository lock.
 */
const INSTALL = 'pants --no-pantsd run //:chromapm.install';

/**
 The label of the command that resolves the machine-global lock.
 */
const UPDATE_GLOBAL = 'pants --no-pantsd run //:chromapm.update.global';

/**
 The label of the command that installs the machine-global lock.
 */
const INSTALL_GLOBAL = 'pants --no-pantsd run //:chromapm.install.global';

/**
 The lock path inside the fixture repository.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 A tool's lock row at one version.

 @param id - tool id

 @param version - locked version

 @returns the row
 */
function toolRow({
  id,
  version,
}: {
  readonly id: string;
  readonly version: string;
},) {
  return {
    request: `github:example/${id}${LATEST_REQUEST}`,
    version,
    route: 'archive',
    bins: [id,],
    env: {},
    options: {},
    artifacts: {
      'linux-x64': {
        url: `https://example.invalid/${id}-${version}.tar.gz`,
        sha256: '0'.repeat(64,),
      },
    },
  };
}

/**
 Every tool id mapped to one version.

 @param version - the version each tool holds

 @returns the version of each tool id
 */
function versionsAt(version: string,): Record<string, string> {
  return Object.fromEntries(TOOLS.map(function pair(id,) {
    return [id, version,] as const;
  },),);
}

/**
 The lock text holding every tool at a version, with the digest chromapm writes.

 @param versionOf - version of each tool id

 @returns the lock text
 */
function lockText(versionOf: Readonly<Record<string, string>>,): string {
  /**
   Tool rows in the plan order.
   */
  const tools = Object.fromEntries(TOOLS.map(function rowOf(id,) {
    return [
      id,
      toolRow({
        id,
        version: versionOf[id] ?? OLD_VERSION,
      },),
    ];
  },),);
  /**
   The lock body the digest covers.
   */
  const body = {
    schemaVersion: SCHEMA_VERSION,
    generatedFrom: GENERATED_FROM,
    tools,
  };
  /**
   The digest the lock records last.
   */
  const digest = `sha256:${createHash('sha256',)
    .update(JSON.stringify(body,),)
    .digest('hex',)}`;
  return `${JSON.stringify({
    ...body,
    digest,
  }, undefined, 2,)}\n`;
}

/**
 The lock text read as the lock object it holds.

 @param text - lock text

 @returns the parsed lock
 */
function parsedLock(text: string,) {
  return JSON.parse(text,) as {
    readonly schemaVersion: number;
    readonly generatedFrom: string;
    readonly tools: Readonly<Record<string, { readonly version: string; }>>;
    readonly digest: string;
  };
}

/**
 What one scripted command answers.
 */
type Scripted = {
  readonly exitCode: number;
  readonly output: string;
  readonly standardOutput: string;
};

/**
 What one night is told to answer, and what it reads.
 */
type NightOptions = {
  readonly tracked: Readonly<Record<string, string>>;
  readonly answers: Readonly<Record<string, Scripted>>;
  readonly edits: Readonly<Record<string, Readonly<Record<string, string>>>>;
  readonly globalLock?: string;
  readonly gh?: (request: GhRequest,) => GhResult;
};

/**
 One scripted night: the effects, the world they act on, the journal and the run itself.
 */
type Night = {
  readonly world: FixtureWorld;
  readonly logLines: readonly string[];
  readonly run: () => Promise<UpdateWithChecksResult>;
};

/**
 Builds one scripted night over the package's fixture.

 @param options - tracked files, scripted answers, edits and the stand-in `gh`

 @returns the night
 */
function scriptedNight({
  tracked,
  answers,
  edits,
  globalLock,
  gh,
}: NightOptions,): Night {
  /**
   The package's fixture.
   */
  const packageFixture = fixture({
    tracked,
    edits,
    ...(gh === undefined ? {} : { gh, }),
  },);
  if (globalLock !== undefined)
    packageFixture.world.files.set(FIXTURE_GLOBAL_LOCK, globalLock,);
  /**
   Lines the run writes to the journal.
   */
  const logLines: string[] = [];
  /**
   The effects of the update.
   */
  const HELP_WITH_OPTIONS = 'Options:\n  --failed-tools-keep-their-rows-of <OLD_LOCK>\n  --write-failed-tools <FILE>\n';
  /**
   Stands in for chromapm's two options: writes the JSON report and puts the failed row back in the lock.

   @param command - the install command carrying the two option paths

   @param script - the failure the stand-in was scripted to hit

   @returns what chromapm answers with the options
   */
  function chromapmWithFailedTools(command: UpdateCommand, script: Scripted,): CommandOutcome {
    /**
     Position of the old lock option.
     */
    const oldLockAt = command.argv.indexOf('--failed-tools-keep-their-rows-of',) + 1;
    /**
     Position of the failed-tools file option.
     */
    const failedAt = command.argv.indexOf('--write-failed-tools',) + 1;
    /**
     The old lock file path.
     */
    const oldLockPath = command.argv[oldLockAt] ?? '';
    /**
     The JSON file path.
     */
    const failedPath = command.argv[failedAt] ?? '';
    /**
     The lock the install worked on.
     */
    const currentPath = command.argv.includes('//:chromapm.install.global',)
      ? FIXTURE_GLOBAL_LOCK
      : `${FIXTURE_REPOSITORY}/${LOCK_PATH}`;
    /**
     The old lock's tool rows.
     */
    const beforeTools = (JSON.parse(packageFixture.world.files.get(oldLockPath,) ?? '{}',) as {
      readonly tools?: Readonly<Record<string, unknown>>;
    }).tools ?? {};
    /**
     The current lock, parsed.
     */
    const current = JSON.parse(packageFixture.world.files.get(currentPath,) ?? '{}',) as {
      schemaVersion: number;
      generatedFrom: string;
      tools: Record<string, unknown>;
      digest: string;
    };
    /**
     The rows of every other tool.
     */
    const others = Object.entries(current.tools,)
      .filter(function isAnother([id,],) {
        return id !== FAILED_TOOL;
      },);
    current.tools = Object.fromEntries(Object.hasOwn(beforeTools, FAILED_TOOL,)
      ? [...others, [FAILED_TOOL, beforeTools[FAILED_TOOL],],]
      : others,);
    /**
     The lock body the digest covers.
     */
    const body = {
      schemaVersion: current.schemaVersion,
      generatedFrom: current.generatedFrom,
      tools: current.tools,
    };
    current.digest = `sha256:${createHash('sha256',)
      .update(JSON.stringify(body,),)
      .digest('hex',)}`;
    packageFixture.world.files.set(currentPath, `${JSON.stringify(current, undefined, 2,)}\n`,);
    packageFixture.world.files.set(failedPath, JSON.stringify({ failed: [{ id: FAILED_TOOL, reason: FAILED_REASON, },], },),);
    return {
      exitCode: 0,
      timedOut: false,
      outputScan: script.output,
      outputScanStandardOutput: script.standardOutput,
      outputTail: script.output,
    };
  }
  const effects: DailyUpdateEffects = {
    ...packageFixture.effects,
    runCommand: async function runScripted(command: UpdateCommand,): Promise<CommandOutcome> {
      /**
       What the fixture answers for this command.
       */
      const answered = await packageFixture.effects.runCommand(command,);
      if (command.label === 'chromapm install --help') {
        return {
          ...answered,
          outputScan: HELP_WITH_OPTIONS,
          outputScanStandardOutput: HELP_WITH_OPTIONS,
          outputTail: HELP_WITH_OPTIONS,
        };
      }
      /**
       What this night answers for it instead.
       */
      const script = answers[command.label];
      if (script === undefined) return answered;
      if ((script.exitCode !== 0) && command.argv.includes('--failed-tools-keep-their-rows-of',))
        return chromapmWithFailedTools(command, script,);
      return {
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
 The standard output of a `chromapm install` that could not install one tool: the prose line it prints beside the
 machine-readable last line, built the way `format_sync_report` builds it plus the JSON object the daily update reads.

 @param id - failed tool id

 @param reason - why its install failed

 @returns the standard output text
 */
function installFailedOutput({
  id,
  reason,
}: {
  readonly id: string;
  readonly reason: string;
},): string {
  return [
    `chromapm install: ${String(TOOLS.length - 1,)} installed, 0 unchanged, 1 failed, 0 stayed behind`,
    `chromapm install: ${id} failed: ${reason}`,
    'chromapm install: folders list /home/user/.chromapm/environment.list unchanged',
    '',
  ].join('\n',);
}

/**
 The issue create call of a night, or undefined when the night opened none.

 @param world - what the night recorded

 @returns the create call
 */
function createdIssue(world: FixtureWorld,) {
  return world.ghCalls.findLast(function isCreate(call,) {
    return call.args[1] === 'create';
  },);
}

//endregion The repository a night runs in

await describe({
  name: 'the daily update when one tool of the toolchain cannot be installed',
  children: [
    it({
      name: 'keeps the new rows the install completed, puts back only the failed tool row, names it and tries it next night',
      fn: async () => {
        /**
         The lock before the night.
         */
        const before = lockText(versionsAt(OLD_VERSION,),);
        /**
         The lock the update writes when every tool moved.
         */
        const updated = lockText(versionsAt(NEW_VERSION,),);
        /**
         The lock expected after the night: the failed tool's old row and every other tool's new row.
         */
        const expected = lockText({
          ...versionsAt(NEW_VERSION,),
          [FAILED_TOOL]: OLD_VERSION,
        },);
        /**
         Output the failed install command prints.
         */
        const failedOutput = installFailedOutput({
          id: FAILED_TOOL,
          reason: FAILED_REASON,
        },);
        const night = scriptedNight({
          tracked: {
            [LOCK_PATH]: before,
            'chromapm.plan.jsonc': 'plan',
          },
          answers: {
            [INSTALL]: {
              exitCode: 1,
              output: failedOutput,
              standardOutput: failedOutput,
            },
          },
          edits: {
            [UPDATE]: {
              [LOCK_PATH]: updated,
            },
          },
        },);
        /**
         What the night did.
         */
        const result = await night.run();
        /**
         The repository toolchain group.
         */
        const group = result.reports[0] as GroupReport;
        expect(group.outcome,).toBe('landed',);
        expect(group.committed,).toEqual([LOCK_PATH,],);
        expect(result.exitCode,).toBe(0,);
        /**
         The lock the night committed.
         */
        const lock = night.world.files.get(`${FIXTURE_REPOSITORY}/${LOCK_PATH}`,);
        expect(lock,).toBe(expected,);
        /**
         The parsed expected lock: rows and digest.
         */
        const parsed = parsedLock(expected,);
        expect(parsed.tools[FAILED_TOOL]?.version,).toBe(OLD_VERSION,);
        for (const id of TOOLS) {
          if (id !== FAILED_TOOL)
            expect(parsed.tools[id]?.version,).toBe(NEW_VERSION,);
        }
        /**
         What the journal says the install step held back.
         */
        const logged = night.logLines.join('\n',);
        expect(logged,).toContain(`\`${FAILED_TOOL}\` is held`,);
        expect(logged,).toContain(FAILED_REASON,);
        /**
         The issue the night opened.
         */
        const created = createdIssue(night.world,);
        expect(created,).toBeDefined();
        expect(created?.args,).toContain(`toolchain update held ${FAILED_TOOL}`,);
        expect(created?.stdin,).toContain(`<!-- toolchain-daily-update held=${FAILED_TOOL} -->`,);
        expect(created?.stdin,).toContain(FAILED_REASON,);
        expect(created?.stdin,).not.toContain('held=alpha',);
        expect(created?.stdin,).not.toContain('held=beta',);
        expect(created?.stdin,).not.toContain('held=gamma',);
        /**
         The next night, whose update resolves the failed tool again.
         */
        const next = scriptedNight({
          tracked: {
            [LOCK_PATH]: lock ?? '',
            'chromapm.plan.jsonc': 'plan',
          },
          answers: {},
          edits: {
            [UPDATE]: {
              [LOCK_PATH]: lockText({
                ...versionsAt(NEW_VERSION,),
                [FAILED_TOOL]: NEXT_VERSION,
              },),
            },
          },
          gh: answerLikeAnEmptyTracker,
        },);
        const nextResult = await next.run();
        expect(nextResult.reports[0]?.outcome,).toBe('landed',);
        /**
         The lock after the next night.
         */
        const afterNext = parsedLock(next.world.files.get(`${FIXTURE_REPOSITORY}/${LOCK_PATH}`,) ?? '');
        expect(afterNext.tools[FAILED_TOOL]?.version,).toBe(NEXT_VERSION,);
      },
    },),
    it({
      name: 'keeps the machine-global lock rows the same way and opens no issue for the tools that installed',
      fn: async () => {
        /**
         The lock before the night.
         */
        const before = lockText(versionsAt(OLD_VERSION,),);
        /**
         The lock the update writes when every tool moved.
         */
        const updated = lockText(versionsAt(NEW_VERSION,),);
        /**
         The lock expected after the night.
         */
        const expected = lockText({
          ...versionsAt(NEW_VERSION,),
          [FAILED_TOOL]: OLD_VERSION,
        },);
        /**
         Output the failed global install prints.
         */
        const failedOutput = installFailedOutput({
          id: FAILED_TOOL,
          reason: FAILED_REASON,
        },);
        const night = scriptedNight({
          tracked: {
            [LOCK_PATH]: before,
            'chromapm.plan.jsonc': 'plan',
          },
          globalLock: before,
          answers: {
            [INSTALL_GLOBAL]: {
              exitCode: 1,
              output: failedOutput,
              standardOutput: failedOutput,
            },
          },
          edits: {
            [UPDATE_GLOBAL]: {
              [FIXTURE_GLOBAL_LOCK]: updated,
            },
          },
        },);
        /**
         What the night did.
         */
        const result = await night.run();
        expect(result.reports[1]?.outcome,).toBe('unchanged',);
        expect(result.exitCode,).toBe(0,);
        expect(night.world.files.get(FIXTURE_GLOBAL_LOCK,),).toBe(expected,);
        const logged = night.logLines.join('\n',);
        expect(logged,).toContain(`\`${FAILED_TOOL}\` is held`,);
        expect(logged,).toContain(FAILED_REASON,);
        /**
         The issues the night opened.
         */
        const creates = night.world.ghCalls.filter(function isCreate(call,) {
          return call.args[1] === 'create';
        },);
        expect(creates,).toHaveLength(1,);
        expect(creates[0]?.stdin,).toContain(`<!-- toolchain-daily-update held=${FAILED_TOOL} -->`,);
        expect(creates[0]?.stdin,).toContain(FAILED_REASON,);
      },
    },),
  ],
},);
