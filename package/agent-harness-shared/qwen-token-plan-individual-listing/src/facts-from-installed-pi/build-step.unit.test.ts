/**
 Tests for the build step that writes this package's generated Pi facts: what it
 takes from one read of the installed Pi, what it refuses, and what it hands the
 facts table.

 Each control here is one the round asked for, shown red before it was green
 (`AGENTS.md` rule `GFP`): a changed cap flows through with no edit, a dropped
 row fails naming it, an added catalog row is ignored, and the image-input limits
 follow the catalog. The catalog those controls hand the step is a stand-in
 written in this file; the build's own read of the real installed Pi is measured
 by the build and compared with the package's built artifact in
 `built-facts.unit.test.ts`.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  InstalledPiUnreadableError,
  mapQwenTokenPlanIndividualModels,
  qwenTokenPlanCatalogFactsFromPi,
  qwenTokenPlanIndividualFactsFrom,
  QWEN_TOKEN_PLAN_CATALOG_ROWS,
  QwenCatalogRowDroppedError,
  QwenCatalogRowShapeError,
  readInstalledPiFacts,
  readQwenCatalogFacts,
  renderPiOwnedFactsFile,
  writePiOwnedFactsFile,
  writtenLine,
} from '../../dist/final/node/index.mjs';

//region Stand-in catalog

/**
 One row of the stand-in catalog: exactly the fields the step reads, said here
 rather than captured from Pi.
 */
type StandInRow = {
  readonly name: string;
  readonly contextWindow: unknown;
  readonly maxTokens: unknown;
  readonly input: unknown;
  readonly reasoning: unknown;
  readonly inputLimits?: unknown;
};

/**
 Ids the stand-in catalog marks as image-capable, so the image-input controls
 have rows to read a block from.
 */
const STAND_IN_IMAGE_IDS = new Set([
  'qwen3.8-max',
  'qwen3.8-flash',
  'qwen3.7-plus',
  'qwen3.6-flash',
  'deepseek-v4.1-flash',
  'deepseek-v4.1-flash-1017',
],);

/**
 Image-input limits the stand-in catalog states: deliberately different from the
 real catalog's block, so a copy of the real numbers cannot pass as a read of
 these.
 */
const STAND_IN_IMAGE_LIMITS = {
  images: {
    resize: {
      maxWidth: 64,
      maxHeight: 48,
      maxBytes: 1_024,
      jpegQuality: 40,
    },
  },
};

/**
 The ids the table names, in the table's order.
 */
const TABLE_IDS = QWEN_TOKEN_PLAN_CATALOG_ROWS.map(function id(row,) {
  return row.id;
},);

/**
 The stand-in catalog: one row per id the table names, plus any extra row a test
 hands in.

 @param maxTokensOf - the output cap the row for one id states

 @param ids - the ids the catalog carries

 @param extraRows - further rows, keyed by id as the real catalog keys them

 @param imageLimits - the image block an image-capable row states

 @returns the catalog table the step reads

 @example
 ```ts
 const catalogRows = standInCatalog({ maxTokensOf: () => 1000 });
 ```
 */
function standInCatalog({
  maxTokensOf,
  ids = TABLE_IDS,
  extraRows = {},
  imageLimits = STAND_IN_IMAGE_LIMITS,
}: {
  readonly maxTokensOf: (id: string,) => number;
  readonly ids?: readonly string[];
  readonly extraRows?: Readonly<Record<string, StandInRow>>;
  readonly imageLimits?: unknown;
}): Record<string, StandInRow> {
  /**
   Rows keyed by id, one per id the caller names.
   */
  const rows: Record<string, StandInRow> = {};
  for (const id of ids) {
    rows[id] = {
      name: `Stand-in ${id}`,
      contextWindow: 100_000,
      maxTokens: maxTokensOf(id,),
      input: STAND_IN_IMAGE_IDS.has(id,) ? ['text', 'image',] : ['text',],
      reasoning: true,
      ...(STAND_IN_IMAGE_IDS.has(id,) ? { inputLimits: imageLimits, } : {}),
    };
  }
  return {
    ...rows,
    ...extraRows,
  };
}

