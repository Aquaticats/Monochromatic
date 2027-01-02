# A request a provider's filter blocked goes to the next model

**Written by Claude**,
unapproved and non-final.
Recorded 2027-01-01.

On 2027-01-01 the owner was asked when a model provider's own filter blocks
an answer by mistake whether Pi may send the same request to the next model
in the pool,
and answered "Ask the next model (Recommended)":
only when nothing of the answer was shown yet,
written to the log,
and only once per request;
if the second provider blocks it too,
the run ends and says so.

This widens the decision of 2026-11-19 about OpenAI's filter alone
([that record](pi-writers-and-reviewers-owner-answers-and-audits-2026-11-17-to-2026-11-19.md),
"Automatic (Recommended)").
Three runs ended on 2026-12-22/2027-01-01 with `Response content blocked by
label` before any output,
all answered by `openrouter/meta/muse-ember-1.1`,
with two different labels;
the stable part read is `blocked by label`,
never the label's name.
A member that blocked a request is not asked again this session,
because the same transcript goes out with every later request.
No subagent-driver change was needed:
the sentence naming both members reaches `summary.json` as the model's error.
