/**
 Curated facts table for the Qwen Token Plan individual route: one row per id
 the table knows, grouped by provenance. Membership comes from the live
 listing (`doc/planning/qwen-token-plan-individual-provider.md` section "Model
 facts table"). The catalog rows take their name, window, output cap,
 input kinds, reasoning flag and image-input limits from the file this package's
 build step writes out of the installed Pi; the id list, the effort maps and the
 compat pins stay typed here, and so does the one row no catalog carries.
 @module
 */

import {
  qwenTokenPlanCatalogFactsFromPi,
} from './generated/pi-owned-model-facts.generated.ts';
import { QWEN_TOKEN_PLAN_CATALOG_ROWS, } from './model-facts.catalog-rows.ts';
import {
  QWEN_TOKEN_PLAN_COMPAT_PINS_WITH_EFFORTS,
  QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS,
  type QwenTokenPlanCatalogFactsFromPi,
  type QwenTokenPlanModelFacts,
  type QwenTokenPlanModelInputLimits,
} from './model-facts.ts';

//region Catalog rows

/**
 One row assembled from the table's own id and efforts and the facts the
 installed Pi states for it.

 @param catalogFacts - generated facts keyed by table id

 @param id - the table id the generated facts are keyed by

 @param efforts - the effort selector the table types for this id, absent for a model that offers none

 @returns the facts row the table serves

 @throws Error when the generated facts carry no row for the id, which a build
 that wrote them would have failed over
 */
function catalogRowOf({
  catalogFacts,
  id,
  efforts,
}: {
  readonly catalogFacts: Readonly<Record<string, QwenTokenPlanCatalogFactsFromPi>>;
  readonly id: string;
  readonly efforts?: QwenTokenPlanModelFacts['efforts'];
}): QwenTokenPlanModelFacts {
  /**
   Facts the build step read out of the installed Pi for this id.
   */
  const fromPi = catalogFacts[id];
  if (fromPi === undefined) {
    throw new Error(
      `the generated Pi facts carry no row for ${id}; run \`pants --no-pantsd export-codegen //package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate\` to write them from the installed Pi`,
    );
  }
  return {
    id,
    name: fromPi.name,
    kind: 'chat',
    contextWindow: fromPi.contextWindow,
    maxTokens: fromPi.maxTokens,
    input: fromPi.input,
    reasoning: fromPi.reasoning,
    ...(efforts === undefined ? {} : { efforts, }),
    ...(fromPi.imageInputLimits === undefined
      ? {}
      : { imageInputLimits: fromPi.imageInputLimits, }),
    compat: efforts === undefined
      ? QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS
      : QWEN_TOKEN_PLAN_COMPAT_PINS_WITH_EFFORTS,
  };
}

//endregion Catalog rows

//region Documented row

/**
 Image-input limits the one documented row pins: the block every image-input
 row of the builtin catalog carries
 (`@earendil-works/pi-ai` 1.5.2 `dist/providers/data/qwen-token-plan-individual.json`,
 extracted 2026-11-11 into
 `src/test-fixtures/fixture.pi-ai-qwen-token-plan-individual-catalog.ts`).

 It is typed here because no catalog row names `qwen4-max-preview`, so the build
 step has no row to read it from, and `OLR` allows a number with no machine form
 to stay typed when a note cites it
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "Five numbers copied from documents that have no machine form").
 */
const DOCUMENTED_ROW_IMAGE_INPUT_LIMITS: QwenTokenPlanModelInputLimits = {
  images: {
    resize: {
      maxWidth: 2_000,
      maxHeight: 2_000,
      maxBytes: 4_718_592,
      jpegQuality: 80,
    },
  },
};

//endregion Documented row

//region Media rows

/**
 The seven media kind rows, in the order the audit lists the kinds. They never
 serve, carry no chat input and hold no token numbers, so the skip rule stays
 data driven and nothing is guessed from them. Kind labels come from
 `doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` question 3 and
 display names from the models.dev `alibaba-token-plan` slice where it carries
 the id (suggested names are marked at the row).
 */
