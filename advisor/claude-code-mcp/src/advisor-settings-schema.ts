/**
 Valibot schemas for the Claude Code advisor settings values.

 @module
 */

import * as v from 'valibot';

import {
  isNonEmptyModelName,
} from './advisor-settings-values.ts';

//region Schemas

/**
 Schema for the boolean `enabled` key.
 */
export const EnabledSchema: v.GenericSchema<boolean> = v.boolean();

/**
 Schema for one reviewer model name, refusing empty and blank text.
 */
const ModelNameSchema: v.GenericSchema<string> = v.pipe(
  v.string(),
  v.check(
    function notBlank(value: string,): boolean {
      return isNonEmptyModelName(value,);
    },
    'must not be empty',
  ),
);

/**
 Schema for the ordered reviewer model list, refusing an empty list.
 */
export const ReviewerModelsSchema: v.GenericSchema<readonly string[]> = v.pipe(
  v.array(ModelNameSchema,),
  v.minLength(
    1,
    'must hold at least one reviewer model',
  ),
);

//endregion Schemas
