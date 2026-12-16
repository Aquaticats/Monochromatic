/**
 The suite name every unit test file of this folder gives itself, and the `[PASS]` line a passing run prints because of it.

 What:  one case reads every `*.unit.test.ts` file beside this one through `bin/the-suites-a-unit-test-file-names.ts`,
        and fails naming the file and the line where every `describe` a file writes is given nothing. A merge owner counts
        `[PASS]` lines by the name they carry, so a file that prints none leaves its exit status as the only evidence that
        it ran.
 Why:   the harness writes a suite's `PASS` line at `debug` where the suite's name is empty
        (`package/test-harness/core/src/describe.ts:382`, where `logPass` is `passLogger.debug` for such a suite), and a
        per-test `PASS` line is `debug` too (`package/test-harness/core/src/it.ts:89`), so a file whose every suite is
        empty writes no line at all on a passing run. Measured on this folder on 2026-12-09: nineteen of its 130 unit
        test files wrote nothing, and each of the nineteen gave every `describe` nothing.
 Why each planted case: a reading that only ever saw the passing arm could pass on a folder where it read no file at all,
        or on one where the word `describe` inside a comment or inside a string counted as a suite. So the planted cases
        give the reading a file whose every suite writes nothing (it must name the file), a file whose inner suite is
        named (it must keep it), a file whose name is computed (it must keep it), a file whose only named `describe`
        stands in a comment or in a string literal (each must still be named), and a file that declares no suite at all
        (it must name the file).
 */
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  basename,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readTheUnitTestFilesOf, } from './the-suites-a-unit-test-file-names.ts';

//region The folder and the scratch place this file reads

/**
 The folder this file stands in, whose every unit test file the first case reads.
 */
const THIS_FOLDER = import.meta.dirname;

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const SCRATCH_PARENT = join(
  homedir(),
  'temp',
  'agent',
);

//endregion The folder and the scratch place this file reads

//region The fixtures the planted cases read

/**
 One scratch folder holding the source files a case reads, removed however the case ends.
 */
type ASuiteFixture = AsyncDisposable & {
  /** Absolute path of the scratch folder. */
  readonly path: string;
};

/**
 One scratch folder holding the given files, made under the place every agent run keeps its scratch.

 @param files - each file's name and its whole text

 @returns the folder, which is removed when the case ends

 @throws Error when the folder or one of its files cannot be written
 */
async function suiteFixture({ files }: {
  readonly files: Readonly<Record<string, string>>;
},): Promise<ASuiteFixture> {
  const folder = await mkdtempDisposable(join(SCRATCH_PARENT, 'the-suite-name-of-a-unit-test-file-',),);
  await Promise.all(Object.entries(files,).map(async function writesOne([name, text,],) {
    await writeFile(join(folder.path, name,), text, 'utf8',);
  },),);
  return folder;
}

/**
 A file whose one suite is given nothing and whose case passes, which a passing run of it prints nothing for.
 */
const A_FILE_WHOSE_EVERY_SUITE_WRITES_NOTHING = `await describe({
  name: '',
  children: [
    it({
      name: 'a case that passes',
      fn: async () => {},
    }),
  ],
});
`;

/**
 A file whose own suite is given nothing and whose inner suite is named, which a passing run of it prints the inner
 suite's line for.
 */
const A_FILE_WHOSE_INNER_SUITE_IS_NAMED = `await describe({
  name: '',
  children: [
    describe({
      name: 'theSubject',
      children: [
        it({
          name: 'a case that passes',
          fn: async () => {},
        }),
      ],
    }),
  ],
});
`;

/**
 A file whose one suite is named by a computed value, which the reading keeps because it cannot know what the value
 writes.
 */
const A_FILE_WHOSE_SUITE_NAME_IS_COMPUTED = `await describe({
  name: theSubject.name,
  children: [
    it({
      name: 'a case that passes',
      fn: async () => {},
    }),
  ],
});
`;

/**
 A file whose only named `describe` stands in a doc comment and whose real suite is given nothing, so the reading must
 name the file.
 */
const A_FILE_WHOSE_ONLY_NAMED_DESCRIBE_STANDS_IN_A_COMMENT = `/**
 A shape a suite is written in, as a doc comment says it.
 \`\`\`ts
 await describe({ name: 'a name the comment writes', children: [] });
 \`\`\`
 */
await describe({
  name: '',
  children: [
    it({
      name: 'a case that passes',
      fn: async () => {},
    }),
  ],
});
`;

