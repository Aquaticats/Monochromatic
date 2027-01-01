/**
 Model facts vocabulary for the Qwen Token Plan individual route: the kind and
 wire-compat pins one model earns, the facts row shape the curated table
 carries, and the resolved shape a harness projection copies straight. Pi's
 schema defaults live here too, as the last fallback of the mapping.
 @module
 */

import type { QwenTokenPlanEffortsDict, } from './thinking-level-map.ts';

//region Public API

/**
 Model kind one listing id earns: chat and router ids answer chat
 completions, the remaining kinds are the dedicated media endpoints that never
 serve as chat (`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`
 question 3).
 */
export type QwenTokenPlanModelKind =
  'chat' | 'router' | 'image' | 'video' | 'tts' | 'asr' | 'realtime';

/**
 Id name markers that classify an id this facts table does not know as media:
 the marker words the Token Plan capability labels use, so a media id arriving
 between refreshes is skipped rather than served as chat. Matched against the
 lowercased id as whole hyphen-delimited tokens.
 */
export const QWEN_TOKEN_PLAN_MEDIA_NAME_MARKERS = [
  'image',
  'video',
  'audio',
  'tts',
  'asr',
  'realtime',
] as const;

/**
 Input modality one model earns: text always, image when the facts row marks
 the model vision-capable.
 */
export type QwenTokenPlanModelInput = 'text' | 'image';

/**
 Resize options one image-input row pins, mirrored field for field from
 `@earendil-works/pi-ai` `providers/model-schema.ts` `ModelImageResizeOptionsSchema`,
 so a value read out of Pi's catalog copies straight back into a Pi model.
 Any field Pi omits stays absent rather than guessed.
 */
export type QwenTokenPlanImageResizeOptions = {
  readonly maxWidth?: number;
  readonly maxHeight?: number;
  readonly maxBytes?: number;
  readonly jpegQuality?: number;
};

/**
 One model's image-input limits, mirrored from Pi's
 `ModelImageInputLimitsSchema`: the resize block plus the per-message and
 per-request counts Pi's schema allows.
 */
export type QwenTokenPlanImageInputLimits = {
  readonly resize?: QwenTokenPlanImageResizeOptions;
  readonly maxPerMessage?: number;
  readonly maxPerRequest?: number;
};

/**
 The input limits one row pins, mirrored from Pi's `ModelInputLimitsSchema`.
 Both harness projections copy it only where the row names image input, so a
 text-only row carries no block at all.
 */
export type QwenTokenPlanModelInputLimits = {
  readonly maxRequestBytes?: number;
  readonly images?: QwenTokenPlanImageInputLimits;
};

/**
 Wire-compat pins copied verbatim by both harness projections: the pins all 13
 rows of the installed `@earendil-works/pi-ai` 1.10.0 catalog carry
 (`dist/providers/data/qwen-token-plan-individual.json`), so an overlapping
 model dispatches identically to the builtin. `supportsReasoningEffort` is true
 exactly when the model offers efforts. The key order matches the builtin rows'
 `compat` blocks byte for byte.

 No `supportsDeveloperRole` pin is here. The rows the plugin's first pinned
 table recorded (`package/pi-plugin/qwen-token-plan-individual/src/`
 `builtin-catalog.fixture.json`, pi-ai 1.5.2) carried one set to `false`, and
 every row since 1.8.0's carries none, so
 `dist/api/openai-completions.js:1284` resolves the role from
 `detectCompat`'s answer for the route (`:1232`: false for a host that is not
 OpenAI's). A pin Pi has withdrawn would be this table's own decision, not a
 copy of Pi's.

 `thinkingTokenBudgetField` names the request field Pi caps reasoning tokens
 with. Since 1.10.0 Pi pins it on exactly the rows that offer no efforts, whose
 thinking has no other dial.
 */
export type QwenTokenPlanCompatPins = {
  readonly thinkingFormat: 'qwen';
  readonly supportsStore: false;
  readonly supportsStrictMode: true;
  readonly supportsReasoningEffort: boolean;
  readonly thinkingTokenBudgetField?: 'thinking_budget';
};

/**
 Wire-compat pins for a model that offers efforts, keyed exactly as the
 builtin catalog rows carry them so a projection copy stays byte-identical.
 */
export const QWEN_TOKEN_PLAN_COMPAT_PINS_WITH_EFFORTS: QwenTokenPlanCompatPins = {
  supportsStrictMode: true,
  thinkingFormat: 'qwen',
  supportsStore: false,
  supportsReasoningEffort: true,
};

/**
 Wire-compat pins for a model with no selectable efforts: identical to the
 builtin's pins for `qwen3.6-flash`, `qwen3.7-max`, and `qwen3.7-plus`, and what
 an id inheriting from older siblings with no efforts is served with.
 An id with neither a facts row nor a sibling omits the budget field.
 */
export const QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS: QwenTokenPlanCompatPins = {
  supportsStrictMode: true,
  thinkingFormat: 'qwen',
  supportsStore: false,
  supportsReasoningEffort: false,
  thinkingTokenBudgetField: 'thinking_budget',
};

/**
 One curated facts row: identity, the kind that decides serviceability, and
 the capabilities the table documents for the id. Optional fields stay absent
 rather than guessed, so the sibling walk can tell "unknown" from "known".
 `imageInputLimits` is present exactly where the row names image input.
 */
export type QwenTokenPlanModelFacts = {
  readonly id: string;
  readonly name: string;
  readonly kind: QwenTokenPlanModelKind;
  readonly contextWindow?: number;
  readonly maxTokens?: number;
  readonly input: readonly QwenTokenPlanModelInput[];
  readonly reasoning: boolean;
  readonly efforts?: QwenTokenPlanEffortsDict;
  readonly imageInputLimits?: QwenTokenPlanModelInputLimits;
  readonly compat: QwenTokenPlanCompatPins;
};

/**
 Facts with every fallback already applied: `contextWindow`, `maxTokens`,
 `input`, `efforts`, and `name` all decided, so each harness projection is a
 straight copy. `efforts` stays absent exactly for the two states that offer no
 selector (non-reasoning, and reasoning with no selectable efforts), which
 `reasoning` tells apart.
 */
export type QwenTokenPlanResolvedModelFacts = {
  readonly id: string;
  readonly name: string;
  readonly kind: QwenTokenPlanModelKind;
  readonly contextWindow: number;
  readonly maxTokens: number;
  readonly input: readonly QwenTokenPlanModelInput[];
  readonly reasoning: boolean;
  readonly efforts?: QwenTokenPlanEffortsDict;
  readonly imageInputLimits?: QwenTokenPlanModelInputLimits;
  readonly compat: QwenTokenPlanCompatPins;
};

/**
 One catalog row as the generated file carries it: the facts the installed
 Pi's own Qwen catalog owns, with no effort map and no compat pins, because Pi's
 catalog states neither in the shape the table serves.
 */
export type QwenTokenPlanCatalogFactsFromPi = {
  readonly name: string;
  readonly contextWindow: number;
  readonly maxTokens: number;
  readonly input: readonly QwenTokenPlanModelInput[];
  readonly reasoning: boolean;
  readonly imageInputLimits?: QwenTokenPlanModelInputLimits;
};

/**
 One generated row: the facts the installed Pi states for a table id, under the
 id the table names them by.
 */
export type QwenTokenPlanCatalogRowFacts = QwenTokenPlanCatalogFactsFromPi & {
  readonly id: string;
};

//endregion Public API
