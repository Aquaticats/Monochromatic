/**
 The build step's write: take what the installed Pi said, render the generated
 module and put it where the package imports it.

 The write is atomic (a unique temporary file in a staging folder, then one
 `rename`), so a bundle running beside a generation reads either the old file or
 the new one, never half of either. A file already holding the rendered text is
 left untouched, so two generations running side by side (two packages' Pants
 calls over this one target) do not rewrite one file between the other's
 steps. Nothing about the content is decided by a
 person: the rows come from the ids the table names, and the window and cap come
 from Pi's own registry. @module
 */

import {
  randomUUID,
} from 'node:crypto';
import {
  mkdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  relative,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import type { InstalledPiFacts, } from './installed-pi.ts';
import {
  QWEN_TOKEN_PLAN_CATALOG_ROWS,
  type QwenTokenPlanCatalogRow,
} from '../model-facts.catalog-rows.ts';
import { readQwenCatalogFacts, } from './catalog-facts.ts';
import { renderPiOwnedFactsFile, } from './render-facts-file.ts';
import { isRecord, } from '../is-record.ts';

//region Reading what stands

/**
 Reads the text a file holds, so a write can leave an equal one alone.

 @param path - file to read

 @returns text of the file, or an empty text when no file stands there

 @throws the read's own error for anything but a missing file

 @example
 ```ts
 await textStandingAt('/nowhere'); // ''
 ```
 */
async function textStandingAt(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (isRecord(error,) && (error.code === 'ENOENT')) return '';
    throw error;
  }
}

//endregion Reading what stands

//region Public API

/**
 What the write produced, which the build prints and the tests read.

 @example
 ```ts
 const { rowIds, ignoredIds } = await writePiOwnedFactsFile({ targetFile, facts });
 ```
 */
export type PiOwnedFactsWrite = {
  readonly rowIds: readonly string[];
  readonly ignoredIds: readonly string[];
  readonly installedPiVersion: string;
  /**
   Whether the rename landed: false when the file already held the rendered text, so nothing was written.
   */
  readonly changed: boolean;
};

/**
 Write the generated facts file from one read of the installed Pi.

 @param targetFile - file URL of the module to write

 @param facts - what the installed Pi said: its version, the catalog module read, the rows, the default pair

 @param rows - the ids the table carries, with their effort maps

 @param temporaryDirectory - hidden cache folder the temporary file is written
   to before its rename, so a Pants workspace run sees no transient file under
   `src/`

 @returns the ids, the ids Pi carried and left out, the Pi version, and whether the file changed

 @throws QwenCatalogRowDroppedError when Pi carries no row for an id the table names

 @throws QwenCatalogRowShapeError when a row does not state a fact the table needs

 @example
 ```ts
 await writePiOwnedFactsFile({ targetFile, facts });
 ```
 */
export async function writePiOwnedFactsFile({
  targetFile,
  facts,
  rows = QWEN_TOKEN_PLAN_CATALOG_ROWS,
  temporaryDirectory,
}: {
  readonly targetFile: URL;
  readonly facts: InstalledPiFacts;
  readonly rows?: readonly QwenTokenPlanCatalogRow[];
  readonly temporaryDirectory?: string;
}): Promise<PiOwnedFactsWrite> {
  /**
   The rows the table takes and the ids Pi carries that it leaves out.
   */
  const {
    facts: catalogFacts,
    ignoredIds,
  } = readQwenCatalogFacts({
    catalogRows: facts.catalogRows,
    rows,
  },);
  /**
   The generated module's whole text.
   */
  const text = renderPiOwnedFactsFile({
    installedPiVersion: facts.installedPiVersion,
    catalogSpecifier: facts.catalogSpecifier,
    defaultContextWindow: facts.defaultLimits
      .contextWindow,
    defaultMaxTokens: facts.defaultLimits
      .maxTokens,
    facts: catalogFacts,
  },);
  /**
   Absolute path of the module, whose folder the write creates when a fresh
   checkout has never generated it.
   */
  const targetPath = fileURLToPath(targetFile,);
  /**
   What already stands at the target, empty when nothing does.
   */
  const existing = await textStandingAt(targetPath,);
  if (existing === text) {
    return {
      rowIds: Object.keys(catalogFacts,),
      ignoredIds,
      installedPiVersion: facts.installedPiVersion,
      changed: false,
    };
  }
  await mkdir(
    dirname(targetPath,),
    { recursive: true, },
  );
  /**
   Folder the temporary file lands in: the hidden cache folder when given, else
   the target's own folder for a caller that names none.
   */
  const stagingFolder = temporaryDirectory ?? dirname(targetPath,);
  if (temporaryDirectory !== undefined) {
    await mkdir(
      stagingFolder,
      { recursive: true, },
    );
  }
  /**
   Temporary file this write owns, unique per process so two generations running
   side by side cannot interleave into one another's text.
   */
  const temporaryPath = join(
    stagingFolder,
    `.${basename(targetPath,)}.${String(process.pid,)}.${randomUUID()}.tmp`,
  );
  await writeFile(
    temporaryPath,
    text,
  );
  try {
    await rename(
      temporaryPath,
      targetPath,
    );
  }
  catch (error) {
    await rm(
      temporaryPath,
      { force: true, },
    );
    throw error;
  }
  return {
    rowIds: Object.keys(catalogFacts,),
    ignoredIds,
    installedPiVersion: facts.installedPiVersion,
    changed: true,
  };
}

/**
 The one line a build prints after a write: how many rows came from which Pi,
 and which catalog rows the table left out.

 @param write - what the write produced

 @param targetFile - file URL of the module written, for the line's own path

 @param fromDirectory - directory the line shows the path relative to

 @returns the line, without a line ending

 @example
 ```ts
 console.log(writtenLine({ write, targetFile, fromDirectory: packageRoot }));
 ```
 */
export function writtenLine({
  write,
  targetFile,
  fromDirectory,
}: {
  readonly write: PiOwnedFactsWrite;
  readonly targetFile: URL;
  readonly fromDirectory: URL;
}): string {
  /**
   The written module's path as the package sees it.
   */
  const shownPath = relative(
    fileURLToPath(fromDirectory,),
    fileURLToPath(targetFile,),
  );
  /**
   The ids Pi carried that the table does not take, when it carried any.
   */
  const ignored = write.ignoredIds
    .length
    === 0
    ? ''
    : `; left out ${write.ignoredIds
      .join(
      ', ',
    )}`;
  /**
   What the write did to the file.
   */
  const action = write.changed ? `wrote ${shownPath}` : `left ${shownPath} unchanged`;
  return `${action} with ${String(write.rowIds
    .length,)} rows from @earendil-works/pi-ai ${write.installedPiVersion}${ignored}`;
}

//endregion Public API
