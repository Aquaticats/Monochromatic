import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { runOneShard, } from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Built library entry the child process imports to call `runOneShard`.
 */
const BUILT_ENTRY_URL = new URL('../../dist/final/node/index.mjs', import.meta.url,).href;

/**
 Stand-in podman program: ignores container options except the report mount,
 where it writes a valid shard report, or fails when the mode asks it to.
 */
const FAKE_PODMAN_SCRIPT = `#!/usr/bin/env node
'use strict';
const fs = require('node:fs');
const path = require('node:path');
if (process.env.FAKE_PODMAN_MODE === 'fail')
  process.exit(1);
const args = process.argv.slice(2);
const reportMount = args
  .map((value, index) => (args[index - 1] === '--volume' ? value : ''))
  .find((value) => value.endsWith(':/out:rw'));
if (reportMount === undefined)
  process.exit(2);
const hostDir = reportMount.slice(0, -':/out:rw'.length);
fs.writeFileSync(path.join(hostDir, 'shard-report.json'), JSON.stringify({
  schemaVersion: 1,
  shardId: 'fixture-shard',
  baseline: { green: true, testsMs: 0, tsrsMs: 0, detail: '' },
  results: [],
  unrun: [],
  anomaly: '',
}) + '\\n');
`;

/**
 Fixture package root carrying its own `node_modules` ancestor so the child's
 scratch parent stays inside the throwaway folder.
 */
type ShardFixture = {
  readonly root: string;
  readonly binDir: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a throwaway fixture root with an executable stand-in podman.
 
 @returns Fixture paths and disposer.
 
 @example
 ```ts
 await using fixture = await shardFixture();
 ```
 */
async function shardFixture(): Promise<ShardFixture> {
  /**
   Throwaway root also serving as the child process cwd.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'mutation-run-one-shard-',
  ),);
  /**
   Directory holding the stand-in podman binary.
   */
  const binDir = join(
    root,
    'bin',
  );
  await mkdir(binDir, { recursive: true, },);
  await mkdir(join(
    root,
    'node_modules',
  ), { recursive: true, },);
  /**
   Stand-in podman path.
   */
  const podmanPath = join(
    binDir,
    'podman',
  );
  await writeFile(
    podmanPath,
    FAKE_PODMAN_SCRIPT,
    'utf8',
  );
  await chmod(podmanPath, 0o755,);
  return {
    root,
    binDir,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Runs one fixture shard in a child process with the stand-in podman first on
 `PATH`.
 
 @param options - Fixture paths and stand-in behaviour.
 
 @example
 ```ts
 await runFixtureShard({ fixture, mode: 'success' });
 ```
 */
async function runFixtureShard(options: {
  readonly fixture: ShardFixture;
  readonly mode: 'success' | 'fail';
},): Promise<void> {
  /**
   Child script importing the built runner and checking its report identity.
   */
  const childScript = `
import { runOneShard } from ${JSON.stringify(BUILT_ENTRY_URL)};
const report = await runOneShard({
  manifest: {
    schemaVersion: 1,
    shardId: 'fixture-shard',
    packagePath: 'package/example/pkg',
    mutants: [],
    tests: [],
    timeoutFloorMs: 1,
    timeoutFactor: 1,
  },
  sourceFileList: '',
  image: 'fixture-image',
  repoRoot: ${JSON.stringify(options.fixture.root)},
  resources: {
    memory: '1g',
    cpus: '1',
    pidsLimit: 1,
    sessionTimeoutSeconds: 1,
    workTmpfsSize: '1g',
  },
  selinuxRelabel: false,
});
if (report.shardId !== 'fixture-shard')
  throw new Error('unexpected shard id ' + report.shardId);
`;
  /**
   Search path with the stand-in podman ahead of every real binary.
   */
  const childPath = `${options.fixture.binDir}:${process.env.PATH ?? ''}`;
  await spawn(
    'node',
    [
      '--input-type=module',
      '-e',
      childScript,
    ],
    {
      cwd: options.fixture.root,
      env: {
        ...process.env,
        PATH: childPath,
        FAKE_PODMAN_MODE: options.mode,
      },
    },
  );
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: runOneShard.name,
      children: [
        it({
          name: 'removes manifest and report directories after a successful container run',
          fn: async () => {
            await using fixture = await shardFixture();
            await runFixtureShard({
              fixture,
              mode: 'success',
            },);
            /**
             Scratch parent left by the child run.
             */
            const scratchParent = join(
              fixture.root,
              'node_modules',
              '.monochromatic',
              'mutation-test',
            );
            /**
             Entries the run left behind, which must be none.
             */
            const leftovers = await readdir(scratchParent,);
            expect(leftovers,).toEqual([],);
          },
        },),
        it({
          name: 'removes manifest and report directories when the container fails',
          fn: async () => {
            await using fixture = await shardFixture();
            await runFixtureShard({
              fixture,
              mode: 'fail',
            },);
            /**
             Scratch parent left by the child run.
             */
            const scratchParent = join(
              fixture.root,
              'node_modules',
              '.monochromatic',
              'mutation-test',
            );
            /**
             Entries the run left behind, which must be none.
             */
            const leftovers = await readdir(scratchParent,);
            expect(leftovers,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
