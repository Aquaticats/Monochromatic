/**
 Guards that the adoption guest's three arm steps run every arm their filterset selects: the adoption arm's four tests, the
 sweep arm's two and the unmount arm's four are one nextest run each, so without `--no-fail-fast` the first failing arm
 cancels the rest and a driver reports nothing about arms that never started (issue 6710, where this is what happened to
 the removal-lineage driver's five arms).

 The scripts are read from their own files rather than imported, because each is a file the guest runs and each resolves
 its backend when it loads; what a control can prove here is what the step's command line says, and the guest's own run
 proves the rest.
 */
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region The steps and the modules they run

/**
 One arm step of the adoption guest: the script that builds its command line, and the Rust module whose tests its
 filterset selects.
 */
type ArmStep = {
  /**
   The script file, relative to this file's folder.
   */
  readonly script: string;
  /**
   The filterset the script's command line carries, which is the module path nextest matches.
   */
  readonly filterset: string;
  /**
   The Rust file the module is declared from, relative to the package's `src` folder.
   */
  readonly module: string;
};

/**
 The three steps, one per arm file of this driver.
 */
const ARM_STEPS: readonly ArmStep[] = [
  {
    script: 'adoption-arm.ts',
    filterset: 'test(zfs_adoption_guest)',
    module: 'the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_adoption_guest_tests.rs',
  },
  {
    script: 'sweep-arm.ts',
    filterset: 'test(zfs_sweep_guest)',
    module: 'the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_sweep_guest_tests.rs',
  },
  {
    script: 'unmount-arm.ts',
    filterset: 'test(zfs_unmount_guest)',
    module: 'the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_unmount_guest_tests.rs',
  },
];

//endregion The steps and the modules they run

//region Reading the files

/**
 One file's lines, read from this file's own folder or from the package's `src` folder.

 @param path - the file, relative to the folder the caller names

 @param from - the folder to read `path` from

 @returns the file's lines, in file order

 @example
 ```ts
 linesOf({ path: 'adoption-arm.ts', from: import.meta.dirname });
 ```
 */
async function linesOf({
  path,
  from,
}: {
  readonly path: string;
  readonly from: string;
},): Promise<readonly string[]> {
  /**
   The file's own text.
   */
  const text: string = await readFile(
    join(
      from,
      path,
    ),
    'utf8',
  );
  return text.split('\n',);
}

/**
 The command line one script runs nextest by.

 @param script - the step whose script is read

 @returns the one line of the script that starts a nextest run

 @throws Error when the script holds a number of nextest runs other than one
 */
async function nextestLineOf({ script, }: { readonly script: ArmStep; },): Promise<string> {
  /**
   The script's lines.
   */
  const lines: readonly string[] = await linesOf({
    path: script.script,
    from: import.meta.dirname,
  },);
  /**
   The script's lines that start a nextest run.
   */
  const runs: readonly string[] = lines.filter(function runsNextest(line,) {
    return line.includes('cargo nextest run',);
  },);
  expect(runs,).toHaveLength(1,);
  return runs[0] ?? '';
}

//endregion Reading the files

await describe({
  name: '',
  children: [
    describe({
      name: 'the adoption guest arm commands',
      children: [
        ...ARM_STEPS.map(function guardsOneStep(step,) {
          return it({
            name: `${ step.script } carries --no-fail-fast, so one failing arm leaves the rest to report`,
            fn: async () => {
              expect(await nextestLineOf({ script: step, },),).toContain('--no-fail-fast',);
            },
          },);
        },),
        ...ARM_STEPS.map(function guardsOneStep(step,) {
          return it({
            name: `${ step.script } keeps every arm output and its status line`,
            fn: async () => {
              /**
               The step's script, whose command line holds the filterset on the line after its own words.
               */
              const lines: readonly string[] = await linesOf({
                path: step.script,
                from: import.meta.dirname,
              },);
              /**
               The script's whole text, so a command split over two lines is read as one.
               */
              const line: string = lines.join('\n',);
              expect(line,).toContain('--no-capture',);
              expect(line,).toContain('--status-level all',);
              expect(line,).toContain(step.filterset,);
            },
          },);
        },),
        ...ARM_STEPS.map(function guardsOneStep(step,) {
          return it({
            name: `${ step.filterset } selects more than one test, which is why the word is needed`,
            fn: async () => {
              /**
               The module's own lines.
               */
              const lines: readonly string[] = await linesOf({
                path: step.module,
                from: join(
                  import.meta.dirname,
                  '..',
                  '..',
                  'src',
                ),
              },);
              /**
               How many tests the module declares, each of which the filterset selects.
               */
              const tests: readonly string[] = lines.filter(function declaresATest(line,) {
                return line.trim() === '#[test]';
              },);
              expect(tests.length,).toBeGreaterThan(1,);
            },
          },);
        },),
      ],
    },),
  ],
},);
