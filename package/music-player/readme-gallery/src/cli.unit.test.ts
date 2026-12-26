/**
 Tests for the command as a person starts it. Importing `cli.ts` starts it too, so it is only ever run as a program.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { commandStartEnvironment, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The program itself.
 */
const CLI = join(
  import.meta.dirname,
  'cli.ts',
);

/**
 The first words the program takes, as its message must name them.
 */
const FIRST_WORDS = [
  'library',
  'capture',
  'capture-android',
  'avif',
].join(', ',);

/**
 Environment variable naming the file the recording preload writes the loaded module URLs into.
 */
const LOADED_MODULES_ENV = 'GALLERY_LOADED_MODULES_FILE';

/**
 Modules holding a command's own code, none of which a refusal may load.

 Each is named by the tail of its path, so the check holds wherever the package sits.
 */
const COMMAND_MODULES = [
  '/src/library.ts',
  '/src/capture.ts',
  '/src/capture-command.ts',
  '/src/android/capture.ts',
  '/src/android/capture-command.ts',
  '/src/avif-run.ts',
  '/src/missing.ts',
  '/src/capture-run.ts',
  '/src/android/paths.ts',
  '/src/gallery-run.ts',
];

/**
 Preload source that records every module URL Node resolves, writing them to the file the environment names when the
 process ends.
 */
const RECORDING_PRELOAD_SOURCE = `import { writeFileSync } from 'node:fs';
import { registerHooks } from 'node:module';

const loaded = [];
registerHooks({
  resolve(specifier, context, nextResolve) {
    const resolved = nextResolve(specifier, context);
    loaded.push(resolved.url);
    return resolved;
  },
});
process.on('exit', function writeLoaded() {
  writeFileSync(process.env.${LOADED_MODULES_ENV}, loaded.join('\\n'));
});
`;

/**
 The ways a call is refused before any command runs, and what its message must name.
 */
const REFUSALS = [
  {
    name: 'no first word',
    args: [],
    expected: ['first word must be one of',],
  },
  {
    name: 'an unknown first word',
    args: ['no-such-word',],
    expected: ['no-such-word',],
  },
  {
    name: '--help',
    args: ['--help',],
    expected: ["Unknown option '--help'",],
  },
  {
    name: 'a wrong option',
    args: [
      'library',
      '--bogus',
    ],
    expected: ["Unknown option '--bogus'",],
  },
];

await describe({
  name: 'cli',
  children: [
    it({
      name: 'without a first word it ends with a failing status and names the words it takes',
      fn: async ({ expect, }) => {
        const result = await runCommand({
          command: process.execPath,
          args: [CLI,],
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain(`one of ${FIRST_WORDS}`,);
      },
    },),
    it({
      name: 'an unknown first word is named in the message',
      fn: async ({ expect, }) => {
        const unknown = 'no-such-word';
        const result = await runCommand({
          command: process.execPath,
          args: [
            CLI,
            unknown,
          ],
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain(unknown,);
      },
    },),
    it({
      name: 'the words it takes, an unknown first word, --help and a wrong option load no command module',
      fn: async ({ expect, }) => {
        await using folder = await usingTempDirectory({ prefix: 'gallery-refusals-loaded-modules-', },);
        /**
         Preload file that records which modules the child loads.
         */
        const preload = join(
          folder.path,
          'record-loaded-modules.mjs',
        );
        await writeFile(
          preload,
          RECORDING_PRELOAD_SOURCE,
          'utf8',
        );
        /**
         Complete environment of the child, with its own home and folders.
         */
        const env = await commandStartEnvironment({ folder: folder.path, },);
        await Promise.all(REFUSALS.map(async function checkRefusal(refusal,) {
          /**
           File the preload writes the loaded module URLs into.
           */
          const loadedFile = join(
            folder.path,
            `${refusal.name.replaceAll(
              ' ',
              '-',
            )}.txt`,
          );
          const result = await runCommand({
            command: process.execPath,
            args: [
              '--import',
              pathToFileURL(preload,).href,
              CLI,
              ...refusal.args,
            ],
            cwd: folder.path,
            env: {
              ...env,
              [LOADED_MODULES_ENV]: loadedFile,
            },
          },);
          expect(result.status,).toBe(1,);
          for (const needle of refusal.expected)
            expect(result.stderr,).toContain(needle,);
          /**
           Every module URL the child resolved, one per line.
           */
          const loaded = (await readFile(
            loadedFile,
            'utf8',
          )).split('\n',)
            .filter(function isUrl(url,) {
              return url !== '';
            },);
          /**
           Loaded URLs that belong to a command's own code.
           */
          const commandModules = loaded.filter(function isCommandModule(url,) {
            return COMMAND_MODULES.some(function names(urlTail,) {
              return url.endsWith(urlTail,);
            },);
          },);
          expect(commandModules,).toEqual([],);
        },),);
      },
      timeout: 60_000,
    },),
  ],
},);
