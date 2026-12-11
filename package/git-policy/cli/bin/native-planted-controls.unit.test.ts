import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { isMissing, } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/fs-guards.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { plantedCommitControls, } from './native-planted-controls-commit.ts';
import { plantedEntryControls, } from './native-planted-controls-entry.ts';
import { plantedLandingControls, } from './native-planted-controls-landing.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 Package directory, one level above this script; every control's `file` is relative to it.
 */
const packageDirectory = join(import.meta.dirname, '..');

/**
 Read a file, treating absence as an answer of its own.

 A control whose file left this crate is a stale entry this case reports beside the others, so one missing file never
 stops the case before it names what the rest of the table says.

 @param path - absolute path of the file

 @returns the file's text as the only element, or no element when nothing stands at that path

 @throws Error when the file exists and cannot be read, so an unreadable source is never taken for an absent one

 @example
 ```ts
 const [text] = await textOfFile('/repo/package/git-policy/cli/src/lib.rs');
 ```
 */
async function textOfFile(path: string): Promise<readonly string[]> {
  try {
    return [await readFile(
      path,
      'utf8',
    )];
  }
  catch (error) {
    if (isMissing(error))
      return [];
    throw error;
  }
}

await describe({
  name: 'plantedControls',
  children: [
    it({
      name: 'every control replaces text that occurs exactly once and names a test that exists',
      fn: async () => {
        /**
         Every Rust source of the native wrapper, joined, to look test functions up in. The sources are walked rather
         than read through a recursive listing, which follows the tree's `uses/` links and reaches each module once per
         chain of them (issue 6580).
         */
        const sources = (await Promise.all((await sourceTreeFiles({ root: join(
          packageDirectory,
          'src',
        ), }))
          .filter(function isRust(path) {
            return path.endsWith('.rs');
          })
          .map(async function readSource(path) {
            return await readFile(
              path,
              'utf8',
            );
          })))
          .join('\n');
        /**
         Controls whose text or test the source no longer has, with the reason.
         */
        const stale = (await Promise.all([...plantedEntryControls, ...plantedCommitControls, ...plantedLandingControls]
          .map(async function staleReasons(control) {
            // A control edits a file of the crate the campaign's suite runs in, so one that names a file anywhere else
            // plants a change nothing compiles and can never be noticed (`native-planted-controls.ts`, `PlantedControl`).
            if (!control.file.startsWith('src/'))
              return [`${control.name}: its file ${control.file} is not under src/, where this crate's compiled sources stand`];
            /**
             Text of the file the control plants its change in, or none when no such file stands in this crate.
             */
            const [text] = await textOfFile(join(packageDirectory, control.file));
            if (text === undefined)
              return [`${control.name}: its file ${control.file} does not stand in this crate`];
            /**
             How often the replaced text occurs; the harness refuses anything but once.
             */
            const occurrences = text.split(control.from).length - 1;
            /**
             Function name of the test that must notice the change.
             */
            const test = control.failing.split('::').at(-1) ?? control.failing;
            return [
              ...(occurrences === 1 ? [] : [`${control.name}: its text occurs ${String(occurrences)} times in ${control.file}`]),
              ...(sources.includes(`fn ${test}(`) ? [] : [`${control.name}: no test named ${control.failing}`]),
            ];
          }))).flat();
        expect(stale).toEqual([]);
      },
    }),
  ],
});
