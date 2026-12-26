/**
 The entries of a TypeScript list module, read without a TypeScript parser by following strings, comments and brackets.

 A list module here exports arrays of objects or a record of arrays, one entry for each package or task it names. Its
 two texts are compared by their entries: an entry's `reason` property is left out, the text outside the entries must
 match, and an entry's own names come from its `folder`, `of`, `task`, `address` or `tasks` properties. Anything the
 reader cannot follow answers nothing, which the caller treats as every package.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  collapsed,
  matchingCloseAt,
  stringArrayOf,
  stringLiteralOf,
  topLevelColonOf,
  topLevelPartsOf,
  withoutComments,
} from './ci-push-checks-package-list-text.ts';

//region Constants and shapes

/**
 One property of an object entry.
 */
type ListProperty = {
  /**
   The property's name.
   */
  readonly key: string;
  /**
   Its value as written.
   */
  readonly value: string;
};

/**
 One entry of a list module.
 */
export type PackageListEntry = {
  /**
   The entry's identity by its export and the names it gives.
   */
  readonly key: string;
  /**
   The package folders or task addresses the entry names.
   */
  readonly identities: readonly string[];
  /**
   Its properties without `reason`, normalized.
   */
  readonly body: string;
};

/**
 A list module read by its entries.
 */
export type ParsedPackageList = {
  /**
   Each entry by its identity.
   */
  readonly entries: readonly PackageListEntry[];
  /**
   The module with entry bodies cut out and comments and extra whitespace gone.
   */
  readonly skeleton: string;
};

/**
 The properties whose values name the packages or tasks of an entry.
 */
const IDENTITY_KEYS: readonly string[] = [
  'address',
  'folder',
  'of',
  'task',
];

/**
 The property whose value is a list of task addresses or globs.
 */
const TASKS_KEY = 'tasks';

/**
 The property whose words never change what a check does.
 */
const REASON_KEY = 'reason';

/**
 The number of leading path parts that name a package folder.
 */
export const PACKAGE_FOLDER_PART_COUNT = 3;




/**
 One exported constant whose value starts an array or object.
 */
type ExportSpan = {
  /**
   The constant's name.
   */
  readonly name: string;
  /**
   The opening bracket's place.
   */
  readonly openAt: number;
  /**
   The closing bracket's place.
   */
  readonly closeAt: number;
  /**
   The opening bracket.
   */
  readonly open: string;
};

//endregion Constants and shapes

//region Following brackets, strings and properties

/**
 The properties of one object entry.

 @param text - the object's text, braces included

 @returns each property, or nothing when the object cannot be read

 @example
 ```ts
 propertiesOfEntry("{ folder: 'package/a/core', reason: 'x' }");
 ```
 */
function propertiesOfEntry(text: string,): Absence<readonly ListProperty[]> {
  /**
   The object's text without its surrounding spaces.
   */
  const trimmed = text.trim();
  if ((!trimmed.startsWith('{',)) || (!trimmed.endsWith('}',))) return NOTHING_FOUND;
  if (matchingCloseAt({
    text: trimmed,
    openAt: 0,
  },) !== (trimmed.length - 1)) return NOTHING_FOUND;
  /**
   The parts inside the braces.
   */
  const parts = topLevelPartsOf(trimmed.slice(
    1,
    -1,
  ),);
  if (!parts.present) return NOTHING_FOUND;
  /**
   The properties read so far.
   */
  const properties: ListProperty[] = [];
  /**
   The property names seen so far, so one repeated name is refused.
   */
  const seen = new Set<string>();
  for (const part of parts.value) {
    /**
     Where the part's top-level colon stands.
     */
    const colon = topLevelColonOf(part,);
    if (colon < 0) return NOTHING_FOUND;
    /**
     The property name as written.
     */
    const rawKey = part.slice(
      0,
      colon,
    )
      .trim();
    /**
     The decoded quoted key, when the key is quoted.
     */
    const quotedKey = stringLiteralOf(rawKey,);
    /**
     The property's name.
     */
    const key = quotedKey.present ? quotedKey.value : rawKey;
    if (!/^[A-Za-z0-9_$]+$/u.test(key,)) return NOTHING_FOUND;
    if (seen.has(key,)) return NOTHING_FOUND;
    seen.add(key,);
    /**
     The property's value.
     */
    const value = part.slice(colon + 1,)
      .trim();
    if (value === '') return NOTHING_FOUND;
    properties.push({
      key,
      value,
    },);
  }
  return present(properties,);
}

/**
 One object entry read by its identity and its properties without `reason`.

 @param text - the object's text

 @param keyPrefix - the export that holds the entry

 @returns the entry, or nothing when it names no package or task or cannot be read

 @example
 ```ts
 objectEntryOf({ text: "{ folder: 'package/a/core', reason: 'x' }", keyPrefix: 'NEEDS' });
 ```
 */