/**
 What one read of the installed Pi answers with, built from a catalog and a
 default pair a test hands in.
 */
function standInPi({
  catalogRows,
  installedPiVersion = '0.0.0-stand-in',
  defaultLimits = {
    contextWindow: 12_345,
    maxTokens: 678,
  },
}: {
  readonly catalogRows: Readonly<Record<string, unknown>>;
  readonly installedPiVersion?: string;
  readonly defaultLimits?: unknown;
},) {
  return {
    installedPiVersion,
    catalogSpecifier: 'stand-in-catalog-module',
    catalogRows,
    defaultLimits,
  };
}

/**
 Run one async body and return what it threw, so a test can assert on the error
 value itself.

 @param body - the body to run

 @returns the thrown value, or `undefined` when nothing threw

 @example
 ```ts
 const caught = await thrownBy(async () => { throw new Error('x'); });
 ```
 */
async function thrownBy(body: () => Promise<unknown>,): Promise<unknown> {
  try {
    await body();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 A folder this test owns, removed when the test ends.

 @param label - what the folder holds, so a leftover names itself

 @returns the folder, disposed at the end of the enclosing block

 @example
 ```ts
 await using directory = await scratch('generated-facts-write');
 ```
 */
async function scratch(label: string,) {
  await mkdir(scratchRoot(), { recursive: true, },);
  return mkdtempDisposable(join(scratchRoot(), `${label}-`,),);
}

//endregion Stand-in catalog

//region The catalog read

await describe({
  name: readQwenCatalogFacts.name,
  children: [
    it({
      name: 'reads one row per id the table names, in the table order',
      fn: async () => {
        /**
         What the step reads out of the stand-in catalog.
         */
        const { facts, ignoredIds, } = readQwenCatalogFacts({
          catalogRows: standInCatalog({ maxTokensOf: () => 1_000, },),
        },);
        expect(Object.keys(facts,),).toEqual(TABLE_IDS,);
        expect(ignoredIds,).toEqual([],);
      },
    },),
    it({
      name: 'carries the cap the catalog states, with nothing typed in this package behind it',
      fn: async () => {
        /**
         The cap the stand-in catalog states for one id.
         */
        const CHANGED_CAP = 393_216;
        /**
         The id whose cap this read is asked about.
         */
        const changedId = 'deepseek-v4.1-flash-1017';
        /**
         What the step read out of a catalog stating that cap.
         */
        const { facts, } = readQwenCatalogFacts({
          catalogRows: standInCatalog({
            maxTokensOf: function cap(id,) {
              return id === changedId ? CHANGED_CAP : 1_000;
            },
          },),
        },);
        expect(facts[changedId]?.maxTokens,).toBe(CHANGED_CAP,);
        expect(facts[changedId]?.contextWindow,).toBe(100_000,);
      },
    },),
    it({
      name: 'carries the image-input limits the catalog states',
      fn: async () => {
        /**
         What the step read out of a catalog stating this test's image block.
         */
        const { facts, } = readQwenCatalogFacts({
          catalogRows: standInCatalog({ maxTokensOf: () => 1_000, },),
        },);
        expect(facts['qwen3.8-max']?.imageInputLimits,)
          .toEqual(STAND_IN_IMAGE_LIMITS,);
      },
    },),
    it({
      name: 'fails naming an id the installed catalog dropped',
      fn: async () => {
        /**
         The id this catalog leaves out.
         */
        const droppedId = TABLE_IDS[0] ?? '';
        /**
         What the read threw.
         */
        const caught = await thrownBy(async function read() {
          readQwenCatalogFacts({
            catalogRows: standInCatalog({
              maxTokensOf: () => 1_000,
              ids: TABLE_IDS.filter(function notDropped(id,) {
                return id !== droppedId;
              },),
            },),
          },);
        },);
        expect(caught,).toBeInstanceOf(QwenCatalogRowDroppedError,);
        expect((caught as Error).message,).toContain(droppedId,);
      },
    },),
    it({
      name: 'reports a catalog row the table names no id for and takes nothing from it',
      fn: async () => {
        /**
         A row the table does not carry, said here as a stand-in: the decision
         under test is that it is left out, not what its numbers are.
         */
        const addedId = 'a-row-the-table-does-not-name';
        /**
         What the step read out of a catalog carrying that row.
         */
        const { facts, ignoredIds, } = readQwenCatalogFacts({
          catalogRows: standInCatalog({
            maxTokensOf: () => 1_000,
            extraRows: {
              [addedId]: {
                name: 'Stand-in added row',
                contextWindow: 1_000_000,
                maxTokens: 262_144,
                input: ['text', 'image',],
                reasoning: true,
                inputLimits: STAND_IN_IMAGE_LIMITS,
              },
            },
          },),
        },);
        expect(ignoredIds,).toEqual([addedId,],);
        expect(Object.hasOwn(facts, addedId,),).toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: 'a catalog row the table cannot copy',
  children: ([
    ['states no name', { name: '', },],
    ['states no window', { contextWindow: undefined, },],
    ['states a fractional window', { contextWindow: 1.5, },],
    ['states no output cap', { maxTokens: undefined, },],
    ['states a cap of zero', { maxTokens: 0, },],
    ['states no reasoning flag', { reasoning: 'yes', },],
    ['states no input kinds', { input: [], },],
    ['states an input kind the table has no word for', { input: ['text', 'video',], },],
    ['states image input and no image limits', { inputLimits: undefined, },],
    ['states image limits that are not an object', { inputLimits: 7, },],
    [
      'states an image block that is not an object',
      { inputLimits: { images: 7, }, },
    ],
    [
      'states a resize block that is not an object',
      { inputLimits: { images: { resize: 7, }, }, },
    ],
    [
      'states a fractional resize bound',
      { inputLimits: { images: { resize: { maxWidth: 1.25, }, }, }, },
    ],
    [
      'states a fractional per-message image count',
      { inputLimits: { images: { maxPerMessage: 0.5, }, }, },
    ],
    [
      'states a fractional per-request image count',
      { inputLimits: { images: { maxPerRequest: 0.5, }, }, },
    ],
    [
      'states a fractional request byte bound',
      { inputLimits: { maxRequestBytes: 0.5, }, },
    ],
  ] as const satisfies readonly (readonly [string, Record<string, unknown>,])[])
    .map(function brokenRowTest([what, override,],) {
      return it({
        name: `fails naming the row when it ${what}`,
        fn: async () => {
          /**
           The id whose row this test breaks.
           */
          const brokenId = 'qwen3.8-max';
          /**
           The row as this test leaves it.
           */
          const row = {
            ...standInCatalog({ maxTokensOf: () => 1_000, },)[brokenId],
            ...override,
          };
          /**
           What the read threw.
           */
          const caught = await thrownBy(async function read() {
            readQwenCatalogFacts({
              catalogRows: {
                ...standInCatalog({ maxTokensOf: () => 1_000, },),
                [brokenId]: row,
              },
            },);
          },);
          expect(caught,).toBeInstanceOf(QwenCatalogRowShapeError,);
          expect((caught as Error).message,).toContain(brokenId,);
        },
      },);
    },),
});

await describe({
  name: 'a catalog row that is not a row of named fields',
  children: [
    it({
      name: 'fails naming the row',
      fn: async () => {
        /**
         What the read threw for a row that is a number.
         */
        const caught = await thrownBy(async function read() {
          readQwenCatalogFacts({
            catalogRows: {
              ...standInCatalog({ maxTokensOf: () => 1_000, },),
              'qwen3.8-max': 7,
            },
          },);
        },);
        expect(caught,).toBeInstanceOf(QwenCatalogRowShapeError,);
        expect((caught as Error).message,).toContain('qwen3.8-max',);
      },
    },),
  ],
},);

//endregion The catalog read

//region The table the facts feed

await describe({
  name: qwenTokenPlanIndividualFactsFrom.name,
  children: [
    it({
      name: 'assembles the catalog rows, the documented row and the seven media rows',
      fn: async () => {
        /**
         The table assembled from one stand-in read.
         */
        const table = qwenTokenPlanIndividualFactsFrom({
          catalogFacts: readQwenCatalogFacts({
            catalogRows: standInCatalog({ maxTokensOf: () => 1_000, },),
          },).facts,
        },);
        expect(table,).toHaveLength(TABLE_IDS.length + 8,);
        expect(table.some(function documented(row,) {
          return row.id === 'qwen4-max-preview';
        },),).toBe(true,);
      },
    },),
    it({
      name: 'serves a changed cap the catalog states',
      fn: async () => {
        /**
         The cap the stand-in catalog states for one id.
         */
        const CHANGED_CAP = 393_216;
        /**
         The id whose cap this test changes.
         */
        const changedId = 'deepseek-v4.1-flash-1017';
        /**
         The table assembled from a catalog stating that cap.
         */
        const table = qwenTokenPlanIndividualFactsFrom({
          catalogFacts: readQwenCatalogFacts({
            catalogRows: standInCatalog({
              maxTokensOf: function cap(id,) {
                return id === changedId ? CHANGED_CAP : 1_000;
              },
            },),
          },).facts,
        },);
        /**
         What the route serves from that table when the listing carries the id.
         */
        const served = mapQwenTokenPlanIndividualModels({
          listing: [{ id: changedId, },],
          facts: table,
        },);
        expect(served[0]?.maxTokens,).toBe(CHANGED_CAP,);
      },
    },),
    it({
      name: 'follows the catalog\'s image-input limits into the served facts',
      fn: async () => {
        /**
         The table assembled from a catalog stating this test's image block.
         */
        const table = qwenTokenPlanIndividualFactsFrom({
          catalogFacts: readQwenCatalogFacts({
            catalogRows: standInCatalog({ maxTokensOf: () => 1_000, },),
          },).facts,
        },);
        /**
         What the route serves for one image-input id.
         */
        const served = mapQwenTokenPlanIndividualModels({
          listing: [{ id: 'qwen3.8-max', },],
          facts: table,
        },);
        expect(served[0]?.imageInputLimits,).toEqual(STAND_IN_IMAGE_LIMITS,);
      },
    },),
    it({
      name: 'never serves an added catalog row the table names no id for',
      fn: async () => {
        /**
         The row the table does not carry.
         */
        const addedId = 'a-row-the-table-does-not-name';
        /**
         The table assembled from a catalog carrying that row.
         */
        const table = qwenTokenPlanIndividualFactsFrom({
          catalogFacts: readQwenCatalogFacts({
            catalogRows: standInCatalog({
              maxTokensOf: () => 1_000,
              extraRows: {
                [addedId]: {
                  name: 'Stand-in added row',
                  contextWindow: 1_000_000,
                  maxTokens: 262_144,
                  input: ['text', 'image',],
                  reasoning: true,
                  inputLimits: STAND_IN_IMAGE_LIMITS,
                },
              },
            },),
          },).facts,
        },);
        expect(table.some(function carried(row,) {
          return row.id === addedId;
        },),).toBe(false,);
      },
    },),
    it({
      name: 'fails naming the command that writes the facts when one is missing',
      fn: async () => {
        /**
         What the assembly threw for a read that carried no rows.
         */
        const caught = await thrownBy(async function assemble() {
          qwenTokenPlanIndividualFactsFrom({ catalogFacts: {}, },);
        },);
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain(
          'pants --no-pantsd export-codegen //package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate',
        );
      },
    },),
  ],
},);

//endregion The table the facts feed

//region The write

await describe({
  name: writePiOwnedFactsFile.name,
  children: [
    it({
      name: 'writes the rows, the version, the catalog module and the default pair',
      fn: async () => {
        await using directory = await scratch('generated-facts-write',);
        /**
         The file this write fills, in a folder that does not exist yet.
         */
        const targetFile = pathToFileURL(join(
          directory.path,
          'nested',
          'facts.generated.ts',
        ),);
        /**
         What the write produced.
         */
        const write = await writePiOwnedFactsFile({
          targetFile,
          facts: standInPi({
            catalogRows: standInCatalog({ maxTokensOf: () => 1_000, },),
            installedPiVersion: '9.9.9',
            defaultLimits: {
              contextWindow: 12_345,
              maxTokens: 678,
            },
          },) as never,
        },);
        expect(write.rowIds,).toEqual(TABLE_IDS,);
        expect(write.installedPiVersion,).toBe('9.9.9',);
        /**
         The text this write left on disk.
         */
        const text = await readFile(targetFile, 'utf8',);
        expect(text,).toContain('9.9.9',);
        expect(text,).toContain('12_345',);
        expect(text,).toContain('678',);
        expect(text,).toContain('stand-in-catalog-module',);
      },
    },),
    it({
      name: 'writes the same bytes twice from one catalog',
      fn: async () => {
        await using directory = await scratch('generated-facts-stable',);
        /**
         The file the two writes fill.
         */
        const targetFile = pathToFileURL(join(directory.path, 'facts.generated.ts',),);
        /**
         The facts both writes take.
         */
        const facts = standInPi({
          catalogRows: standInCatalog({ maxTokensOf: () => 1_000, },),
        },) as never;
        await writePiOwnedFactsFile({
          targetFile,
          facts,
        },);
        /**
         The text the first write left.
         */
        const first = await readFile(targetFile, 'utf8',);
        await writePiOwnedFactsFile({
          targetFile,
          facts,
        },);
        /**
         The text the second write left.
         */
        const second = await readFile(targetFile, 'utf8',);
        expect(second,).toBe(first,);
      },
    },),
    it({
      name: 'leaves the file untouched when the rendered text is already there, so a second generation beside it writes nothing',
      fn: async () => {
        await using directory = await scratch('generated-facts-unchanged',);
        /**
         The file the two writes fill.
         */
        const targetFile = pathToFileURL(join(directory.path, 'facts.generated.ts',),);
        /**
         The facts both writes take.
         */
        const facts = standInPi({
          catalogRows: standInCatalog({ maxTokensOf: () => 1_000, },),
        },) as never;
        /**
         What the first write left.
         */
        const firstWrite = await writePiOwnedFactsFile({
          targetFile,
          facts,
        },);
        expect(firstWrite.changed,).toBe(true,);
        /**
         The file's identity after the first write: a rename over it would give it a new one.
         */
        const before = await stat(targetFile,);
        /**
         What the second write left.
         */
        const secondWrite = await writePiOwnedFactsFile({
          targetFile,
          facts,
        },);
        expect(secondWrite.changed,).toBe(false,);
        expect(secondWrite.rowIds,).toEqual(firstWrite.rowIds,);
        expect((await stat(targetFile,)).ino,).toBe(before.ino,);
      },
    },),
    it({
      name: 'stages through a temporary directory and leaves no temporary file in the target folder',
      fn: async () => {
        await using directory = await scratch('generated-facts-staged',);
        /**
         Folder the generated module lands in.
         */
        const targetDirectory = join(directory.path, 'target',);
        /**
         Hidden cache folder the temporary file stages in.
         */
        const temporaryDirectory = join(directory.path, 'cache',);
        /**
         The file this write fills.
         */
        const targetFile = pathToFileURL(join(targetDirectory, 'facts.generated.ts',),);
        await writePiOwnedFactsFile({
          targetFile,
          facts: standInPi({
            catalogRows: standInCatalog({ maxTokensOf: () => 1_000, },),
          },) as never,
          temporaryDirectory,
        },);
        expect((await readdir(targetDirectory,)).toSorted(),).toEqual(['facts.generated.ts',],);
        expect(await readdir(temporaryDirectory,),).toEqual([],);
      },
    },),
    it({
      name: 'leaves the target absent when the catalog dropped a row',
      fn: async () => {
        await using directory = await scratch('generated-facts-dropped',);
        /**
         The file this write would fill.
         */
        const targetFile = pathToFileURL(join(directory.path, 'facts.generated.ts',),);
        /**
         What the write threw.
         */
        const caught = await thrownBy(async function write() {
          await writePiOwnedFactsFile({
            targetFile,
            facts: standInPi({
              catalogRows: standInCatalog({
                maxTokensOf: () => 1_000,
                ids: [],
              },),
            },) as never,
          },);
        },);
        expect(caught,).toBeInstanceOf(QwenCatalogRowDroppedError,);
        /**
         What reading the target answered, which must be "not there".
         */
        const readBack = await thrownBy(async function read() {
          await readFile(targetFile, 'utf8',);
        },);
        expect((readBack as { readonly code?: string; }).code,).toBe('ENOENT',);
      },
    },),
  ],
},);

await describe({
  name: writtenLine.name,
  children: [
    it({
      name: 'names the file, the row count, the Pi version and the ids left out',
      fn: async () => {
        expect(writtenLine({
          write: {
            rowIds: ['a', 'b',],
            ignoredIds: ['a-left-out-id',],
            installedPiVersion: '1.7.0',
            changed: true,
          },
          targetFile: pathToFileURL('/package/src/generated/facts.generated.ts',),
          fromDirectory: pathToFileURL('/package/',),
        },),).toBe(
          'wrote src/generated/facts.generated.ts with 2 rows from @earendil-works/pi-ai 1.7.0; left out a-left-out-id',
        );
      },
    },),
    it({
      name: 'says nothing about ids left out when the catalog carried none',
      fn: async () => {
        expect(writtenLine({
          write: {
            rowIds: ['a',],
            ignoredIds: [],
            installedPiVersion: '1.7.0',
            changed: true,
          },
          targetFile: pathToFileURL('/package/src/generated/facts.generated.ts',),
          fromDirectory: pathToFileURL('/package/',),
        },),).not.toContain('left out',);
      },
    },),
    it({
      name: 'says the file was left unchanged when the write changed nothing',
      fn: async () => {
        expect(writtenLine({
          write: {
            rowIds: ['a',],
            ignoredIds: [],
            installedPiVersion: '1.7.0',
            changed: false,
          },
          targetFile: pathToFileURL('/package/src/generated/facts.generated.ts',),
          fromDirectory: pathToFileURL('/package/',),
        },),).toBe(
          'left src/generated/facts.generated.ts unchanged with 1 rows from @earendil-works/pi-ai 1.7.0',
        );
      },
    },),
  ],
},);

//endregion The write

//region The rendered module

await describe({
  name: renderPiOwnedFactsFile.name,
  children: [
    it({
      name: 'escapes a name Pi states with a quote, a backslash or a line break',
      fn: async () => {
        /**
         The text one row with such a name renders to.
         */
        const text = renderPiOwnedFactsFile({
          installedPiVersion: '1.0.0',
          catalogSpecifier: 'module',
          defaultContextWindow: 1,
          defaultMaxTokens: 2,
          facts: {
            weird: {
              name: 'Quote \' Backslash \\ Break \n Separator \u2028 Paragraph \u2029',
              contextWindow: 1_000,
              maxTokens: 999,
              input: ['text',],
              reasoning: false,
            },
          },
        },);
        expect(text,).toContain(String.raw`\'`,);
        expect(text,).toContain(String.raw`\\`,);
        expect(text,).toContain(String.raw`\n`,);
        expect(text,).toContain(String.raw`\u2028`,);
        expect(text,).toContain(String.raw`\u2029`,);
        expect(text,).toContain('999',);
      },
    },),
    it({
      name: 'groups a number of four digits and leaves a shorter one alone',
      fn: async () => {
        /**
         The text a default pair under and over four digits renders to.
         */
        const text = renderPiOwnedFactsFile({
          installedPiVersion: '1.0.0',
          catalogSpecifier: 'module',
          defaultContextWindow: 999,
          defaultMaxTokens: 1_000,
          facts: {},
        },);
        expect(text,).toContain('= 999;',);
        expect(text,).toContain('= 1_000;',);
      },
    },),
    it({
      name: 'writes no image block for a row that states none',
      fn: async () => {
        /**
         The text one text-only row renders to.
         */
        const text = renderPiOwnedFactsFile({
          installedPiVersion: '1.0.0',
          catalogSpecifier: 'module',
          defaultContextWindow: 1,
          defaultMaxTokens: 2,
          facts: {
            'text-only': {
              name: 'Text Only',
              contextWindow: 1,
              maxTokens: 2,
              input: ['text',],
              reasoning: true,
            },
          },
        },);
        expect(text,).not.toContain('imageInputLimits',);
      },
    },),
  ],
},);

//endregion The rendered module

//region The installed Pi read

await describe({
  name: readInstalledPiFacts.name,
  children: [
    it({
      name: 'narrows a reader\'s answer to plain data',
      fn: async () => {
        await using directory = await scratch('installed-pi-read',);
        /**
         A stand-in reader answering what the plugin's own reader answers.
         */
        const readerFile = await writeStandInReader({
          directory: directory.path,
          body: `export async function readInstalledPiFacts() {
  return {
    installedPiVersion: '1.2.3',
    catalogSpecifier: 'stand-in-module',
    catalogRows: { 'qwen3.8-max': { name: 'Stand-in' } },
    defaultLimits: { contextWindow: 1000, maxTokens: 100 },
  }
}`,
        },);
        /**
         What this package read through that module.
         */
        const facts = await readInstalledPiFacts({
          scratchDirectory: pathToFileURL(join(directory.path, 'scratch',),),
          readerFile,
        },);
        expect(facts.installedPiVersion,).toBe('1.2.3',);
        expect(facts.catalogSpecifier,).toBe('stand-in-module',);
        expect(Object.keys(facts.catalogRows,),).toEqual(['qwen3.8-max',],);
        expect(facts.defaultLimits,).toEqual({
          contextWindow: 1_000,
          maxTokens: 100,
        },);
      },
    },),
    it({
      name: 'passes the scratch folder to the reader as a path',
      fn: async () => {
        await using directory = await scratch('installed-pi-scratch',);
        /**
         Where the reader is asked to work.
         */
        const scratchDirectory = join(directory.path, 'reader-scratch',);
        /**
         A reader that reports the path it was given.
         */
        const readerFile = await writeStandInReader({
          directory: directory.path,
          body: `export async function readInstalledPiFacts({ scratchDirectory }) {
  return {
    installedPiVersion: scratchDirectory,
    catalogSpecifier: 'stand-in-module',
    catalogRows: {},
    defaultLimits: { contextWindow: 1, maxTokens: 1 },
  }
}`,
        },);
        /**
         What the read answered, whose version field carries the given path.
         */
        const facts = await readInstalledPiFacts({
          scratchDirectory: pathToFileURL(scratchDirectory,),
          readerFile,
        },);
        expect(facts.installedPiVersion,).toBe(scratchDirectory,);
      },
    },),
    it({
      name: 'fails with one line naming the install when the reader module is missing',
      fn: async () => {
        await using directory = await scratch('installed-pi-missing',);
        /**
         What the read threw for a path nothing sits at.
         */
        const caught = await thrownBy(async function read() {
          await readInstalledPiFacts({
            scratchDirectory: pathToFileURL(join(directory.path, 'scratch',),),
            readerFile: pathToFileURL(join(directory.path, 'absent.ts',),),
          },);
        },);
        expect(caught,).toBeInstanceOf(InstalledPiUnreadableError,);
        expect((caught as Error).message,).toContain('pnpm install',);
        expect((caught as Error).message,).not.toContain('\n',);
      },
    },),
    it({
      name: 'fails with one line when the reader exports no read',
      fn: async () => {
        await using directory = await scratch('installed-pi-no-export',);
        /**
         A reader module that exports nothing of the kind.
         */
        const readerFile = await writeStandInReader({
          directory: directory.path,
          body: 'export const nothing = true;',
        },);
        /**
         What the read threw.
         */
        const caught = await thrownBy(async function read() {
          await readInstalledPiFacts({
            scratchDirectory: pathToFileURL(join(directory.path, 'scratch',),),
            readerFile,
          },);
        },);
        expect(caught,).toBeInstanceOf(InstalledPiUnreadableError,);
        expect((caught as Error).message,).toContain('readInstalledPiFacts',);
      },
    },),
    it({
      name: 'fails with one line when the reader throws',
      fn: async () => {
        await using directory = await scratch('installed-pi-throws',);
        /**
         A reader that refuses to answer.
         */
        const readerFile = await writeStandInReader({
          directory: directory.path,
          body: `export async function readInstalledPiFacts() {
  throw new Error('Pi is not installed here')
}`,
        },);
        /**
         What the read threw.
         */
        const caught = await thrownBy(async function read() {
          await readInstalledPiFacts({
            scratchDirectory: pathToFileURL(join(directory.path, 'scratch',),),
            readerFile,
          },);
        },);
        expect(caught,).toBeInstanceOf(InstalledPiUnreadableError,);
        expect((caught as Error).cause,).toBeInstanceOf(Error,);
        expect(((caught as Error).cause as Error).message,)
          .toContain('Pi is not installed here',);
      },
    },),
  ],
},);

await describe({
  name: 'an installed Pi answer this build cannot read',
  children: ([
    ['whose catalog is not a row table', { catalogRows: 7, },],
    ['that names no version', { installedPiVersion: '', },],
    ['that names no catalog module', { catalogSpecifier: '', },],
    ['that carries no default limits', { defaultLimits: 7, },],
    [
      'whose default window is not a positive whole number',
      { defaultLimits: { contextWindow: 0, maxTokens: 1, }, },
    ],
    [
      'whose default output cap is not a positive whole number',
      { defaultLimits: { contextWindow: 1, maxTokens: 1.5, }, },
    ],
  ] as const satisfies readonly (readonly [string, Record<string, unknown>,])[])
    .map(function unreadableAnswerTest([what, override,],) {
      return it({
        name: `fails with one line for a reader ${what}`,
        fn: async () => {
          await using directory = await scratch('installed-pi-shape',);
          /**
           The answer the stand-in reader gives: well formed, then overridden.
           */
          const answer = {
            installedPiVersion: '1.2.3',
            catalogSpecifier: 'stand-in-module',
            catalogRows: {},
            defaultLimits: {
              contextWindow: 1_000,
              maxTokens: 100,
            },
            ...override,
          };
          /**
           A reader module that answers with those fields.
           */
          const readerFile = await writeStandInReader({
            directory: directory.path,
            body: `export async function readInstalledPiFacts() {\n  return ${JSON.stringify(answer,)};\n}`,
          },);
          /**
           What the read threw.
           */
          const caught = await thrownBy(async function read() {
            await readInstalledPiFacts({
              scratchDirectory: pathToFileURL(join(directory.path, 'scratch',),),
              readerFile,
            },);
          },);
          expect(caught,).toBeInstanceOf(InstalledPiUnreadableError,);
          expect((caught as Error).message,).not.toContain('\n',);
        },
      },);
    },),
});

//endregion The installed Pi read

//region The generated file this build wrote

await describe({
  name: 'the generated facts this build wrote',
  children: [
    it({
      name: 'carry the ids the table names, in the table order',
      fn: async () => {
        expect(Object.keys(qwenTokenPlanCatalogFactsFromPi,),).toEqual(TABLE_IDS,);
      },
    },),
    it({
      name: 'state a positive window and output cap on every row',
      fn: async () => {
        for (const row of Object.values(qwenTokenPlanCatalogFactsFromPi,)) {
          expect(Number.isInteger(row.contextWindow,),).toBe(true,);
          expect(row.contextWindow,).toBeGreaterThan(0,);
          expect(Number.isInteger(row.maxTokens,),).toBe(true,);
          expect(row.maxTokens,).toBeGreaterThan(0,);
        }
      },
    },),
  ],
},);

//endregion The generated file this build wrote

//region Helpers the reader tests use

/**
 Write one stand-in reader module into a test's own folder.

 @param directory - folder the module is written in

 @param body - the module's source

 @returns file URL of the module

 @example
 ```ts
 const readerFile = await writeStandInReader({ directory, body: 'export {}' });
 ```
 */
async function writeStandInReader({
  directory,
  body,
}: {
  readonly directory: string;
  readonly body: string;
}): Promise<URL> {
  /**
   Folder the stand-in module sits in, named as the plugin's own source folder
   so a module that resolves a relative import still can.
   */
  const sourceDirectory = join(directory, 'src',);
  await mkdir(sourceDirectory, { recursive: true, },);
  /**
   The module's own path.
   */
  const modulePath = join(sourceDirectory, 'installed-pi-facts.ts',);
  await writeFile(modulePath, `${body}\n`,);
  return pathToFileURL(modulePath,);
}

//endregion Helpers the reader tests use
