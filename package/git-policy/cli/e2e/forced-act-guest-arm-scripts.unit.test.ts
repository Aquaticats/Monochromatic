/**
 Guard:
  the forced act's two guest arms start the library test binary a round built in a container and pushed,
  so no guest compiles this crate for either arm.

 What:
  Hold each of the two scripts `forced-act-guest-arm-scripts.ts` builds to four facts,
  read from the two files' own text:
  neither runs `cargo nextest run`;
  each starts the path the helper declares,
  with libtest's own filter for its test set;
  each unpacks that helper's archive into that helper's folder;
  and each keeps the `SKIPPED` refusal and one `grep` per marker.
 Why:
  `cargo nextest run` compiles whatever a round pushed into the guest before it runs it,
  so an arm started that way can never be the binary the round built outside it
  (`package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts`,
  `armScript` and `releaseArmScript`;
  issue 6733).
  A returning arm is still not a passing arm,
  so the `SKIPPED` refusal and every marker grep stay beside the start line,
  and a script that drops one of them passes a run no arm performed.

  Both files are read as text rather than imported:
  the scripts module resolves nothing as it loads,
  but a control that imported the helper would fail to load on a tree that has no helper at all,
  which is the tree this guard was written on,
  and a control that cannot load proves nothing.
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region What the control reads, and where it looks for it

/**
 The module that builds both arm scripts, beside this control.
 */
const THE_SCRIPTS_FILE = 'forced-act-guest-arm-scripts.ts';

/**
 The helper that builds the binary outside the guest, beside this control.
 */
const THE_HELPER_FILE = 'forced-act-guest-libtest-binary.ts';

/**
 The compile word a guest must not run again for either arm.
 */
const THE_COMPILE_WORD = 'cargo nextest run';

/**
 The option libtest's own filter replaces.
 */
const THE_NEXTEST_FILTERSET = '--filterset';

/**
 The guest path of the pushed binary, as the helper declares it.
 */
const THE_BINARY_DECLARES = 'LIBTEST_BINARY_IN_THE_GUEST';

/**
 The guest folder the pushed archive is unpacked into, as the helper declares it.
 */
const THE_FOLDER_DECLARES = 'LIBTEST_FOLDER_IN_THE_GUEST';

/**
 The pushed archive, as the helper declares it.
 */
const THE_ARCHIVE_DECLARES = 'LIBTEST_ARCHIVE_IN_THE_GUEST';

/**
 The folder both backends' guests read a pushed file from, which the archive is pushed into.
 */
const THE_GUEST_SHARED_FOLDER = '/mnt/shared/';

/**
 The module the arm's test set is declared in, whose name is libtest's filter.
 */
const THE_ARM_TEST_NAME = 'the_forced_act_guest_arm_tests';

/**
 The module the six `release-*` phases are declared in.
 */
const THE_RELEASE_TEST_NAME = 'the_forced_act_guest_arm_release_tests';

/**
 The words a directly started binary takes in place of nextest's `--run-ignored all --no-capture`.
 */
const THE_LIBTEST_WORDS = '--include-ignored --nocapture';

/**
 The refusal the driver greps a log for, which an arm that returned without running writes first.
 */
const THE_SKIPPED_REFUSAL = 'grep --quiet \'^SKIPPED\'';

/**
 What one marker is grepped with, once per marker, in both scripts.
 */
const THE_MARKER_GREP = 'grep --quiet --fixed-strings';

/**
 What the script unpacks the pushed archive with, which puts the binary where the helper says it is.
 */
const THE_UNPACK_WORD = 'tar --extract --gzip --file';

//endregion What the control reads, and where it looks for it

//region Reading one file's own text

/**
 One file beside this control, and empty text when the tree holds no such file.

 @param file - the file's name beside this control

 @returns the file's whole text, or empty text when it is absent

 @example
 ```ts
 await textOf({ file: 'forced-act-guest-libtest-binary.ts' });
 ```
 */
async function textOf({ file, }: { readonly file: string; },): Promise<string> {
  /**
   The files beside this control, which say whether the one this reading wants is there at all.
   */
  const beside: readonly string[] = await readdir(import.meta.dirname,);
  // A tree with no helper answers empty text, so every fact read out of it fails its own assertion below instead of
  // taking this file's load with it.
  if (!beside
    .includes(file,))
    return '';
  return await readFile(
    join(
      import.meta.dirname,
      file,
    ),
    'utf8',
  );
}

