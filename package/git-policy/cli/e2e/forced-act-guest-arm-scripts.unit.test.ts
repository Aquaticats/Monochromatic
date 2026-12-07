/**
 Guard:
  the forced act's two guest arms start the library test binary a round built in a container and pushed,
  so no guest compiles this crate for either arm.

 What:
  Hold each of the two scripts `forced-act-guest-arm-scripts.ts` builds to four facts,
  read from the two files' own text:
  neither runs `cargo nextest run`;
  each starts the guest path the helper declares,
  with libtest's own filter for its test set;
  each keeps the `SKIPPED` refusal and one `grep` per marker.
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
  the scripts module resolves nothing at load,
  but the helper is a guest driver's own module and a control that imported it would fail to load on a tree that has no
  helper at all,
  which is the tree this guard was written on.
  The chain the text holds is the one the round runs:
  the script starts the constant the helper declares,
  the helper declares it under the folder the script unpacks the pushed archive into,
  and the driver pushes that archive there.
 */

import {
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

//region The two files and what the control reads out of them

/**
 The module that builds both arm scripts, beside this control.
 */
const THE_SCRIPTS_FILE = 'forced-act-guest-arm-scripts.ts';

/**
 The helper that builds the binary outside the guest and declares where the guest finds it, beside this control.
 */
const THE_HELPER_FILE = 'forced-act-guest-libtest-binary.ts';

/**
 The name the compile word a guest must not run again is searched by.
 */
const THE_COMPILE_WORD = 'cargo nextest run';

/**
 The name libtest's own filter replaces nextest's filterset with.
 */
const THE_NEXTEST_FILTERSET = '--filterset';

/**
 The declaration the path the arms start is read from, in the helper's own source.
 */
const THE_GUEST_PATH_DECLARES = 'export const LIBTEST_BINARY_IN_THE_GUEST = ';

/**
 The module the arm's test set is declared in, whose name libtest filters on.
 */
const THE_ARM_TEST_NAME = 'the_forced_act_guest_arm_tests';

/**
 The module the release phases' test set is declared in.
 */
const THE_RELEASE_TEST_NAME = 'the_forced_act_guest_arm_release_tests';

/**
 The words a directly started libtest binary takes in place of nextest's `--run-ignored all --no-capture`.
 */
const THE_LIBTEST_WORDS = '--include-ignored --nocapture';

/**
 The refusal the driver greps a log for, which an arm that returned without running writes first.
 */
const THE_SKIPPED_REFUSAL = 'grep --quiet \'^SKIPPED\'';

/**
 What a marker's line is grepped with, one marker per line, in both scripts.
 */
const THE_MARKER_GREP = 'grep --quiet --fixed-strings';

/**
 What the script unpacks the pushed archive with, which puts the binary where the helper says it is.
 */
const THE_UNPACK_WORD = 'tar --extract --gzip --file';

/**
 Reads one file beside this control, and answers empty text when the tree holds no such file.

 @param file - the file's name beside this control

 @returns the file's whole text, or empty text when it is absent

 @example
 ```ts
 await textOf({ file: 'forced-act-guest-libtest-binary.ts' });
 ```
 */
async function textOf({ file, }: { readonly file: string; },): Promise<string> {
  try {
    return await readFile(
      join(
        import.meta.dirname,
        file,
      ),
      'utf8',
    );
  }
  catch {
    // A tree that holds no helper answers empty text, so every fact read out of it fails its own assertion below instead
    // of taking this file's load with it.
    return '';
  }
}

/**
 The guest path the helper declares the binary at.

 @param helper - the helper's whole source

 @returns the path between the declaration's first quote and its last, empty when the helper declares none

 @example
 ```ts
 guestPathOf({ helper: "export const LIBTEST_BINARY_IN_THE_GUEST = '/root/x';\n" }); // '/root/x'
 ```
 */
function guestPathOf({ helper, }: { readonly helper: string; },): string {
  /**
   Where the helper's declaration opens, or `-1` when it declares no path.
   */
  const opensAt = helper
    .indexOf(
    THE_GUEST_PATH_DECLARES,
    );
  if (opensAt === (-1))
    return '';
  /**
   The declaration's own line, which holds the path whole.
   */
  const line = helper
    .slice(
    opensAt + THE_GUEST_PATH_DECLARES.length,
    )
    .split('\n',)[0]
    ?? '';
  /**
   Where the path's first quote opens.
   */
  const firstQuote = line
    .indexOf(
    '\'',
    );
  /**
   Where that path's last quote opens.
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
 One arm script's own text, out of the module that builds both.

 The module holds the two scripts as two functions, so a script's text is what stands from its own declaration to the
 next one.

 @param scripts - the module's whole source

 @param opens - the line the function's declaration begins with

 @param closes - the line the next declaration begins with, or empty for the last function

 @returns the function's own text

 @throws Error when the module no longer declares the function this guard reads

 @example
 ```ts
 scriptOf({ scripts, opens: 'export function armScript({', closes: 'export function releaseArmScript({' });
 ```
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
    throw new Error(`the forced act's scripts no longer declare ${closes}, so this guard cannot tell the two arms apart`,);
  return scripts
    .slice(
    opensAt,
    closesAt,
    );
}

/**
 The module that builds both scripts, read once for every control below.
 */
const THE_SCRIPTS = await textOf({ file: THE_SCRIPTS_FILE, },);

/**
 The helper's own source, read once for the path its constant declares.
 */
const THE_HELPER = await textOf({ file: THE_HELPER_FILE, },);

/**
 The guest path the helper declares the pushed binary at.
 */
const THE_GUEST_BINARY = guestPathOf({ helper: THE_HELPER, },);

/**
 One arm script, the test set its filter names, and the log it writes.

 `armScript` runs the arm's own phases into `/root/forced-act-arm.log`, and `releaseArmScript` runs the six `release-*`
 phases into `/root/forced-act-release.log`.
 */
type AnArm = {
  /**
   The line the script's own declaration begins with.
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
   The log the script writes the arm's output into.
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

//endregion The two files and what the control reads out of them

await describe({
  name: 'the forced act\'s guest arms run the pushed binary',
  children: [
    //region The helper declares one guest path
    it({
      name: 'the helper declares the guest path the arms start',
      fn: () => {
        expect(THE_GUEST_BINARY,)
          .toMatch(/^\/root\/[a-z0-9/._-]+$/u,);
      },
    },),
    //endregion The helper declares one guest path
    //region Neither arm compiles in the guest
    ...THE_TWO_ARMS.map(function guardedOneArm(arm: AnArm,) {
      return it({
        name: `${arm.filter} is started from the pushed binary, so no arm runs ${THE_COMPILE_WORD}`,
        fn: () => {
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
    //region Each arm starts the path the helper answers
    ...THE_TWO_ARMS.map(function guardedOneArm(arm: AnArm,) {
      return it({
        name: `${arm.filter} starts the helper's own path with libtest's filter`,
        fn: () => {
          /**
           The arm's own text.
           */
          const script: string = scriptOf({
            scripts: THE_SCRIPTS,
            opens: arm.opens,
            closes: arm.closes,
          },);
          expect(script,)
            .toContain(`\${LIBTEST_BINARY_IN_THE_GUEST} ${arm.filter} ${THE_LIBTEST_WORDS}`,);
          expect(script,)
            .toContain(THE_UNPACK_WORD,);
          // What the unpack lands beside is the folder the helper's own path stands in: a path the archive does not
          // reach is a start line that names nothing the guest holds.
          expect(script,)
            .toContain(THE_GUEST_BINARY,);
        },
      },);
    },),
    //endregion Each arm starts the path the helper answers
    //region A returning arm is still not a passing arm
    ...THE_TWO_ARMS.map(function guardedOneArm(arm: AnArm,) {
      return it({
        name: `${arm.filter} keeps the SKIPPED refusal and one grep per marker`,
        fn: () => {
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
      fn: () => {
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
      name: 'a helper that declares no guest path answers empty text, never a guess',
      fn: () => {
        expect(guestPathOf({ helper: '', },),)
          .toBe('',);
        expect(
          guestPathOf({ helper: `export const LIBTEST_BINARY_IN_THE_GUEST: string = '';\n`, },),
        )
          .toBe('',);
      },
    },),
    //endregion The reading itself refuses a tree it cannot see
  ],
},);
