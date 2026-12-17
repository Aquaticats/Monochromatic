/**
 The field reads one installed Pi Qwen catalog row goes through: text, whole
 numbers, booleans, input kinds, and the image-input limits block, each checked
 against the shape the facts table copies, then assembles the facts one row
states. @module
 */

import { isRecord, } from '../is-record.ts';
import type {
  QwenTokenPlanCatalogFactsFromPi,
  QwenTokenPlanImageInputLimits,
  QwenTokenPlanImageResizeOptions,
  QwenTokenPlanModelInput,
  QwenTokenPlanModelInputLimits,
} from '../model-facts.ts';
import {
  QwenCatalogRowShapeError,
} from './catalog-facts-errors.ts';

//region Field reads

/**
 One field of a catalog row as plain text.

 @param id - catalog id the row belongs to, for the failure line

 @param field - field name the row carries

 @param value - value the row stated

 @returns the text the row stated

 @throws QwenCatalogRowShapeError when the value is not a non-empty string
 */
function textField({
  id,
  field,
  value,
}: {
  readonly id: string;
  readonly field: string;
  readonly value: unknown;
}): string {
  if (((typeof value) !== 'string') || (value.length === 0)) {
    throw new QwenCatalogRowShapeError(
      id,
      `states no ${field} (got ${String(value,)})`,
    );
  }
  return value;
}

/**
 One field of a catalog row as a positive whole number: every number this table
 copies is a token count, so zero and fractions describe none of them.

 @param id - catalog id the row belongs to, for the failure line

 @param field - field name the row carries

 @param value - value the row stated

 @returns the number the row stated

 @throws QwenCatalogRowShapeError when the value is not a positive integer
 */
function positiveIntegerField({
  id,
  field,
  value,
}: {
  readonly id: string;
  readonly field: string;
  readonly value: unknown;
}): number {
  if (
    ((typeof value) !== 'number') || (!Number.isInteger(value))
      || (value <= 0)
  ) {
    throw new QwenCatalogRowShapeError(
      id,
      `states no whole positive ${field} (got ${String(value,)})`,
    );
  }
  return value;
}

/**
 One field of a catalog row as a boolean flag.

 @param id - catalog id the row belongs to, for the failure line

 @param field - field name the row carries

 @param value - value the row stated

 @returns the flag the row stated

 @throws QwenCatalogRowShapeError when the value is not a boolean
 */
function booleanField({
  id,
  field,
  value,
}: {
  readonly id: string;
  readonly field: string;
  readonly value: unknown;
}): boolean {
  if ((typeof value) !== 'boolean') {
    throw new QwenCatalogRowShapeError(
      id,
      `states no boolean ${field} (got ${String(value,)})`,
    );
  }
  return value;
}

/**
 The input kinds a row states, narrowed to the vocabulary the table serves.

 @param id - catalog id the row belongs to, for the failure line

 @param value - `input` as the row stated it

 @returns the input kinds, text always first as Pi states them

 @throws QwenCatalogRowShapeError when a kind is outside the vocabulary
 */
function inputField({
  id,
  value,
}: {
  readonly id: string;
  readonly value: unknown;
}): readonly QwenTokenPlanModelInput[] {
  if ((!Array.isArray(value,)) || (value.length === 0)) {
    throw new QwenCatalogRowShapeError(
      id,
      `states no input kinds (got ${String(value,)})`,
    );
  }
  /**
   Kinds collected after each one is checked against the vocabulary.
   */
  const kinds: QwenTokenPlanModelInput[] = [];
  for (const kind of value as readonly unknown[]) {
    if ((kind !== 'text') && (kind !== 'image')) {
      throw new QwenCatalogRowShapeError(
        id,
        `states input kind ${String(kind,)}, which this table's vocabulary does not have`,
      );
    }
    kinds.push(kind,);
  }
  return kinds;
}

/**
 The resize block one image-input row states, field for field, so a value read
 here copies straight back into a Pi model.

 @param id - catalog id the row belongs to, for the failure line

 @param value - `images.resize` as the row stated it

 @returns the resize options the row stated

 @throws QwenCatalogRowShapeError when a stated field is not a positive integer
 */
function resizeField({
  id,
  value,
}: {
  readonly id: string;
  readonly value: unknown;
}): QwenTokenPlanImageResizeOptions {
  if (!isRecord(value,)) {
    throw new QwenCatalogRowShapeError(
      id,
      `states no image resize block (got ${String(value,)})`,
    );
  }
  /**
   Each resize field Pi's schema allows, read only where the row states one.
   */
  const resize: {
    maxWidth?: number;
    maxHeight?: number;
    maxBytes?: number;
    jpegQuality?: number;
  } = {};
  for (const field of [
    'maxWidth',
    'maxHeight',
    'maxBytes',
    'jpegQuality',
  ] as const) {
    /**
     Value the row stated for this resize field.
     */
    const stated = value[field];
    if (stated === undefined) {
      continue;
    }
    resize[field] = positiveIntegerField({
      id,
      field: `image resize ${field}`,
      value: stated,
    },);
  }
  return resize;
}

