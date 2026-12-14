# AGENTS.md machine-contract proposals from the 2026-10-31 measurement

[rules]: ../../AGENTS.md

## Link destinations and rule lengths, 2026-12-14T11:00:03-05:00

The owner clarified “Markdown link sources don't count.”
The owner contrasted `Thing: [Link](...)` with the preferred `[Thing](...)`.
In `6adf69bf13`,
Codex updated `RLM` to exclude Markdown link destinations from both limits
and `MD4` to put the link on the subject itself.
Codex replaced the bare path in the Claude preamble with a link explaining why the wait helper was withdrawn.
Its destination resolves relative to the generated `CLAUDE.md` at the repository root.

Count the body after the leading tag,
colon and separator.
Skip indentation and link destinations.
Keep the descriptive text,
link punctuation,
optional titles,
inline code,
interior spaces and line endings.
A quoted Markdown example in a code span stays literal.
Count whitespace-separated words and Unicode extended grapheme clusters.
Both caps include equality.

Codex parsed the source with micromark and measured graphemes with `Intl.Segmenter`.
All 304 shared rules and all 314 rules in the generated `CLAUDE.md` fit.
The maxima are 37 words and 199 clusters.
The linked `RPW` is 35 words and 193 clusters.
Tests covered a long destination with nested parentheses,
a destination with spaces,
a title,
a code span,
a bare path,
an accent,
a multi-code-point emoji and CRLF.
A linked fixture passed at 50 words and 200 clusters and failed at 51 words or 201 clusters.
Codex ran these measurements separately from the repository formatter.
The permanent checker proposal remains in issue #566.
This report cites no owner acceptance,
rejection or requested edits for the resulting revision.

## Grapheme count before the link exemption, 2026-12-14T08:35:00-05:00

The owner changed the unit in `RLM`.
“Char counting of a rule (except leading tag and leading formatting) follows Grapheme clusters.”
The owner then chose “Count interior spaces and line breaks,
shorten the six (Recommended).
Every rule will fit.
Only the six and RLM need wording edits.”
This supersedes the whitespace exemption in the December 14 measurement at 08:11:04.

Both caps include equality.
Skip the first three-character tag and colon,
the separator before the body and indentation at the start of each line.
In the remaining source,
count whitespace-separated words and Unicode extended grapheme clusters.
Keep internal spaces,
line endings,
inline Markdown syntax and any second occurrence of a tag.
A CRLF pair is one cluster.
Several code points can also form one cluster in a letter with an accent or an emoji sequence.

In `d4f25154ba` Codex used the local `monochromatic-lint` package's `--fix` on [`AGENTS.md`][rules].
Only `RLM`,
`QRY`,
`NLG`,
`NHR`,
`CM7`,
`WC2` and `LCR` changed beyond leading indentation.
Codex compared the indentation-only pass with the input one line at a time and by Pandoc CommonMark tree.
The pass removed leading spaces from 1,342 lines without changing the tree.
The second pass produced the same bytes.
Codex ran `mise run sync:files`,
checked the rendered source and generated copies with Pandoc and saw zero drift in `mise run check:files`.

Codex counted all 304 tagged paragraphs with `Intl.Segmenter` in grapheme mode (ICU 78.3,
Unicode 17).
The tag count and the distinct tag count matched.
Maxima were 37 words and 199 clusters.
The accepted `SGO` wording measured 32 words and 191 clusters.
A fixture containing accented letters and emoji passed at exactly 50 words and 200 clusters.
The controls failed at 51 words or 201 clusters independently.
A CRLF,
indentation and embedded tag control also passed.
This measurement used a separate script.
Issue #566 covers the proposed permanent checker.
This report cites no owner acceptance,
rejection or requested edits for the resulting source revision.

## Superseded whitespace count, 2026-12-14T08:11:04-05:00

For the character limit the owner said “Update the 200 char rule to say TAG:
and whitespace is exempt and 200 is inclusive.”
For the word limit the owner added “Make 50 words inclusive too.”
At that point these instructions superseded proposal 1's counting convention.

Codex updated [`AGENTS.md`][rules] and ran `mise run sync:files`.
That revision allowed 50 words and 200 non-whitespace characters after the tag and its colon.
The limits included equality.
A tag quoted inside the body counted.

Codex checked all 303 root rule blocks against the tag count and the limits.
The largest word count was 37 and the largest character count was 193.
A boundary example with 50 words and 200 characters passed.
A 51-word example and a 201-character example each failed independently.
A mixed-whitespace control passed.
`mise run check:files` reported no drift after generation.

Commit `7386e5181b` closed issue #1821.
Commit `7cf8dfebc0` included 50 words at the boundary.
The separate checker proposed in issue #566 remains outside this wording change.
This note cites the instructions for the rule edits and no owner response to the note itself.

## Why

The 2026-10-31 machine-parsability audit
(`doc/audit/agents-md-machine-parsability-2026-10-31.md`)
found three gaps between what `AGENTS.md` claims a machine can rely on
and what any machine can actually read or check today.
Each proposal tightens an existing rule or splits one where `RLM` forces it,
and carries the measurement that produced it.
Nothing here edits `AGENTS.md` before the user accepts.
New code minting follows `NCD`:
both forbidden-strings appendixes were checked
and no reserved or existing code collides.

## Proposal 1: RLM pins its counting and its boundary

