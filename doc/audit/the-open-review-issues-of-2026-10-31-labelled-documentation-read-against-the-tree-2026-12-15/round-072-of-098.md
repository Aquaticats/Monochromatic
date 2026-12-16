# Round 072 of 098: documentation open issues read against the tree

This file is round 072 of 098 of the owner's backlog sort:
a reading of 20 open issues labelled `documentation`,
from the 2026-10-31 repository review,
each checked against `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Nothing in the repository was changed and nothing was posted to GitHub.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0
- Total read:
  20

## Entries

### Issue 4902

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions-taken-without-the-owner.md:3` still reads "Decisions 1 to 28,",
and the numbered list still runs 17 at line 207,
20 at line 216 ("20.
BOTH LANES NOW REFUSE A CHANGE THE DOCUMENT DOES NOT CARRY,"),
19 at line 250 ("19.
THE TWO LANES CAN NOW BE COMPARED SLICE BY SLICE,"),
18 at line 268 ("18.
THE BENCH NOW PRICES SENDING AND ANSWERING SEPARATELY.")
and 21 at line 278.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Every decision keeps its own number and text,
so a reader finds any decision by its number and no content is misstated;
only the reading order departs from the numbering.

### Issue 4903

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions-producing-roster-width.md:265` reads "RANKING:",
line 266 reads "A > D > B > C.",
line 270 reads "D would be re-litigating a decision you made.",
and the file still closes at line 277 with "D,"
and line 278 with "do #84 first",
with no sentence reconciling that recommendation with the ranking.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who takes the closing delegate line acts on the option the ranking puts second
and that the document calls re-litigation.

### Issue 4904

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions-producing-roster-width.md:176` reads "and their kept counts,",
line 177 reads "3 and 4,",
and line 178 reads "span the whole range every other width falls in."
The other rows at lines 167,
168,
171 and 172 give kept counts of 3,
2,
2 and 2,
so that range is 2 to 3 and the 4 lies outside it.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The paragraph states a span that the table it reads does not support.

### Issue 4905

Verdict:
`no longer holds`.
Evidence:
commit `ec7f506a62` put a blank line before every heading that lacked one,
and it inserted the blank line before each of the three headings.
`doc/planning/translation-repair-mio12-wording-2026-09-10.md:162` now reads "It supplies no endorsement or objection."
with a blank line at line 163 before the heading at line 164,
and the same shape stands at lines 282 to 284 and lines 359 to 361.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The blank line before every heading is present,
and the issue described layout only.

### Issue 4906

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions-rendering-audit-placement.md:12` and line 14 record the answered option B,
line 17 reads "The ranking below puts C first and is SUPERSEDED,",
and the file still closes at line 124 with "WHAT I WOULD DO IF YOU DELEGATE THIS:",
line 125 with "C now,",
then the rest of the recommendation and "DELEGATE" at line 130,
with no superseded mark on the recommendation.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who goes on the closing recommendation is told to do option C,
the option the same file records the owner replaced with the census.

### Issue 4907

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions-thin-roster-verdict-and-cache.md:95` reads "RANKING:",
line 96 reads "B > C > A.",
and the file still ends at line 105 on a line holding only "B".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The lone letter repeats the top-ranked B,
and the ranking at line 96 still states the choice,
so the wording misleads nobody about the answer.

### Issue 4908

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions-thin-roster-verdict-and-cache.md:32` to 37 read
"Of the 150 cached repair slices,"
and "Not one is below quorum,";
lines 38 to 41 read "Across all 56 settled artifacts,"
"34 unmet-quorum findings appear,"
"in 7 entries,";
line 93 still prices option C's population as "34 slices in 7 entries today."
and line 101 still says the version bump "discards the 150 slices already on disk to gain a filter over none of them."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Option C's cost describes 34 refiner findings across settled artifacts as 34 slices in 7 entries,
while the file records no cached slice below quorum.

### Issue 4909

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions-transcribed-image-class.md:110` reads
"Across the corpus there are 210 aligned blockquote pairs,",
and line 203 reads "Measured over all 211 aligned blockquote pairs it fires nine times:",
with nothing between naming where a pair was added.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The file gives two base populations for the same corpus,
so a reader cannot tell which base the refused ratio guard's threshold claim rests on.

### Issue 4910

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions.md:236` still reads
"(the archive block review removed it 5 of 6 on XingZ627 and XingZ628,",
and lines 237 to 239 list "kept it on XingZ626,",
"XingZ630 and XingZ631,"
and "rewrote it into an under-construction warning on XingZ629".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The tally says five removals while the same parenthesis lists two removals,
three keeps and one rewrite,
so a reader gets contradictory answers about whether the placeholder was mostly removed or mostly kept.

### Issue 4911

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-09-07-1114-to-2108-utc.md:486` still reads
"`bedrock-barrel.ts` takes the Bedrock surface out of `provider-barrel.ts`.",
and `doc/planning/translation-repair-openrouter-2026-09-03-2026-09-08-1607-to-2242-utc.md:795` reads
"the footnote exports moved to `footnote-barrel.ts` at the pipeline barrel's line budget;",
and a search of every tracked path on `origin/main` finds none of the three names.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The entries name three files that are not in the tree,
so a reader looking for the Bedrock,
provider or footnote surface has no path to open.

### Issue 4912

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-09-03.md:205` still reads "- **Rejected:",
line 206 reads "  re-routing a voice whose transient-retry ladder is exhausted.**",
line 355 reads "  **decided:",
and line 356 reads "  120 s**,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
CommonMark renders each bold span across the line break exactly as written,
so the text departs from rules MD8 and MD6 while misleading no reader.

### Issue 4913

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-open-decisions.md:3` still reads "STATUS ON 2026-08-26:",
line 4 reads "EVERY QUESTION IS ANSWERED,",
line 229 reads "Every numbered question in this document is answered.",
and the section at line 204,
"## Question 13:
entry time to complete after quality hardening",
ends at line 225 with the protocol paragraph and records no answer.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the status stops looking,
while the Question 13 section still holds no option,
ruling or decision.

### Issue 4915

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-09-03.md:277` still reads
"- **The Parasail ignore and the OpenInference ignore both held**:"
with line 282 "no DeepSeek Flash stream on OpenInference.",
while `doc/planning/translation-repair-openrouter-2026-09-03-2026-09-04-0454-to-0545-utc.md:318` to 322
record the misspelling `openinference`,
that "the ignore had never reached the wire."
and that OpenInference served 43 streams;
no note is appended at the earlier entry.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader takes the 09-03 bullet as evidence that the OpenInference ignore worked,
where the next day's entry records that the ignore was never in force.

### Issue 4916

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-09-25-0022-to-0600-utc.md:459` still holds only ":",
line 460 begins "SETTLED in 17.2 min,",
line 464 begins "`CuspariaKLSY15` ran on frozen `e57a2589c` (class one hundred twenty-one),"
with no heading above it,
and the Entries block at lines 5 to 13 still lists eight names without CuspariaKLSY15.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The index and the headings each count eight reads while the file holds nine,
so a reader inventorying the reads misses the CuspariaKLSY15 read.

### Issue 4917

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-09-26-classes-138-to-149.md:110` still reads
"The en_CA scan reads the same three US spellings as hulicaijia29 (`center`,",
with `realize` and `mom` at lines 111 and 112,
while lines 59 to 66 of the same file record that all three were false positives
and "`realize` is Canadian spelling,"
"which takes -ize."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who finds the check list takes away a wrong classification of realize
and a failed check the same file withdraws.

### Issue 4918

Verdict:
`holds`.
Evidence:
the note sits only at `doc/planning/translation-repair-openrouter-2026-09-03-2026-09-26-classes-150-to-159.md:686`,
"Suite PASS counts are therefore counts of `describe` blocks,"
and line 687 "not tests;",
while the record's front matter and other files carry no such note;
for example `doc/planning/translation-repair-openrouter-2026-09-03-2026-09-27-to-2026-09-28.md:94` reads
"The full suite passed 1174 at `b45000747`."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader comparing PASS numbers across the record reads describe-block counts as test counts
and infers coverage the number does not carry.

### Issue 4919

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-09-25-0630-to-0850-utc.md:105` still reads
"launched 08:48 UTC):",
and line 106 reads "SETTLED at 09:23 UTC in 33.5 min,",
a span of 35 minutes.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The three figures printed for one run cannot all be right,
so a reader takes an inconsistent duration as a measured figure.

### Issue 4920

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-15.md:266` to 271 still print
"11,874,915 ms against TianqiChen66624's 10,629,332 ms.",
"540 rounds took 11.10 h of calls,"
and "calls in flight averaged 5.64 (`run-timing-report`).",
while 11.10 h of calls over the 3.30 h pass gives 3.36;
lines 49 to 51 in the same file divide the same kinds of figure for the earlier run
(17.10 h over 10,629,332 ms gives the printed 5.79).
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The printed in-flight average is not the pass's call hours over its pass time,
and `doc/planning/translation-repair-openrouter-2026-09-03-2026-10-18.md:173`
quotes it as comparable evidence about concurrency.

### Issue 4921

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-21-gemma-lift-restart-zheermao22-run.md:568`
still reads "`repairFindings` is 63 lower,",
and lines 570 to 574 list "`stage-voice-lost` 34 (97),",
"`stage-roster-incomplete` 32 (66),",
"`panel-packet` 59 (62),",
"`select-self-vote` 10 (7),",
"`duplicate-issue-merged` 8 (3),",
a fall of 92.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The named kinds sum to a fall of 92 against the stated drop of 63,
so a reader cannot reconcile the breakdown with the figure it explains.

### Issue 4922

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-21-gemma-lift-restart-xingz6017-providers.md:150`
still reads "`seat unreachable` appears on 3043 lines:",
line 151 reads "1200 for `gemma-4-e2b` and 1 for `gemma-4-31b` (the Bedrock credential),",
and lines 152 to 155 read "and 1843 for out of budget (Qwen 764,"
"Kimi 397,"
"`glm-5.3` 682).",
whose parts sum to 3044.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated total is one short of the five parts printed under it,
and that total is the figure the run's class verdict carries forward.
