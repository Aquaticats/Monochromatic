# Finding prose that says the same thing twice

**Written by Claude**,
2026-12-26.
Status:
built and in use,
released as an alpha on GitHub since 2026-12-26.
Since 2026-12-27 the tool compares whole places instead of single paragraphs:
"The method for places" describes it,
and the sections on the first version stay as its record.

## What the owner decided

- A copy that `file-enforcer` generates is allowed,
  and the files it is generated from are always scanned.
  So `AGENTS.md` and `CLAUDE.md` pass as they are.
- On `jscpd`,
  which compares words:
  "it at least can't detect content written in 2 ways but expressing exactly the same idea."
- The meaning search uses Voyage,
  with a key the owner will supply.
  "please don't use that key yet" was said of the key slopo uses.
- The new key is kept by the `secret` command as `DUPLICATE_PROSE_VOYAGE_API_KEY`,
  and this search is the first real trial of that command.
  The owner makes the first run.
- Costs are tracked,
  although the owner's Voyage limits are almost unlimited.
- Everything is compared,
  decisions and troubleshooting notes included.
  Claude had recommended living documents only,
  and the owner asked:
  "Why not C when we have file-enforcer?"
  "Why everything is compared" has the answer.

## What was measured

### Copied words

A script compared paragraphs and list items of at least twelve words across tracked Markdown,
leaving out archives such as audits and handovers.
It found 870 that stand in more than one file.
302 of them are `CLAUDE.md` and its sources,
and 326 are the deliberate copy `package/done/variant-postcss`.
The other 242 need a look.

### Reworded ideas

Twelve `AGENTS.md` rules were reworded by hand
and searched for among 4989 real passages with `Qwen3-Embedding-0.6B`,
run offline on this computer.
Claude wrote the rewordings,
so they are a small and possibly easy sample.

- The right rule came first for ten of the twelve.
- No rewording shared more than two consecutive words with its rule,
  so a tool that compares words finds none of them.
- No score separates the same idea from the same topic.
  At 0.7 the search keeps four of the twelve and 1297 passage pairs;
  at 0.6 it keeps eleven and 23211 pairs.

### The same test with Voyage

The owner made this run on 2026-12-26 through the `secret` command.
`voyage-4-large` read 5024 passages for 277182 tokens,
which is 0.033 US dollars at list price.

- The right rule came first for nine of the twelve,
  against ten for the offline model.
  For a tenth,
  the first place went to the text in `doc/philosophy/agents.md` that explains the same rule.
- All twelve decoys,
  which share the topic and say something else,
  scored lower than the rewording,
  against eleven for the offline model.
- At 0.7 it keeps four of the twelve and 639 passage pairs;
  at 0.6 it keeps eight and 5988 pairs.
- Twelve rewordings are too few to call either model better.

### How many proposed pairs are real

Each passage was paired with the passage nearest to it in another file,
which gives 4421 pairs.
Claude read twelve random pairs from each band of scores,
alone and once.

- 0.8 and higher,
  80 pairs:
  nine of twelve say the same thing.
- 0.7 to 0.8,
  354 pairs:
  one of twelve,
  a rule and the text that explains it.
- 0.6 to 0.7,
  1348 pairs:
  one of twelve.
- Lower than 0.6,
  2639 pairs:
  none of twelve.

### Voyage's rerankers

A reranker reads both passages together and scores the pair,
where an embedding scores each passage alone.
Every pair was scored in both directions and the two scores averaged.
The searches in this section used 5024 passages and their ten nearest neighbours in other files.

- All twelve hand-made rewordings scored higher than every decoy with each of the five setups tried.
- With `rerank-3-lite`,
  0.65 keeps ten of the twelve and 534 passage pairs.
  By embedding score alone,
  keeping ten takes 42953 pairs.
- One rewording was never proposed,
  because its rule is not among its ten nearest neighbours.
- 290 of the 296 pairs from 0.7 up came from the five nearest neighbours.
- Claude read twelve new random pairs from each band,
  alone and once.
  From 0.8 up,
  eleven of twelve say the same thing.
  From 0.65 to 0.8,
  three of 24 do.
- Letting all five setups vote was no better than the best single one,
  which was `rerank-2.5` told to accept the same idea and to refuse the same topic.
  The sample was drawn with the scores of `rerank-3-lite`,
  which favours the others,
  so this order is not settled.