/**
 A file whose only named `describe` stands in a string literal and whose real suite is given nothing, so the reading must
 name the file.
 */
const A_FILE_WHOSE_ONLY_NAMED_DESCRIBE_STANDS_IN_A_STRING
  = `const A_SHAPE_A_TEST_WRITES = 'await describe({ name: "a name the string writes", children: [] });';

await describe({
  name: '',
  children: [
    it({
      name: 'a case that passes',
      fn: async () => {},
    }),
  ],
});
`;

/**
 A file that declares no suite at all, which no passing run of it prints a line for either.
 */
const A_FILE_THAT_DECLARES_NO_SUITE = `export const NOTHING = 1;
`;

//endregion The fixtures the planted cases read

//region The suite names this folder gives

await describe({
  name: 'every unit test file of bin gives its suite a name',
  children: [
    it({
      name: 'reads every unit test file beside it, and names the one whose every suite writes nothing',
      fn: async () => {
        const read = await readTheUnitTestFilesOf({ folder: THIS_FOLDER, },);
        expect(read.files,).toContain(basename(import.meta.filename,),);
        expect(read.findings,).toEqual([],);
      },
    },),

    it({
      name: 'names a file whose every suite writes nothing',
      fn: async () => {
        await using fixture = await suiteFixture({
          files: { 'no-name.unit.test.ts': A_FILE_WHOSE_EVERY_SUITE_WRITES_NOTHING, },
        },);
        const read = await readTheUnitTestFilesOf({ folder: fixture.path, },);
        expect(read.findings,).toHaveLength(1,);
        expect(read.findings[0],).toContain('no-name.unit.test.ts:1 ',);
      },
    },),

    it({
      name: 'keeps a file whose inner suite is named though its own suite writes nothing',
      fn: async () => {
        await using fixture = await suiteFixture({
          files: { 'named-inside.unit.test.ts': A_FILE_WHOSE_INNER_SUITE_IS_NAMED, },
        },);
        const read = await readTheUnitTestFilesOf({ folder: fixture.path, },);
        expect(read.findings,).toEqual([],);
      },
    },),

    it({
      name: 'keeps a file whose suite name is computed',
      fn: async () => {
        await using fixture = await suiteFixture({
          files: { 'computed-name.unit.test.ts': A_FILE_WHOSE_SUITE_NAME_IS_COMPUTED, },
        },);
        const read = await readTheUnitTestFilesOf({ folder: fixture.path, },);
        expect(read.findings,).toEqual([],);
      },
    },),

    it({
      name: 'reads no describe a comment writes',
      fn: async () => {
        await using fixture = await suiteFixture({
          files: { 'named-in-comment.unit.test.ts': A_FILE_WHOSE_ONLY_NAMED_DESCRIBE_STANDS_IN_A_COMMENT, },
        },);
        const read = await readTheUnitTestFilesOf({ folder: fixture.path, },);
        expect(read.findings,).toHaveLength(1,);
        expect(read.findings[0],).toContain('named-in-comment.unit.test.ts',);
      },
    },),

    it({
      name: 'reads no describe a string literal writes',
      fn: async () => {
        await using fixture = await suiteFixture({
          files: { 'named-in-string.unit.test.ts': A_FILE_WHOSE_ONLY_NAMED_DESCRIBE_STANDS_IN_A_STRING, },
        },);
        const read = await readTheUnitTestFilesOf({ folder: fixture.path, },);
        expect(read.findings,).toHaveLength(1,);
        expect(read.findings[0],).toContain('named-in-string.unit.test.ts',);
      },
    },),

    it({
      name: 'names a file that declares no suite',
      fn: async () => {
        await using fixture = await suiteFixture({
          files: { 'no-suite.unit.test.ts': A_FILE_THAT_DECLARES_NO_SUITE, },
        },);
        const read = await readTheUnitTestFilesOf({ folder: fixture.path, },);
        expect(read.findings,).toHaveLength(1,);
        expect(read.findings[0],).toContain('declares no describe',);
      },
    },),
  ],
},);

//endregion The suite names this folder gives
