/**
 Text emission for the Neuralwatt listing recording: a reduced listing entry to
 the TypeScript source the generated modules carry.

 The emission is one linear pass per entry, with no regular expression, so a
 display name with an apostrophe, a number with digits to group, or an unexpected
 value shape all land as valid source text.
 @module
 */

import type {
  NeuralWattListingEntry,
} from './listing.ts';

//region Layout

/**
 Spaces one nesting step of emitted source adds.
 */
const INDENT_STEP = 2;

/**
 Spaces a recorded entry starts at inside a chunk's array literal.
 */
const ENTRY_INDENT = 4;

/**
 Digits a whole number needs before the repository's style groups it with
 underscore separators, which is every number of a thousand or more.
 */
const GROUPING_MIN_DIGITS = 4;

/**
 Digits one separator group holds.
 */
const GROUP_SIZE = 3;

/**
 Prefix every chunk module's file name carries.
 */
const CHUNK_FILE_PREFIX = 'neuralwatt-listing-recording-chunk-';

/**
 Suffix every generated module's file name carries.
 */
const MODULE_SUFFIX = '.ts';

/**
 The task a person runs to write the recording, named in every generated module.
 */
export const WRITING_TASK = 'pants --no-pantsd export-codegen //package/agent-harness-shared/neuralwatt-listing:generate.listing-recording';

//endregion Layout

//region Scalars

/**
 One number as the repository's TypeScript style spells it: an integer of four
 digits or more carries underscore separators, and any other value is written as
 it is.

 @param value - number the recording carries

 @returns the source text for that number
 */
function numberText(value: number,): string {
  if (!Number.isInteger(value,))
    return String(value,);
  /**
   Absolute value's digits, which are grouped from the right.
   */
  const digits = String(Math.abs(value,),);
  if (digits.length < GROUPING_MIN_DIGITS)
    return String(value,);
  /**
   Groups the digits split into, counted from the right.
   */
  const groupCount = Math.ceil(digits.length / GROUP_SIZE,);
  /**
   Groups collected most significant first, each cut from the right so the last
   group holds the ones digit.
   */
  const groups = Array.from(
    { length: groupCount, },
    function toGroup(
      _unused: unknown,
      index: number,
    ) {
      /**
       Digits to the right of this group, which fix where it ends.
       */
      const right = digits.length - ((groupCount - 1
        - index) * GROUP_SIZE);
      return digits.slice(
        Math.max(
          0,
          right - GROUP_SIZE,
        ),
        right,
      );
    },
  );
  /**
   Grouped magnitude the sign is prepended to.
   */
  const grouped = groups.join('_',);
  return value < 0 ? `-${grouped}` : grouped;
}

/**
 One scalar as source text, quoting strings so a display name with an apostrophe
 stays valid TypeScript.

 @param value - scalar the recording carries

 @returns the source text for that scalar
 */
function scalarText(value: unknown,): string {
  if ((typeof value) === 'string')
    return `'${value.replaceAll(
      String.raw`'`,
      String.raw`\'`,
    )}'`;
  if ((typeof value) === 'number')
    return numberText(value,);
  return String(value,);
}

//endregion Scalars

//region Values

/**
 One value as source text, recursing only into the shallow shape a reduced
 listing entry carries.

 @param value - value the recording carries

 @param indent - spaces the value's own line starts at

 @returns the source text for that value

 @example
 ```ts
 const text = emitValue({ value: entry, indent: ENTRY_INDENT });
 ```
 */
