/**
 JSON parsing and layout-preserving formatting for the settings installer.

 Parse errors name the document path without copying its text into the diagnostic.
 */

import { SettingsInstallationError, } from './install-settings-error.ts';

//region Constants

/**
 Leading byte-order mark a JSON document may carry, which Pi strips before parsing.
 */
const BYTE_ORDER_MARK = '\uFEFF';

/**
 Line ending used when a new document is written.
 */
const DEFAULT_LINE_ENDING = '\n';

/**
 Indentation used when a new document is written.
 */
const DEFAULT_INDENT = '  ';

/**
 The format a new JSON document receives.
 */
export const DEFAULT_JSON_FORMAT: JsonFormat = {
  bom: false,
  indent: DEFAULT_INDENT,
  lineEnding: DEFAULT_LINE_ENDING,
  trailingNewline: true,
};

//endregion Constants

//region Types

/**
 How an existing JSON document is laid out, so new writes keep its style.
 */
export type JsonFormat = {
  /**
   Whether the document starts with a byte-order mark.
   */
  readonly bom: boolean;

  /**
   Whitespace used for one indentation level.
   */
  readonly indent: string;

  /**
   Line ending used by the document.
   */
  readonly lineEnding: string;

  /**
   Whether the document ends with a newline.
   */
  readonly trailingNewline: boolean;
};

//endregion Types

//region Parsing and formatting

/**
 Says whether a parsed JSON value is an object rather than an array or scalar.

 @param value - parsed JSON value

 @returns whether the value is a plain JSON object

 @example
 ```ts
 if (!isJsonObject(parsed)) throw new Error('expected an object');
 ```
 */
export function isJsonObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  if ((typeof value) !== 'object') {
    return false;
  }
  if (value === null) {
    return false;
  }
  return !Array.isArray(value,);
}

/**
 Parses one JSON object, keeping the document text out of the raised error.

 @param text - document text as read

 @param path - path named in a refusal

 @param label - short description of the document

 @returns the top-level object

 @throws SettingsInstallationError when the text is not a JSON object

 @example
 ```ts
 const parsed = parseJsonObject({ text, path: '/tmp/settings.json', label: 'settings file' });
 ```
 */
export function parseJsonObject({
  text,
  path,
  label,
}: {
  readonly text: string;
  readonly path: string;
  readonly label: string;
},): Readonly<Record<string, unknown>> {
  /**
   Document text without a leading byte-order mark.
   */
  const body = text.startsWith(BYTE_ORDER_MARK,)
    ? text.slice(BYTE_ORDER_MARK.length,)
    : text;
  /**
   Parsed JSON value before its shape is known.
   */
  const parsed: unknown = parseJsonValue({
    text: body,
    path,
    label,
  },);
  if (!isJsonObject(parsed,)) {
    throw new SettingsInstallationError({
      operation: 'read',
      message: `The ${label} ${path} must contain a JSON object at the top level; nothing was changed.`,
    },);
  }
  return parsed;
}

/**
 Parses JSON text without copying its error text into the diagnostic.

 @param text - document text as read

 @param path - path named in a refusal

 @param label - short description of the document

 @returns the parsed value

 @throws SettingsInstallationError when the text is not valid JSON
 */
function parseJsonValue({
  text,
  path,
  label,
}: {
  readonly text: string;
  readonly path: string;
  readonly label: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    /**
     Diagnostic wording chosen without copying parse-error text.
     */
    const reason = Error.isError(error,)
      ? 'is not valid JSON'
      : 'could not be parsed as JSON';
    throw new SettingsInstallationError({
      operation: 'read',
      message: `The ${label} ${path} ${reason}; nothing was changed.`,
    },);
  }
}

/**
 Reads the layout of an existing JSON document.

 @param text - document text

 @returns the indentation, line ending, final newline, and byte-order mark to keep

 @example
 ```ts
 const format = jsonFormatOf({ text: '{}\n' });
 ```
 */
export function jsonFormatOf({ text, }: { readonly text: string; },): JsonFormat {
  /**
   Whether the document starts with a byte-order mark.
   */
  const bom = text.startsWith(BYTE_ORDER_MARK,);
  /**
   Document text without a leading byte-order mark.
   */
  const body = bom
    ? text.slice(BYTE_ORDER_MARK.length,)
    : text;
  /**
   Line ending used by the document.
   */
  const lineEnding = body.includes('\r\n',)
    ? '\r\n'
    : DEFAULT_LINE_ENDING;
  /**
   Whether the document ends with a newline.
   */
  const trailingNewline = body.endsWith('\n',);
  /**
   Indentation detected from the first indented line.
   */
  const indent = indentOf({ text: body, },);
  return {
    bom,
    indent,
    lineEnding,
    trailingNewline,
  };
}

/**
 Finds the indentation of the first indented line in a JSON document.

 @param text - document text without a byte-order mark

 @returns the detected indentation or two spaces for compact documents
 */
function indentOf({ text, }: { readonly text: string; },): string {
  for (const line of text.split('\n',)) {
    if (line.length === 0) {
      continue;
    }
    if (line.startsWith('\t',)) {
      if (line.trim()
        .length
        > 0) {
        return '\t';
      }
      continue;
    }
    /**
     Count of leading indentation spaces.
     */
    let spaces = 0;
    while ((spaces < line.length) && (line[spaces] === ' ')) {
      spaces += 1;
    }
    if ((spaces > 0) && (spaces < line.length)
      && (line[spaces] !== '\r')) {
      return ' '.repeat(spaces,);
    }
  }
  return DEFAULT_INDENT;
}

/**
 Writes a JSON value using the supplied layout.

 @param value - JSON value to encode

 @param format - layout to preserve

 @returns the complete document text

 @throws SettingsInstallationError when the value cannot be encoded

 @example
 ```ts
 const text = jsonTextOf({ value: { packages: [] }, format: DEFAULT_JSON_FORMAT });
 ```
 */
export function jsonTextOf({
  value,
  format,
}: {
  readonly value: unknown;
  readonly format: JsonFormat;
},): string {
  /**
   Encoded JSON body with the default line ending.
   */
  const serialized = JSON.stringify(
    value,
    null,
    format.indent,
  );
  if (serialized === undefined) {
    throw new SettingsInstallationError({
      operation: 'write',
      message: 'The settings value could not be encoded as JSON; nothing was changed.',
    },);
  }
  /**
   Encoded JSON body using the recorded line ending.
   */
  const body = format.lineEnding === DEFAULT_LINE_ENDING
    ? serialized
    : serialized.split('\n',)
      .join(format.lineEnding,);
  /**
   Document prefix according to the byte-order mark setting.
   */
  const prefix = format.bom
    ? BYTE_ORDER_MARK
    : '';
  /**
   Document suffix according to the trailing newline setting.
   */
  const suffix = format.trailingNewline
    ? format.lineEnding
    : '';
  return `${prefix}${body}${suffix}`;
}

//endregion Parsing and formatting
