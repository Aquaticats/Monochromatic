/**
 The two rules this repository's linter configuration owes a lifted package, and every thing it says that the two layout
 rules refuse.

 A library the plan lifts leaves the program crate for `package/<job>/core-rust`, and the plan decides that each lifted
 package carries the two layout rules with allow lists of its own, written by the round that lifts it
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the
 crate"). The block a package owes, and the pair of lists it names, are one change: the linter refuses a list it cannot
 read and names no file the block covers, so a block whose list is missing makes the repository's lint red for every file.

 Two rules answer it, and the first is what keeps the tree green between one lift and the next:

 - every `layout-` block that names a folder under `package/<job>/core-rust` names exactly that one folder, turns both
   rules on at `"error"`, names the two lists beside that package's crate, and both of those lists stand;
 - every package of `COVERED_PACKAGES` is named once there, and a block of that shape covers it.

 A package this project has not lifted yet is named in `COVERED_PACKAGES` by no round but the one that lifts it: the split
 command's rounds 3 and 9 read a package as not done until its two lists are written, which is where that state is seen,
 and a rule here would keep the repository's lint red for a block another round owes.

 The program's own block and the ZFS binding's are outside both rules, because neither names a `package/<job>/core-rust`
 folder: each of them covers a whole package, whose shape is not this reading's question.
 */
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type LayoutBlock,
  type LayoutBlockFault,
  blockOf,
  CORE_RUST_FOLDER,
  faultsOfBlock,
  LAYOUT_BLOCK_PREFIX,
  packagesOf,
  crateGlobOf,
} from './the-layout-block-a-lifted-package-owes.ts';
import {
  configurationBlocksOf,
  UnreadableConfigurationError,
} from './a-jsonc-configuration-read-as-json.ts';

//region The packages this project has covered

/**
 The packages whose layout blocks and allow lists this repository keeps, named by the folder under `package/` their crate
 stands in.

 A round that lifts a library adds its package here in the same commit that writes its block and its two lists, and a
 package is named here only once that block stands.
 */
export const COVERED_PACKAGES: readonly string[] = [
  'dependent-version-bump-check',
  'disposable-test-folders',
  'fix-packages-after-copying-a-folder',
  'parallel-work-within-a-budget',
  'starting-and-watching-programs',
];

//endregion The packages this project has covered

//region The names the configuration is read by

/**
 The repository linter's configuration, relative to the repository's root.

 The linter reads an allow list relative to the folder this file sits in, so that folder is the repository's root and the
 paths a block writes are read from it.
 */
export const CONFIGURATION_FILE: string = 'monochromatic-lint.config.jsonc';

//endregion The names the configuration is read by

//region What one reading answers

/**
 One block of this reading's shape and the package folder its `"files"` names.
 */
export type CoveredBlock = {
  /**
   The block's `"name"`.
   */
  readonly block: string;
  /**
   The job name of the one package whose crate the block names, which is its folder under `package/`.
   */
  readonly job: string;
};

/**
 What one configuration says about the layout rules of the packages this project has lifted.
 */
export type LayoutBlocksReading = {
  /**
   Every block of this reading's shape with the one package each covers: what a control counts to show the reading
   reached the blocks and answered nothing rather than reading none of them.
   */
  readonly covered: readonly CoveredBlock[];
  /**
   Every thing those blocks and the list of covered packages say that the two rules refuse.
   */
  readonly faults: readonly LayoutBlockFault[];
};

/**
 One text read from a file, and the reason it could not be.

 The two answers are exclusive, and the reason is empty when the text was read.
 */
type TextReading = {
  /**
   The file's whole text, empty when the file could not be read.
   */
  readonly text: string;
  /**
   Why the file could not be read, empty when it was.
   */
  readonly failure: string;
};

//endregion What one reading answers

//region Reading the configuration's file

/**
 One file's whole text, or the reason the operating system gave for reading none.

 @param path - the file's path

 @returns the text and no failure, or no text and the reason

 @example
 ```ts
 const reading = await textOf({ path: '/repo/monochromatic-lint.config.jsonc' });
 ```
 */
async function textOf({ path, }: {
  readonly path: string;
},): Promise<TextReading> {
  try {
    return {
      text: await readFile(
        path,
        'utf8',
      ),
      failure: '',
    };
  }
  catch (error) {
    return {
      text: '',
      failure: caughtValueText(error,),
    };
  }
}

/**
 The blocks one configuration's text holds, or the reason no reader took it.

 @param text - the whole text of the configuration

 @returns the blocks and no failure, or no block and the reason

 @example
 ```ts
 const reading = blocksOf({ text: await readFile(file, 'utf8') });
 ```
 */
function blocksOf({ text, }: {
  readonly text: string;
},): {
  readonly blocks: readonly unknown[];
  readonly failure: string
} {
  try {
    return {
      blocks: configurationBlocksOf({ text, },),
      failure: '',
    };
  }
  catch (error) {
    if (!(error instanceof UnreadableConfigurationError)) throw error;
    return {
      blocks: [],
      failure: caughtValueText(error,),
    };
  }
}

