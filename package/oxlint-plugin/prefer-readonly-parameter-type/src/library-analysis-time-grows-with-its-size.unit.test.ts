/**
 Time to analyse a consumer whose function calls an installed package grows with
 the called library, not with its square.

 A library of helpers that each call a callback parameter makes the analyzer follow
 many owned call edges and record provenance for many call sites. Locating a call
 site by rescanning its source file, or indexing a scope's assignments once per call
 expression, makes that work grow with the square of the library. Work in proportion
 to the library measures near 2 per doubling; work in proportion to its square near 4.

 @module
 */

import {
  cpSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';
import { join, } from 'node:path';

import { isFunctionLikeDeclaration, } from 'tsrs/ast/is';

import {
  buildEffectSummaryIndex,
  closeSemanticBridge,
  NO_EFFECT_SUMMARY,
  openSemanticFile,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates linear growth from quadratic growth.

 Two runs of this file on 2026-12-25 on rented machines measured the fixed walk at
 1.67 and 1.88 per doubling from a 400-helper base, and the same shape with the
 three one-pass changes reverted at 3.21 and 3.22 from a 1400-helper base.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Installed package name the generated library answers under.
 */
const LIBRARY_NAME = 'library-size-probe';

/**
 Installed package version matched by the fixture lockfile key.
 */
const LIBRARY_VERSION = '1.0.0';

/**
 Consumer source that calls the library with a row and a callback.
 */
const CONSUMER_SOURCE = `import { run, } from '${LIBRARY_NAME}';

export type Row = { label: string; };

export function entry(
  row: Row,
  sink: (value: Row,) => void,
): void {
  run(row, sink,);
}
`;

/**
 Library declarations the consumer's checker resolves the call against.
 */
const LIBRARY_DECLARATION_SOURCE = 'export declare function run(row: { label: string; }, sink: (value: { label: string; }) => void): void;\n';

/**
 Folder this run writes its fixture templates and fresh run folders under.
 */
const SCRATCH = mkdtempSync(join(
  scratchRoot(),
  'readonly-library-growth-',
),);

/**
 Number of fresh fixtures opened so far, each under a folder of its own so no
 persistent cache one run wrote answers a later run.
 */
const runsStarted = { count: 0, };

/**
 Builds the library source with a number of helper functions.
 
 @param size - Helpers the library declares

 @returns JavaScript implementation source
 */
function librarySource(size: number,): string {
  /**
   Helper declarations, each invoking its callback parameter with its row.
   */
  const helpers = Array.from(
    { length: size, },
    function helperAt(_unused, index,) {
      return `function helper${String(index,)}(row, sink) { sink(row,); return row; }\n`;
    },
  )
    .join('',);
  /**
   Calls from the exported function to every helper.
   */
  const calls = Array.from(
    { length: size, },
    function callAt(_unused, index,) {
      return `  helper${String(index,)}(row, sink,);\n`;
    },
  )
    .join('',);
  return `${helpers}export function run(row, sink) {\n${calls}  return row;\n}\n`;
}

/**
 Writes one fixture template for a library size.
 
 @param size - Library size in helper functions

 @returns Template folder path
 */
function writeTemplate(size: number,): string {
  /**
   Template folder holding the consumer project and its installed dependency.
   */
  const root = join(
    SCRATCH,
    `template-${String(size,)}`,
  );
  /**
   Installed dependency root under the consumer's node_modules.
   */
  const packageRoot = join(
    root,
    'node_modules',
    LIBRARY_NAME,
  );
  mkdirSync(
    packageRoot,
    { recursive: true, },
  );
  writeFileSync(
    join(
      packageRoot,
      'package.json',
    ),
    `${JSON.stringify(
      {
        name: LIBRARY_NAME,
        version: LIBRARY_VERSION,
        type: 'module',
        exports: {
          types: './index.d.ts',
          default: './index.js',
        },
      },
      null,
      2,
    )}\n`,
  );
  writeFileSync(
    join(
      packageRoot,
      'index.js',
    ),
    librarySource(size,),
  );
  writeFileSync(
    join(
      packageRoot,
      'index.d.ts',
    ),
    LIBRARY_DECLARATION_SOURCE,
  );
  /* Key shape copied from this repository's `pnpm-lock.yaml`. The eligibility gate scans for
   * keys at two-space indentation without regard to section. */
  writeFileSync(
    join(
      root,
      'pnpm-lock.yaml',
    ),
    `lockfileVersion: '9.0'\n\npackages:\n\n  ${LIBRARY_NAME}@${LIBRARY_VERSION}:\n    resolution: {integrity: sha512-${'A'.repeat(86,)}==}\n\nsnapshots:\n\n  ${LIBRARY_NAME}@${LIBRARY_VERSION}: {}\n`,
  );
  writeFileSync(
    join(
      root,
      'tsconfig.json',
    ),
    `${JSON.stringify(
      {
        compilerOptions: {
          strict: true,
          module: 'nodenext',
          moduleResolution: 'nodenext',
          target: 'esnext',
          noEmit: true,
        },
        include: ['consumer.ts',],
      },
      null,
      2,
    )}\n`,
  );
  writeFileSync(
    join(
      root,
      'consumer.ts',
    ),
    CONSUMER_SOURCE,
  );
  return root;
}

/**
 Opens a fresh copy of one library-size fixture with nothing remembered.
 
 @param templates - Template folders by size

 @param size - Library size to open

 @returns Session, fixture folder, and consumer path
 */
function openFresh({
  templates,
  size,
}: {
  readonly templates: ReadonlyMap<number, string>;
  readonly size: number;
}): {
  readonly session: ReturnType<typeof openSemanticFile>;
  readonly consumerPath: string;
  readonly fixtureRoot: string;
} {
  /**
   Template this run copies, written on first use.
   */
  const template = templates.get(size,)
    ?? writeTemplate(size,);
  templates.set(
    size,
    template,
  );
  runsStarted.count += 1;
  /**
   Fresh fixture folder for this run, so no path-keyed cache answers it.
   */
  const fixtureRoot = join(
    SCRATCH,
    `run-${String(runsStarted.count,)}`,
  );
  cpSync(
    template,
    fixtureRoot,
    { recursive: true, },
  );
  /**
   Consumer source path inside the fresh fixture.
   */
  const consumerPath = join(
    fixtureRoot,
    'consumer.ts',
  );
  return {
    session: openSemanticFile({
      fileName: consumerPath,
      sourceText: CONSUMER_SOURCE,
      hasBOM: false,
    },),
    consumerPath,
    fixtureRoot,
  };
}

/**
 Analyses one opened consumer: the work that is timed.
 
 @param opened - Fixture opened by `openFresh`
 
 @returns Effect index over the consumer and the library it calls
 */
function analyse({
  session,
}: ReturnType<typeof openFresh>,): unknown {
  return buildEffectSummaryIndex({
    project: session.project,
    activeSourceFile: session.sourceFile,
  },);
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio stands
 from the bound.
 
 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

//endregion Fixtures

await describe({
  name: buildEffectSummaryIndex.name,
  concurrency: 1,
  children: [
    it({
      name: 'analyses a consumer calling a generated library in time that grows with the library',
      fn: async () => {
        /**
         Template folders by size, written once and copied per round.
         */
        const templates = new Map<number, string>();
        /**
         Size of the called library that opens each doubling, large enough that
         rescanning a file per call site dominates the fixed project setup.
         */
        const LIBRARY_SIZE = 1400;
        /**
         Ratio of the doubled size to the base size.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (size: number,) => openFresh({
            templates,
            size,
          },),
          run: analyse,
          size: LIBRARY_SIZE,
          repeats: 3,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'called library',
          measurement,
        },);
        closeSemanticBridge();
      },
    },),
    it({
      name: 'applies the called library effects to the consumer parameter',
      fn: async () => {
        /**
         Fixture copy holding one library of the smallest measured size.
         */
        const opened = openFresh({
          templates: new Map<number, string>(),
          size: 8,
        },);
        /**
         Index over the consumer and its called library.
         */
        const index = buildEffectSummaryIndex({
          project: opened.session.project,
          activeSourceFile: opened.session.sourceFile,
        },);
        /**
         Consumer callable declaration named by the entry export.
         */
        const declaration = opened.session.nodeAtOffset(CONSUMER_SOURCE.indexOf('entry',),)
          .parent;
        if (!isFunctionLikeDeclaration(declaration,))
          throw new Error('Expected consumer entry declaration.',);
        /**
         Summary proving analysis reached the installed library.
         */
        const summary = index.get(declaration,);
        if (summary === NO_EFFECT_SUMMARY)
          throw new Error('Expected consumer effect summary.',);
        expect([...summary.opaqueParameterIndexes,],).toEqual([0,],);
        expect([...summary.invokedParameterIndexes,],).toEqual([1,],);
        rmSync(opened.fixtureRoot, { recursive: true, force: true, },);
        closeSemanticBridge();
      },
    },),
  ],
},);

rmSync(SCRATCH, { recursive: true, force: true, },);
