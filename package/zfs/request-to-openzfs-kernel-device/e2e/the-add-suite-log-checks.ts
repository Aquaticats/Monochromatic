// The add suite's log-reading controls: skipped tests, the source test list and the one-checkout rule.

import {
  deepStrictEqual,
  doesNotThrow,
  strictEqual,
} from 'node:assert/strict';
import { readdir, readFile, } from 'node:fs/promises';
import { join, relative, sep, } from 'node:path';

import { refuseAnotherRepositoryForTheWrapperTests, } from './build-the-wrapper-tests-in-the-guest.ts';
import {
  ADD_SUITE_MODULES,
  isAddSuiteTestName,
} from './the-add-suite-selected-modules.ts';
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
  strictEqual(missing.length, 1,);
  strictEqual(missing[0]?.includes(asAccount,) ?? false, true,);
  strictEqual(missing[0]?.includes('zfs-add-arm-account',) ?? false, true,);
  /**
   The recipe's own source text.
   */
  const recipeText: string = await theRecipesOwnText({
    keeps: function keepsAll(): boolean {
      return true;
    },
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
 The checkout this recipe lives in, which is the one its build pushes.
 */
const thisCheckout = join(
  import.meta.dirname,
  '../../../..',
);

/**
 The folder of the wrapper's binary tests.
 */
const testFolder = join(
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
function namesInSource({
  source,
  module,
}: {
  readonly source: string;
  readonly module: string;
},): {
  readonly tests: readonly string[];
  readonly nested: readonly { readonly file: string; readonly name: string }[];
} {
  /**
   The test names found in the source's own lines.
   */
  const tests: string[] = [];
  /**
   The modules declared in files of their own.
   */
  const nested: { readonly file: string; readonly name: string }[] = [];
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
    if (state.pendingPath !== '' && line.startsWith('mod ',) && line.endsWith(';',)) {
      nested.push({
        file: state.pendingPath,
        name: line.slice('mod '.length, -1,).trim(),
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
      tests.push(`${module}${afterFn.split('(',)[0]?.split('<',)[0]?.trim() ?? ''}`);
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
      return !line.trimStart().startsWith('//',);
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
    found.tests.length,
    source.split('#[test]',).length - 1,
    `a test of ${file} is written in a form this check cannot read`,
  );
  /**
   The tests of the modules the file declares in files of their own.
   */
  const nested: readonly (readonly string[])[] = await Promise.all(
    found.nested.map(function childTests(declared: { readonly file: string; readonly name: string },): Promise<readonly string[]> {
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
  for (const { name, sourceFile, } of ADD_SUITE_MODULES) {
    const names = await testsOf({
      file: sourceFile,
      module: `${name}::`,
    },);
    if (names.length === 0)
      throw new Error(`the add suite module ${name} holds no test in ${sourceFile}`,);
    for (const fullName of names) {
      if (!isAddSuiteTestName(fullName,))
        throw new Error(`the add suite module ${name} holds test ${fullName}, which its selection does not take in`,);
    }
  }
  console.log('The ZFS add lists name every test the sources hold.',);
}

//endregion The list names every test the sources hold

//region Every guest test module is selected or has another driver

/**
 The source markers of a test module that asks whether this run is inside its guest.
 */
const GUEST_TEST_GUARD_MARKERS: readonly string[] = [
  '!guest()',
  '!in_the_guest()',
  '!in_this_guest()',
  '!in_guest()',
  'std::env::var(GUEST_VARIABLE)',
  'std::env::var_os(GUEST_VARIABLE)',
];

/**
 The guest test modules whose tests another driver runs instead of the add suite.
 Every cli.e2e driver in this list is manual: no workflow or task starts one by itself.
 */
const GUEST_MODULES_RUN_ELSEWHERE: readonly {
  readonly modules: readonly string[];
  readonly driver: string;
  readonly task: string;
}[] = [
  {
    modules: [
      'zfs_adoption_guest',
      'zfs_holder_scan_guest',
      'zfs_sweep_guest',
      'zfs_unmount_guest',
    ],
    driver: 'check_guest_adoption (adoption, holder-scan, sweep and unmount arms)',
    task: '//package/git-policy/cli:e2e.mount-git-worktree-clone-datasets',
  },
  {
    modules: ['zfs_lost_event_triggers_guest',],
    driver: 'check_guest_lost_events',
    task: '//package/git-policy/cli:e2e.lost-event-triggers',
  },
  {
    modules: ['zfs_step_22_measurement',],
    driver: 'measure_guest_zfs_step_22',
    task: '//package/git-policy/cli:e2e.zfs-step-22-measurements',
  },
  {
    modules: ['zfs_step_21_guest',],
    driver: 'check_guest_zfs_step_21',
    task: '//package/git-policy/cli:e2e.zfs-step-21-arms',
  },
  {
    modules: ['zfs_shutdown_unmount_guest',],
    driver: 'check_guest_shutdown_unmount',
    task: '//package/git-policy/cli:e2e.shutdown-unmount',
  },
  {
    modules: [
      'the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_guest_tests',
      'the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_reboot_guest_tests',
      'the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_immutable_guest_tests',
      'zfs_enclosed_unit_guest',
      'zfs_refused_removal_guest',
      'zfs_shutdown_stop_line_guest',
    ],
    driver: 'check_guest_checkout_boot',
    task: '//package/git-policy/cli:e2e.zfs-checkout-boot',
  },
  {
    modules: ['zfs_managed_lock_guest',],
    driver: 'check_guest_git_lock',
    task: '//package/git-policy/cli:e2e.managed-git-lock',
  },
  {
    modules: [
      'the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_guest_arm_tests',
      'the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_lines_guest_arm_tests',
      'zfs_doctor_route_guest',
    ],
    driver: 'check_guest_doctor',
    task: '//package/git-policy/cli:e2e.doctor-zfs-route',
  },
  {
    modules: ['zfs_sanoid_coverage_guest',],
    driver: 'check_guest_snapshot_schedule',
    task: '//package/git-policy/cli:e2e.sanoid-coverage',
  },
  {
    modules: ['zfs_slot_state_guest',],
    driver: 'check_guest_slot_move',
    task: '//package/git-policy/cli:e2e.zfs-slot-state',
  },
  {
    modules: ['zfs_grammar_commands_guest',],
    driver: 'check_guest_cancel_and_settle',
    task: '//package/git-policy/cli:e2e.cancel-and-settle-commands',
  },
  {
    modules: ['zfs_removal_refusal_guest',],
    driver: 'check_guest_removal_lineage',
    task: '//package/git-policy/cli:e2e.removal-lineage-proof',
  },
  {
    modules: [
      'zfs_removal_force_guest_arms',
      'zfs_removal_force_guest_holders',
      'zfs_removal_force_guest_lock_and_changes',
      'zfs_removal_force_guest_plan',
    ],
    driver: 'check_guest_removal_force',
    task: '//package/git-policy/cli:e2e.removal-force',
  },
  {
    modules: [
      'zfs_momentary_holder_guest',
      'zfs_removal_slot_unmount_guest',
      'zfs_step9_m_arms',
    ],
    driver: 'none: no driver starts these tests',
    task: '',
  },
  {
    modules: [
      'making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_protocol_arm_tests',
    ],
    driver: 'the zfs-protocol-arm recipe step (no cli.e2e driver)',
    task: '//package/zfs/request-to-openzfs-kernel-device:e2e',
  },
];

/**
 Remove the comment lines that may mention a guard without a test asking it.

 @param source - file text

 @returns the text without its comment lines
 */
function withoutCommentLines(source: string,): string {
  return source
    .split('\n',)
    .filter(function notComment(line: string,): boolean {
      return !line.trimStart()
        .startsWith('//',);
    },)
    .join('\n',);
}

/**
 Every Rust source under one folder, skipping one subtree.

 @param directory - folder to walk

 @param skipped - absolute folder to skip, or empty text

 @returns the absolute file paths
 */
async function rustFilesUnder(
  directory: string,
  skipped: string,
): Promise<readonly string[]> {
  const entries = await readdir(
    directory,
    { withFileTypes: true, },
  );
  const files: string[] = [];
  for (const entry of entries) {
    const path = join(
      directory,
      entry.name,
    );
    if (entry.isDirectory()) {
      if (path !== skipped)
        files.push(...await rustFilesUnder(
          path,
          skipped,
        ),);
      continue;
    }
    if (entry.isFile() && entry.name.endsWith('.rs',))
      files.push(path,);
  }
  return files;
}

/**
 The declared module paths and files of the binary tests folder.

 @param file - source file in the binary tests folder

 @param module - module path of that file, empty at the binary tests root

 @returns each file with its module path
 */
async function declaredModuleFiles({
  file,
  module,
}: {
  readonly file: string;
  readonly module: string;
},): Promise<readonly { readonly file: string; readonly module: string }[]> {
  const source = withoutCommentLines(await readFile(
    join(
      testFolder,
      file,
    ),
    'utf8',
  ),);
  const found = namesInSource({
    source,
    module,
  },);
  const result: { readonly file: string; readonly module: string }[] = [
    {
      file,
      module,
    },
  ];
  for (const child of found.nested) {
    const childModule = (module === '') ? child.name : `${module}::${child.name}`;
    result.push(...await declaredModuleFiles({
      file: child.file,
      module: childModule,
    },),);
  }
  return result;
}

/**
 Every test module whose source asks whether this run is inside its guest.

 @returns each guarded module path and its file, plus every declared module path
 */
async function guestGuardModulesInSources(): Promise<{
  readonly guarded: readonly { readonly module: string; readonly file: string }[];
  readonly declared: ReadonlySet<string>;
}> {
  const rootSource = withoutCommentLines(await readFile(
    join(
      testFolder,
      'binary_tests.rs',
    ),
    'utf8',
  ),);
  const root = namesInSource({
    source: rootSource,
    module: '',
  },);
  const declaredFiles: { readonly file: string; readonly module: string }[] = [];
  for (const child of root.nested) {
    declaredFiles.push(...await declaredModuleFiles({
      file: child.file,
      module: child.name,
    },),);
  }
  const guarded: { readonly module: string; readonly file: string }[] = [];
  for (const entry of declaredFiles) {
    const source = withoutCommentLines(await readFile(
      join(
        testFolder,
        entry.file,
      ),
      'utf8',
    ),);
    if (!source.includes('#[test]',))
      continue;
    if (GUEST_TEST_GUARD_MARKERS.some(function holds(marker: string,): boolean {
      return source.includes(marker,);
    },))
      guarded.push(entry,);
  }
  const sourceFolder = join(
    thisCheckout,
    'package/git-policy/cli/src',
  );
  const fixtureFolder = join(
    thisCheckout,
    'package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses',
  );
  const outsideFiles = await rustFilesUnder(
    sourceFolder,
    fixtureFolder,
  );
  const outsideSources = await Promise.all(outsideFiles.map(async function readOne(file: string,): Promise<{
    readonly module: string;
    readonly file: string;
    readonly source: string;
  }> {
    const source = withoutCommentLines(await readFile(
      file,
      'utf8',
    ),);
    const module = relative(
      sourceFolder,
      file,
    )
      .replace(/\.rs$/u, '',)
      .replace(/\/mod$/u, '',)
      .split(sep,)
      .join('::',);
    return {
      module,
      file,
      source,
    };
  },),);
  for (const entry of outsideSources) {
    if (!entry.source.includes('#[test]',))
      continue;
    if (!entry.source.includes('guest()',))
      continue;
    guarded.push({
      module: entry.module,
      file: entry.file,
    },);
  }
  return {
    guarded,
    declared: new Set(declaredFiles.map(function nameOf(entry: { readonly module: string },): string {
      return entry.module;
    },),),
  };
}

/**
 The guest test modules neither selected by the add suite nor named with another driver.

 @param modules - every guest test module path the sources hold

 @returns one sentence per module with no selection or driver entry

 @example
 ```ts
 unselectedGuestModuleProblems({ modules: ['zfs_new_guest'] });
 ```
 */
export function unselectedGuestModuleProblems({
  modules,
}: {
  readonly modules: readonly string[];
},): readonly string[] {
  const elsewhere = new Set(GUEST_MODULES_RUN_ELSEWHERE.flatMap(function modulesOf(entry: { readonly modules: readonly string[] },): readonly string[] {
    return entry.modules;
  },),);
  const problems: string[] = [];
  for (const module of modules) {
    if (isAddSuiteTestName(`${module}::`,))
      continue;
    if (elsewhere.has(module,))
      continue;
    problems.push(`guest test module ${module} is neither in the add suite selection nor in the list naming the driver that runs it`,);
  }
  return problems;
}

/**
 Hold that every guest test module is in the add suite selection or named with the driver that runs it.

 Every cli.e2e driver in this list is manual: no workflow or task starts one by itself, and the three modules whose
 entry says no driver have nothing that starts them at all.

 @throws Error when a guarded module is in neither list, a selected module is not declared, or a new module is not refused

 @example
 ```ts
 await checkGuestModulesAreSelectedOrHaveADriver();
 ```
 */
export async function checkGuestModulesAreSelectedOrHaveADriver(): Promise<void> {
  const { guarded, declared, } = await guestGuardModulesInSources();
  const problems = [
    ...unselectedGuestModuleProblems({
      modules: guarded.map(function moduleOf(entry: { readonly module: string },): string {
        return entry.module;
      },),
    },),
    ...ADD_SUITE_MODULES
      .filter(function notDeclared(entry: { readonly name: string },): boolean {
        return !declared.has(entry.name,);
      },)
      .map(function missing(entry: { readonly name: string },): string {
        return `the add suite selection names module ${entry.name}, which binary_tests.rs does not declare`;
      },),
  ];
  const newModuleProblems = unselectedGuestModuleProblems({
    modules: ['a_guest_module_no_selection_or_driver_names',],
  },);
  if (newModuleProblems.length === 0)
    throw new Error('a new guest test module that nobody runs was not refused',);
  if (problems.length > 0)
    throw new Error(problems.join('; ',),);
  console.log('The add suite selection or another driver list holds every guest test module.',);
}

//endregion Every guest test module is selected or has another driver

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
export async function checkTheBuildReadsOneCheckout({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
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
        String(error,).includes('cannot build',),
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
