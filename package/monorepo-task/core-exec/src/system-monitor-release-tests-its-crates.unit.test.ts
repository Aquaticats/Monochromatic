/**
 Holds the system monitor's release to its own tests: the build job tests every crate whose code is in the program before
 it builds the program, and the jobs that attest and publish need that job.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import {
  join,
  normalize,
} from 'node:path';

/**
 The checkout this test runs in.
 */
const CHECKOUT = join(import.meta.dirname, '../../../..',);

/**
 The crate the released program is.
 */
const PROGRAM_CRATE = 'package/system-monitor/app';

/**
 The key of the workflow that lists the tested crates.
 */
const TESTED_CRATES_KEY = 'TESTED_CRATES: ';

/**
 What stands before the folder in a `path =` entry of a manifest.
 */
const PATH_KEY = 'path = "';

/**
 The folders a manifest's `[dependencies]` name, as the manifest writes them. What only tests or build scripts use is
 in other tables.

 @param manifest - text of a `Cargo.toml`

 @returns each folder

 @example
 ```ts
 const folders = dependencyFoldersIn('[dependencies]\na = { path = "../a" }');
 ```
 */
function dependencyFoldersIn(manifest: string,): readonly string[] {
  /**
   The table a line stands in, as its header writes it.
   */
  const table = { header: '', };
  return manifest.split('\n',)
    .flatMap(function folderOfLine(line: string,): readonly string[] {
      if (line.startsWith('[',)) table.header = line.trim();
      if ((table.header !== '[dependencies]') || (!line.includes(PATH_KEY,))) return [];
      return [line.split(PATH_KEY,)[1]
        ?.split('"',)[0]
        ?? '',];
    },);
}

/**
 The crates of this repository whose code is in the program.

 @returns their folders

 @example
 ```ts
 const crates = await cratesInTheProgram();
 ```
 */
async function cratesInTheProgram(): Promise<readonly string[]> {
  /**
   The crates found so far. The loop also visits those it adds.
   */
  const found = new Set([PROGRAM_CRATE,],);
  for (const folder of found) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each manifest names the next ones to read
    const manifest = await readFile(join(CHECKOUT, folder, 'Cargo.toml',), 'utf8',);
    for (const dependency of dependencyFoldersIn(manifest,)) {
      const reached = normalize(join(folder, dependency,),);
      found.add(reached,);
    }
  }
  return [...found,];
}

/**
 Reads the release workflow.

 @returns its text

 @example
 ```ts
 const workflow = await readWorkflow();
 ```
 */
async function readWorkflow(): Promise<string> {
  return await readFile(join(CHECKOUT, '.github/workflows/system-monitor-release.yml',), 'utf8',);
}

await describe({
  name: 'the release of the system monitor',
  children: [
    it({
      name: 'tests every crate whose code is in the program',
      fn: async () => {
        /**
         The crates the workflow lists.
         */
        const listed = (await readWorkflow()).split(TESTED_CRATES_KEY,)[1]
          ?.split('\n',)[0]
          ?.split(' ',)
          ?? [];
        expect(listed.toSorted(),).toEqual((await cratesInTheProgram()).toSorted(),);
      },
    },),
    it({
      name: 'tests them in the build job before it builds, and publishes nothing without that job',
      fn: async () => {
        const workflow = await readWorkflow();
        /**
         Where the build job, its tests, the build and the jobs after it stand.
         */
        const places = [
          '\n  build:\n',
          'run: node package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-changed.ts\n',
          'run: cargo build --release --locked\n',
          '\n  checksums:\n    needs: [detect, build]\n',
          '\n  release:\n    needs: [detect, build, checksums]\n',
        ].map(function placeOf(text: string,): number {
          return workflow.indexOf(text,);
        },);
        expect(places,).not
          .toContain(-1,);
        expect(places,).toEqual(places.toSorted(function byPlace(left: number, right: number,): number {
          return left - right;
        },),);
      },
    },),
  ],
},);
