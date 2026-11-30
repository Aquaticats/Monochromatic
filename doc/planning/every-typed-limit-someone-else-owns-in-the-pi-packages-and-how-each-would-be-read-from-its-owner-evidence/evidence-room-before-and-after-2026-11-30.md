# Evidence room before and after the reserves came from the models

Recorded 2026-11-30T13:10:47.430Z.
Unapproved and non-final as a record,
and the owner declares completion.

The owner's answer of 2026-11-30 was "Yes,
derive from the model".
It is recorded in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Whether our own reserves count as typed limits".
That answer accepted a loss of evidence room,
and it called the loss "an amount nobody has measured".
This page is that measurement,
so the size of the loss is visible to everyone who reads the decision.

## How each figure was produced

- Candidates:
  pi's own model records,
  read through `ModelRuntime.getAvailable` with `allowModelNetwork: false`.
  That is the same source `pi --list-models` prints.
  The records are then narrowed by `resolveEffectiveScope`,
  exactly as both plugins narrow them.
  The account's settings name model patterns,
  so the resolved scope holds 10 of the 85 available models.
  Its source is `settings`.
  No file under `~/.pi/agent` was printed,
  and the capture prints no record beyond a slug,
  a window and a cap.
- Before:
  the typed reserves and the typed four characters per token that `main` carried,
  which are `REVIEW_OUTPUT_TOKENS` 16384,
  `REVIEW_FRAMING_TOKENS` 256,
  `ESTIMATED_CHARACTERS_PER_TOKEN` 4,
  `DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS` 32000,
  and `DEFAULT_CONTEXT_OVERHEAD_TOKENS` 256.
- After:
  the built packages of this branch,
  which are `buildBudgetedGoalReviewPrompt`'s budget and `maxContextCharsForAdvisorModel`'s derivation.
  Each takes the record's own `maxTokens` as the reserve,
  and each reads the character budget from the estimator in hand.
- The goal reviewer's figures exclude its own rubric and its evidence claim.
  The rubric is `1,497` characters,
  and the claim is `91` characters.
  Both are measured from the built prompt rather than typed.
- The advisor's figures exclude its serialized-input reserve,
  which is `397` tokens.
  That figure is measured from the built advisor system prompt,
  its user-message framing,
  and the typed 256-token overhead.
- The capture is `evidence-room-before-and-after-2026-11-30.mjs` in this folder.
  Run it from the repository root with the root as its argument:

  ```sh
  node doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner-evidence/evidence-room-before-and-after-2026-11-30.mjs "$PWD"
  ```

  It makes no network call and no provider call.
  The numbers below are its own output at the time above.

## The candidates the plugins can choose on this account

- Window `272,000` tokens and published cap `128,000` tokens,
  `openai/gpt-6-astra`,
  `openai/gpt-6.1-sol`.
  Goal reviewer `255,360` tokens / `1,019,852` characters before,
  `143,744` tokens / `501,516` characters after.
  Advisor `239,603` tokens / `958,412` characters before,
  `143,603` tokens / `574,410` characters after.
- Window `750,000` tokens and published cap `128,000` tokens,
  `openai/gpt-6.2-astra`,
  `openai/gpt-6.2-sol`.
  Goal reviewer `733,360` tokens / `2,931,852` characters before,
  `621,744` tokens / `2,174,516` characters after.
  Advisor `717,603` tokens / `2,870,412` characters before,
  `621,603` tokens / `2,486,410` characters after.
- Window `1,000,000` tokens and published cap `384,000` tokens,
  `opencode-go/deepseek-v4.1-flash`,
  `qwen-token-plan-individual/deepseek-v4.1-flash-1017`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `615,744` tokens / `2,153,516` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `615,603` tokens / `2,462,410` characters after.
- Window `1,048,576` tokens and published cap `1,048,576` tokens,
  `opencode-go/kimi-k3.1-pro`.
  Goal reviewer `1,031,936` tokens / `4,126,156` characters before,
  `-256` tokens / `0` characters after.
  Advisor `1,016,179` tokens / `4,064,716` characters before,
  `-397` tokens / `0` characters after.
- Window `1,048,576` tokens and published cap `131,072` tokens,
  `opencode-go/mimo-v2.6-pro`.
  Goal reviewer `1,031,936` tokens / `4,126,156` characters before,
  `917,248` tokens / `3,208,780` characters after.
  Advisor `1,016,179` tokens / `4,064,716` characters before,
  `917,107` tokens / `3,668,426` characters after.
- Window `1,000,000` tokens and published cap `131,072` tokens,
  `qwen-token-plan-individual/qwen3.8-max`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `868,672` tokens / `3,038,764` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `868,531` tokens / `3,474,122` characters after.