Spotted failure mode:
the character half of `RLM` is already broken by 14 rules
(over 200 characters after whitespace normalization,
maximum 277 at `RXI`),
while the counting convention exists only as recorded practice
(`doc/planning/agents-md-gap-proposals.md` measures a proposal at
"39 words and 279 characters",
which reproduces only with the code prefix included).
The boundary is ambiguous the same way:
`QRY`,
`SGD`,
`WR2` sit at exactly 200 characters,
and "under 50 words and 200 characters" read strictly flags them too.
A checker
(`gh issue view 566`)
would have to guess both points.

Proposed wording,
replacing the current `RLM` text
(26 words and 171 characters):

```text
RLM:
 Each tagged rule stays under 50 words and at most 200 characters,
 code prefix included,
 after whitespace normalization;
 split longer guidance into fresh tagged rules.
```

The boundary is a flagged choice.
The wording above ("at most 200 characters") keeps `QRY`,
`SGD`,
`WR2` compliant and matches how the limit is discussed elsewhere
("over the 200 character limit").
The strict reading ("under 50 words and 200 characters",
24 words and 163 characters) flags those 3 rules for splitting instead.

Settled by the user 2026-10-31:
the boundary is at most 200 characters counting the code prefix,
so the first wording stands and `QRY`,
`SGD`,
`WR2` stay compliant.

Evidence:
measured 2026-10-31 with `~/temp/agent/agents-md-audit.ts`:
14 rules over 200 characters,
3 exactly at 200,
35 between 191 and 199,
so the limit is live guidance that drifts between hand-repair episodes
(`VRB` and `CPN` were split down after the 2026-10-20 triage named them).

Risks:
wording churn in one rule;
none for behaviour,
since the counting it pins is the convention already in use.

## Proposal 2: GRM marks definitions and quotes apart

Spotted failure mode:
`TAG` promises codes unique across `AGENTS.md`,
skills,
and package docs,
but no machine can run that check
because definitions and quotations look identical.
Every one of the 232 codes also opens a line in generated `CLAUDE.md`,
203 open lines in `doc/planning/agents-md-optimization.md`,
and 10 further docs quote 1 to 8 each,
so a naive scan reports 232 false collisions.
The same measurement found the rule-block grammar unstated:
a rule runs to the next blank line,
and its continuation lines open at column 0 or one space with no recoverable semantics
(63 column-0 lines among 1005 indented ones,
and `monochromatic-lint` itself inserts column-0 lines into rule blocks
because `continuation_prefix` takes the paragraph's opening-line prefix).

Proposed wording,
a fresh rule `GRM` placed after `TAG`
(36 words and 187 characters):

```text
GRM:
 A rule is its `CODE:` line plus continuation lines to the next blank line,
 which may open at column 0 or one space;
 rule text quoted in hand-written docs keeps its code off column 0.
```

Code choice:
`GRM` reads as "grammar" and collides with nothing
(232 `AGENTS.md` codes,
28 skill codes,
both forbidden-strings appendixes).
Alternatives considered and rejected:
`SYN` (first reads as TCP SYN or syllabus),
`RBG` (first reads as initials),
`RLE` (first reads as run-length encoding).

Evidence:
quote surface and indent split measured 2026-10-31;
probe `~/temp/agent/probe-2026-10-31/` shows the linter inserting
`default 2) instead.` at column 0 into the `NLG` rule block.
`TAG` itself is 189 characters,
so the clause has no room there and `RLM` sends it to a fresh rule.

Risks:
hand-written docs quoting rule text need their quote lines indented
(about 220 lines across 12 docs,
mechanical),
and the checker must exclude generated mirrors by construction
(`file-enforcer` owns `CLAUDE.md`).
The lower-ranked alternative is a checker allowlist of known quote sites,
which avoids the churn but rots silently as new docs quote rules.

## Proposal 3: repair the gate finding at AGENTS.md:673

Spotted failure mode:
`mise run lint:monochromatic-lint -- AGENTS.md CLAUDE.md` exits 1 today
with one `markdown/semantic-line-breaks` finding and its mirror
(`AGENTS.md:673:41`,
`CLAUDE.md:722:41`,
"A line break belongs here,
after a prose break-point character.").
The site is the comma after `--cpus` inside its parentheses in `NLG`.

Proposed repair:
take the linter's own fix
(a line break after the comma),
then regenerate `CLAUDE.md` through `file-enforcer` and commit both.

Evidence:
task run 2026-10-31,
exit 1 with exactly these two findings.

Risks:
the inserted line opens at column 0
(the linter's prefix model),
which `GRM` from proposal 2 declares meaningless;
without `GRM` the repair deepens the indent inconsistency instead.

## What landed after the 2026-10-31 question

Landed:
proposal 3,
as commit `caf7665d40`
(`docs(AGENTS.md): repair the semantic break in the NLG example`),
taking `monochromatic-lint`'s own fix and regenerating `CLAUDE.md` with `mise run sync:files`.
`mise run lint:monochromatic-lint -- AGENTS.md CLAUDE.md` now exits 0,
and issue #1820 closes on auto-push.

Settled:
the `RLM` boundary is at most 200 characters counting the code prefix
(proposal 1).

Held in the tracker instead of direct edits:
proposal 1 as issue #1821
and proposal 2 as issue #1822,
opened at the user's request.
