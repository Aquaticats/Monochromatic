/**
 What the committed stop hook does to the drive when a turn ends, and what it starts.

 The person waits for the answer of the hook at the end of every turn.
 A fast drive hides the disk work of an answer, so the work is counted and never timed:
 the transcript may be read once, the verdict is appended to its log once, each file of the plugin is read once,
 and the only programs started are the bundle and the Node that runs it.

 The shared logger's own log folder is left out of the count:
 what it does there belongs to every program that logs, and not to this hook.

 Linux and `strace` only.

 @module
 */

import {
  commandTheManifestRuns,
  makeHookFixture,
  pluginHookEnvironment,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import {
  describe,
  expect,
  it,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import { countDiskWork, } from '@monochromatic-dev/test-harness-core/ts/count-disk-work-of-a-run.ts';
import {
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import {
  readFile,
  realpath,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  offlineJudgeEnvironment,
  stopped,
} from './stopped-turn.test-fixture.ts';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 Committed bundle the manifest names.
 */
const BUNDLE_PATH = join(
  PLUGIN_ROOT,
  'bundle',
  'node',
  'index.mjs',
);

/**
 Looks a recursive `mkdir` gives a folder that is there already: the refused call and Node's own look after it.
 */
const LOOKS_TO_MAKE_A_FOLDER_THAT_IS_THERE = 2;

/**
 For a kind of work this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

await describe({
  name: 'how much disk the committed stop-reminder takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads the transcript and each of its files once, appends one verdict and starts no program besides Node',
      fn: async () => {
        await using fixture = await makeHookFixture();
        /**
         Variables of the offline judge.
         */
        const environment = offlineJudgeEnvironment();
        /**
         The event of the counted stop.
         */
        const event = await stopped(fixture,);
        /**
         Folder of the hook's own records.
         */
        const stateFolder = join(
          fixture.home,
          '.local',
          'state',
          'monochromatic',
          'stop-reminder',
        );
        /**
         Log the hook appends each verdict to.
         */
        const verdictsPath = join(
          stateFolder,
          'verdicts.jsonl',
        );
        /**
         The hook as the manifest and Claude Code start it.
         */
        const stop = {
          command: '/bin/sh',
          args: [
            '-c',
            await commandTheManifestRuns({
              pluginRoot: PLUGIN_ROOT,
              event,
            },),
          ],
          input: JSON.stringify(event,),
          env: {
            ...fixture.environment,
            ...pluginHookEnvironment({
              fixture,
              pluginRoot: PLUGIN_ROOT,
              extraEnvironment: environment,
            },),
          },
          cwd: fixture.workFolder,
        };
        // The first stop of a home makes the folders that every later stop finds; the second one is judged.
        await countDiskWork({
          ...stop,
          folders: [fixture.home,],
        },);

        /**
         A program that does nothing, started by the bundle's own first line.
         What starting a script takes of its file belongs to the system: the `env` that line names
         opens the script and reads its first bytes on Ubuntu 26.04, and does not on other systems.
         */
        const doingNothing = join(
          fixture.workFolder,
          'doing-nothing.mjs',
        );
        /**
         Lines of the committed bundle, the first of which says how it is started.
         */
        const [firstLine = '',] = (await readFile(
          BUNDLE_PATH,
          'utf8',
        ))
          .split(
          '\n',
          1,
          );
        await writeFile(
          doingNothing,
          `${firstLine}\n`,
          { mode: 0o700, },
        );
        /**
         The control: what starting a script and nothing more does to the script.
         */
        const started = (await countDiskWork({
          command: doingNothing,
          env: stop.env,
          cwd: stop.cwd,
          folders: [fixture.workFolder,],
        },))
          .paths
          .get(await realpath(doingNothing,),);
        /**
         Bytes that starting took of the script beside the one whole read Node gives it.
         */
        const bytesToStart = (started?.bytesRead ?? 0) - (await stat(doingNothing,))
          .size;
        /**
         Size of the committed bundle.
         */
        const { size: bundleSize, } = await stat(BUNDLE_PATH,);

        /**
         What a stop may do to one path.

         @param path - path the stop touched

         @returns the most allowed

         @example
         ```ts
         await allowed(verdictsPath,);
         ```
         */
        async function allowed(path: string,): Promise<WorkAllowed> {
          // The bundle is opened and read as often as the script that does nothing, with its own size.
          if (path === await realpath(BUNDLE_PATH,)) {
            return {
              opens: started?.opens ?? 0,
              reads: started?.reads ?? 0,
              bytesRead: bundleSize + bytesToStart,
              stats: ANY_NUMBER,
            };
          }
          if (path === verdictsPath) {
            return {
              opens: 1,
              writes: 1,
            };
          }
          // Node looks for a `package.json` beside a source file, and the logger for a `node_modules` above the work.
          if (path.endsWith('/src/package.json',))
            return { failedOpens: 1, };
          if (path.endsWith('/node_modules',))
            return { stats: 1, };
          // The hook makes the folder of its records before each append. Where it is there already,
          // Node's recursive `mkdir` is refused and then looks to see that a folder stands there.
          if (path === stateFolder)
            return { stats: LOOKS_TO_MAKE_A_FOLDER_THAT_IS_THERE, };
          return {
            ...await readingEachFileOnce(path,),
            stats: ANY_NUMBER,
          };
        }
        /**
         The counted stop.
         */
        const run = await expectDiskWorkOfRunWithin({
          ...stop,
          what: 'one stop',
          folders: [
            fixture.workFolder,
            stateFolder,
            PLUGIN_ROOT,
          ],
          allowed,
          mustOpen: [
            await realpath(event.transcript_path,),
            await realpath(verdictsPath,),
            await realpath(BUNDLE_PATH,),
          ],
          programs: [
            BUNDLE_PATH,
            join(
              fixture.programsFolder,
              'node',
            ),
          ],
        },);
        // A hook that stops short of the judge would read little and prove nothing: its verdict log shows it asked.
        expect(await readFile(
          verdictsPath,
          'utf8',
        ),).toContain('work_closed',);      },
      timeout: 300_000,
    },),
  ],
},);