const MEDIA_FACTS: readonly QwenTokenPlanModelFacts[] = [
  {
    id: 'wan2.7-image',
    name: 'Wan2.7 Image',
    kind: 'image',
    input: [],
    reasoning: false,
    compat: QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS,
  },
  {
    id: 'wan2.7-image-pro',
    name: 'Wan2.7 Image Pro',
    kind: 'image',
    input: [],
    reasoning: false,
    compat: QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS,
  },
  {
    // Suggested name: the models.dev slice carries no row for this id.
    id: 'wan3.0-video',
    name: 'Wan3.0 Video',
    kind: 'video',
    input: [],
    reasoning: false,
    compat: QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS,
  },
  {
    id: 'qwen-image-3.0-pro',
    name: 'Qwen-Image-3.0-Pro',
    kind: 'image',
    input: [],
    reasoning: false,
    compat: QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS,
  },
  {
    // Suggested name from the models.dev row for `qwen-audio-3.0-asr-flash`.
    id: 'qwen-audio-3.0-tts-plus',
    name: 'Qwen-Audio-3.0-TTS Plus',
    kind: 'tts',
    input: [],
    reasoning: false,
    compat: QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS,
  },
  {
    id: 'qwen-audio-3.0-asr-flash',
    name: 'Qwen-Audio-3.0-ASR Flash',
    kind: 'asr',
    input: [],
    reasoning: false,
    compat: QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS,
  },
  {
    // Suggested name from the models.dev row for `qwen-audio-3.0-asr-flash`.
    id: 'qwen-audio-3.0-realtime-plus',
    name: 'Qwen-Audio-3.0-Realtime Plus',
    kind: 'realtime',
    input: [],
    reasoning: false,
    compat: QWEN_TOKEN_PLAN_COMPAT_PINS_WITHOUT_EFFORTS,
  },
];

//endregion Media rows

//region Public API

/**
 The facts table assembled from one read of the installed catalog: the
 catalog rows in the order the table names them, then the documented row, then
 the seven media kind rows.

 The generated facts are a parameter rather than a closed dependency, so a test
 hands a stand-in catalog's read through the very assembly a build uses.

 @param catalogFacts - generated facts keyed by table id, in table order

 @returns the facts rows the route serves

 @throws Error when the generated facts carry no row for an id the table names

 @example
 ```ts
 const facts = qwenTokenPlanIndividualFactsFrom({
   catalogFacts: qwenTokenPlanCatalogFactsFromPi,
 });
 ```
 */
export function qwenTokenPlanIndividualFactsFrom({
  catalogFacts,
}: {
  readonly catalogFacts: Readonly<Record<string, QwenTokenPlanCatalogFactsFromPi>>;
}): readonly QwenTokenPlanModelFacts[] {
  return [
    ...QWEN_TOKEN_PLAN_CATALOG_ROWS.map(function catalogRow(row,) {
      return catalogRowOf({
        catalogFacts,
        id: row.id,
        ...(row.efforts === undefined ? {} : { efforts: row.efforts, }),
      },);
    },),
    {
      // Display name chosen to match the builtin naming style ("Qwen3.8 Max");
      // no catalog row names this id anywhere.
      id: 'qwen4-max-preview',
      name: 'Qwen4 Max Preview',
      kind: 'chat',
      contextWindow: 1_000_000,
      maxTokens: 393_216,
      input: [
        'text',
        'image',
      ],
      reasoning: true,
      efforts: {
        low: 'low',
        medium: 'medium',
        xhigh: 'xhigh',
      },
      imageInputLimits: DOCUMENTED_ROW_IMAGE_INPUT_LIMITS,
      compat: QWEN_TOKEN_PLAN_COMPAT_PINS_WITH_EFFORTS,
    },
    ...MEDIA_FACTS,
  ];
}

/**
 The table the package serves: what the last build step read out of the
 installed Pi, assembled with the rows a person keeps typed.

 Provenance per group:

 - catalog rows: the installed `@earendil-works/pi-ai`, read at build time for
   the name, window, output cap, input kinds, reasoning flag and image-input
   limits, through
   `pants --no-pantsd export-codegen //package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate`.
   The ids and their effort maps are the table's own
   (`src/model-facts.catalog-rows.ts`) and the generated file is never checked
   in;
 - documented row: `qwen4-max-preview`, from
   `doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` question 2
   (1M context, 393,216 max output shared with thinking, efforts
   `low`/`medium`/`xhigh`), with no catalog row anywhere;
 - media kind rows: the seven rows above.
 */
export const qwenTokenPlanIndividualFacts: readonly QwenTokenPlanModelFacts[] =
  qwenTokenPlanIndividualFactsFrom({ catalogFacts: qwenTokenPlanCatalogFactsFromPi, },);

//endregion Public API
