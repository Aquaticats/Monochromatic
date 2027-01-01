/**
 Parsing and validation for the Claude Code advisor settings file.

 @module
 */

import * as v from 'valibot';

import {
  DEFAULT_ADVISOR_SETTINGS,
  SETTINGS_KEY_SET,
  VALID_ENABLED_TEXT,
  VALID_KEYS_TEXT,
  VALID_MODELS_TEXT,
  VALID_SETTINGS_TEXT,
} from './advisor-settings-constants.ts';
import { settingsFailure, } from './advisor-settings-error.ts';
import {
  EnabledSchema,
  ReviewerModelsSchema,
} from './advisor-settings-schema.ts';
import type { AdvisorSettings, } from './advisor-settings-types.ts';
import {
  decodeSettingsJsonc,
  describeValue,
  isNonEmptyModelName,
  isSettingsObject,
  isUnknownArray,
} from './advisor-settings-values.ts';

//region Field validation

/**
 Read and validate the present `enabled` key.

 @param filePath - settings file path named in diagnostics

 @param decoded - settings object being validated

 @returns configured enabled flag or the default when absent

 @throws {@link AdvisorSettingsError} when the present value is not a boolean

 @example
 ```ts
 readEnabledSetting({ filePath, decoded: { enabled: false } }); // false
 ```
 */
function readEnabledSetting(
  {
    filePath,
    decoded,
  }: {
    readonly filePath: string;
    readonly decoded: Readonly<Record<string, unknown>>;
  },
): boolean {
  if (!('enabled' in decoded))
    return DEFAULT_ADVISOR_SETTINGS.enabled;
  /**
   Parse outcome for the present `enabled` value.
   */
  const enabledResult = v.safeParse(
    EnabledSchema,
    decoded.enabled,
  );
  if (!enabledResult.success) {
    settingsFailure({
      filePath,
      key: 'enabled',
      problem: `must be ${VALID_ENABLED_TEXT}, but found ${describeValue(decoded.enabled,)}`,
      validValues: VALID_ENABLED_TEXT,
    },);
  }
  return enabledResult.output;
}

/**
 Read and validate the present `reviewerModels` key.

 @param filePath - settings file path named in diagnostics

 @param decoded - settings object being validated

 @returns configured model list or the default when absent

 @throws {@link AdvisorSettingsError} when the present value is not a non-empty list of non-empty strings

 @example
 ```ts
 readReviewerModelsSetting({ filePath, decoded: { reviewerModels: ['opus'] } });
 ```
 */
function readReviewerModelsSetting(
  {
    filePath,
    decoded,
  }: {
    readonly filePath: string;
    readonly decoded: Readonly<Record<string, unknown>>;
  },
): readonly string[] {
  if (!('reviewerModels' in decoded))
    return DEFAULT_ADVISOR_SETTINGS.reviewerModels;
  /**
   Raw reviewer model value being diagnosed.
   */
  const rawModels = decoded.reviewerModels;
  /**
   Parse outcome for the present `reviewerModels` value.
   */
  const modelsResult = v.safeParse(
    ReviewerModelsSchema,
    rawModels,
  );
  if (!modelsResult.success) {
    if (!isUnknownArray(rawModels,)) {
      settingsFailure({
        filePath,
        key: 'reviewerModels',
        problem: `must be an ordered list of one or more non-empty model names, but found ${describeValue(rawModels,)}`,
        validValues: VALID_MODELS_TEXT,
      },);
    }
    if (rawModels.length === 0) {
      settingsFailure({
        filePath,
        key: 'reviewerModels',
        problem: 'must hold at least one reviewer model, but the list is empty',
        validValues: VALID_MODELS_TEXT,
      },);
    }
    /**
     Position of the first entry that is not a non-empty string.
     */
    const badIndex = rawModels.findIndex(function isBadEntry(entry: unknown,): boolean {
      return !isNonEmptyModelName(entry,);
    },);
    /**
     Raw offending entry when an index was found.
     */
    const badEntry = badIndex === (-1) ? undefined : rawModels[badIndex];
    settingsFailure({
      filePath,
      key: `reviewerModels[${String(badIndex,)}]`,
      problem: `must be a non-empty model name, but found ${describeValue(badEntry,)}`,
      validValues: 'non-empty model names such as "fable" or "opus"',
    },);
  }
  return Object.freeze([...modelsResult.output,],);
}

//endregion Field validation

//region Parsing

/**
 Parse and validate settings JSONC text.

 @param filePath - path named in diagnostics

 @param source - raw settings file contents

 @returns validated settings with defaults for absent keys

 @throws {@link AdvisorSettingsError} when the text does not parse, names an unknown key, or holds a defaultless invalid value

 @example
 ```ts
 parseAdvisorSettings({ filePath: '/home/owner/.config/monochromatic-dev/advisor/claude-code.jsonc', source: '{ "enabled": false }' });
 ```
 */
export function parseAdvisorSettings(
  {
    filePath,
    source,
  }: {
    readonly filePath: string;
    readonly source: string;
  },
): AdvisorSettings {
  /**
   Decoded JSONC value before shape validation.
   */
  const decoded = decodeSettingsJsonc({
    filePath,
    source,
  },);

  if (!isSettingsObject(decoded,)) {
    settingsFailure({
      filePath,
      problem: `must hold one settings object, but found ${describeValue(decoded,)}`,
      validValues: VALID_SETTINGS_TEXT,
    },);
  }

  /**
   Keys the file carries that this server would otherwise silently ignore.
   */
  const unknownKeys = Object.keys(decoded,)
    .filter(function isUnknownKey(key: string,): boolean {
      return !SETTINGS_KEY_SET.has(key,);
    },);
  if (unknownKeys.length > 0) {
    /**
     First unknown key named in the error subject.
     */
    const [firstUnknownKey,] = unknownKeys;
    /**
     Unknown keys after the first, named beside it.
     */
    const extraUnknownKeys = unknownKeys.slice(1,);
    /**
     Quoted names of the extra unknown keys.
     */
    const quotedExtraKeys = extraUnknownKeys.map(function quoteKey(key: string,): string {
      return JSON.stringify(key,);
    },);
    /**
     Clause naming any extra unknown keys.
     */
    const extraKeysClause = extraUnknownKeys.length === 0 ? '' : ` (also unknown: ${quotedExtraKeys.join(', ',)})`;
    settingsFailure({
      ...(firstUnknownKey === undefined ? {} : { key: firstUnknownKey, }),
      filePath,
      problem: `is not a settings key this server uses${extraKeysClause}`,
      validValues: `keys ${VALID_KEYS_TEXT}; remove or rename the unknown key`,
    },);
  }

  return {
    enabled: readEnabledSetting({
      filePath,
      decoded,
    },),
    reviewerModels: readReviewerModelsSetting({
      filePath,
      decoded,
    },),
  };
}

//endregion Parsing