function objectEntryOf({
  text,
  keyPrefix,
}: {
  readonly text: string;
  readonly keyPrefix: string;
},): Absence<PackageListEntry> {
  /**
   The object's properties.
   */
  const properties = propertiesOfEntry(text,);
  if (!properties.present) return NOTHING_FOUND;
  /**
   The values that name packages or tasks.
   */
  const identities: string[] = [];
  for (const property of properties.value) {
    if (IDENTITY_KEYS.includes(property.key,)) {
      /**
       The property's string value.
       */
      const value = stringLiteralOf(property.value,);
      if (!value.present) return NOTHING_FOUND;
      identities.push(value.value,);
      continue;
    }
    if (property.key === TASKS_KEY) {
      /**
       The task addresses or globs the property names.
       */
      const values = stringArrayOf(property.value,);
      if ((!values.present) || (values.value.length === 0)) return NOTHING_FOUND;
      identities.push(...values.value,);
    }
  }
  if (identities.length === 0) return NOTHING_FOUND;
  /**
   The entry's properties other than its reason, ordered by name.
   */
  const body = properties.value
    .filter(function isNotReason(property: ListProperty,): boolean {
      return property.key !== REASON_KEY;
    },)
    .map(function propertyText(property: ListProperty,): string {
      return `${property.key}=${collapsed(property.value,)}`;
    },)
    .toSorted(function byName(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },)
    .join(';',);
  return present({
    key: `${keyPrefix}#${[...identities,].toSorted()
      .join('|',)}`,
    identities,
    body,
  },);
}

//endregion Following brackets, strings and properties

//region Reading a list module

/**
 Each exported constant whose value starts an array or object, with where that value ends.

 @param text - comment-free module text

 @returns the spans, or nothing when a bracket does not close

 @example
 ```ts
 exportSpansOf("export const A = [];");
 ```
 */
function exportSpansOf(text: string,): Absence<readonly ExportSpan[]> {
  /**
   The opening of an exported constant's value.
   */
  const pattern = /^export const ([A-Za-z0-9_$]+)[^=\n]*=[ \t]*([[{])/gmu;
  /**
   The spans found so far.
   */
  const spans: ExportSpan[] = [];
  for (const match of text.matchAll(pattern,)) {
    /**
     The bracket that opens the value.
     */
    const open = match[2] ?? '';
    /**
     The opening bracket's place.
     */
    const openAt = (match.index ?? 0) + match[0].length - 1;
    /**
     Where its matching close stands.
     */
    const closeAt = matchingCloseAt({
      text,
      openAt,
    },);
    if (closeAt < 0) return NOTHING_FOUND;
    spans.push({
      name: match[1] ?? '',
      openAt,
      closeAt,
      open,
    },);
  }
  if (spans.length === 0) return NOTHING_FOUND;
  return present(spans,);
}

/**
 The entry arrays and record of one list module.

 @param text - the module's text

 @returns the entries read and the text outside them, or nothing when the module cannot be read

 @example
 ```ts
 parsePackageListText("export const A = [{ folder: 'package/a/core', reason: 'x' }];");
 ```
 */
export function parsePackageListText(text: string,): Absence<ParsedPackageList> {
  /**
   The module without comments.
   */
  const clean = withoutComments(text,);
  /**
   Its exported array or object values.
   */
  const spans = exportSpansOf(clean,);
  if (!spans.present) return NOTHING_FOUND;
  /**
   Each entry by its identity.
   */
  const entries = new Map<string, PackageListEntry>();
  /**
   The pieces of the module that stay in its skeleton.
   */
  const pieces: string[] = [];
  /**
   Where the skeleton's next piece starts.
   */
  const walk = { at: 0, };
  for (const span of spans.value) {
    /**
     The value's text inside its brackets.
     */
    const body = clean.slice(
      span.openAt + 1,
      span.closeAt,
    );
    /**
     Its text without surrounding spaces.
     */
    const trimmed = body.trim();
    /**
     Whether this value was read as entries, so its body leaves the skeleton.
     */
    let readAsEntries = false;
    if ((span.open === '[') && ((trimmed === '') || trimmed.startsWith('{',))) {
      /**
       The array's top-level parts.
       */
      const parts = topLevelPartsOf(body,);
      if (!parts.present) return NOTHING_FOUND;
      readAsEntries = true;
      for (const part of parts.value) {
        if (!part.startsWith('{',)) return NOTHING_FOUND;
        /**
         The entry this part holds.
         */
        const entry = objectEntryOf({
          text: part,
          keyPrefix: span.name,
        },);
        if (!entry.present) return NOTHING_FOUND;
        if (entries.has(entry.value.key,)) return NOTHING_FOUND;
        entries.set(
          entry.value.key,
          entry.value,
        );
      }
    }
    if ((span.open === '{')
      && ((trimmed === '') || trimmed.startsWith('\'',) || trimmed.startsWith('"',))) {
      /**
       The record's top-level parts.
       */
      const parts = topLevelPartsOf(body,);
      if (!parts.present) return NOTHING_FOUND;
      readAsEntries = true;
      for (const part of parts.value) {
        /**
         Where the part's top-level colon stands.
         */
        const colon = topLevelColonOf(part,);
        if (colon < 0) return NOTHING_FOUND;
        /**
         The record key.
         */
        const key = stringLiteralOf(part.slice(
          0,
          colon,
        ).trim(),);
        /**
         The value the key holds.
         */
        const value = part.slice(colon + 1,)
          .trim();
        if ((!key.present) || (value === '')) return NOTHING_FOUND;
        /**
         The entry's identity.
         */
        const entryKey = `${span.name}#${key.value}`;
        if (entries.has(entryKey,)) return NOTHING_FOUND;
        entries.set(entryKey, {
          key: entryKey,
          identities: [key.value,],
          body: collapsed(value,),
        },);
      }
    }
    if (readAsEntries) {
      pieces.push(clean.slice(
        walk.at,
        span.openAt + 1,
      ),);
      walk.at = span.closeAt;
    }
  }
  pieces.push(clean.slice(walk.at,),);
  return present({
    entries: [...entries.values(),],
    skeleton: collapsed(pieces.join('',),),
  },);
}

//endregion Reading a list module
