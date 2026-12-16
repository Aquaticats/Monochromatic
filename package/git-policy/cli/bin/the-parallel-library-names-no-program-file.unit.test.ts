/**
 A control on the split's round 5 for the parallel library, read where the lift put the files: the placement data's
 rows for the library each stand at their file in the package's own `src` and none of them in the program crate, the one
 test that needs real Git stands beside the program file whose row sends it to
 `the_word_a_typed_line_names_and_running_git_for_it`, and the
 panic control stands with its own subject and names no other module's test helper.

 WHAT CAME OUT OF THIS FILE WHEN THE LIBRARY WAS LIFTED, and why: five cases held that a file the placement data places
 in the library names no module of the program — one over the checkout and four over a fixture tree of this control's
 own. That shape can no longer be written: the package does not depend on the program's crate, so a library file that
 names a program module is a loop between crates, which `cargo` refuses
 (`package/parallel-work-within-a-budget/core-rust/Cargo.toml`, `[dependencies]`: `tokio`, `rustix`, `libc`,
 `sysinfo`, `tracing` and the optional test-folders library, and no path to `package/git-policy/cli`). A control for
 what cannot be written is not kept. The case that read no library file at all in a tree that held none went with them,
 because a case that passes over zero files proves nothing; this file's first case now asks the plan's data for its rows
 and each of those rows for its file, so a tree where the rows place nothing fails instead of passing.

 Every fact below is found from the tree and from the plan's data, never from a typed list of file paths.
 */
import {
  basename,
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  readCrateSources,
  readText,
} from './the-crate-split-rounds-left-sources.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The library's job name, which the plan's data and the package folder both spell.
 */
const THE_LIBRARY = 'parallel-work-within-a-budget';

/**
 The folder the library's package stands in, under the repository root.
 */
const THE_LIBRARY_PACKAGE = `package/${THE_LIBRARY}/core-rust`;

/**
 The target folder the plan gives every file of the library.
 */
const THE_LIBRARY_FOLDER = 'running_independent_jobs_side_by_side';

/**
 The program folder the plan sends the awaited Git step's file to.
 */
const THE_PROGRAM_FOLDER = 'the_word_a_typed_line_names_and_running_git_for_it';

/**
 The program file of the awaited Git step, whose row the moved control needs beside it.
 */
const THE_PROGRAM_FILE = 'transaction_git_awaiting';

/**
 The control of an item that awaits a real Git child, which stands beside that program file.
 */
const THE_MOVED_CONTROL = 'an_item_may_await_a_git_child_tests';

/**
 The library's subject whose panics its own control keeps as one item's answer.
 */
const THE_PANIC_SUBJECT = 'a_panic_that_ends_one_item.rs';

/**
 The control of that subject, which names no other module's test helper.
 */
const THE_PANIC_CONTROL = 'a_panic_that_ends_one_item_tests.rs';

/**
 The repository root this control stands in, three folders above the package's `bin`.
 */
const REPOSITORY_ROOT = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Every file of the library's package sources, by its own name.

 @param root - repository root the package is read from

 @returns each file of the package's `src`, by its name

 @example
 ```ts
 const held = await filesOfTheLibrarysPackage({ root: '/repo' });
 ```
 */
async function filesOfTheLibrarysPackage({ root, }: {
  readonly root: string;
},): Promise<ReadonlyMap<string, string>> {
  /**
   Every file under the package's `src`, which is the one folder the plan gives the library.
   */
  const files: readonly string[] = await sourceTreeFiles({
    root: join(root, THE_LIBRARY_PACKAGE, 'src',),
  },);
  /**
   The files, by their own names.
   */
  const held = new Map<string, string>();
  for (const file of files) {
    held.set(
      basename(file,),
      file,
    );
  }
  return held;
}

