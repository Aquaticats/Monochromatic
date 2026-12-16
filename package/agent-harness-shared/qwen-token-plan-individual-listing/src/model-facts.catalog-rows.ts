/**
 The table's own catalog ids, in the order the table lists them, each
 with the effort selector it offers.

 Membership and effort maps are the table's, not Pi's: the ids decide which
 rows the build step reads out of the installed Pi's Qwen catalog
 (`QWEN_TOKEN_PLAN_CATALOG_ROWS` is where that read starts), and a row Pi adds
 is never picked up because no id here names it. The effort maps stay typed
 because `OLR` reaches limits, not selectors
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "Four answers of 2026-11-30 at about 07:50 on typed limits").

 A typed map is still a claim about Pi, so the plugin's pinned-table tripwire
 compares it: `deepseek-v4-flash-0731` and `deepseek-v4-pro-0813` gained
 `low: 'low'` on 2026-12-04 because every row of the installed
 `@earendil-works/pi-ai` 1.8.0 catalog maps `low` to `low` for them
 (`dist/providers/data/qwen-token-plan-individual.json`), and the table's
 earlier maps sent the level as unsupported. The DeepSeek rows and the two
 `qwen3.8` rows gained `off: null`, "supported, send nothing", on 2026-12-15,
 because `@earendil-works/pi-ai` 1.10.0 no longer marks `off` as unsupported
 for them. The two GLM rows still name no `off`, as Pi's do. @module
 */

import type { QwenTokenPlanEffortsDict, } from './thinking-level-map.ts';

//region Public API

/**
 One id the table takes its limits from the installed Pi for, and the efforts
 the table types beside them.

 @example
 ```ts
 const row: QwenTokenPlanCatalogRow = { id: 'qwen3.8-max', efforts: { low: 'low', }, };
 ```
 */
export type QwenTokenPlanCatalogRow = {
  readonly id: string;
  readonly efforts?: QwenTokenPlanEffortsDict;
};

/**
 The catalog ids the facts table carries, in table order: the ten rows pi-ai
 1.5.2 shipped when the table was written, then the two sibling-catalog rows,
 then `qwen4-max`. `qwen4-max-preview` is not here: the table carries it as one typed row
 that cites its audit, because no catalog row names it.

 `qwen4-max` was kept out until the owner said otherwise, and the owner did on
 2026-12-15, choosing "Use qwen4-max (Recommended)" for the review pool
 (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
 "The review pool runs qwen4-max").
 */
export const QWEN_TOKEN_PLAN_CATALOG_ROWS: readonly QwenTokenPlanCatalogRow[] = [
  {
    id: 'qwen3.8-max',
    efforts: {
      off: null,
      low: 'low',
      medium: 'medium',
      xhigh: 'xhigh',
    },
  },
  {
    id: 'qwen3.8-flash',
    efforts: {
      off: null,
      low: 'low',
      medium: 'medium',
      xhigh: 'xhigh',
    },
  },
  {
    id: 'qwen3.7-max',
  },
  {
    id: 'qwen3.7-plus',
  },
  {
    id: 'qwen3.6-flash',
  },
  {
    id: 'glm-5.2',
    efforts: {
      high: 'high',
      max: 'max',
    },
  },
  {
    id: 'glm-5.3',
    efforts: {
      low: 'low',
      high: 'high',
      max: 'max',
    },
  },
  {
    id: 'deepseek-v4-flash-0731',
    efforts: {
      off: null,
      low: 'low',
      high: 'high',
      max: 'max',
    },
  },
  {
    id: 'deepseek-v4-pro',
    efforts: {
      off: null,
      high: 'high',
      max: 'max',
    },
  },
  {
    id: 'deepseek-v4-pro-0813',
    efforts: {
      off: null,
      low: 'low',
      high: 'high',
      max: 'max',
    },
  },
  {
    id: 'deepseek-v4.1-flash',
    efforts: {
      off: null,
      low: 'low',
      high: 'high',
      max: 'max',
    },
  },
  {
    id: 'deepseek-v4.1-flash-1017',
    efforts: {
      off: null,
      low: 'low',
      high: 'high',
      max: 'max',
    },
  },
  {
    id: 'qwen4-max',
    efforts: {
      off: 'none',
      low: 'low',
      high: 'high',
      xhigh: 'xhigh',
    },
  },
];

//endregion Public API
