/**
 Reading the top-level and job-level `permissions` declarations out of a GitHub Actions workflow text.

 The walk reads comments, indentation and the two YAML forms a workflow here writes: an inline `permissions:` value
 (`{}`, `read-all`, `write-all` or a flow mapping) and an indented mapping. A form it cannot read becomes an
 {@link PermissionsSpec} of kind `unreadable`, so the check fails closed instead of passing a workflow that might ask for
 write access.

 @module
 */

import {
  type Absence,
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';

//region Permission values

/**
 One `permissions` value as the workflow declares it.
 */
export type PermissionsSpec =
  | {
    readonly kind: 'empty';
  }
    | {
      readonly kind: 'read-all';
    }
    | {
      readonly kind: 'write-all';
    }
    | {
      readonly kind: 'mapping';
    /**
     Each scope and the access its line declares.
     */
      readonly entries: ReadonlyMap<string, string>;
    }
    | {
      readonly kind: 'unreadable';
    /**
     The text the walker could not read.
     */
      readonly text: string;
    };

/**
 One job a workflow declares, with the `permissions` key its own fields hold.
 */
export type WorkflowJob = {
  /**
   The job's id, as `jobs.<id>` spells it.
   */
  readonly id: string;
  /**
   The job's own `permissions`, when the job declares one.
   */
  readonly permissions?: PermissionsSpec;
};

/**
 What the permission walk reads from one workflow text.
 */
export type WorkflowPermissions = {
  /**
   The workflow's top-level `permissions`, when it declares one.
   */
  readonly topLevel?: PermissionsSpec;
  /**
   The jobs the workflow declares, in file order.
   */
  readonly jobs: readonly WorkflowJob[];
};

//endregion Permission values

//region Reading YAML lines

/**
 The shorthand permission that grants no write scope.
 */
const READ_ALL = 'read-all';

/**
 The shorthand permission that grants every write scope.
 */
const WRITE_ALL = 'write-all';

/**
 The shorthand permission that grants nothing.
 */
const NO_PERMISSIONS = '{}';

/**
 The quote a scan currently stands inside.
 */
type QuoteCharacter = 'none' | '\'' | '"';

/**
 The indentation of one physical line, counted in spaces.

 @param line - one physical line

 @returns the number of leading spaces

 @example
 ```ts
 indentOf({ line: '  permissions: {}' }); // 2
 ```
 */
function indentOf({ line, }: { readonly line: string; },): number {
  return line.length
    - line.trimStart()
      .length;
}

/**
 The line without its YAML comment, keeping quoted `#` bytes.

 @param line - one physical line

 @returns the line up to a `#` that begins a comment outside quotes

 @example
 ```ts
 withoutComment({ line: '  permissions: {} # none' }); // '  permissions: {} '
 ```
 */
export function withoutComment({ line, }: { readonly line: string; },): string {
  /**
   The quote state the scan carries from one byte to the next.
   */
  const state: { quote: QuoteCharacter } = { quote: 'none', };
  for (let at = 0; at < line.length; at += 1) {
    /**
     The byte at this position.
     */
    const character = line.slice(
      at,
      at + 1,
    );
    if (state.quote !== 'none') {
      if (character === state.quote) state.quote = 'none';
      continue;
    }
    if (character === '\'') {
      state.quote = '\'';
      continue;
    }
    if (character === '"') {
      state.quote = '"';
      continue;
    }
    /**
     The byte before this one, which decides whether `#` begins a comment.
     */
    const previous = line.at(at - 1,);
    if ((character === '#') && ((at === 0) || (previous === ' ')
      || (previous === '\t'))) {
      return line.slice(
        0,
        at,
      );
    }
  }
  return line;
}

/**
 A scalar value without surrounding quotes.

 @param text - the value as the YAML line spells it

 @returns the value with matching single or double quotes removed

 @example
 ```ts
 unquoted({ text: "'write'" }); // 'write'
 ```
 */
function unquoted({ text, }: { readonly text: string; },): string {
  /**
   The trimmed value, which a matching quote pair wraps.
   */
  const trimmed = text.trim();
  if (trimmed.length < 2) return trimmed;
  /**
   The first byte of the trimmed value.
   */
  const first = trimmed.slice(
    0,
    1,
  );
  if (((first === '\'') || (first === '"')) && trimmed.endsWith(first,))
    return trimmed.slice(
      1,
      -1,
    );
  return trimmed;
}

/**
 The permission value written inline on the `permissions:` line.

 @param value - the text after the colon, trimmed and without a comment

 @returns the permission value the walker reads

 @example
 ```ts
 inlinePermissionsSpecOf({ value: 'write-all' }); // { kind: 'write-all' }
 ```
 */
function inlinePermissionsSpecOf({ value, }: { readonly value: string; },): PermissionsSpec {
  /**
   The unquoted inline value.
   */
  const text = unquoted({ text: value, },);
  if (text === NO_PERMISSIONS) return { kind: 'empty', };
  if (text === READ_ALL) return { kind: 'read-all', };
  if (text === WRITE_ALL) return { kind: 'write-all', };
  if (text.startsWith('{',) && text.endsWith('}',)) {
    /**
     The flow mapping's entries, split at commas.
     */
    const entries = new Map<string, string>();
    /**
     The mapping body without its braces.
     */
    const body = text.slice(
      1,
      -1,
    )
      .trim();
    if (body === '') return { kind: 'empty', };
    for (const entry of body.split(',',)) {
      /**
       Where the entry's own colon ends its key.
       */
      const colonAt = entry.indexOf(':',);
      if (colonAt <= 0) return {
        kind: 'unreadable',
        text,
      };
      entries.set(
        unquoted({ text: entry.slice(
          0,
          colonAt,
        ), },),
        unquoted({ text: entry.slice(colonAt + 1,), },),
      );
    }
    return {
      kind: 'mapping',
      entries,
    };
  }
  return {
    kind: 'unreadable',
    text,
  };
}

/**
 The permission value one `permissions:` key declares.

 @param lines - the workflow's cleaned lines

 @param keyAt - the index of the `permissions:` line

 @returns the permission value the block or inline form declares

 @example
 ```ts
 permissionsSpecOf({ lines: ['permissions:', '  contents: read'], keyAt: 0 });
 ```
 */
function permissionsSpecOf({
  lines,
  keyAt,
}: {
  readonly lines: readonly string[];
  readonly keyAt: number;
},): PermissionsSpec {
  /**
   The key's own cleaned line.
   */
  const line = lines[keyAt] ?? '';
  /**
   Where the key's own colon stands.
   */
  const colonAt = line.indexOf(':');
  /**
   The text after the colon.
   */
  const value = line.slice(colonAt + 1,)
    .trim();
  if (value !== '') return inlinePermissionsSpecOf({ value, },);
  /**
   The key's own indentation.
   */
  const indent = indentOf({ line, },);
  /**
   The scope entries read from the indented block.
   */
  const entries = new Map<string, string>();
  for (let at = keyAt + 1; at < lines.length; at += 1) {
    /**
     The following cleaned line.
     */
    const bare = lines[at] ?? '';
    /**
     The line without its indentation.
     */
    const trimmed = bare.trim();
    if (trimmed === '') continue;
    if (indentOf({ line: bare, },) <= indent) return entries.size === 0
      ? {
        kind: 'unreadable',
        text: 'permissions: with no value',
      }
      : {
        kind: 'mapping',
        entries,
      };
    /**
     Where this mapping entry's colon stands.
     */
    const entryColonAt = trimmed.indexOf(':',);
    if (entryColonAt <= 0) return {
      kind: 'unreadable',
      text: trimmed,
    };
    entries.set(
      unquoted({ text: trimmed.slice(
        0,
        entryColonAt,
      ), },),
      unquoted({ text: trimmed.slice(entryColonAt + 1,), },),
    );
  }
  return entries.size === 0
    ? {
      kind: 'unreadable',
      text: 'permissions: with no value',
    }
    : {
      kind: 'mapping',
      entries,
    };
}

/**
 Whether one line holds a top-level key, and where its value begins.

 @param line - one cleaned line

 @returns the key and the value after its colon, or nothing when this line is not a top-level key

 @example
 ```ts
 topLevelKeyOf({ line: 'permissions: {}' }); // present({ key: 'permissions', value: '{}' })
 ```
 */
function topLevelKeyOf({ line, }: { readonly line: string; },): Absence<{
  readonly key: string;
  readonly value: string;
}> {
  if (indentOf({ line, },) !== 0) return NOTHING_FOUND;
  /**
   Where the key's colon stands.
   */
  const colonAt = line.indexOf(':');
  if (colonAt <= 0) return NOTHING_FOUND;
  return present({
    key: line.slice(
      0,
      colonAt,
    )
      .trim(),
    value: line.slice(colonAt + 1,)
      .trim(),
  },);
}

/**
 The jobs a workflow declares, each with its own `permissions` value.

 @param lines - the workflow's cleaned lines

 @returns each job in file order

 @example
 ```ts
 jobsOf({ lines: ['jobs:', '  build:', '    permissions: {}'] });
 ```
 */
function jobsOf({ lines, }: { readonly lines: readonly string[]; },): readonly WorkflowJob[] {
  /**
   Where the top-level `jobs:` key stands.
   */
  const jobsAt = lines.findIndex(function isJobs(line: string,): boolean {
    /**
     The top-level key this line holds, if any.
     */
    const key = topLevelKeyOf({ line, },);
    if (!key.present) return false;
    return key.value
      .key
      === 'jobs';
  },);
  if (jobsAt === (-1)) return [];
  /**
   The lines below `jobs:`, stopped at the next top-level key.
   */
  const block: number[] = [];
  for (let at = jobsAt + 1; at < lines.length; at += 1) {
    /**
     The cleaned line.
     */
    const bare = lines[at] ?? '';
    if (bare.trim() === '') continue;
    if (indentOf({ line: bare, },) === 0) break;
    block.push(at,);
  }
  /**
   The first line of the jobs block, when it has one.
   */
  const [first] = block;
  if (first === undefined) return [];
  /**
   The indentation a job key stands at.
   */
  const jobIndent = indentOf({ line: lines[first] ?? '', },);
  /**
   The jobs read so far.
   */
  const jobs: WorkflowJob[] = [];
  for (let index = 0; index < block.length; index += 1) {
    /**
     The current line index in the workflow.
     */
    const at = block[index];
    if (at === undefined) continue;
    /**
     The cleaned line.
     */
    const bare = lines[at] ?? '';
    if (indentOf({ line: bare, },) !== jobIndent) continue;
    /**
     The trimmed job key line.
     */
    const trimmed = bare.trim();
    /**
     Where the job key's colon stands.
     */
    const colonAt = trimmed.indexOf(':');
    if (colonAt <= 0) continue;
    /**
     The value the job key line holds after its colon.
     */
    const afterColon = trimmed.slice(colonAt + 1,)
      .trim();
    if (afterColon !== '') continue;
    /**
     The job's id.
     */
    const id = unquoted({ text: trimmed.slice(
      0,
      colonAt,
    ), },);
    /**
     The job's body lines, up to the next job key or the block's end.
     */
    const body: number[] = [];
    for (let next = index + 1; next < block.length; next += 1) {
      /**
       The following line's index.
       */
      const nextAt = block[next];
      if (nextAt === undefined) break;
      /**
       The following cleaned line.
       */
      const nextBare = lines[nextAt] ?? '';
      if (indentOf({ line: nextBare, },) <= jobIndent) break;
      body.push(nextAt,);
    }
    /**
     The first field line of the job's body, when it has one.
     */
    const [firstField] = body;
    /**
     The job's own permissions line index, or a negative number when it declares none.
     */
    const permissionsInBody = firstField === undefined
      ? (-1)
      : body.findIndex(function isPermissions(bodyAt: number,): boolean {
        /**
         The cleaned field line.
         */
        const bodyLine = lines[bodyAt] ?? '';
        if (indentOf({ line: bodyLine, },) !== indentOf({ line: lines[firstField] ?? '', },)) return false;
        /**
         Where this field's colon stands.
         */
        const fieldColonAt = bodyLine.indexOf(':');
        if (fieldColonAt <= 0) return false;
        /**
         The field name before the colon.
         */
        const fieldName = bodyLine.slice(
          0,
          fieldColonAt,
        )
          .trim();
        return fieldName === 'permissions';
      },);
    /**
     The job's permissions line index in the workflow, when it has one.
     */
    const permissionsAt = permissionsInBody === (-1) ? (-1) : (body[permissionsInBody] ?? (-1));
    if (permissionsAt === (-1)) {
      jobs.push({ id, },);
    }
    else {
      jobs.push({
        id,
        permissions: permissionsSpecOf({
          lines,
          keyAt: permissionsAt,
        },),
      },);
    }
    /**
     The last body line, so the outer loop resumes at the next job key.
     */
    const lastBody = body.at(-1,);
    if (lastBody !== undefined) index = block.indexOf(lastBody,);
  }
  return jobs;
}

//endregion Reading YAML lines

//region Reading one workflow

/**
 The top-level and job-level permissions of one workflow text.

 @param text - the workflow file's whole text

 @returns the top-level permissions and every job's permissions

 @example
 ```ts
 const permissions = workflowPermissionsOf({ text: 'jobs:\n  build:\n    permissions: {}\n' });
 ```
 */
export function workflowPermissionsOf({ text, }: { readonly text: string; },): WorkflowPermissions {
  /**
   The workflow's lines with comments removed, which both walks read.
   */
  const lines = text.split('\n',)
    .map(function cleaned(line: string,): string {
      /**
       The line without a carriage return its newline may have carried.
       */
      const bare = line.endsWith('\r',) ? line.slice(
        0,
        -1,
      ) : line;
      return withoutComment({ line: bare, },);
    },);
  /**
   Where the top-level `permissions:` key stands, or a negative number when there is none.
   */
  const permissionsAt = lines.findIndex(function isPermissions(line: string,): boolean {
    /**
     The top-level key this line holds, if any.
     */
    const key = topLevelKeyOf({ line, },);
    if (!key.present) return false;
    return key.value
      .key
      === 'permissions';
  },);
  /**
   Every job the workflow declares.
   */
  const jobs = jobsOf({ lines, },);
  if (permissionsAt === (-1)) return { jobs, };
  return {
    topLevel: permissionsSpecOf({
      lines,
      keyAt: permissionsAt,
    },),
    jobs,
  };
}

//endregion Reading one workflow
