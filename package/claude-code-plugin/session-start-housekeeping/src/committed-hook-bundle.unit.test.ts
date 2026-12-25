/**
 Starts the committed bundle of session-start-housekeeping the way its manifest does, in a made-up checkout.

 The checkout's daily update status entry and the `file-enforcer` program are stand-ins written by each test:
 nothing here rests on what the real ones print.

 @module
 */

import {
  answerOf,
  commonEventFields,
  type HookFixture,
  makeHookFixture,
  runAsTheManifestDoes,
  expectAnswerWithinTimesOfDoingNothing,
  writeFixtureProgram,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { pathToFileURL, } from 'node:url';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 What the stand-in status entry prints.
 */
const STAND_IN_NOTICE = 'Stand-in: the daily update is switched off.';

/**
 Most this hook's fastest answer may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average near 90 on 30 threads): 2.54 to 3.36
 over fourteen runs of eleven turns each:
 ten of this file alone, three beside the other seven plugins' files and one through the eight Pants tasks at once.
 With five turns the same hook read 2.25 to 3.70.
 */
const MOST_TIMES_DOING_NOTHING = 5.5;

/**
 Turns of each side. This hook starts Git and a shell, so its turns vary more than those of a hook that only reads.
 */
const TURNS = 11;

/**
 The variables that send the hook's sandbox roots into the fixture.

 @param fixture - fixture whose home takes the stand-in for `/tmp`

 @returns the variables

 @example
 ```ts
 sandboxRedirect(fixture,);
 ```
 */
function sandboxRedirect(fixture: HookFixture,) {
  return {
    HOOK_TEST_SANDBOX_PARENT: join(
      fixture.home,
      'stand-in-for-tmp',
    ),
    NODE_OPTIONS: `--import=${
      pathToFileURL(join(
        import.meta.dirname,
        'redirect-sandbox-roots.test-fixture.ts',
      ),).href
    }`,
  };
}

/**
 A stand-in SessionStart event.

 @param fixture - fixture whose work folder the session opens in

 @param source - how the session started

 @returns the event

 @example
 ```ts
 sessionStart({ fixture, source: 'startup', });
 ```
 */
function sessionStart(
  {
    fixture,
    source,
  }: {
    readonly fixture: HookFixture;
    readonly source: 'startup' | 'resume';
  },
) {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'SessionStart',
    source,
  } as const;
}

/**
 Writes a file of the work folder, making its folders.

 @param fixture - fixture that holds the work folder

 @param path - path inside the work folder

 @param content - text of the file

 @example
 ```ts
 await writeInWorkFolder({ fixture, path: 'config', content: '', });
 ```
 */
async function writeInWorkFolder(
  {
    fixture,
    path,
    content,
  }: {
    readonly fixture: HookFixture;
    readonly path: string;
    readonly content: string;
  },
): Promise<void> {
  /**
   Where the file goes.
   */
  const file = join(
    fixture.workFolder,
    path,
  );
  await mkdir(
    resolve(
      file,
      '..',
    ),
    { recursive: true, },
  );
  await writeFile(
    file,
    content,
  );
}

/**
 Runs `git` in the work folder, with the environment every throwaway repository of a test gets.

 @param fixture - fixture that holds the work folder

 @param words - the words after `git`

 @throws Error when Git refused, with what it printed

 @example
 ```ts
 gitInWorkFolder({ fixture, words: ['init', '--quiet',], });
 ```
 */
function gitInWorkFolder(
  {
    fixture,
    words,
  }: {
    readonly fixture: HookFixture;
    readonly words: readonly string[];
  },
): void {
  /**
   What Git left.
   */
  const run = spawnSync(
    standingGitProgram,
    [...words,],
    {
      cwd: fixture.workFolder,
      env: fixtureGitEnvironment(),
      encoding: 'utf8',
    },
  );
  if (run.status !== 0)
    throw new Error(`git ${words.join(' ',)} ended with ${String(run.status,)}: ${run.stderr}`,);
}