/**
 The image-input block one row states, field for field, including the
 per-message and per-request counts Pi's schema allows beside the resize block.

 @param id - catalog id the row belongs to, for the failure line

 @param value - `inputLimits` as the row stated it

 @returns the input limits the row stated

 @throws QwenCatalogRowShapeError when a stated field is not a positive integer
 */
function inputLimitsField({
  id,
  value,
}: {
  readonly id: string;
  readonly value: unknown;
}): QwenTokenPlanModelInputLimits {
  if (!isRecord(value,)) {
    throw new QwenCatalogRowShapeError(
      id,
      `states image input limits that are not an object (got ${String(value,)})`,
    );
  }
  /**
   The request-wide byte bound Pi's schema allows beside the image block.
   */
  const {maxRequestBytes} = value;
  /**
   The per-image block, which is where the resize numbers live.
   */
  const imagesStated = value.images;
  /**
   Image limits the row stated, or `undefined` when it stated no image block.
   */
  const images = imagesStated === undefined
    ? undefined
    : imageLimitsField({
      id,
      value: imagesStated,
    },);
  return {
    ...(maxRequestBytes === undefined
      ? {}
      : {
        maxRequestBytes: positiveIntegerField({
          id,
          field: 'maxRequestBytes',
          value: maxRequestBytes,
        },),
      }),
    ...(images === undefined ? {} : { images, }),
  };
}

/**
 The inner image block one row states: the resize options beside the per-message
 and per-request counts Pi's schema allows.

 @param id - catalog id the row belongs to, for the failure line

 @param value - `inputLimits.images` as the row stated it

 @returns the image block the row stated

 @throws QwenCatalogRowShapeError when a stated field is not a positive integer
 */
function imageLimitsField({
  id,
  value,
}: {
  readonly id: string;
  readonly value: unknown;
}): QwenTokenPlanImageInputLimits {
  if (!isRecord(value,)) {
    throw new QwenCatalogRowShapeError(
      id,
      `states image limits that are not an object (got ${String(value,)})`,
    );
  }
  /**
   Resize block the row stated, when it stated one.
   */
  const resizeStated = value.resize;
  /**
   Per-message image count the row stated, when it stated one.
   */
  const {maxPerMessage} = value;
  /**
   Per-request image count the row stated, when it stated one.
   */
  const {maxPerRequest} = value;
  return {
    ...(resizeStated === undefined
      ? {}
      : { resize: resizeField({
        id,
        value: resizeStated,
      },), }),
    ...(maxPerMessage === undefined
      ? {}
      : {
        maxPerMessage: positiveIntegerField({
          id,
          field: 'image maxPerMessage',
          value: maxPerMessage,
        },),
      }),
    ...(maxPerRequest === undefined
      ? {}
      : {
        maxPerRequest: positiveIntegerField({
          id,
          field: 'image maxPerRequest',
          value: maxPerRequest,
        },),
      }),
  };
}

//endregion Field reads

//region One row

/**
 The facts one catalog row states, in the shape the table serves them.

 @param id - catalog id the row belongs to

 @param catalogRow - the row the installed Pi carries for that id

 @returns the facts this row states

 @throws QwenCatalogRowShapeError when the row does not state a fact the table
 needs, image limits included for an image-input row

 @example
 ```ts
 const facts = catalogFactsOf({ id: 'qwen3.8-max', catalogRow });
 ```
 */
export function catalogFactsOf({
  id,
  catalogRow,
}: {
  readonly id: string;
  readonly catalogRow: unknown;
}): QwenTokenPlanCatalogFactsFromPi {
  if (!isRecord(catalogRow,)) {
    throw new QwenCatalogRowShapeError(
      id,
      `is not a row of named fields (got ${String(catalogRow,)})`,
    );
  }
  /**
   Input kinds the row states, which decide whether it must state image limits.
   */
  const input = inputField({
    id,
    value: catalogRow.input,
  },);
  /**
   Input limits the row states, or `undefined` for a row that states none.
   */
  const limitsStated = catalogRow.inputLimits;
  /**
   Input limits this row earns, read only where Pi stated them.
   */
  const imageInputLimits = limitsStated === undefined
    ? undefined
    : inputLimitsField({
      id,
      value: limitsStated,
    },);
  if (input.includes('image',) && (imageInputLimits === undefined)) {
    throw new QwenCatalogRowShapeError(
      id,
      'states image input and no image limits, and the projection copies Pi\'s limits rather than inventing them',
    );
  }
  return {
    name: textField({
      id,
      field: 'name',
      value: catalogRow.name,
    },),
    contextWindow: positiveIntegerField({
      id,
      field: 'contextWindow',
      value: catalogRow.contextWindow,
    },),
    maxTokens: positiveIntegerField({
      id,
      field: 'maxTokens',
      value: catalogRow.maxTokens,
    },),
    input,
    reasoning: booleanField({
      id,
      field: 'reasoning',
      value: catalogRow.reasoning,
    },),
    ...(imageInputLimits === undefined ? {} : { imageInputLimits, }),
  };
}

//endregion One row
