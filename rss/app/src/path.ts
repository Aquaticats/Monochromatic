import { join, } from 'node:path';

/**
 Resolves the directory storing ignore JSONL files: `RSS_IGNORE_PATH` when set and non-empty, otherwise the
 package's `ignore/` folder beside the source directory.

 @returns absolute path to the ignore directory
 */
function resolveIgnorePath(): string {
  /**
   Ignore directory override read from the environment, absent or empty when unset.
   */
  const configured = process.env
    .RSS_IGNORE_PATH;
  if ((configured !== undefined) && (configured !== ''))
    return configured;
  return join(
    import.meta.dirname,
    '..',
    'ignore',
  );
}

/**
 Absolute path to the directory storing ignore JSONL files.
 Used by server routes and ignore content reading to persist and filter "ignored" items.
 */
export const IGNORE_PATH: string = resolveIgnorePath();
