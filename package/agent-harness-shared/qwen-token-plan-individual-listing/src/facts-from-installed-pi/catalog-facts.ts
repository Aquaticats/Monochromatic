/**
 The twelve catalog rows, read out of what the installed Pi says and shaped the
 way the facts table serves them.

 This module decides nothing about membership: the caller hands in the ids the
 table carries, so a row Pi adds is reported and left out, and a row Pi drops
 fails the build with a line naming it. What Pi cannot answer (a row declaring
 image input with no image limits, a number that is not a positive integer) also
 fails here, because the table would otherwise carry a fact nobody stated. @module
 */

import { isRecord, } from '../is-record.ts';
import {
  QWEN_TOKEN_PLAN_CATALOG_ROWS,
  type QwenTokenPlanCatalogRow,
} from '../model-facts.catalog-rows.ts';
import type {
  QwenTokenPlanCatalogFactsFromPi,
  QwenTokenPlanImageInputLimits,
  QwenTokenPlanImageResizeOptions,
  QwenTokenPlanModelInput,
  QwenTokenPlanModelInputLimits,
} from '../model-facts.ts';

//region Types

/**
 What one read of the installed catalog produced: the rows the table takes, in
 table order, and the ids Pi carries that the table leaves out.

 @example
 ```ts
 const { facts, ignoredIds } = readQwenCatalogFacts({ catalogRows });
 ```
 */
export type QwenCatalogFactsRead = {
  readonly facts: Readonly<Record<string, QwenTokenPlanCatalogFactsFromPi>>;
  readonly ignoredIds: readonly string[];
};

/**
 The installed Pi carries no row for an id the table names.

 A dropped row changes which models the route serves, and what that means for
 membership was never measured
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The Qwen facts table of thirteen rows"), so the build stops rather than
 deciding it.
 */
export class QwenCatalogRowDroppedError extends Error {
  /**
   Build one dropped-row failure.

   @param id - the catalog id Pi no longer carries
   */
  constructor(id: string,) {
    super(
      `the installed Pi's Qwen catalog carries no row for ${id}; the table takes its twelve rows from that catalog, and a dropped row needs the owner's decision before the table can lose it`,
    );
    this.name = 'QwenCatalogRowDroppedError';
  }
}

/**
 A catalog row does not state a fact this read can copy: a missing or
 non-numeric window, an input kind the vocabulary does not have, or image input
 without the image limits every image row of the catalog carries.
 */
export class QwenCatalogRowShapeError extends Error {
  /**
   Build one row-shape failure.

   @param id - the catalog id whose row does not fit

   @param detail - what the row states instead, said after the id
   */
  constructor(
    id: string,
    detail: string,
  ) {
    super(
      `the installed Pi's row for ${id} ${detail}; the build copies Pi's own facts and states none of them itself`,
    );
    this.name = 'QwenCatalogRowShapeError';
  }
}

//endregion Types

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
 */
function catalogFactsOf({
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

//region Public API

/**
 The facts the table takes from the installed catalog, keyed by the id the table
 names them under, plus the ids Pi carries that the table leaves out.

 The ids come from the caller (the table's own list by default), never from the
 catalog, so an id Pi adds is reported in `ignoredIds` and never picked up.

 @param catalogRows - the row table the installed Pi's Qwen catalog exports

 @param rows - the ids the table carries, with their effort maps

 @returns the twelve rows' facts in table order and the ids left out

 @throws QwenCatalogRowDroppedError when Pi carries no row for an id the table names

 @throws QwenCatalogRowShapeError when a row does not state a fact the table needs

 @example
 ```ts
 const { facts, ignoredIds } = readQwenCatalogFacts({ catalogRows });
 ```
 */
export function readQwenCatalogFacts({
  catalogRows,
  rows = QWEN_TOKEN_PLAN_CATALOG_ROWS,
}: {
  readonly catalogRows: Readonly<Record<string, unknown>>;
  readonly rows?: readonly QwenTokenPlanCatalogRow[];
}): QwenCatalogFactsRead {
  /**
   Facts collected in the table's own order, which is the order the table lists.
   */
  const facts: Record<string, QwenTokenPlanCatalogFactsFromPi> = {};
  /**
   Ids the table names, so the report can say which catalog rows it left out.
   */
  const wantedIds = new Set<string>();
  for (const row of rows) {
    wantedIds.add(row.id,);
    if (!Object.hasOwn(
      catalogRows,
      row.id,
    )) {
      throw new QwenCatalogRowDroppedError(row.id,);
    }
    facts[row.id] = catalogFactsOf({
      id: row.id,
      catalogRow: catalogRows[row.id],
    },);
  }
  return {
    facts,
    ignoredIds: Object.keys(catalogRows,)
      .filter(function unwanted(id,) {
        return !wantedIds.has(id);
      },),
  };
}

//endregion Public API
