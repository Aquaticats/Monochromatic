// Moved 2026-12-20 by the advisor package move into `package/advisor` (`doc/planning/claude-code-mcp-advisor.md`); the path below is historical: `package/agent-harness-shared/advisor` is now `package/advisor/core`.
// Run from the repository root: node doc/planning/<this folder>/evidence-room-before-and-after-2026-11-30.mjs .
// Reads pi's own model records and the built packages; no network, no provider call, no model record printed beyond window and cap.
import { pathToFileURL } from 'node:url';

// Repository root, taken from the argument or the working directory.
const root = process.argv[2] ?? process.cwd();

// Built entries this round measured, all relative to the repository root.
const paths = {
  modelSelection: `${root}/package/agent-harness-shared/model-selection/dist/final/node/index.mjs`,
  advisor: `${root}/package/agent-harness-shared/advisor/dist/final/node/index.mjs`,
  goal: `${root}/package/pi-plugin/goal/dist/final/node/index.mjs`,
  codingAgent: `${root}/package/pi-plugin/goal/node_modules/@earendil-works/pi-coding-agent/dist/index.js`,
  piEstimate: `${root}/package/pi-plugin/goal/node_modules/@earendil-works/pi-ai/dist/utils/estimate.js`,
};

const { ModelRuntime } = await import(pathToFileURL(paths.codingAgent).href);
const { estimateTextTokens } = await import(pathToFileURL(paths.piEstimate).href);
const {
  estimateAdvisorInputTokens,
  maximumTextCharactersForTokens,
  resolveEffectiveScope,
} = await import(pathToFileURL(paths.modelSelection).href);
const {
  buildAdvisorSystemPrompt,
  buildAdvisorUserMessageText,
  DEFAULT_CONFIG,
  DEFAULT_CONTEXT_OVERHEAD_TOKENS,
} = await import(pathToFileURL(paths.advisor).href);
const { buildBudgetedGoalReviewPrompt, buildGoalReviewSystemPrompt } = await import(
  pathToFileURL(paths.goal).href
);

// Reserves main's code typed, copied from its constants at the time of this capture.
const BEFORE = { goalOutputTokens: 16_384, framingTokens: 256, advisorOutputTokens: 32_000, charactersPerToken: 4 };

// Reviewer rubric the goal sends, whose length its evidence room excludes.
const GOAL_RUBRIC = buildGoalReviewSystemPrompt({ humanInputAvailable: false });

// Claim length the goal prefixes to its evidence, read from the built prompt rather than typed:
// the difference between the prompt text and the transcript it retained is exactly the claim.
const GOAL_CLAIM_LENGTH = (function measureClaimLength() {
  const sentinel = 'E'.repeat(64);
  const prompt = buildBudgetedGoalReviewPrompt({
    evidence: { objective: 'measure', transcriptChunks: [sentinel] },
    model: { contextWindow: 1_000_000, maxTokens: 1 },
    humanInputAvailable: false,
  });
  if (prompt.transcriptTruncated) throw new Error('claim measurement truncated its sentinel');
  return prompt.userContent.length - sentinel.length;
})();

// Advisor system prompt the advisor sends, whose length its budget excludes.
const ADVISOR_SYSTEM_PROMPT = buildAdvisorSystemPrompt(DEFAULT_CONFIG);

// Input tokens the advisor spends before serialized context, at main's own calculation.
function advisorReservedInputTokens() {
  const framing = buildAdvisorUserMessageText({ contextText: '' });
  return estimateAdvisorInputTokens({ systemPrompt: ADVISOR_SYSTEM_PROMPT, contextText: framing })
    + DEFAULT_CONTEXT_OVERHEAD_TOKENS;
}

// Character budget main's typed four produced for a token budget.
function beforeCharacters(tokens) {
  return Math.max(1, tokens) * BEFORE.charactersPerToken;
}

// Goal evidence room under main's typed reserves.
function goalBefore(contextWindow) {
  const tokens = contextWindow - BEFORE.goalOutputTokens - BEFORE.framingTokens;
  return {
    reserveTokens: BEFORE.goalOutputTokens + BEFORE.framingTokens,
    evidenceTokens: tokens,
    evidenceCharacters: tokens <= 0
      ? 0
      : Math.max(0, beforeCharacters(tokens) - GOAL_RUBRIC.length - GOAL_CLAIM_LENGTH),
  };
}

