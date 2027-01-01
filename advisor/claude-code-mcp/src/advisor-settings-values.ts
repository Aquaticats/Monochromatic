/**
 Value inspection and JSONC decoding helpers for advisor settings.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  jsoncGetValue,
  parseJsonc,
  type StringJsonc,
} from '@monochromatic-dev/jsonc-edit-core-ts/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  DEFAULT_ADVISOR_SETTINGS,
  settingsLogger,
  VALID_SETTINGS_TEXT,
} from './advisor-settings-constants.ts';
import { settingsFailure, } from './advisor-settings-error.ts';
import type { AdvisorSettings, } from './advisor-settings-types.ts';

//region Value inspection

/**
 Name a value's shape in plain words for a diagnostic.

 @param value - value found where the settings file expected another shape

 @returns plain description of the value

 @example
 ```ts
 describeValue(['fable']); // 'an array'
 ```
 */
export function describeValue(value: unknown,): string {
  if (value === null)
    return 'null';
  if (Array.isArray(value,))
    return 'an array';
  if ((typeof value) === 'string')
    return `the text ${JSON.stringify(value,)}`;
  if ((typeof value) === 'number')
    return `the number ${String(value,)}`;
  if ((typeof value) === 'boolean')
    return `the value ${String(value,)}`;
  if ((typeof value) === 'object')
    return 'an object';
  return typeof value;
}

/**
 Whether a model entry is a string with some non-space text.

 @param value - candidate reviewer model entry

 @returns whether the entry is a non-empty model name

 @example
 ```ts
 isNonEmptyModelName('fable'); // true
 ```
 */
export function isNonEmptyModelName(value: unknown,): value is string {
  if ((typeof value) !== 'string')
    return false;
  /**
   Entry text without surrounding spaces.
   */
  const trimmed = value.trim();
  return trimmed.length > 0;
}

/**
 Whether a decoded value is a plain settings object.

 @param value - decoded JSONC value

 @returns whether key-wise reading is possible

 @example
 ```ts
 isSettingsObject({ enabled: true }); // true
 ```
 */
export function isSettingsObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether a decoded value is an array of unknown entries.

 @param value - decoded JSONC value

 @returns whether element indexing is possible

 @example
 ```ts
 isUnknownArray(['fable']); // true
 ```
 */
export function isUnknownArray(value: unknown,): value is readonly unknown[] {
  return Array.isArray(value,);
}

/**
 Whether a filesystem failure reports a missing path.

 @param error - caught read failure

 @returns whether the operating system reported `ENOENT`

 @example
 ```ts
 isMissingFileError(Object.assign(new Error('gone'), { code: 'ENOENT' })); // true
 ```
 */
export function isMissingFileError(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

//endregion Value inspection

//region Defaults and decoding

/**
 Return fresh default settings so no caller shares the default model list.

 @returns settings with every key resolved to its default

 @example
 ```ts
 defaultAdvisorSettings(); // { enabled: true, reviewerModels: ['fable', 'opus'] }
 ```
 */
export function defaultAdvisorSettings(): AdvisorSettings {
  return {
    enabled: DEFAULT_ADVISOR_SETTINGS.enabled,
    reviewerModels: [...DEFAULT_ADVISOR_SETTINGS.reviewerModels,],
  };
}

/**
 Decode settings text through the JSONC parser, naming the file on failure.

 @param filePath - path named in diagnostics

 @param source - raw settings file contents

 @returns decoded value before shape validation

 @throws {@link AdvisorSettingsError} when the text does not parse as JSONC

 @example
 ```ts
 decodeSettingsJsonc({ filePath, source: '{ "enabled": true }' });
 ```
 */
export function decodeSettingsJsonc(
  {
    filePath,
    source,
  }: {
    readonly filePath: string;
    readonly source: string;
  },
): unknown {
  /**
   Function-scoped logger naming this parse boundary.
   */
  const l = tagged({
    tag: decodeSettingsJsonc.name,
    l: settingsLogger,
  },);
  try {
    /**
     Parsed comment-preserving document owned by jsonc-edit.
     */
    const document = parseJsonc({
      // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- settings file text crosses the compile-time StringJsonc brand at the parser boundary, where parseJsonc validates the whole document.
      source: source as StringJsonc,
    },);
    return jsoncGetValue({
      state: { root: document, },
      path: [],
    },);
  }
  catch (error) {
    /**
     Failure text from the JSONC parser.
     */
    const failure = caughtValueText(error,);
    l.warn(`could not parse settings file ${filePath}: ${failure}`,);
    return settingsFailure({
      filePath,
      problem: `could not be parsed as JSON with comments and trailing commas (${failure})`,
      validValues: VALID_SETTINGS_TEXT,
      cause: error,
    },);
  }
}

//endregion Defaults and decoding