//endregion Reading the configuration's file

//region Everything this repository's configuration owes a lifted package

/**
 Everything this repository's configuration says about the layout rules of the packages this project has lifted.

 The configuration is read once, and each `layout-` block that names a `package/<job>/core-rust` folder is asked the
 shape's questions about the one package it names. Then each package of `covered` is asked for a block, so a package this
 project has covered and no block covers is a fault that names that package.

 @param root - repository root, which holds the configuration and the two lists a block names

 @param covered - the packages this project has covered, each of which a block must cover

 @returns the blocks of this shape with the package each covers, and every fault, in the order the configuration writes
 its blocks and then the order `covered` writes its packages

 @example
 ```ts
 const reading = await layoutBlocksReadingOf({ root: '/repo' });
 for (const fault of reading.faults) console.error(fault.message);
 ```
 */
export async function layoutBlocksReadingOf({
  root,
  covered = COVERED_PACKAGES,
}: {
  readonly root: string;
  readonly covered?: readonly string[];
},): Promise<LayoutBlocksReading> {
  /**
   The configuration's whole text, or the reason there is none.
   */
  const read = await textOf({ path: join(
    root,
    CONFIGURATION_FILE,
  ), },);
  if (read.failure !== '') {
    return {
      covered: [],
      faults: [{
        block: CONFIGURATION_FILE,
        message: `The configuration ${CONFIGURATION_FILE} cannot be read from ${root}: ${read.failure}`,
      },],
    };
  }
  /**
   The configuration's blocks, or the reason the text is no configuration.
   */
  const parsed = blocksOf({ text: read.text, },);
  if (parsed.failure !== '') {
    return {
      covered: [],
      faults: [{
        block: CONFIGURATION_FILE,
        message: `${CONFIGURATION_FILE} is a file whose blocks cannot be read from ${root}. ${parsed.failure}`,
      },],
    };
  }
  /**
   Every block of this shape, in the order the configuration writes them.
   */
  const blocks: CoveredBlock[] = [];
  /**
   Each of those blocks as the configuration writes it, in the same order.
   */
  const written: LayoutBlock[] = [];
  /**
   The packages a block of this shape covers, which the second rule reads.
   */
  const coveredByABlock = new Set<string>();
  /**
   Every fault a block's own shape draws, in the order the configuration writes the blocks.
   */
  const shapeFaults: LayoutBlockFault[] = [];
  for (const entry of parsed.blocks) {
    /**
     The block, as far as it writes itself.
     */
    const block = blockOf({ value: entry, },);
    if (!block.name
      .startsWith(LAYOUT_BLOCK_PREFIX,)) continue;
    /**
     The packages whose crate the block names.
     */
    const jobs = packagesOf({ files: block.files, },);
    if (jobs.length === 0) continue;
    if (jobs.length > 1) {
      shapeFaults.push({
        block: block.name,
        message: `The block "${block.name}" names ${String(jobs.length,)} package folders under `
          + `package/<job>/${CORE_RUST_FOLDER} (${jobs.join(', ',)}), and a layout block of a lifted package names `
          + 'exactly one.',
      },);
      continue;
    }
    /**
     The one package the block names.
     */
    const job = jobs[0] ?? '';
    coveredByABlock.add(job,);
    blocks.push({
      block: block.name,
      job,
    },);
    written.push(block,);
  }
  /**
   The faults of every block of this shape, each block's own in the order the configuration writes them.
   */
  const blockFaults = await Promise.all(blocks.map(async function faultsOf(
    one,
    index
  ) {
    return await faultsOfBlock({
      job: one.job,
      block: one.block,
      files: written[index]
        ?.files
        ?? [],
      rules: written[index]
        ?.rules
        ?? {},
      root,
    },);
  },),);
  /**
   Every fault, the blocks' own first and then the packages this project has covered.
   */
  const faults: LayoutBlockFault[] = [
    ...shapeFaults,
    ...blockFaults.flat(),
  ];
  /**
   The packages `covered` has already named, so a list that repeats one is a fault.
   */
  const named = new Set<string>();
  for (const job of covered) {
    if (named.has(job,)) {
      faults.push({
        block: CONFIGURATION_FILE,
        message: `The package ${job} is named more than once among the packages this project has covered, and each `
          + 'package is named once there.',
      },);
      continue;
    }
    named.add(job,);
    if (coveredByABlock.has(job,)) continue;
    faults.push({
      block: CONFIGURATION_FILE,
      message: `The package ${job} is named among the packages this project has covered, and no block of `
        + `${CONFIGURATION_FILE} of the shape "${LAYOUT_BLOCK_PREFIX}<job>" covers `
        + `${crateGlobOf({ job, },)} with the two allow lists beside its crate.`,
    },);
  }
  return {
    covered: blocks,
    faults,
  };
}

//endregion Everything this repository's configuration owes a lifted package
