// The add suite's log-reading controls: skipped tests, the source test list and the one-checkout rule.

import {
  deepStrictEqual,
  doesNotThrow,
  strictEqual,
} from 'node:assert/strict';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { refuseAnotherRepositoryForTheWrapperTests, } from './build-the-wrapper-tests-in-the-guest.ts';
import {
  ORIGIN_SNAPSHOT_ARM,
  allowedNotRun,
  allowedNotRunWithMissingStep,
  asAccount,
  asRoot,
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  textHoldsCode,
  theRecipesOwnText,
} from './the-recipe-files-a-check-reads.ts';

//region The skipped test reading

/**
 The signature of the log check the case driver provides.
 */
export type CheckLog = (input: {
  readonly role: 'checkout' | 'account' | 'batch' | 'sweep';
  readonly lines: readonly string[];
  readonly expected: number;
}) => Promise<string>;

/**
 Run the cases that hold the skipped test reading: a SKIP or UNRUN line fails naming its test unless another step runs it.

 @param check - the case driver against a disposable log

 @param checkout - a passing checkout log

 @param starting - the nextest START row prefix

 @param prefix - the nextest PASS row prefix

 @param refused - the status a refused log exits with

 @param originSkipped - the skip line the origin snapshot arm prints outside the guest

 @throws Error when a case gives another verdict or a refusal names no test

 @example
 ```ts
 await checkSkippedTestsAreRefusedByName({ check, checkout, starting, prefix, refused, originSkipped, });
 ```
 */
export async function checkSkippedTestsAreRefusedByName({
  check,
  checkout,
  starting,
  prefix,
  refused,
  originSkipped,
}: {
  readonly check: CheckLog;
  readonly checkout: readonly string[];
  readonly starting: string;
  readonly prefix: string;
  readonly refused: number;
  readonly originSkipped: string;
},): Promise<void> {
  /**
   A log where the origin snapshot arm printed its SKIP line inside its START and PASS rows.
   */
  const originSaid: string = await check({
    role: 'checkout',
    lines: [
      ...checkout,
      `${starting}${ORIGIN_SNAPSHOT_ARM}`,
      originSkipped,
      `${prefix}${ORIGIN_SNAPSHOT_ARM}`,
    ],
    expected: refused,
  },);
  strictEqual(
    originSaid.includes(ORIGIN_SNAPSHOT_ARM,),
    true,
    `the refusal names the skipped arm: ${originSaid}`,
  );
  /**
   A log where a root test returned on an UNRUN line that no step is named for.
   */
  const unrunSaid: string = await check({
    role: 'checkout',
    lines: [
      ...checkout,
      `${starting}${asRoot[0]}`,
      'UNRUN this arm needs something the run did not give it',
      `${prefix}${asRoot[0]}`,
    ],
    expected: refused,
  },);
  strictEqual(
    unrunSaid.includes(asRoot[0],),
    true,
    `the refusal names the test that returned without running: ${unrunSaid}`,
  );
  /**
   The steps the allowed skips name.
   */
  const allowedSteps: ReadonlySet<string> = new Set(allowedNotRun.map(function stepOf({ step, },): string {
    return step;
  },),);
  deepStrictEqual(
    allowedNotRunWithMissingStep(allowedSteps,),
    [],
  );
  /**
   The allowed steps with the delegated account's step taken out.
   */
  const withoutAccount: ReadonlySet<string> = new Set([...allowedSteps,].filter(function notAccount(step: string,): boolean {
    return step !== 'zfs-add-arm-account';
  },),);
  /**
   The missing-step sentences for that set.
   */
  const missing: readonly string[] = allowedNotRunWithMissingStep(withoutAccount,);
  strictEqual(
    missing.length,
    1,
  );
  strictEqual(
    missing[0]
      ?.includes(asAccount,)
      ?? false,
    true,
  );
  strictEqual(
    missing[0]
      ?.includes('zfs-add-arm-account',)
      ?? false,
    true,
  );
  /**
   The recipe's own source text.
   */
  const recipeText: string = await theRecipesOwnText({
    keeps: keepsAll,
  },);
  strictEqual(
    textHoldsCode({
      text: recipeText,
      fragment: 'allowedNotRunWithMissingStep(newSet(commands.keys(),),)',
    },),
    true,
    'the recipe refuses an allowed skip whose step is in no step',
  );
}

//endregion The skipped test reading

//region The list names every test the sources hold

/**
 A recipe text reader that keeps every line.

 @returns whether the text is kept
 */
function keepsAll(): boolean {
  return true;
}

/**
 The checkout this recipe lives in, which is the one its build pushes.
 */
export const thisCheckout: string = join(
  import.meta.dirname,
  '../../../..',
);

/**
 The folder of the wrapper's binary tests.
 */
export const testFolder: string = join(
  thisCheckout,
  'package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses',
);

/**
 The source text's test functions and the modules it declares by path, read without a regular expression.

 @param source - file text with its comment lines taken out

 @param module - module prefix of the names, empty at the top

 @returns each test name and each declared module's path and name

 @example
 ```ts
 namesInSource({ source, module: '', });
 ```
 */
