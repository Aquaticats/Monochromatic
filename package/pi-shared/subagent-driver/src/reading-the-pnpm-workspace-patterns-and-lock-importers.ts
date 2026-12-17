/**
 Reading the workspace patterns of `pnpm-workspace.yaml` and the importer blocks of `pnpm-lock.yaml`: which manifest paths belong to
 the workspace and what block each importer owes in the lockfile.

 The readers are text scans rather than a YAML parser, because this package declares no YAML dependency and the parts read have a
 fixed shape in pnpm's lockfile version 9.

 @module
 */

//region Constants

/**
 The manifest of the workspace root, whose importer key is the lockfile's `.`.
 */
const ROOT_MANIFEST_PATH = 'package.json';

/**
 The lockfile importer key of the workspace root.
 */
const ROOT_IMPORTER_KEY = '.';

/**
 The suffix a workspace member's manifest path ends with.
 */
const MANIFEST_SUFFIX = '/package.json';

/**
 The prefix of a workspace list entry in `pnpm-workspace.yaml`.
 */
const LIST_ENTRY_PREFIX = '- ';

/**
 The indentation width of one lockfile importer key.
 */
const IMPORTER_INDENTATION = 2;

//endregion Constants

//region Types

/**
 The lockfile importer key a manifest path belongs to, or why the path is outside the workspace.
 */
export type ImporterKey =
  | {
    readonly workspace: true;
    readonly key: string;
  }
    | {
      readonly workspace: false;
    };

/**
 One importer line read as its key and the text after its colon, or nothing when the line names no key.
 */
type ImporterLine =
  | {
    readonly found: true;
    readonly key: string;
    readonly rest: string;
  }
    | {
      readonly found: false;
    };

//endregion Types

//region Workspace patterns

/**
 Reads the package patterns the workspace file lists under `packages`.

 @param text - the `pnpm-workspace.yaml` text

 @returns the patterns in the order the file lists them

 @example
 ```ts
 const patterns = workspacePatternsIn({ text: "packages:\n  - 'package/*\\/*'\n", });
 ```
 */
export function workspacePatternsIn({ text }: { readonly text: string },): readonly string[] {
  /**
   The patterns read so far.
   */
  const patterns: string[] = [];
  /**
   Whether the reader is inside the top-level `packages:` list.
   */
  let inPackages = false;
  for (const line of text.split('\n',)) {
    /**
     The line without its indentation or trailing spaces.
     */
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('#')) {
      continue;
    }
    if (!line.startsWith(' ')) {
      inPackages = trimmed === 'packages:';
      continue;
    }
    if ((!inPackages) || (!trimmed.startsWith(LIST_ENTRY_PREFIX,))) {
      continue;
    }
    /**
     The entry after the list marker, before any comment.
     */
    const rest = trimmed.slice(LIST_ENTRY_PREFIX.length,)
      .trim();
    /**
     The quote character that opens the pattern, when the entry is quoted.
     */
    const quote = rest.charAt(0,);
    if ((quote === "'") || (quote === '"')) {
      /**
       Where the opening quote closes.
       */
      const end = rest.indexOf(
        quote,
        1,
      );
      if (end > 1) {
        patterns.push(rest.slice(
          1,
          end,
        ),);
      }
      continue;
    }
    /**
     Where a trailing comment begins, if one does.
     */
    const comment = rest.indexOf('#',);
    /**
     The unquoted pattern, without its comment.
     */
    const unquoted = ((comment === (-1)) ? rest : rest.slice(
      0,
      comment,
    )).trim();
    if (unquoted !== '') {
      patterns.push(unquoted,);
    }
  }
  return patterns;
}

/**
 Says whether one path matches one workspace pattern, where `*` stands for one whole path segment.

 @param pattern - one pattern of the workspace file

 @param path - the folder's path relative to the checkout

 @returns whether every segment of the path matches the pattern
 */
function patternMatchesPath({
  pattern,
  path,
}: {
  readonly pattern: string;
  readonly path: string;
}): boolean {
  /**
   The pattern without a leading `./`.
   */
  const withoutLeading = pattern.startsWith('./',) ? pattern.slice(2,) : pattern;
  /**
   The pattern without a trailing slash.
   */
  const normalized = withoutLeading.endsWith('/',) ? withoutLeading.slice(
    0,
    -1,
  ) : withoutLeading;
  /**
   The pattern's segments.
   */
  const patternSegments = normalized.split('/',);
  /**
   The path's segments.
   */
  const pathSegments = path.split('/',);
  if (patternSegments.length !== pathSegments.length) {
    return false;
  }
  for (let index = 0; index < patternSegments.length; index += 1) {
    /**
     The pattern's segment at this position.
     */
    const segment = patternSegments[index];
    if ((segment !== '*') && (segment !== pathSegments[index])) {
      return false;
    }
  }
  return true;
}