- Window `1,000,000` tokens and published cap `262,144` tokens,
  `qwen-token-plan-individual/qwen4-max`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `737,600` tokens / `2,580,012` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `737,459` tokens / `2,949,834` characters after.

`opencode-go/kimi-k3.1-pro` publishes a cap as wide as its window,
so it now leaves no evidence room at all.
Both plugins pass it over,
and neither falls back to a typed reserve for it.

## The remaining available models, in case a session narrows the scope differently

- Window `400,000` tokens and published cap `128,000` tokens,
  `openai/chat-latest`,
  `openai/gpt-5`,
  `openai/gpt-5-mini`,
  `openai/gpt-5-nano`,
  `openai/gpt-5-pro`,
  `openai/gpt-5.1`,
  `openai/gpt-5.2`,
  `openai/gpt-5.2-pro`,
  `openai/gpt-5.3-codex`,
  `openai/gpt-5.4-mini`,
  `openai/gpt-5.4-nano`,
  `openai/gpt-5.6-cyber`,
  `openai/gpt-daybreak-red-latest`.
  Goal reviewer `383,360` tokens / `1,531,852` characters before,
  `271,744` tokens / `949,516` characters after.
  Advisor `367,603` tokens / `1,470,412` characters before,
  `271,603` tokens / `1,086,410` characters after.
- Window `1,047,576` tokens and published cap `32,768` tokens,
  `openai/gpt-4.1`,
  `openai/gpt-4.1-mini`.
  Goal reviewer `1,030,936` tokens / `4,122,156` characters before,
  `1,014,552` tokens / `3,549,344` characters after.
  Advisor `1,015,179` tokens / `4,060,716` characters before,
  `1,014,411` tokens / `4,057,642` characters after.
- Window `128,000` tokens and published cap `16,384` tokens,
  `openai/gpt-4o`,
  `openai/gpt-4o-2024-08-06`,
  `openai/gpt-4o-2024-11-20`,
  `openai/gpt-4o-mini`.
  Goal reviewer `111,360` tokens / `443,852` characters before,
  `111,360` tokens / `388,172` characters after.
  Advisor `95,603` tokens / `382,412` characters before,
  `111,219` tokens / `444,874` characters after.
- Window `272,000` tokens and published cap `128,000` tokens,
  `openai/gpt-5.4`,
  `openai/gpt-5.5`,
  `openai/gpt-5.6-luna`,
  `openai/gpt-5.6-sol`,
  `openai/gpt-5.6-terra`,
  `openai/gpt-6-sol`,
  `openai/gpt-6.1-terra`.
  Goal reviewer `255,360` tokens / `1,019,852` characters before,
  `143,744` tokens / `501,516` characters after.
  Advisor `239,603` tokens / `958,412` characters before,
  `143,603` tokens / `574,410` characters after.
- Window `1,050,000` tokens and published cap `128,000` tokens,
  `openai/gpt-5.4-pro`,
  `openai/gpt-5.5-pro`,
  `openai/gpt-6-astra-healthcare`,
  `openai/gpt-6-cyber`,
  `openai/gpt-6.1-sol-healthcare`,
  `openai/gpt-6.2-astra-healthcare`,
  `openai/gpt-6.2-sol-healthcare`,
  `openai/gpt-daybreak-blue-latest`,
  `opencode-go/gpt-5.6-luna`,
  `opencode-go/gpt-6-luna`.
  Goal reviewer `1,033,360` tokens / `4,131,852` characters before,
  `921,744` tokens / `3,224,516` characters after.
  Advisor `1,017,603` tokens / `4,070,412` characters before,
  `921,603` tokens / `3,686,410` characters after.
- Window `750,000` tokens and published cap `128,000` tokens,
  `openai/gpt-6-luna`.
  Goal reviewer `733,360` tokens / `2,931,852` characters before,
  `621,744` tokens / `2,174,516` characters after.
  Advisor `717,603` tokens / `2,870,412` characters before,
  `621,603` tokens / `2,486,410` characters after.
- Window `200,000` tokens and published cap `100,000` tokens,
  `openai/o3`,
  `openai/o3-pro`.
  Goal reviewer `183,360` tokens / `731,852` characters before,
  `99,744` tokens / `347,516` characters after.
  Advisor `167,603` tokens / `670,412` characters before,
  `99,603` tokens / `398,410` characters after.
- Window `1,048,576` tokens and published cap `131,072` tokens,
  `opencode-go/beam-free`,
  `opencode-go/mimo-v2.6-flash`,
  `opencode-go/muse-spark-1.2-contributor`,
  `opencode-go/muse-spark-1.3-contributor`.
  Goal reviewer `1,031,936` tokens / `4,126,156` characters before,
  `917,248` tokens / `3,208,780` characters after.
  Advisor `1,016,179` tokens / `4,064,716` characters before,
  `917,107` tokens / `3,668,426` characters after.