export function namesInSource({
  source,
  module,
}: {
  readonly source: string;
  readonly module: string;
},): {
  readonly tests: readonly string[];
  readonly nested: readonly {
    readonly file: string;
    readonly name: string
  }[];
} {
  /**
   The test names found in the source's own lines.
   */
  const tests: string[] = [];
  /**
   The modules declared in files of their own.
   */
  const nested: {
    readonly file: string;
    readonly name: string
  }[] = [];
  /**
   The pending attribute state: whether a test attribute waits for its function, and the path an attribute waits to declare.
   */
  const state = {
    pendingTest: false,
    pendingPath: '',
  };
  for (const rawLine of source.split('\n',)) {
    /**
     The line without its surrounding whitespace.
     */
    const line: string = rawLine.trim();
    if (line.startsWith('#[path = "',)) {
      /**
       The path inside the attribute's quotes.
       */
      const quoted: string = line.slice('#[path = "'.length,);
      state.pendingPath = quoted.split('"',)[0] ?? '';
      continue;
    }
    if ((state.pendingPath !== '') && line.startsWith('mod ',)
      && line.endsWith(';',)) {
      nested.push({
        file: state.pendingPath,
        name: line.slice(
          'mod '.length,
          -1,
        )
          .trim(),
      },);
      state.pendingPath = '';
      continue;
    }
    if (line.startsWith('#[test]',)) {
      state.pendingTest = true;
      continue;
    }
    if (state.pendingTest && line.startsWith('#[',))
      continue;
    if (state.pendingTest && line.startsWith('fn ',)) {
      /**
       The function name before any generic list or argument list.
       */
      const afterFn: string = line.slice('fn '.length,);
      tests.push(`${module}${afterFn.split('(',)[0]
        ?.split('<',)[0]
        ?.trim()
        ?? ''}`);
      state.pendingTest = false;
    }
  }
  return {
    tests,
    nested,
  };
}

/**
 The names one source file's tests are run under, with those of the modules it declares by path.
 Comment lines are left out first, because a doc comment may mention the attribute.

 @param file - source file in the binary tests' folder

 @param module - module prefix of the names, empty at the top

 @returns the names as nextest prints them after `zfs_add_guest::`

 @example
 ```ts
 await testsOf({ file: 'binary_zfs_add_guest_tests.rs', module: '' });
 ```
 */
async function testsOf({
  file,
  module,
}: {
  readonly file: string;
  readonly module: string;
},): Promise<readonly string[]> {
  /**
   The file without its comment lines.
   */
  const source: string = (await readFile(
    join(
      testFolder,
      file,
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function notComment(line: string,): boolean {
      return !line.trimStart()
        .startsWith('//',);
    },)
    .join('\n',);
  /**
   The test names this file and its declared modules hold.
   */
  const found = namesInSource({
    source,
    module,
  },);
  strictEqual(
    found.tests
      .length,
    source.split('#[test]',)
      .length
      - 1,
    `a test of ${file} is written in a form this check cannot read`,
  );
  /**
   The tests of the modules the file declares in files of their own.
   */
  const nested: readonly (readonly string[])[] = await Promise.all(
    found.nested
      .map(function childTests(declared: {
        readonly file: string;
        readonly name: string
      },): Promise<readonly string[]> {
        return testsOf({
          file: declared.file,
          module: `${module}${declared.name}::`,
        },);
      },),
  );
  return [
    ...found.tests,
    ...nested.flat(),
  ];
}

/**
 Hold that the expected lists name every test the add source files hold.

 @throws Error when a test the sources hold is missing from the lists or a list names a test no source holds

 @example
 ```ts
 await checkTheListNamesEveryTest();
 ```
 */
export async function checkTheListNamesEveryTest(): Promise<void> {
  deepStrictEqual(
    [...await testsOf({
      file: 'binary_zfs_add_guest_tests.rs',
      module: '',
    },),].toSorted(),
    [
      ...asRoot,
      ORIGIN_SNAPSHOT_ARM,
      ...splitArms.map(function nameOf({ name, }: { readonly name: string },): string {
        return name;
      },),
      asAccount,
    ].toSorted(),
    'the add suite\'s expected lists and the tests its sources hold differ',
  );
  console.log('The ZFS add lists name every test the sources hold.',);
}

//endregion The list names every test the sources hold



//region The build reads one checkout only

/**
 Hold that the add arms refuse another wrapper repository and accept this checkout.

 @param folder - a disposable folder that is not this checkout

 @throws Error when a refusal or an acceptance differs

 @example
 ```ts
 await checkTheBuildReadsOneCheckout({ folder });
 ```
 */
export function checkTheBuildReadsOneCheckout({
  folder,
}: {
  readonly folder: string;
},): void {
  for (const step of [
    'zfs-add',
    'zfs-add-arm',
    'zfs-batch-arm',
    'zfs-sweep-arm',
  ]) {
    try {
      refuseAnotherRepositoryForTheWrapperTests({
        step,
        wrapperRepository: folder,
      },);
      throw new Error(`step ${step} accepted the other checkout`,);
    } catch (error) {
      strictEqual(
        String(error,)
          .includes('cannot build',),
        true,
        `step ${step} refuses another checkout: ${String(error,)}`,
      );
    }
    doesNotThrow(
      function thisOne() {
        refuseAnotherRepositoryForTheWrapperTests({
          step,
          wrapperRepository: thisCheckout,
        },);
      },
      step,
    );
  }
  doesNotThrow(function aStepThatPushesTheNamedRepository() {
    refuseAnotherRepositoryForTheWrapperTests({
      step: 'wrapper',
      wrapperRepository: folder,
    },);
  },);
}

//endregion The build reads one checkout only
