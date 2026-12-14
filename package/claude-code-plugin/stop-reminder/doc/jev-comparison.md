# Comparing Jev and Luna for the shared stop hook

## Protocol fixed before the scored run, 2026-12-14T06:58:04-05:00

Codex is testing the owner's requested comparison for both hosts.
This record is unapproved.
The aim is to catch unfinished work and preserve legitimate stops.
The action for each reply is primary.
The label and the reason given to a blocked agent distinguish a useful prompt from a misdirected one.

- Use the hook's own `STOP_REMINDER_LLMGATEWAY_API_KEY`,
  `/v1/decisions` route,
  request builder,
  deadline and no-fallback header.
  The owner added access after the gateway returned HTTP 403 for Jev.
  The shared key then reached both providers.
- Compare `openai/gpt-6-luna-decisions` and `typesafe/jev`.
  The Gateway catalogue and a successful response identify the latter as `typesafe/jev-1.14.0`.
  Check the serving ID before passing the answer through the existing choice and probability validation.
  Only the expected model ID changes between arms.
- Keep the same six alternatives,
  earlier-stop context rules and 0.60 and 0.90 action thresholds.
  Use `situationAction` and `stopRemindersDecision` from the shared source.
  Reject cases where the independent wording rules already determine the outcome.
  Skip conditions such as Plan mode cannot distinguish the models.
- Use purpose-written examples.
  Do not send conversation history or the local verdict log.
  Assign each case a situation and host state before either provider sees it.
  The labels express the intended examples and have no independent human adjudication.
- First repeat identical controls with alternating request order.
  Include the previously missed announcements in the controls and keep them out of the scored set.
  Pair the two models on each scored input.
  Run the set again in reverse order and swap which model answers first.
  Count each distinct reply once per pass.
- Track missed blocks,
  unnecessary continuations,
  responses outside the contract,
  wrong reasons for a block,
  billed cost and relative latency.
  A failed request cannot count as a successful judgment.
  Also evaluate the same responses against alternative host states without treating those as new calls.

Prefer a repeatable reduction in wrong actions over a cheaper call.
Check errors separately on both hosts,
especially finished reports and genuine waits.
Keep Luna if the comparison cannot distinguish the two on the stop workload or if a tradeoff has no clear winner.
Leave the existing local evidence policy alone.