/**
 Reads the lockfile importer key a manifest path belongs to, or nothing when the path is neither the root manifest nor a workspace
 member.

 @param path - the manifest path relative to the checkout

 @param patterns - the workspace patterns

 @returns the importer key, or the absence of one

 @example
 ```ts
 const key = importerKeyOf({ path: 'package/a/b/package.json', patterns: ['package/*\\/*'], });
 ```
 */
export function importerKeyOf({
  path,
  patterns,
}: {
  readonly path: string;
  readonly patterns: readonly string[];
}): ImporterKey {
  if (path === ROOT_MANIFEST_PATH) {
    return {
      workspace: true,
      key: ROOT_IMPORTER_KEY,
    };
  }
  if (!path.endsWith(MANIFEST_SUFFIX,)) {
    return { workspace: false, };
  }
  /**
   The folder that holds the manifest.
   */
  const folder = path.slice(
    0,
    -MANIFEST_SUFFIX.length,
  );
  for (const pattern of patterns) {
    if (patternMatchesPath({
      pattern,
      path: folder,
    },)) {
      return {
        workspace: true,
        key: folder,
      };
    }
  }
  return { workspace: false, };
}

//endregion Workspace patterns

//region Lockfile importers

/**
 Reads one importer key from an indented lockfile line, or nothing when the line names no key.

 @param text - the line without its indentation

 @returns the key and the text after its colon, or nothing
 */
function importerLineIn({ text }: { readonly text: string },): ImporterLine {
  /**
   The quote character that opens the key, when the key is quoted.
   */
  const quote = text.charAt(0,);
  if ((quote === "'") || (quote === '"')) {
    /**
     Where the opening quote closes.
     */
    const end = text.indexOf(
      quote,
      1,
    );
    if (end <= 1) {
      return { found: false, };
    }
    /**
     What follows the closing quote.
     */
    const after = text.slice(end + 1,)
      .trimStart();
    if (!after.startsWith(':',)) {
      return { found: false, };
    }
    return {
      found: true,
      key: text.slice(
        1,
        end,
      ),
      rest: after.slice(1,)
        .trim(),
    };
  }
  /**
   Where the unquoted key ends.
   */
  const colon = text.indexOf(':',);
  if (colon <= 0) {
    return { found: false, };
  }
  /**
   The key without surrounding spaces.
   */
  const key = text.slice(
    0,
    colon,
  )
    .trim();
  return {
    found: true,
    key,
    rest: text.slice(colon + 1,)
      .trim(),
  };
}

/**
 Reads the importer blocks a lockfile's text holds, keyed by each importer's path.

 @param lockText - the `pnpm-lock.yaml` text

 @returns each importer's block text, which is empty for an importer written `{}`

 @example
 ```ts
 const importers = importersIn({ lockText: "importers:\n\n  .: {}\n", });
 ```
 */
export function importersIn({ lockText }: { readonly lockText: string },): ReadonlyMap<string, string> {
  /**
   The importer blocks read so far.
   */
  const importers = new Map<string, string>();
  /**
   Whether the reader is inside the top-level `importers:` mapping.
   */
  let inImporters = false;
  /**
   Whether an importer block is open.
   */
  let hasCurrent = false;
  /**
   The importer whose block is being read.
   */
  let currentKey = '';
  /**
   The meaningful lines of the current importer's block.
   */
  let currentLines: string[] = [];
  /**
   Stores the block read so far, when an importer was open.
   */
  function finishCurrent(): void {
    if (hasCurrent) {
      importers.set(
        currentKey,
        currentLines.join('\n',),
      );
    }
    hasCurrent = false;
    currentKey = '';
    currentLines = [];
  }
  for (const line of lockText.split('\n',)) {
    /**
     The line without its indentation or trailing spaces.
     */
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('#')) {
      continue;
    }
    /**
     How many spaces the line is indented by.
     */
    let indentation = 0;
    while (line.charAt(indentation,) === ' ') {
      indentation += 1;
    }
    if (indentation === 0) {
      if (trimmed === 'importers:') {
        inImporters = true;
        continue;
      }
      if (inImporters) {
        break;
      }
    }
    if (!inImporters) {
      continue;
    }
    if (indentation === IMPORTER_INDENTATION) {
      finishCurrent();
      /**
       The importer key and value this line holds.
       */
      const entry = importerLineIn({ text: trimmed, },);
      if (entry.found) {
        hasCurrent = true;
        currentKey = entry.key;
        currentLines = [];
      }
      continue;
    }
    if (hasCurrent) {
      currentLines.push(trimmed,);
    }
  }
  finishCurrent();
  return importers;
}

//endregion Lockfile importers
