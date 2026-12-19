/**
 Files an Oxlint run left without TypeScript semantic evidence.

 The `prefer-readonly-parameter-type` plugin drives TypeScript through a native
 child process. When the bridge cannot answer for a file, the rule warns
 `semantic evidence unavailable for <file>: <reason>: SemanticBridgeError: ...`
 and skips that file instead of reporting a diagnostic. A run whose exit status
 counts only surviving diagnostics cannot tell that loss from a clean file.

 One such warning is a known state of a healthy run: `project-not-found` for a
 file outside every configured project, such as a standalone script beside a
 package's tsconfig. That file never had semantic evidence to lose, so this
 module names only the files whose evidence was lost because the bridge or
 project lookup failed.

 @module
 */

//region Types and constants

/**
 Prefix every unavailable-evidence warning carries before the affected file.
 */
const WARNING_MARKER = 'semantic evidence unavailable for ';

/**
 Reason the readonly rule reports for a file outside every configured project.

 This is a known state of a good run, not lost evidence: the package `tsconfig`
 includes `src/**\/*.ts` and `*.config.ts`, and a standalone script beside it
 matches neither. It is skipped so a package whose only semantic warning is this
 one stays green.
 */
const KNOWN_SEMANTIC_GAP_REASONS: ReadonlySet<string> = new Set(['project-not-found',],);

/**
 Separator between the warning's marker and the file name.
 */
const LINE_END = '\n';

/**
 Answer from an offset search that found nothing.
 */
const NOT_FOUND = -1;

//endregion Types and constants

//region Detection

/**
 Names every file whose semantic evidence an Oxlint run lost.

 Reads the plugin's own warnings from captured standard error in one linear pass
 and keeps the first occurrence of each file. A line whose reason is
 `project-not-found` is a known state in a healthy run and is left out; every
 other reason, including an unclassified error rendered without a reason, lost
 evidence for that file.

 @param stderr - Standard error Oxlint captured from the run, plugin warnings included

 @returns Affected file paths in first-seen order, empty when none lost evidence

 @example
 ```ts
 filesWithoutSemanticEvidence({
   stderr: '[warn] ... semantic evidence unavailable for /repo/standalone.ts: project-not-found: ...',
 });
 // => []
 ```
 */
export function filesWithoutSemanticEvidence({
  stderr,
}: {
  readonly stderr: string;
},): readonly string[] {
  /**
   Files named by a warning whose reason is not the known project gap.
   */
  const files: string[] = [];
  /**
   Files already reported, so a file seen by several sibling rules appears once.
   */
  const seen = new Set<string>();
  /**
   Offset of the line being read, advanced past every line so the walk stays linear.
   */
  let cursor = 0;
  while (cursor < stderr.length) {
    /**
     Offset of the current line's terminator, or the end of the string.
     */
    const lineEnd = stderr.indexOf(
      LINE_END,
      cursor,
    );
    /**
     Offset of the current line's terminator, or the end of the string when it has none.
     */
    const next = (lineEnd === NOT_FOUND) ? stderr.length : lineEnd;
    /**
     Current warning line, without its terminator.
     */
    const line = stderr.slice(
      cursor,
      next,
    );
    cursor = next + 1;
    /**
     Offset of the warning marker in this line, or not found for ordinary output.
     */
    const markerAt = line.indexOf(WARNING_MARKER,);
    if (markerAt === NOT_FOUND)
      continue;
    /**
     Warning text after the marker, beginning with the affected file.
     */
    const afterMarker = line.slice(markerAt + WARNING_MARKER.length,);
    /**
     Offset separating the affected file from its reason or error text.
     */
    const separator = afterMarker.indexOf(': ',);
    if (separator <= 0)
      continue;
    /**
     File the warning names.
     */
    const file = afterMarker.slice(
      0,
      separator,
    );
    /**
     Warning text after the file name, beginning with its reason when classified.
     */
    const afterFile = afterMarker.slice(separator + 2,);
    /**
     Offset of the separator after a classified warning's reason.
     */
    const reasonEnd = afterFile.indexOf(': ',);
    /**
     Reason named by a classified warning, empty for an unclassified error.
     */
    const reason = (reasonEnd === NOT_FOUND) ? '' : afterFile.slice(
      0,
      reasonEnd,
    );
    if (KNOWN_SEMANTIC_GAP_REASONS.has(reason,))
      continue;
    if (seen.has(file,))
      continue;
    seen.add(file,);
    files.push(file,);
  }
  return files;
}

//endregion Detection