await describe({
  name: 'committed session-start-housekeeping bundle',
  concurrency: 1,
  children: [
    it({
      name: 'cleans a checkout at a start, brings its local files up to date and relays the daily update',
      fn: async function testHousekeeping(): Promise<void> {
        await using fixture = await makeHookFixture();
        gitInWorkFolder({
          fixture,
          words: [
            'init',
            '--quiet',
          ],
        },);
        await Promise.all(
          [
            ['file-enforcer.config.jsonc', '{}\n',],
            ['package/monorepo-task/core-exec/src/daily-update-status.ts',
              `process.stdout.write('${STAND_IN_NOTICE}\\n',);\n`,],
            ['package/group/example/dist/final/HEAD/leaked', 'x',],
            ['package/group/example/dist/final/index.mjs', 'export {};\n',],
            ['package/group/plugin/bundle/config', 'x',],
            ['.mcp.json', '{}\n',],
            ['HEAD', '',],
            ['config', 'a user file, not empty\n',],
          ]
            .map(async function writeOne([path, content,],): Promise<void> {
              await writeInWorkFolder({
                fixture,
                path: path ?? '',
                content: content ?? '',
              },);
            },),
        );
        await writeFixtureProgram({
          fixture,
          name: 'file-enforcer',
          source: '#!/bin/sh\nprintf \'%s\\n\' "$*" >> "$HOME/file-enforcer-was-given"\n',
        },);
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: sessionStart({
            fixture,
            source: 'startup',
          },),
          extraEnvironment: sandboxRedirect(fixture,),
        },);
        const answer = answerOf(run,);
        expect(answer.hookSpecificOutput?.additionalContext,).toBe(STAND_IN_NOTICE,);
        expect(answer.systemMessage,).toBeUndefined();
        expect(await readFile(
          join(
            fixture.home,
            'file-enforcer-was-given',
          ),
          'utf8',
        ),).toBe('write --outputs local\n',);
        /**
         What is left in the work folder, by path.
         */
        const left = await readdir(
          fixture.workFolder,
          { recursive: true, },
        );
        expect(left,).toContain('config',);
        expect(left,).toContain('package/group/example/dist/final/index.mjs',);
        expect(left,).not.toContain('.mcp.json',);
        expect(left,).not.toContain('HEAD',);
        expect(left,).not.toContain('package/group/example/dist/final/HEAD',);
        expect(left,).not.toContain('package/group/plugin/bundle/config',);
        /**
         Sandbox roots the hook made, in the folder that stood for `/tmp`.
         */
        const roots = await readdir(join(
          fixture.home,
          'stand-in-for-tmp',
        ),);
        expect(roots,).toContain(`claude-${String(process.getuid?.(),)}`,);
      },
    },),
    it({
      name: 'keeps a .mcp.json that Git tracks',
      fn: async function testKeepsTracked(): Promise<void> {
        await using fixture = await makeHookFixture();
        gitInWorkFolder({
          fixture,
          words: [
            'init',
            '--quiet',
          ],
        },);
        await writeInWorkFolder({
          fixture,
          path: '.mcp.json',
          content: '{}\n',
        },);
        gitInWorkFolder({
          fixture,
          words: [
            'add',
            '--',
            '.mcp.json',
          ],
        },);
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: sessionStart({
            fixture,
            source: 'startup',
          },),
          extraEnvironment: sandboxRedirect(fixture,),
        },);
        expect(run.exitCode,).toBe(0,);
        expect(await readdir(fixture.workFolder,),).toContain('.mcp.json',);
      },
    },),
    it({
      name: 'says nothing and keeps the files of a folder that is no checkout',
      fn: async function testLeavesAlone(): Promise<void> {
        await using fixture = await makeHookFixture();
        await Promise.all(
          [
            '.mcp.json',
            'HEAD',
            'config',
            'notes/refs',
          ]
            .map(async function writeOne(path,): Promise<void> {
              await writeInWorkFolder({
                fixture,
                path,
                content: 'a user file, not empty\n',
              },);
            },),
        );
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: sessionStart({
            fixture,
            source: 'resume',
          },),
          extraEnvironment: sandboxRedirect(fixture,),
        },);
        expect(run.exitCode,).toBe(0,);
        expect(run.answerText,).toBe('',);
        /**
         What is left in the work folder, by path.
         */
        const left = await readdir(
          fixture.workFolder,
          { recursive: true, },
        );
        expect(left.toSorted(),).toStrictEqual([
          '.mcp.json',
          'HEAD',
          'config',
          'notes',
          'notes/refs',
        ],);
      },
    },),
    it({
      name: `starts a session within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        const event = sessionStart({
          fixture,
          source: 'startup',
        },);
        await expectAnswerWithinTimesOfDoingNothing({
          fixture,
          event,
          timeHook: async function timeHook() {
            return await runAsTheManifestDoes({
              fixture,
              pluginRoot: PLUGIN_ROOT,
              event,
              extraEnvironment: sandboxRedirect(fixture,),
            },);
          },
          mostTimes: MOST_TIMES_DOING_NOTHING,
          rounds: TURNS,
        },);
      },
    },),
  ],
},);
