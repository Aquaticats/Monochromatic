/**
 Unit tests for the package manifest's published runtime requirements and built command.

 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Runtime floor the publish decision requires for built artifacts
 (`doc/decision/npm-publishing.md`,
 "Runtime floor: `engines.node >=24`").
 */
const NODE_RUNTIME_FLOOR = '>=24';

/**
 Built command file the manifest's `watch-restart` bin names.
 */
const BUILT_COMMAND_PATH = 'dist/final/node/cli.mjs';

/**
 Bound for the built command's `--help` start; it prints usage and exits at once.
 */
const COMMAND_START_TIMEOUT_MS = 30_000;

/**
 The package manifest beside this source folder.
 */
const manifestPath = join(
  import.meta.dirname,
  '..',
  'package.json',
);

/**
 The package folder, working directory for starting the built command.
 */
const packageDirectory = join(
  import.meta.dirname,
  '..',
);

/**
 The parsed package manifest.
 */
const manifest: {
  readonly bin?: Readonly<Record<string, string>>;
  readonly engines?: Readonly<Record<string, string>>;
  readonly private?: boolean;
} = JSON.parse(await readFile(
  manifestPath,
  'utf8',
),) as {
  readonly bin?: Readonly<Record<string, string>>;
  readonly engines?: Readonly<Record<string, string>>;
  readonly private?: boolean;
};

await describe({
  name: 'package manifest',
  children: [
    it({
      name: 'declares the Node runtime floor and a built watch-restart command that starts',
      fn: async () => {
        expect(manifest.private,).toBe(false,);
        expect(manifest.engines?.node,).toBe(NODE_RUNTIME_FLOOR,);
        expect(manifest.bin?.['watch-restart'],).toBe(BUILT_COMMAND_PATH,);
        const help = execFileSync(
          process.execPath,
          [
            manifest.bin?.['watch-restart'] ?? BUILT_COMMAND_PATH,
            '--help',
          ],
          {
            cwd: packageDirectory,
            encoding: 'utf8',
            timeout: COMMAND_START_TIMEOUT_MS,
          },
        );
        expect(help,).toContain('watch-restart',);
      },
    },),
  ],
},);
