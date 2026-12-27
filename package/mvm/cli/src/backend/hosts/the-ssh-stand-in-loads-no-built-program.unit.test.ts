/**
 The stand-in `ssh` starts anew for every call a test makes, hundreds of times
 in one file, so it must load no more than it needs. On 2026-12-27 one import of
 two constants from the built program made each start take 122 ms in place of 47,
 and test files ran into their time limits.
 */

import { readFileSync, } from 'node:fs';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Folder the built program stands in, as part of a path.
 */
const BUILT_FOLDER = '/dist/';

/**
 Start of the words that name a file of this package in an import statement.
 */
const FROM_A_FILE = " from '.";

/**
 End of an import statement, after the name of the file.
 */
const END_OF_A_STATEMENT = "';";

/**
 Finds every file a program loads at its start through relative imports. An
 `import()` inside a function loads nothing at the start and does not count.

 @param entry - path of the program

 @returns the program and what it loads, each once
 */
function filesLoadedFrom(entry: string,): readonly string[] {
  /**
   Files found so far; a file added while this walks is visited too.
   */
  const found = new Set<string>([entry,],);
  for (const path of found) {
    // What the built program loads itself does not matter here: that it is loaded at all is the finding.
    if (path.includes(BUILT_FOLDER,))
      continue;
    for (const line of readFileSync(path, 'utf8',).split('\n',)) {
      /**
       Whether the line starts or ends an import or export statement.
       */
      const isAStatement = line.startsWith('import ',)
        || line.startsWith('export ',)
        || line.startsWith('} ',);
      /**
       Whether that statement names a file of this package.
       */
      const namesAFile = isAStatement
        && line.includes(FROM_A_FILE,)
        && line.endsWith(END_OF_A_STATEMENT,);
      if (!namesAFile)
        continue;
      /**
       Name of the file, which starts at the dot the searched words end with.
       */
      const named = line.slice(
        (line.indexOf(FROM_A_FILE,) + FROM_A_FILE.length) - 1,
        -END_OF_A_STATEMENT.length,
      );
      found.add(join(dirname(path,), named,),);
    }
  }
  return [...found,];
}

await describe({
  name: 'the stand-in ssh of the host tests',
  children: [
    it({
      name: 'loads its own small files and not the built program',
      fn: () => {
        /**
         Every file one start loads.
         */
        const loaded = filesLoadedFrom(join(import.meta.dirname, 'fixture.ssh-stand-in.ts',),);
        expect(loaded.some(function isTheStateFile(path,): boolean {
          return path.endsWith('fixture.json-state-file.ts',);
        },),).toBe(true,);
        expect(loaded.filter(function isBuilt(path,): boolean {
          return path.includes(BUILT_FOLDER,);
        },),).toEqual([],);
      },
    },),
  ],
},);
