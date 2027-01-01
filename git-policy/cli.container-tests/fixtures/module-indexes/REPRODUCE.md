# Reproducing the module index fixtures

Run this command from the repository root at or before the captured TypeScript sources.
It reads only repository files and this fixture directory,
and it writes nothing.
It exits zero only when every recorded case deep-equals the actual TypeScript function.

```sh
# package/git-policy/cli.container-tests/fixtures/module-indexes/REPRODUCE.md
node --input-type=module-typescript <<'NODE'
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const root = process.cwd();
const fixturePath = join(
  root,
  'package/git-policy/cli.container-tests/fixtures/module-indexes/one-index-per-target-folder-cases.json',
);
const corpus = JSON.parse(await readFile(fixturePath, 'utf8'));
const repo = 'package/git-policy/cli/bin/';
const load = (name) => import(pathToFileURL(join(root, repo, name)).href);
const topLevel = await load('native-one-index-per-target-folder.ts');
const readingOldIndex = await load('native-one-index-per-target-folder-reading-an-old-index.ts');
const carryingLines = await load('native-one-index-per-target-folder-carrying-the-lines.ts');
const carryingBody = await load('native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts');
const carryingList = await load('native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts');
const sayingWhy = await load('native-one-index-per-target-folder-carrying-the-lines-saying-why-a-line-is-refused.ts');
const readingBody = await load('native-one-index-per-target-folder-reading-the-body.ts');
const readingLines = await load('native-one-index-per-target-folder-reading-the-lines.ts');
const readingLinesIdentifiers = await load('native-one-index-per-target-folder-reading-the-lines-identifiers-and-spaces.ts');
const readingReexports = await load('native-one-index-per-target-folder-reading-the-reexports.ts');
const renaming = await load('native-one-index-per-target-folder-renaming-a-carried-line.ts');
const parts = await load('native-one-index-per-target-folder-parts.ts');

assert.equal(parts.MARKER_WORDS, corpus.markerWords);
assert.deepEqual(parts.MARKER_LINES, corpus.markerLines);
assert.equal(parts.FENCE_OPENING, corpus.fenceOpening);
assert.equal(parts.FENCE_OPENING_TYPOGRAPHIC, corpus.fenceOpeningTypographic);

const placementsOf = (entries) => {
  const placements = new Map();
  for (const entry of entries) {
    const placement = {
      targetFolder: entry.targetFolder,
      targetModule: entry.targetModule,
      aFolderOfItsOwn: entry.aFolderOfItsOwn,
    };
    if (entry.modulePath !== null) placement.modulePath = entry.modulePath;
    placements.set(entry.module, placement);
  }
  return placements;
};
const preamblesOf = (entries) => {
  const preambles = new Map();
  for (const entry of entries) preambles.set(entry.targetFolder, entry.lines);
  return preambles;
};
const actualOf = (testCase) => {
  const operation = testCase.operation;
  const input = testCase.input;
  const text = input.text ?? '';
  if (operation === 'theTopDocWithoutTheList') return readingOldIndex.theTopDocWithoutTheList({ text });
  if (operation === 'parseOldIndex') return readingOldIndex.parseOldIndex({ text });
  if (operation === 'reexportedItemsOf') return carryingLines.reexportedItemsOf({ text });
  if (operation === 'linesOf') return readingOldIndex.linesOf({ text });
  if (operation === 'paragraphsOf') return readingOldIndex.paragraphsOf(input);
  if (operation === 'readBody') return readingBody.readBody(input);
  if (operation === 'modDeclarationOf') return readingLines.modDeclarationOf({ line: input.line });
  if (operation === 'useLineOf') return readingLines.useLineOf({ line: input.line });
  if (operation === 'readUseItem') return readingLines.readUseItem(input);
  if (operation === 'useModuleOf') return readingLines.useModuleOf(input);
  if (operation === 'reexportedNamesOf') return readingReexports.reexportedNamesOf(input);
  if (operation === 'pathValueIn') return readingLines.pathValueIn({ line: input.line });
  if (operation === 'identifierAt') return readingLinesIdentifiers.identifierAt(input);
  if (operation === 'skipSpaces') return readingLinesIdentifiers.skipSpaces(input);
  if (operation === 'visibilityEnd') return readingLinesIdentifiers.visibilityEnd(input);
  if (operation === 'isBlankDocLine') return readingLines.isBlankDocLine({ line: input.line });
  if (operation === 'isDocLine') return readingLines.isDocLine({ line: input.line });
  if (operation === 'docWords') return readingLines.docWords({ line: input.line });
  if (operation === 'paragraphWords') return readingLines.paragraphWords({ lines: input.lines });
  if (operation === 'isFenceOpening') return readingLines.isFenceOpening({ line: input.line });
  if (operation === 'isEntryLine') return readingLines.isEntryLine({ line: input.line });
  if (operation === 'isContinuationLine') return readingLines.isContinuationLine({ line: input.line });
  if (operation === 'backtickedName') return readingLines.backtickedName({ text: input.text });
  if (operation === 'declarationRenamed') return renaming.declarationRenamed(input);
  if (operation === 'pathRenamed') return renaming.pathRenamed(input);
  if (operation === 'useRenamed') return renaming.useRenamed(input);
  if (operation === 'entryRenamed') return renaming.entryRenamed(input);
  if (operation === 'fenceFor') return renaming.fenceFor(input);
  if (operation === 'moduleOfFileOf') {
    const parsed = readingOldIndex.parseOldIndex({ text });
    return [...carryingList.moduleOfFileOf({ parsed }).entries()];
  }
  if (operation === 'pathOfBlock') return carryingBody.pathOfBlock({ block: input.block });
  if (operation === 'carriedItemsOf') {
    const parsed = readingOldIndex.parseOldIndex({ text });
    return carryingBody.carriedItemsOf({
      parsed,
      placements: placementsOf(input.placements),
      everyTargetFolder: input.everyTargetFolder,
      folderPath: input.folderPath,
    });
  }
  if (operation === 'carriedEntriesOf') {
    const parsed = readingOldIndex.parseOldIndex({ text });
    return carryingList.carriedEntriesOf({
      parsed,
      placements: placementsOf(input.placements),
      moduleOfFile: carryingList.moduleOfFileOf({ parsed }),
    });
  }
  if (operation === 'unsplitLine') return sayingWhy.unsplitLine(input);
  if (operation === 'findingsOf') return sayingWhy.findingsOf(input);
  return topLevel.oneIndexPerTargetFolder({
    text,
    folder: input.folder,
    placements: placementsOf(input.placements),
    preambles: preamblesOf(input.preambles),
  });
};

for (const testCase of corpus.cases) {
  assert.deepStrictEqual(actualOf(testCase), testCase.expected, testCase.name);
}
console.log(`verified ${corpus.cases.length} cases`);
NODE
```
