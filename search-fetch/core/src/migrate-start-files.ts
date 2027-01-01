/**
 Shell start-file cleanup for the one-time credential migration.

 Each existing start file is rewritten only when removing an old key line or pinning the store path changes it, and
 its original mode is kept.

 @module
 */

import type { ShellStartFile, } from './migrate-shell-files.ts';
import { cleanStartFileText, } from './migrate-shell-lines.ts';
import {
  fileMode,
  readTextIfPresent,
  writeTextAtomic,
} from './migrate-files.ts';

/**
 Remove old provider-key lines from every existing shell start file and pin the store path.

 @param startFiles - existing start files in fixed order

 @param storePath - absolute encrypted store path

 @returns labels of the files whose text changed

 @throws when a file cannot be read or written; the caller restores every backup

 @example
 ```ts
 await cleanStartFiles({ startFiles: [], storePath: '/repo/.env.local.json', });
 ```
 */
export async function cleanStartFiles({
  startFiles,
  storePath,
}: {
  readonly startFiles: readonly ShellStartFile[];
  readonly storePath: string;
}): Promise<readonly string[]> {
  /**
   Labels of files this run rewrote.
   */
  const changedLabels: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- Start files are written in fixed order so a failure restores the files already touched without racing another write. */
  for (const file of startFiles) {
    /**
     Current file text, when the file exists.
     */
    const text = await readTextIfPresent({ path: file.path, },);
    if (!text.present)
      continue;
    /**
     Rewritten text and whether it differs.
     */
    const next = cleanStartFileText({
      text: text.value,
      kind: file.kind,
      storePath,
    },);
    if (!next.changed)
      continue;
    /**
     Existing file mode to keep.
     */
    const mode = await fileMode(file.path,);
    await writeTextAtomic({
      path: file.path,
      text: next.text,
      mode,
    },);
    changedLabels.push(file.label,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return changedLabels;
}
