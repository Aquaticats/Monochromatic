/**
 The catalog rows, read out of what the installed Pi says and shaped the
 way the facts table serves them.

 This module decides nothing about membership: the caller hands in the ids the
 table carries, so a row Pi adds is reported and left out, and a row Pi drops
 fails the build with a line naming it. What Pi cannot answer (a row declaring
 image input with no image limits, a number that is not a positive integer) also
 fails here, because the table would otherwise carry a fact nobody stated. @module
 */

import {
  QWEN_TOKEN_PLAN_CATALOG_ROWS,
  type QwenTokenPlanCatalogRow,
} from '../model-facts.catalog-rows.ts';
import type {
  QwenTokenPlanCatalogFactsFromPi,
} from '../model-facts.ts';
import {
  QwenCatalogRowDroppedError,
} from './catalog-facts-errors.ts';
import {
  catalogFactsOf,
} from './catalog-field-reads.ts';

export {
  QwenCatalogRowDroppedError,
  QwenCatalogRowShapeError,
} from './catalog-facts-errors.ts';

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

//endregion Types





//region Public API

/**
 The facts the table takes from the installed catalog, keyed by the id the table
 names them under, plus the ids Pi carries that the table leaves out.

 The ids come from the caller (the table's own list by default), never from the
 catalog, so an id Pi adds is reported in `ignoredIds` and never picked up.

 @param catalogRows - the row table the installed Pi's Qwen catalog exports

 @param rows - the ids the table carries, with their effort maps

 @returns the rows' facts in table order and the ids left out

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