// Goal evidence room under the candidate's own published cap.
function goalAfter(contextWindow, maxTokens) {
  const tokens = contextWindow - maxTokens - BEFORE.framingTokens;
  return {
    reserveTokens: maxTokens + BEFORE.framingTokens,
    evidenceTokens: tokens,
    evidenceCharacters: tokens <= 0
      ? 0
      : Math.max(
        0,
        maximumTextCharactersForTokens({ estimateTokens: estimateTextTokens, tokens })
          - GOAL_RUBRIC.length
          - GOAL_CLAIM_LENGTH,
      ),
  };
}

// Advisor evidence room under main's typed reserves.
function advisorBefore(contextWindow) {
  const tokens = contextWindow - BEFORE.advisorOutputTokens - advisorReservedInputTokens();
  return {
    reserveTokens: BEFORE.advisorOutputTokens + BEFORE.framingTokens,
    evidenceTokens: tokens,
    evidenceCharacters: beforeCharacters(tokens),
  };
}

// Advisor evidence room under the candidate's own published cap.
function advisorAfter(contextWindow, maxTokens) {
  const tokens = contextWindow - maxTokens - advisorReservedInputTokens();
  return {
    reserveTokens: maxTokens + BEFORE.framingTokens,
    evidenceTokens: tokens,
    evidenceCharacters: tokens <= 0
      ? 0
      : maximumTextCharactersForTokens({
        estimateTokens: (contextText) => estimateAdvisorInputTokens({ systemPrompt: '', contextText }),
        tokens,
      }),
  };
}

// Model runtime reading pi's own records without the network.
const runtime = await ModelRuntime.create({ allowModelNetwork: false, signal: AbortSignal.timeout(30_000) });
// Models pi reports as available on this account.
const models = (await runtime.getAvailable(undefined, { signal: AbortSignal.timeout(30_000) }))
  .toSorted((left, right) => left.provider.localeCompare(right.provider) || left.id.localeCompare(right.id));

// Effective scope the plugins resolve on this account.
const scope = await resolveEffectiveScope({
  ctx: { cwd: root, modelRegistry: { getAvailable: () => models } },
});

// One row per candidate with both plugins' rooms.
function measureModel(model) {
  return {
    slug: `${model.provider}/${model.id}`,
    contextWindow: model.contextWindow,
    maxTokens: model.maxTokens,
    goalBefore: goalBefore(model.contextWindow),
    goalAfter: goalAfter(model.contextWindow, model.maxTokens),
    advisorBefore: advisorBefore(model.contextWindow),
    advisorAfter: advisorAfter(model.contextWindow, model.maxTokens),
  };
}

// Sentence every figure in this capture rests on.
const provenance = {
  candidates: 'pi ModelRuntime.getAvailable with allowModelNetwork false (same source as pi --list-models)',
  goalBefore: 'main constants: REVIEW_OUTPUT_TOKENS 16384, REVIEW_FRAMING_TOKENS 256, ESTIMATED_CHARACTERS_PER_TOKEN 4',
  goalAfter: 'built pi-plugin-goal prompt budget: model.maxTokens reserve, estimateTextTokens figure',
  advisorBefore: 'main constants: DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS 32000, DEFAULT_CONTEXT_OVERHEAD_TOKENS 256, TOKEN_ESTIMATE_CHARS_PER_TOKEN 4',
  advisorAfter: 'built advisor core budget: model.maxTokens reserve, host estimator figure',
  goalRubricCharacters: GOAL_RUBRIC.length,
  goalClaimCharacters: GOAL_CLAIM_LENGTH,
  advisorReservedInputTokens: advisorReservedInputTokens(),
  scopeSource: scope.source,
  scopeEntries: scope.entries.length,
  availableModels: models.length,
  measuredAt: new Date().toISOString(),
};

console.log(JSON.stringify({
  provenance,
  scopeRows: scope.entries.map((entry) => measureModel(entry.model)),
  availableRows: models.map((model) => measureModel(model)),
}, null, 2));
