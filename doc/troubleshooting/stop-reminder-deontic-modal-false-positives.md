# Stop reminder flags obligation modals as uncertainty

Observed 2026-08-13 over one long session,
six firings,
all false positives of the same shape.

## Symptom

`ccsr` refuses a stop with "Your response contains uncertain language" for
sentences that express OBLIGATION or ABILITY rather than doubt:

```text
  "I should be straight about this cycle"          obligation
  "this conclusion should be re-taken"             recommendation
  "affects how every precision figure should be read"   recommendation
  "everything that could be done without you"      ability, scope
```

Each was written as a confident statement.
None hedges a factual claim,
which is what the check exists to catch.

## Cause

`package/claude-code-plugin/source/src/handler/stop-reminder/uncertainty-phrases.ts:31-50` lists bare modal-plus-be forms among the trigger phrases:

```text
  'may be', 'might be', 'could be', 'should be'
```

Those forms carry at least three senses,
and only one is epistemic:

-   EPISTEMIC,
     which the check wants:
     "the share should be about 3%".
-   DEONTIC,
     obligation or recommendation:
     "this should be re-taken".
-   ABILITY or scope:
     "everything that could be done".

The engine matches the phrase and has no notion of sense,
so the two non-epistemic uses fire every time.

## Evidence that this is unhandled rather than intended

-   `package/claude-code-plugin/source/src/handler/stop-reminder/uncertainty.unit.test.ts:17-155` contains no case with `should be` at all,
     in either sense,
     so neither behaviour is pinned.
-   Nothing in the handler mentions participles,
     obligation,
     or modal sense.
-   The package already has the concept of DISMISSING a matched phrase on context:
     `package/claude-code-plugin/source/src/handler/stop-reminder/uncertainty-citations.ts:276` checks the citation signal on one prose line,
     which `package/claude-code-plugin/source/src/handler/stop-reminder/uncertainty.ts:176-183` applies per line.
     So a sense check has a natural home in the existing design rather than needing new machinery.

## A cheap discriminator, if one is wanted

Deontic and ability uses of these modals are overwhelmingly followed by a past participle,
because they are passive:
"should be read",
"should be re-taken",
"could be done",
"may be dropped".
Epistemic uses are followed by a quantity,
an article,
or an adjective:
"should be about 3%",
"could be a bug",
"might be smaller".

Dismissing a match whose next word ends in `-ed` or `-en` would have cleared all six observations here,
and would leave the epistemic cases the check is
for.
Whether that trade is worth making is a judgement about how noisy the hook should be,
which is why this is recorded rather than changed.

## Changed on 2026-12-25

The owner wrote "And fix the faulty hook" after it had blocked several correct replies in one session.
Claude chose the rule and its limits.

`package/claude-code-plugin/source/src/handler/stop-reminder/uncertainty-hedge-sense.ts` removes two uses
before the phrase scan runs:

- "should be" followed by a participle that states a rule,
  such as "should be refused" or "should be shown".
- the reader's own doubt,
  such as "if you're not sure of the PIN" or "you may be retrying the update".

A participle that reports an outcome keeps its reminder:
"should be fixed",
"should be resolved" and the other words in `OUTCOME_WORDS`.

### Measurement on real replies

Claude ran the old and the new scan over every distinct reply in the hook's verdict log
(`~/.local/state/monochromatic/stop-reminder/verdicts.jsonl`,
which keeps the last 600 characters of each reply) at 2026-12-25T17:16-05:00.
Of 9,173 replies,
the old scan flagged 275 and the new one 262.
Claude read the 13 that are no longer flagged:
11 state a rule or a choice,
two describe the reader,
and none is a guess by the agent.

### What it still gets wrong

- "Nothing else should be talking to the key" is an instruction and is still flagged.
  "It should be working" has the same shape and is a guess.
- "You may be hitting a limit" is a guess the agent could check and is no longer flagged.
- "What the width should be" asks for a choice and is still flagged.