/**
 What one constant of the helper's source is assigned, read from the line that declares it.

 @param helper - the helper's whole source

 @param name - the constant's own name

 @returns the text between the assignment's first and last quote, empty when the helper declares no such constant

 @example
 ```ts
 declaredPathOf({ helper: "export const A = '/root/a';\n", name: 'A' }); // '/root/a'
 ```
 */
function declaredPathOf({
  helper,
  name,
}: {
  readonly helper: string;
  readonly name: string;
},): string {
  /**
   Where the helper's declaration opens, or `-1` when it declares no such constant.
   */
  const opensAt = helper
    .indexOf(
    `export const ${name}`,
    );
  if (opensAt === (-1))
    return '';
  /**
   The declaration's own line, which holds the type and the value whole.
   */
  const line = helper
    .slice(
    opensAt,
    )
    .split('\n',)[0]
    ?? '';
  /**
   Where the assignment stands, after whatever type the declaration states.
   */
  const assignedAt = line
    .indexOf(
    '=',
    );
  if (assignedAt === (-1))
    return '';
  /**
   Where the value's first quote opens.
   */
  const firstQuote = line
    .indexOf(
    '\'',
    assignedAt,
    );
  /**
   Where that value's last quote opens.
   */
  const lastQuote = line
    .lastIndexOf(
    '\'',
    );
  if ((firstQuote === (-1)) || (lastQuote <= firstQuote))
    return '';
  return line
    .slice(
    firstQuote + 1,
    lastQuote,
    );
}

/**
 One arm script's own text, out of the module that declares both.

 @param scripts - the module's whole source

 @param opens - the line the function's declaration begins with

 @param closes - the line the next declaration begins with, or empty for the module's last function

 @returns the function's own text

 @throws Error when the module no longer declares one of the two functions
 */
function scriptOf({
  scripts,
  opens,
  closes,
}: {
  readonly scripts: string;
  readonly opens: string;
  readonly closes: string;
},): string {
  /**
   Where this script's declaration opens, or `-1` when the module no longer writes it.
   */
  const opensAt = scripts
    .indexOf(
    opens,
    );
  if (opensAt === (-1))
    throw new Error(`the forced act's scripts no longer declare ${opens}, so this guard reads no arm`,);
  if (closes === '')
    return scripts
      .slice(
      opensAt,
      );
  /**
   Where the next declaration opens after it.
   */
  const closesAt = scripts
    .indexOf(
    closes,
    opensAt,
    );
  if (closesAt === (-1))
    throw new Error(`the forced act's scripts no longer declare ${closes}, so this guard cannot tell the arms apart`,);
  return scripts
    .slice(
    opensAt,
    closesAt,
    );
}

/**
 The module that builds both scripts, read once for every control below.
 */
const THE_SCRIPTS: string = await textOf({ file: THE_SCRIPTS_FILE, },);

/**
 The helper's own source.
 */
const THE_HELPER: string = await textOf({ file: THE_HELPER_FILE, },);

/**
 The guest path the helper declares the pushed binary at.
 */
const THE_GUEST_BINARY: string = declaredPathOf({
  helper: THE_HELPER,
  name: THE_BINARY_DECLARES,
},);

/**
 The guest folder the helper declares the pushed archive is unpacked into.
 */
const THE_GUEST_FOLDER: string = declaredPathOf({
  helper: THE_HELPER,
  name: THE_FOLDER_DECLARES,
},);

/**
 The guest path the helper declares the pushed archive at.
 */
const THE_GUEST_ARCHIVE: string = declaredPathOf({
  helper: THE_HELPER,
  name: THE_ARCHIVE_DECLARES,
},);

/**
 One arm, and the test set its own filter names.
 */
type AnArm = {
  /**
   The line the script's declaration begins with.
   */
  readonly opens: string;
  /**
   The line the next declaration begins with, empty for the module's last function.
   */
  readonly closes: string;
  /**
   The test's own name, which is libtest's filter.
   */
  readonly filter: string;
  /**
   The log the script writes the arm's output into, as the module's own constant.
   */
  readonly log: string;
};

/**
 The two arms this guard holds, in the order the module declares them.
 */
const THE_TWO_ARMS: readonly AnArm[] = [
  {
    opens: 'export function armScript({',
    closes: 'export function releaseArmScript({',
    filter: THE_ARM_TEST_NAME,
    log: 'ARM_LOG',
  },
  {
    opens: 'export function releaseArmScript({',
    closes: '',
    filter: THE_RELEASE_TEST_NAME,
    log: 'RELEASE_LOG',
  },
];

//endregion Reading one file's own text

