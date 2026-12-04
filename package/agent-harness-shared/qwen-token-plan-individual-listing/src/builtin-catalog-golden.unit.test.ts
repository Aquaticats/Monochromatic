import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  expandQwenTokenPlanThinkingLevelMap,
  qwenTokenPlanIndividualFacts,
} from '../dist/final/node/index.mjs';

import {
  PI_AI_1_8_0_THINKING_LEVEL_VALUES,
  piAiQwenTokenPlanIndividualCatalog,
} from './test-fixtures/fixture.pi-ai-qwen-token-plan-individual-catalog.ts';

/**
 Facts row one builtin id earns, or a thrown error when the curated table
 lost it, since the golden pins the table against the builtin catalog.
 */
function factsRowOf(id: string) {
  const row = qwenTokenPlanIndividualFacts.find(function matchesId(candidate) {
    return candidate.id === id;
  });
  if (row === undefined) {
    throw new Error(`facts table carries no row for builtin id ${id}`);
  }
  return row;
}

await describe({
  name: 'builtin catalog golden expansion',
  children: [
    describe({
      name: 'fixture completeness',
      children: [
        it({
          name: 'pins the fixture to the 10 rows pi-ai 1.5.2 shipped',
          fn: async () => {
            expect(Object.keys(piAiQwenTokenPlanIndividualCatalog))
              .toHaveLength(10);
          },
        }),
      ],
    }),
    describe({
      name: 'expansion equality',
      children: Object.values(piAiQwenTokenPlanIndividualCatalog).map(
        function goldenRow(row) {
          return it({
            name: row.thinkingLevelMap === undefined
              ? `keeps ${row.id} efforts absent, matching its builtin row without a map`
              : `expands ${row.id} efforts to its builtin thinkingLevelMap`,
            fn: async () => {
              const factsRow = factsRowOf(row.id);
              if (row.thinkingLevelMap === undefined) {
                expect(factsRow.efforts).toBeUndefined();
                return;
              }
              // `piAiQwenTokenPlanIndividualCatalog` records pi-ai 1.5.2; the
              // levels 1.8.0 moved are recorded beside it and applied here, so
              // this comparison uses Pi's current values, not a withdrawn
              // record.
              expect(expandQwenTokenPlanThinkingLevelMap({
                efforts: factsRow.efforts ?? {},
              })).toEqual({
                ...row.thinkingLevelMap,
                ...PI_AI_1_8_0_THINKING_LEVEL_VALUES[row.id],
              });
            },
          });
        },
      ),
    }),
  ],
});