- The search took 38 seconds.
  All tests together cost 0.25 US dollars at list price.

## Proposed first version

These are suggestions,
not decisions.
The owner's word on it:
"Voyage only,
but there are a lot of things we can do with just voyage,
and slopo,
the de-facto prior art for this new tool,
has many built in logics too to deal with a single embedding model's unreliability."

1.  Read tracked Markdown,
    without the files `file-enforcer` generates,
    archives and logs.
    Keep `AGENTS.md` and `doc/philosophy/agents.md` from being compared with each other,
    because one explains the other.
2.  Embed each passage with `voyage-4-large`,
    and keep the result by a hash of the text,
    so only changed text costs again.
3.  Take each passage's five nearest neighbours.
4.  Score those pairs with `rerank-3-lite`,
    and score what is left from 0.65 up again with `rerank-2.5` and the instruction.
5.  Report in two ways,
    as slopo does.
    A report on everything shows pairs from 0.72 up.
    A check of a change shows pairs from 0.62 up,
    but only for passages the change touches,
    where a few false alarms cost little.
    "Which score decides" has the measurements behind both numbers.
6.  Taken over from slopo as ideas:
    pairs that share a passage become one group,
    copies that lie far apart rank higher,
    and a dismissed group stays dismissed until its text or path changes.

slopo is under AGPL-3.0-or-later,
so its code is not copied.