export function emitValue({
  value,
  indent,
}: {
  readonly value: unknown;
  readonly indent: number;
},): string {
  /**
   Spaces this value's closing line starts at.
   */
  const pad = ' '.repeat(indent,);
  /**
   Spaces this value's members start at.
   */
  const inner = ' '.repeat(indent + INDENT_STEP,);
  if (Array.isArray(value,)) {
    if (value.length === 0)
      return '[]';
    /**
     One line per array member.
     */
    const items = value.map(function emitMember(member: unknown,) {
      /**
       Member's own source text, one nesting step in.
       */
      const memberText = emitValue({
        value: member,
        indent: indent + INDENT_STEP,
      },);
      return `${inner}${memberText},`;
    },);
    return `[\n${items.join('\n',)}\n${pad}]`;
  }
  if (((typeof value) === 'object') && (value !== null)) {
    /**
     One line per disclosed field.
     */
    const rows = Object.entries(value,)
      .map(function emitField([key, field,]: [
        string,
        unknown,
      ],) {
        if (Array.isArray(field,)) {
          /**
           Spaces a list field's members start at.
           */
          const memberIndent = indent + INDENT_STEP
            + INDENT_STEP;
          /**
           The list's own source text.
           */
          const fieldText = emitValue({
            value: field,
            indent: memberIndent,
          },);
          return `${inner}${key}:\n${' '.repeat(memberIndent,)}${fieldText},`;
        }
        /**
         The field's own source text, one nesting step in.
         */
        const fieldText = emitValue({
          value: field,
          indent: indent + INDENT_STEP,
        },);
        return `${inner}${key}: ${fieldText},`;
      },);
    if (rows.length === 0)
      return '{}';
    return `{\n${rows.join('\n',)}\n${pad}}`;
  }
  return scalarText(value,);
}

//endregion Values

//region Modules

/**
 One chunk module's source text.

 @param name - exported constant name this chunk declares

 @param first - one-based index of its first entry in the recording

 @param last - one-based index of its last entry in the recording

 @param entries - reduced entries this chunk carries, in endpoint order

 @returns the module source

 @example
 ```ts
 const source = chunkModuleText({ name, first: 1, last: 4, entries });
 ```
 */
export function chunkModuleText({
  name,
  first,
  last,
  entries,
}: {
  readonly name: string;
  readonly first: number;
  readonly last: number;
  readonly entries: readonly NeuralWattListingEntry[];
},): string {
  /**
   One emitted line per recorded entry.
   */
  const body = entries.map(function emitEntry(entry) {
    /**
     The entry's own source text.
     */
    const entryText = emitValue({
      value: entry,
      indent: ENTRY_INDENT,
    },);
    return `${' '.repeat(ENTRY_INDENT,)}${entryText},`;
  },);
  return `/**
 Generated Neuralwatt listing recording, one segment. Written by
 \`${WRITING_TASK}\`;
 Git ignores it. @module
 */

import type { NeuralWattListingEntry, } from '../listing.ts';

//region Public API

/**
 Listing entries ${String(first,)} to ${String(last,)} of the recording, in
 endpoint order. Split into segments so each module stays within the
 repository file size limit; \`neuralWattListingRecording\` joins them.
 */
export const ${name}:
  readonly NeuralWattListingEntry[] = [
${body.join('\n',)}
  ];

//endregion Public API
`;
}

/**
 The recording index's source text: the chunks, the fetch time, and the module
 name `recording.ts` re-exports.

 @param chunkNames - exported constant names of the chunks, in order

 @param fetchedAt - ISO 8601 time the live read answered

 @returns the module source

 @example
 ```ts
 const source = recordingModuleText({ chunkNames, fetchedAt });
 ```
 */
export function recordingModuleText({
  chunkNames,
  fetchedAt,
}: {
  readonly chunkNames: readonly string[];
  readonly fetchedAt: string;
},): string {
  /**
   One import line per chunk.
   */
  const imports = chunkNames.map(function emitImport(
    name,
    index
  ) {
    /**
     File this chunk is written to.
     */
    const fileName = `${CHUNK_FILE_PREFIX}${String(index + 1,)}${MODULE_SUFFIX}`;
    return `import { ${name}, } from './${fileName}';`;
  },);
  /**
   One spread line per chunk, joining them in endpoint order.
   */
  const spreads = chunkNames.map(function emitSpread(name) {
    return `  ...${name},`;
  },);
  return `/**
 Generated Neuralwatt listing recording: the reduced catalog a start serves when
 its live read fails, times out or maps to no serviceable model. Written by
 \`${WRITING_TASK}\`;
 Git ignores it. @module
 */

import type { NeuralWattListingEntry, } from '../listing.ts';
${imports.join('\n',)}

//region Public API

/**
 Time this recording was read, in ISO 8601, as the generator's clock reported
 it.
 */
export const NEURALWATT_LISTING_RECORDING_FETCHED_AT = '${fetchedAt}';

/**
 Every entry the listing read answered with, reduced to the fields the mapping
 reads, in endpoint order.
 */
export const neuralWattListingRecording: readonly NeuralWattListingEntry[] = [
${spreads.join('\n',)}
];

//endregion Public API
`;
}

//endregion Modules