await describe({
  name: 'the forced act\'s guest arms run the pushed binary',
  children: [
    //region The helper declares one binary, one folder and one archive
    it({
      name: 'the helper declares the binary inside the folder, and the archive in the guest\'s shared folder',
      fn: async () => {
        expect(THE_GUEST_FOLDER
          .startsWith('/root/',),)
          .toBe(true,);
        expect(THE_GUEST_BINARY
          .startsWith('/root/',),)
          .toBe(true,);
        expect(THE_GUEST_BINARY
          .startsWith(`${THE_GUEST_FOLDER}/`,),)
          .toBe(true,);
        expect(THE_GUEST_ARCHIVE
          .startsWith(THE_GUEST_SHARED_FOLDER,),)
          .toBe(true,);
      },
    },),
    //endregion The helper declares one binary, one folder and one archive
    //region Neither arm compiles in the guest
    ...THE_TWO_ARMS.map(function guardsOneArm(arm: AnArm,) {
      return it({
        name: `${arm.filter} is started from the pushed binary, so no arm runs ${THE_COMPILE_WORD}`,
        fn: async () => {
          /**
           The arm's own text.
           */
          const script: string = scriptOf({
            scripts: THE_SCRIPTS,
            opens: arm.opens,
            closes: arm.closes,
          },);
          expect(script,)
            .not
            .toContain(THE_COMPILE_WORD,);
          expect(script,)
            .not
            .toContain(THE_NEXTEST_FILTERSET,);
        },
      },);
    },),
    //endregion Neither arm compiles in the guest
    //region Each arm starts the path the helper answers, out of the archive the helper packs
    ...THE_TWO_ARMS.map(function guardsOneArm(arm: AnArm,) {
      return it({
        name: `${arm.filter} starts the helper's own path with libtest's filter`,
        fn: async () => {
          /**
           The arm's own text.
           */
          const script: string = scriptOf({
            scripts: THE_SCRIPTS,
            opens: arm.opens,
            closes: arm.closes,
          },);
          expect(script,)
            .toContain(`\${${THE_BINARY_DECLARES}} ${arm.filter} ${THE_LIBTEST_WORDS}`,);
        },
      },);
    },),
    ...THE_TWO_ARMS.map(function guardsOneArm(arm: AnArm,) {
      return it({
        name: `${arm.filter} unpacks the helper's archive into the helper's folder`,
        fn: async () => {
          /**
           The arm's own text.
           */
          const script: string = scriptOf({
            scripts: THE_SCRIPTS,
            opens: arm.opens,
            closes: arm.closes,
          },);
          expect(script,)
            .toContain(THE_UNPACK_WORD,);
          expect(script,)
            .toContain(`\${${THE_ARCHIVE_DECLARES}}`,);
          expect(script,)
            .toContain(`\${${THE_FOLDER_DECLARES}}`,);
        },
      },);
    },),
    //endregion Each arm starts the path the helper answers, out of the archive the helper packs
    //region A returning arm is still not a passing arm
    ...THE_TWO_ARMS.map(function guardsOneArm(arm: AnArm,) {
      return it({
        name: `${arm.filter} keeps the SKIPPED refusal and one grep per marker`,
        fn: async () => {
          /**
           The arm's own text.
           */
          const script: string = scriptOf({
            scripts: THE_SCRIPTS,
            opens: arm.opens,
            closes: arm.closes,
          },);
          expect(script,)
            .toContain(THE_SKIPPED_REFUSAL,);
          expect(script,)
            .toContain(THE_MARKER_GREP,);
          expect(script,)
            .toContain(
            ['${', arm.log, '}',].join('',),
            );
        },
      },);
    },),
    //endregion A returning arm is still not a passing arm
    //region The reading itself refuses a tree it cannot see
    it({
      name: 'a module that declares no arm is refused, never guessed',
      fn: async () => {
        /**
         The failure a module without the arm's declaration earns.
         */
        let caught: unknown;
        try {
          scriptOf({
            scripts: THE_SCRIPTS,
            opens: 'export function anArmNothingDeclares({',
            closes: '',
          },);
        }
        catch (thrown) {
          caught = thrown;
        }
        expect(caught,)
          .toBeInstanceOf(Error,);
      },
    },),
    it({
      name: 'a helper that declares no constant answers empty text, never a guess',
      fn: async () => {
        expect(declaredPathOf({
          helper: '',
          name: THE_BINARY_DECLARES,
        },),)
          .toBe('',);
        expect(declaredPathOf({
          helper: `export const ${THE_BINARY_DECLARES}: string = '';\n`,
          name: THE_BINARY_DECLARES,
        },),)
          .toBe('',);
      },
    },),
    //endregion The reading itself refuses a tree it cannot see
  ],
},);
