# Codeberg

This project does not file anything on Codeberg:
no issues,
no comments,
no merge requests,
and no discussion replies,
including reports whose content or drafting involved agent assistance.
That holds even though Codeberg's terms restrict hosted projects rather than tracker comments,
and even where the report is accurate and the thread lacks its evidence.

## Why this is out of scope

Codeberg's membership approved terms that restrict machine-generated content.
The live clause is section 2 (1) 7 of
[`Codeberg/org` `TermsOfUse.md`, line 50](https://codeberg.org/Codeberg/org/src/branch/main/TermsOfUse.md#L50):

```text
7. You must not share projects that mostly consist of code written by "generative AI"-tools (including services such as *Claude*, *OpenAI Codex*). Such projects having an unclear copyright status (see requirements § 2 (1) 1 and § 2 (1) 3) and furthermore have little safeguards to ensure that they do not include harmful code (c.f. § 2 (1) 5).
```

The tracker pages carry the matching platform banner,
"LLM-generated content is being restricted".
Read strictly,
the clause governs projects hosted on Codeberg,
so a comment on someone else's tracker is outside it.
Read as intent,
the host has declared itself hostile to machine-generated content,
and a maintainer there can decline agent-assisted work without breaking any written rule.
The risk that carries is a publicly visible rejection on the account,
against no upside this project needs.

Independently of the terms,
Codeberg is not a place this project invests tracking effort in.
Work is moving off Codeberg-hosted projects,
so a report filed there would not shorten any path here.

## What we do instead

- Diagnose locally and write it up in `doc/troubleshooting/<topic>.md`,
  including the symptom,
  root cause,
  verification,
  and workarounds,
  so the next session does not redo the work.
- Keep any upstream report as a draft inside that doc,
  marked not to post,
  as the record of what the thread lacked.
- Keep the workaround on our side,
  and say in the doc which behaviour it gives up.
- For anyone else hitting the bug,
  the local doc is the reference;
  nothing is published to Codeberg.

## Exception

None for posting.
The only thing that lifts this file is a deliberate decision that Codeberg is again a place this
project files reports,
recorded here with its reason.

## What is exempt from doing at all

Because the target is Codeberg-hosted,
expensive work whose only payoff would be an upstream filing is not started:
no upstream build to prove a fix,
no prototyping against their patch stack,
no version matrix,
no reproduction repository.
Recording that such a step is owed and unrun is enough,
with the reason,
in the troubleshooting doc that hit this.

The first case is
`doc/troubleshooting/ironfox-161-android-home-screen-glean-lateinit-crash.md`,
which carries an applicability-checked fix patch and a comment draft for
`ironfox-oss/bugs`.
Both stay unfiled.
