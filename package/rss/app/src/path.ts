import { join, } from 'node:path';

/**
 Absolute path to the directory storing ignore JSONL files.
 Used by server routes and ignore content reading to persist and filter "ignored" items.
 Taken from `RSS_IGNORE_PATH` when set and non-empty, otherwise resolved relative to
 the source directory (one level up to package root, then into `ignore/`).
 */
export const IGNORE_PATH: string = (() => {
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
})();