A first run over all 104969 live passages costs about 3 US dollars at
[Voyage's list price](https://docs.voyageai.com/docs/pricing),
scaled up from the test.
Every request's tokens and cost are written down.

## Accepted, and what the build adds

The owner chose "A:
Build it (Recommended)" on 2026-12-26,
for a new package that only reports and never blocks a commit.

**Written by Claude**,
decided while starting the build:

- The package is `package/duplicate-prose/cli`,
  a Rust crate,
  and its command is `duplicate-prose`.
  TypeScript was chosen first,
  on the time of the search alone and because the owner reads it best.
  The owner asked about memory and said that they read Rust too,
  "just not as proficient".
  Rust then did better on both counts,
  as "Memory and time of the neighbour search" shows.
- `file-enforcer` gets a command that lists every path it generates.
  Asking `file-enforcer explain` took about 0.2 seconds for each file with twelve calls at once,
  which is eight minutes for the live Markdown.

### Memory and time of the neighbour search

Measured on 2026-12-26 with 104969 vectors
(the real ones of the test,
repeated) and four threads,
on a computer that was busy with other work.
The times are scaled up from a few passages for each thread.

- Rust,
  every number of a vector kept as one byte,
  all of it in memory:
  108 to 109 MB at the peak,
  1.6 to 2.3 minutes when built for this processor
  and 3.1 to 3.6 minutes when built for any x86-64 processor.
  It finds 99.5 percent of the true five nearest.
- Rust,
  the first 256 numbers in memory and whole vectors read from disk:
  105 to 112 MB,
  1.5 to 15.5 minutes.
  The search itself takes under three of them;
  the rest is reading,
  which depends on how busy the disk is.
- TypeScript,
  in the same way:
  247 to 250 MB,
  6.9 to 14.7 minutes.

Written by Claude:
the tool keeps one byte for each number and never reads a vector from disk during the search.
It uses four threads unless told otherwise.
A test holds the peak memory at full size.

### File format

The owner asked for a standard format for the vectors.

Written by Claude:
everything that was paid for (vectors,
reranker scores and the cost of each request) is kept in one SQLite file,
as slopo does.
A vector is a blob with one signed byte for each number,
which is how [sqlite-vec](https://alexgarcia.xyz/sqlite-vec/api-reference.html) reads `int8` vectors,
so common tools can open and search the file.

- SQLite grows by a few passages at a time,
  finds a vector by the hash of its text,
  and survives a run that is cut off.
  Reading whole vectors through it took 5 to 7 MB more memory than a plain file.
- [safetensors](https://github.com/huggingface/safetensors) is a header followed by one block of numbers without gaps.
  It suits a finished set of vectors:
  adding one changes the header,
  and it has nowhere to look up a text.

### Which score decides

**Written by Claude**,
measured on 2026-12-26 with the 108 judged pairs.
The averaged score of `rerank-2.5`,
asked with the instruction,
decides what is shown.
The score of `rerank-3-lite` only picks what the second model reads.

- The report on everything shows pairs from 0.72 up.
  Of the 84 judged pairs that come from the repository it shows 18,
  15 of them real,
  and finds 15 of the 22 real ones.
  Of the twelve hand-made rewordings it finds eight.
  With `rerank-3-lite` from 0.8 up it would be 14 of 16,
  14 of 22,
  and one of twelve.
- The check of a change shows pairs from 0.62 up:
  29 pairs,
  20 of them real,
  and eleven of the twelve rewordings.

The judged pairs were drawn in equal numbers from each band of scores,
and low bands hold far more pairs,
so the share of false pairs in real use will be higher than this near the cut-off.
Claude judged one of these pairs differently on two readings,
which shows how firm the labels are.

### Which pairs the second model reads

The owner chose on 2026-12-26 that `rerank-2.5` reads the pairs `rerank-3-lite` gives 0.65 or more.
The first value was 0.55.
In the test with 5000 passages under 5 percent of the pairs passed it;
in the whole repository 42 percent did,
measured on the first 39 percent of the pairs,
because nearest neighbours lie much closer among 95000 passages.
That made the first full run dearer than the 3 US dollars the owner had been told.

- From 0.65 up 23 percent of the pairs pass.
- All 26 judged pairs the report shows pass it,
  and 28 of the 31 real ones the check of a change shows.
  The check looks at few passages,
  so it can use the lower value.

### First real run

On 2026-12-26 `duplicate-prose embed` gave all 95065 different texts of the repository a vector:
98 requests,
6879783 tokens,
0.83 US dollars at list price,
533 seconds.
The file took 446 MB,
because the table was declared `WITHOUT ROWID` and each row spilled into a page of its own.
An ordinary table with an index takes 136 MB,
measured with rows of the same size;
the next schema version changes to it.

### First full scoring and report

Finished 2026-12-26T06:28:00-05:00,
over 95000 passages and 398223 pairs.

- All requests so far cost 5.80 US dollars at list price,
  and the tests before them 0.25.
- The run that finished the work took 19 minutes:
  five for comparing vectors,
  the rest for Voyage.
  The most memory seen,
  looking every 15 seconds,
  was 219 MB.
- `report` takes 8.3 seconds and 81 MB.
- Three faults showed only in real use and are fixed with tests:
  a paragraph longer than the rerankers read ended the run,
  so did a rate limit that lasted longer than three seconds,
  and so did a paragraph another session changed between `embed` and `score`.
- Every worktree uses the database of the main checkout.

The report has 8991 groups with 17005 passages in 2174 files.
Claude read 50 random ones,
ten from each band of scores,
alone and once:
38 say the same thing.
Near the cut-off,
from 0.72 to 0.76,
it was eight of ten,
so the cut-off is not too low.

What the groups are,
sorted by the folders their files stand in:

- 4383 hold only records:
  decisions,
  troubleshooting notes and a few dated or handover files inside packages.
  Plans,
  audits and the handover folder were never compared,
  because the settings leave them out.
  Many of them quote the same words of the owner,
  or fill in the same template.
- 2182 hold one living document and records.
- 2240 hold two or more living documents.
  Of these,
  1046 score 0.8 or more.
- 164 are translations of the website's pages.
  The settings leave them out since.
- 22 are licence texts,
  and those kept in a `notices` folder are left out since.

The two files that repeat each other most are the `README.md` and the `SPEC.md` of `package/git-policy/cli`,
in 297 groups.

### The first check of real changes

On 2026-12-26 `check` looked at what 233 commits of one morning changed:
124 passages.
It found 85 pairs,
took 10.6 seconds and cost 0.017 US dollars.
A second run took 3.7 seconds and cost nothing.
The most memory seen was 190 MB.

### How often the report is right, and how much it misses

The owner asked on 2026-12-26 for at most 5 percent wrong and at most 5 percent missed,
and said "Voyage provides enough".
That goal is not reached.

Claude Sonnet read 500 items without seeing a score:
300 random groups of the report and 200 pairs from below its cut-off.
Asked twice about the same 100 items,
it gave the same yes or no each time.

- In 38 of the 300 reported groups the whole paragraphs say the same,
  and in 204 more they share one full statement and add others.
- Of the 200 pairs from below the cut-off one says wholly the same,
  but 66 of the 120 between 0.55 and 0.72 have a full statement in common.
  So the report misses most of those.

A paragraph is therefore too coarse,
and single sentences were tried:
296 pairs of sentences,
judged by Claude Sonnet and by DeepSeek,
each alone
([the pairs with both answers](finding-prose-that-says-the-same-thing-twice-evidence/judged-sentence-pairs-2026-12-26.jsonl)).

- The two judges agree on 239 of the 296.
  Most of the rest is one kind:
  the same sentence about two different things,
  such as "No issue was filed" in the notes on two defects.
- Six questions were put to both `rerank-2.5` and `rerank-3`,
  with and without the surrounding paragraph,
  beside two embeddings.
  `rerank-3` follows such a question although Voyage documents that for `rerank-2.5` only,
  and does best when asked whether the two are paraphrases.
- On the 239 clear pairs that single score is 75 percent right while it finds 75 percent.
  Held to 95 percent right it finds 34 percent;
  held to 95 percent found it is 52 percent right.
- All Voyage scores together,
  weighed by a small model that was tested on pairs it had not seen,
  are no better.

The owner then decided three things on 2026-12-26:

- The same sentence about two different things is a repeat,
  "but we shouldn't really count sentence by sentence?
  This question reveals a bigger problem."
- "Voyage only,
  Voyage offers a lot of stuff."
- "Minimum:
  At least 40 words."
  Of the reported groups with a paragraph of 12 to 15 words 60 percent were right,
  and 93 percent of those with 40 words or more.

So whole places were compared:
the text below one heading,
at least 40 words,
cut near 400.
`rerank-3` was asked whether a person who looks after both would write them only once,
in both directions,
and the higher score counts.
The judges chose between "mostly" the same,
one whole "point" in common,
and "no".
On 281 pairs of a first sample they never said "mostly" and "no" about the same pair
([all judged pairs](finding-prose-that-says-the-same-thing-twice-evidence/judged-places-2026-12-26.jsonl)).

- The cut-off 0.69 came from the first sample,
  where it was 95 percent right and found 83 percent.
  That sample held only pairs already matched,
  so it flattered the result.
- On 300 of 5000 random candidates,
  judged afterwards,
  0.69 was 66 percent right and found 73 percent.
  Held to 95 percent right,
  the score finds 60 percent by Sonnet's answers,
  and 68 percent of the pairs where both judges agree.
- On those agreed pairs a cut-off of 0.75 shows 32 of the 38 repeats and none of the 111 others,
  and 0.60 shows all 38 repeats with 27 of the others.
  Weighed by how common such pairs are,
  that is 68 percent found,
  and 36 percent right.
- Combining all scores finds 64 to 68 percent at 95 percent right,
  which is no clear gain.
- Pairs with only one point in common count as neither right nor wrong here.
- `rerank-3-lite` with the same question picks nearly the same pairs for less than half the price.

The owner was then asked whether to build a strict report with a cut-off of 0.75,
and chose "B:
Keep researching first".

What helped most is measuring the overlap itself.
Each statement of the shorter place is put to `rerank-3` and `rerank-2.5` with the whole other place,
and the question is whether that place says it.
The average,
weighed by words,
is the share of the shorter place that the other one says.
A small rule weighs it together with the scores for the whole places,
the overlap the other way round,
the lengths and the share of common words.

- Frozen with its cut-off before a third sample was drawn,
  it showed 112 of 1200 new candidates.
  Sonnet called 75 of them mostly the same,
  35 one whole point in common,
  and 2 no repeat.
  It found 59 percent of the places that are mostly the same.
- Trained on all three samples,
  848 judged pairs,
  and always tested on files it had not seen,
  it does better at a lower cut-off.
  "Wrong" is the share of shown pairs that say nothing twice,
  and "found" the share of the places that are mostly the same.
  - By Sonnet's answers on the third sample:
    80 percent found with 6.2 percent wrong,
    95 percent found with 13.0 percent wrong.
  - Where both judges agree on the third sample:
    95 percent found with 5.6 percent wrong.
  - Where both agree on the second and third sample:
    85 percent found with 4.3 percent wrong,
    95 percent found with 8.9 percent wrong.

So the two limits are nearly reached on the clear cases and not on the doubtful ones.
[The rule and its cut-off](finding-prose-that-says-the-same-thing-twice-evidence/rule-frozen-before-the-fourth-sample.json)
were frozen for a fourth sample of 1000 new candidates,
320 of them judged.
It missed none of the 49 places that both judges call mostly the same,
and 7.6 percent of what it showed was wrong.

"Mostly the same" means that about half of the shorter place is repeated,
but the rule averaged over all its statements.
With the best matching half of the statements instead,
every variant tried stays within both limits on the clear cases,
always tested on files it had not seen:
887 judged pairs of the samples two to four,
161 clear repeats and 188 clear others.
That idea came after the samples were read,
so a fifth sample had to confirm it.

### The method for places

1.  A place is the text below one heading,
    made of its paragraphs of at least 12 words,
    cut before it passes 400 words,
    and left out under 40 words.
2.  `voyage-4-large` gives each place a vector.
    Its ten nearest places in other files with a similarity of 0.5 or more are candidates.
3.  `rerank-3-lite` is asked in both directions whether the other place says it again:
    the instruction `once`.
    Pairs whose higher score is 0.62 or more go on.
    The query is this sentence,
    a line break,
    `Text: ` and the place:
    "Relevant means that the document says again what the text says,
    in any wording,
    so that a person who looks after both would write it only once."
4.  `rerank-2.5` is asked the same.
    Pairs from 0.54 up go on.
5.  Each statement of the shorter place is put to `rerank-3-lite` with the whole longer place,
    and each statement of the longer one with the whole shorter place:
    the instruction `says`.
    The query is built the same way from "Relevant means that the document says what the text says,
    in any wording.
    The document may say much more.
    A document that only has the same subject,
    or says something else about it,
    is not relevant."
    The signal is the word-weighted average of the best matching half of the shorter place,
    and of as many words of the longer one.
6.  [The rule](finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places.json)
    weighs these with the ratio of the lengths,
    the logarithm of the shorter length and the share of common words.
    Pairs from -0.25 up are shown.
    [Worked examples](finding-prose-that-says-the-same-thing-twice-evidence/rule-for-places-worked-examples.json)
    hold every number of 40 pairs.
7.  The report is one list,
    the strongest result first,
    and each hit shows the statement of each place that the other one repeats most clearly.

The rule was fitted on all 1524 judged pairs.
The earlier fit,
with the cut-off -0.2,
stands in the Git history of its file,
and the next paragraphs measure that one.

On the clear cases of samples two to four this is 4.3 percent wrong and 96.7 percent found.
By Sonnet's answers alone,
doubtful pairs included,
it is 9.4 percent wrong and 93.4 percent found.
Any cut-off from -0.1 to -0.3 stays within both limits on the clear cases.

The fifth sample did not confirm it.
The rule and its cut-offs were committed before the sample was drawn:
1000 new candidates,
356 of them judged by both judges.

- On the clear cases 5.9 percent of what it showed was wrong,
  and it found 94.7 percent.
  Drawing the judged pairs again puts the wrong share between 3.4 and 8.6 percent,
  and the found share between 86.5 and 100 percent.
- By Sonnet's answers alone it is 9.4 percent wrong and 90.8 percent found,
  by DeepSeek's alone 9.1 and 87.0.
- All but one of the 17 clearly wrong pairs have a result under 0.25,
  close to the cut-off.

So the rule was near both limits and held neither for certain.

Refitted on all 1524 judged pairs,
the same signals do better than the fifth sample alone suggests.
Each of the samples two to five was tested with a rule and a cut-off that came from the other samples only.

- On the clear cases 4.0 percent is wrong,
  between 2.4 and 5.7 when the pairs are drawn again,
  and 96.0 percent is found,
  between 92.0 and 99.0.
- By Sonnet's answers alone it is 8.4 percent wrong and 92.0 percent found,
  by DeepSeek's alone 6.9 and 89.1.
- `rerank-3` and `rerank-2.5` for the statements,
  shared rare words,
  shared runs of three words and the distance to other neighbours change these numbers by less than that spread.

The clear cases leave out most of what is shown.
Of the shown pairs,
weighed by how common they are:

- 23 percent are mostly the same for both judges,
  and 16 percent for one of them.
- 50 percent share one point only for both judges.
- 7 percent are no repeat for one judge,
  and 4 percent for both.

Where both judges see at least one shared point,
51 percent of the pairs are shown.
So the limits hold only while a pair with one shared point is neither wrong when shown nor missed when not.
The rule shows 11.3 percent of the candidates,
about 23,000 pairs of places in the repository.
The owner was asked on 2026-12-26 whether two places that share one point and otherwise say different things are a repeat,
and chose "A:
Show it,
but don't score it".
The option also said that the tool would then be built and that the first full run costs about 17 US dollars.

What these numbers leave out:

- Two places that share one point only count as neither wrong nor missed.
- Repeats beyond the ten nearest places are not measured.
- The first run over the repository was expected to cost about 17 US dollars at list price:
  5.0 for the first pass,
  4.2 for the second,
  7.3 for the statements and 0.8 for the vectors.
  Asking `rerank-3` for the statements as well would make it about 45,
  for 3.0 instead of 4.0 percent wrong at 95 percent found.

### The finished tool against the judged pairs

The first full run ended on 2026-12-27T00:30:54-05:00.

- It compared 204345 pairs.
  56093 went on after the first step and 42589 after the second.
- It cost 17.05 US dollars at list price,
  took 54 minutes on a busy computer and used 463 MB of memory at its peak.
- The report has 9919 groups with 13088 places in 2022 files.
  It takes 11 seconds and 266 MB.

1207 judged pairs of the samples two to five still have the same text on both sides.
A pair counts as shown when both places stand in one group,
also when only other places of the group connect them.

- The tool treats 1189 of them as the measuring scripts did.
- On the clear cases 4.6 percent of what it shows is wrong and it finds 96.0 percent.
  Drawing the pairs again gives 2.7 to 6.8 and 92.0 to 99.3.
- By Sonnet's answers alone it is 9.4 percent wrong and 90.1 percent found,
  by DeepSeek's alone 7.6 and 90.2.
- Of what it shows,
  21 percent is mostly the same for both judges,
  and in 88 percent both see at least one shared point.

The rule was fitted on these same pairs,
so the test with samples it had not seen,
4.0 percent wrong and 96.0 percent found,
says more about new text.
That test counted five pairs of the website's Catalan and English pages as found;
the settings leave such pairs out,
and the numbers of the tool do not hold them.

### Whether another Voyage model finds more

The owner asked on 2026-12-26 whether
[contextualized chunk embeddings](https://docs.voyageai.com/docs/contextualized-chunk-embeddings) would help,
and how `voyage-code-3` compares with the `voyage-4` series.

17580 paragraphs of 604 living documents were embedded with each model.
Files with a mail address and those too long for one request were left out.
The same 1500 random paragraphs then asked for their five nearest neighbours in other files,
and the usual two rerankers read every proposed pair.
461 pairs scored 0.72 or more.
Found among them:

- `voyage-4-large`,
  in use,
  0.12 US dollars per million tokens:
  353.
- `voyage-4`,
  0.06:
  362.
- `voyage-code-3`,
  0.18,
  listed by Voyage as an older model:
  362.
- `voyage-code-4`,
  0.12:
  297.
- `voyage-context-4`,
  0.12:
  295.

Drawing the 1500 paragraphs again a thousand times puts `voyage-context-4` 33 to 84 pairs behind `voyage-4-large`
and `voyage-code-4` 34 to 81 behind.
`voyage-4` and `voyage-code-3` cannot be told apart from it.

`voyage-context-4` puts the rest of the document into each paragraph's vector,
which helps a question find its paragraph
and pulls equal ideas from different documents apart.
Its vectors also change with every edit of the file,
so a stored vector could not be kept by the paragraph's own text.

Neither a second model nor more neighbours is worth its cost.
Five of `voyage-4-large` find 353 pairs in 7500 read ones,
ten find 421 in 15000,
and five each of it and `voyage-context-4` find 392 in 13207.
Counted by paragraphs with at least one match it is 223,
226 and 225.

The rerankers judged the pairs,
no person did,
and they read each paragraph without its document.
The test cost 0.77 US dollars at list price.
Code was not measured;
slopo uses `voyage-code-4` for it.

### Why everything is compared

Claude had proposed to hide groups that hold only records,
because such a repeat "needs no action".
That was wrong:
the `concat` rule of `file-enforcer` writes one source text into several documents,
as it does for `CLAUDE.md`,
and generated files are skipped,
so a repeated record can be fixed like any other text.

The report of 2026-12-26T17:55:44-05:00 had 8828 groups,
4143 of them only in `doc/decision` and `doc/troubleshooting`:

- In 750 of these 4143,
  more than half of the passages open with a question of the filing checklist in the `troubleshooting-doc` skill,
  such as "Would the repo welcome our contribution?",
  often answered with "not applicable".
  The owner then chose that a note whose problem is not upstream's answers only the first question.
  The skill says so since,
  and 138 old notes lost about 300 answers that said nothing.
  Answers with a fact in them stayed,
  so 645 of these groups are left.
- In a sample of twenty,
  others were one fact copied between neighbouring notes.
- Hiding them would not change what a person sees first:
  none of the twenty groups printed by default holds only records.

A shared source changes every document made from it.
A record that must keep the words of its day gets a link or a dismissal with its reason instead.

### Clearing the repeats

The owner asked for the repeats of the first full report to be dealt with.
It had 9979 groups,
2133 of them from a score of 0.75 up and 458 from 0.9 up.
The work starts with the strongest,
and stops at 0.75 until the owner has seen examples of what is left.

Notes copied word for word into many records came first,
such as the one on the rename of the Git wrapper.
Each keeps its date and the current name and links to the one full list.

Then four families of documents were tried,
one agent for each,
with DeepSeek writing and Claude reading every change:
the READMEs of three shadow tools,
two notes on one terminal behavior,
the configuration of the Git wrapper in its README and its specification,
and the READMEs of the music player beside its design decisions.
Three of the four took out too much.
A README then said only that `SPEC.md` has the rule,
or sent a person who wants to install the player to a page for developers.
The rule that came of it is in [the README of the tool](../../package/duplicate-prose/cli/README.md#report).

The agents also judged each group they were given.
At a score of 0.75 or more they called 18 of 117 not a repeat,
and 47 a repeat that each reader needs in place.
Below 0.75 they called 46 of 93 not a repeat.
These families were picked because they repeat most,
so the shares do not hold for the whole report.

Comparing copies also finds outdated ones:
the README of the Git wrapper still said that certain lock files are removed,
which its specification had changed.

Every group from 0.9 up has a judgement since 2026-12-27.
Of the 458 at the start,
228 were reworked:
one place explains the matter,
and the others say the main thing and link to it.
The other 230 stay on purpose.
Claude read every change before it was merged,
and in about every second task put something back:
a warning,
an owner's words,
or a sentence that now said the opposite.
Two checks came of that and ran over every merge:
no quoted words may vanish from the repository,
and no two sections may only point at each other.

The report of that day has 10069 groups,
2119 of them from 0.75 up and 359 from 0.9 up.
The sum does not fall,
because the repository gains documents every day.
All 359 are in [the list of dismissals](../../duplicate-prose.ignore.txt),
each with its reason.
Many of them are reworked groups:
two places that both say the main thing still score high,
and are meant to.

A random sample of 14 groups between 0.75 and 0.9 was worked through as a trial.
Two were changed and saved two lines,
and 12 stay.
Of the 1760 groups in that range,
567 stand only in dated records and troubleshooting notes,
and 158 only between the README and the specification of the Git wrapper.

The owner chose "Only the Git wrapper" for that range on 2026-12-27,
over stopping,
which was the recommendation,
and over all of them.
The 73 groups that stood solely in its README and its specification that evening were worked through:
54 were reworked and 19 stay on purpose.
The README keeps what a person sees and types,
and the specification keeps the mechanism.
Claude read every change and put something back in seven of the ten branches.
One of them said that a program from before a restart is never taken for dead,
which is the opposite of what the wrapper does.
No group from 0.75 up is left in these two documents without a reason in the list.

## Open

- The other groups from 0.75 to 0.9 stay in the report and nobody works on them:
  a random sample gained two lines from 14 groups,
  and each change can take out something a reader needs.
- The rule and its cut-offs rest on 1524 pairs that two models judged,
  Claude Sonnet and DeepSeek.
  No person judged any.
- `rerank-2.5` is listed by Voyage as an older model.