- Window `1,000,000` tokens and published cap `128,000` tokens,
  `opencode-go/claude-haiku-5-5`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `871,744` tokens / `3,049,516` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `871,603` tokens / `3,486,410` characters after.
- Window `1,000,000` tokens and published cap `384,000` tokens,
  `opencode-go/deepseek-v4-pro`,
  `qwen-token-plan-individual/deepseek-v4-flash-0731`,
  `qwen-token-plan-individual/deepseek-v4-pro`,
  `qwen-token-plan-individual/deepseek-v4-pro-0813`,
  `qwen-token-plan-individual/deepseek-v4.1-flash`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `615,744` tokens / `2,153,516` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `615,603` tokens / `2,462,410` characters after.
- Window `1,048,576` tokens and published cap `65,536` tokens,
  `opencode-go/gemini-4-argon`,
  `opencode-go/hy4`,
  `opencode-go/hy4-flash-free`,
  `opencode-go/hy4-preview`.
  Goal reviewer `1,031,936` tokens / `4,126,156` characters before,
  `982,784` tokens / `3,438,156` characters after.
  Advisor `1,016,179` tokens / `4,064,716` characters before,
  `982,643` tokens / `3,930,570` characters after.
- Window `1,000,000` tokens and published cap `131,072` tokens,
  `opencode-go/glm-5.3`,
  `opencode-go/glm-5.3-flash`,
  `opencode-go/minimax-m3`,
  `opencode-go/qwen3.8-flash`,
  `opencode-go/qwen3.8-max`,
  `qwen-token-plan-individual/glm-5.2`,
  `qwen-token-plan-individual/glm-5.3`,
  `qwen-token-plan-individual/qwen3.7-max`,
  `qwen-token-plan-individual/qwen3.8-flash`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `868,672` tokens / `3,038,764` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `868,531` tokens / `3,474,122` characters after.
- Window `500,000` tokens and published cap `500,000` tokens,
  `opencode-go/grok-4.7`.
  Goal reviewer `483,360` tokens / `1,931,852` characters before,
  `-256` tokens / `0` characters after.
  Advisor `467,603` tokens / `1,870,412` characters before,
  `-397` tokens / `0` characters after.
- Window `1,000,000` tokens and published cap `65,536` tokens,
  `opencode-go/hungerg-free`,
  `opencode-go/qwen3.7-plus`,
  `opencode-go/step-5-preview`,
  `qwen-token-plan-individual/qwen3.6-flash`,
  `qwen-token-plan-individual/qwen3.7-plus`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `934,208` tokens / `3,268,140` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `934,067` tokens / `3,736,266` characters after.
- Window `256,000` tokens and published cap `128,000` tokens,
  `opencode-go/hy3`.
  Goal reviewer `239,360` tokens / `955,852` characters before,
  `127,744` tokens / `445,516` characters after.
  Advisor `223,603` tokens / `894,412` characters before,
  `127,603` tokens / `510,410` characters after.
- Window `262,144` tokens and published cap `131,072` tokens,
  `opencode-go/iceman-contributor-free`.
  Goal reviewer `245,504` tokens / `980,428` characters before,
  `130,816` tokens / `456,268` characters after.
  Advisor `229,747` tokens / `918,988` characters before,
  `130,675` tokens / `522,698` characters after.
- Window `262,144` tokens and published cap `262,144` tokens,
  `opencode-go/kimi-k2.7-code`.
  Goal reviewer `245,504` tokens / `980,428` characters before,
  `-256` tokens / `0` characters after.
  Advisor `229,747` tokens / `918,988` characters before,
  `-397` tokens / `0` characters after.
- Window `1,048,576` tokens and published cap `1,048,576` tokens,
  `opencode-go/kimi-k3`.
  Goal reviewer `1,031,936` tokens / `4,126,156` characters before,
  `-256` tokens / `0` characters after.
  Advisor `1,016,179` tokens / `4,064,716` characters before,
  `-397` tokens / `0` characters after.
- Window `1,000,000` tokens and published cap `262,144` tokens,
  `opencode-go/longcat-2.5`,
  `opencode-go/qwen4-max`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `737,600` tokens / `2,580,012` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `737,459` tokens / `2,949,834` characters after.
- Window `1,000,000` tokens and published cap `512,000` tokens,
  `opencode-go/minimax-m3.1-flash`.
  Goal reviewer `983,360` tokens / `3,931,852` characters before,
  `487,744` tokens / `1,705,516` characters after.
  Advisor `967,603` tokens / `3,870,412` characters before,
  `487,603` tokens / `1,950,410` characters after.