await describe({
  name: 'the lifted library stands in its own package, and its controls stand where they are needed',
  children: [
    it({
      name: 'places every row of the library in its package, and none of them in the program crate',
      fn: async () => {
        /**
         The plan's data, read once.
         */
        const data = await placementDataOf({ root: REPOSITORY_ROOT, },);
        /**
         Every row of the data whose crate is the library, from both maps it writes rows in.
         */
        const rows = [...data.placements.values(), ...data.decided.values(),]
          .filter(function ours(one) {
            return one.crate === THE_LIBRARY;
          },);
        expect(rows.length,).toBeGreaterThan(0,);
        /**
         The files the package's own `src` holds, by name.
         */
        const held = await filesOfTheLibrarysPackage({ root: REPOSITORY_ROOT, },);
        /**
         The files the program crate's `src` holds, by name.
         */
        const sources = await readCrateSources({ root: REPOSITORY_ROOT, },);
        const program = new Set(sources.sources.map(function named(file) {
          return basename(file,);
        },),);
        /**
         The rows whose file stands nowhere in the package, or still stands in the program crate.
         */
        const amiss: readonly string[] = rows
          .filter(function heldNeither(one) {
            return (!held.has(`${one.file}.rs`,)) || program.has(`${one.file}.rs`,);
          },)
          .map(function named(one) {
            return `${one.folder}/${one.file}`;
          },);
        expect(amiss,).toEqual([],);
        /**
         The one folder the plan gives the library, which every row names.
         */
        expect(
          new Set(rows.map(function folderOf(one) {
            return one.folder;
          },),),
        ).toEqual(new Set([THE_LIBRARY_FOLDER,],),);
      },
    },),

    it({
      name: 'places the program file the moved control exercises in the_word_a_typed_line_names_and_running_git_for_it',
      fn: async () => {
        /**
         The plan's data, read once.
         */
        const data = await placementDataOf({ root: REPOSITORY_ROOT, },);
        /**
         The rows the data writes for that file, from both maps it writes rows in.
         */
        const named = [...data.placements.values(), ...data.decided.values(),]
          .filter(function namesTheFile(one) {
            return one.file === THE_PROGRAM_FILE;
          },);
        expect(named.length,).toBeGreaterThan(0,);
        expect(
          named.map(function target(one) {
            return `${one.crate}/${one.folder}`;
          },),
        ).toEqual([`cli/${THE_PROGRAM_FOLDER}`,],);
      },
    },),

    it({
      name: 'stands the moved control beside that program file, which declares it by its path line',
      fn: async () => {
        /**
         The program crate's sources, read once.
         */
        const sources = await readCrateSources({ root: REPOSITORY_ROOT, },);
        /**
         The file whose own name is the program file's, and nothing when the tree holds none.
         */
        const reaches = sources.sources.filter(function named(file) {
          return basename(file,) === `${THE_PROGRAM_FILE}.rs`;
        },);
        expect(reaches.length,).toBe(1,);
        const [subject,] = reaches;
        expect(subject,).toBeDefined();
        if (subject === undefined)
          return;
        /**
         The control, which stands in the subject's folder.
         */
        const control = join(
          dirname(subject,),
          `${THE_MOVED_CONTROL}.rs`,
        );
        expect(sources.sources,).toContain(control,);
        expect(sources.texts.get(subject,) ?? '',).toContain(`#[path = "${THE_MOVED_CONTROL}.rs"]`,);
      },
    },),

    it({
      name: 'stands the panic control beside its own subject, which declares it by its path line',
      fn: async () => {
        /**
         The package's files, by name.
         */
        const held = await filesOfTheLibrarysPackage({ root: REPOSITORY_ROOT, },);
        /**
         The subject and the control, which stand in the one folder the plan gives the library.
         */
        const subject = held.get(THE_PANIC_SUBJECT,);
        const control = held.get(THE_PANIC_CONTROL,);
        expect(subject,).toBeDefined();
        expect(control,).toBeDefined();
        if ((subject === undefined) || (control === undefined))
          return;
        /**
         The folder a path stands in.
         */
        function folderOf(path: string,): string {
          return dirname(path,);
        }
        expect(folderOf(control,),).toBe(folderOf(subject,),);
        expect(await readText({ path: subject, },),).toContain(`#[path = "${THE_PANIC_CONTROL}"]`,);
        expect(await readText({ path: control, },),).not.toContain('crate::merge::',);
      },
    },),
  ],
},);
