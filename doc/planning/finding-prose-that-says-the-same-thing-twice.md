# Finding prose that says the same thing twice

**Written by Claude**,
2026-12-26.
Status:
open.
Nothing is adopted or built.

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

## What follows from it

These are suggestions,
not decisions.

- Pairs from 0.8 up can be reported as they are.
- Lower pairs need a language model to judge them,
  because most only share a topic.
- Only one of the twelve hand-made rewordings reached 0.8,
  so a report without a judge misses thorough rewordings.
- `AGENTS.md` and `doc/philosophy/agents.md` state and explain the same rules on purpose,
  so that pair of files needs an exemption.
- slopo 0.9.1 embeds code only:
  it has no Markdown parser and refuses other file extensions.
- [jscpd](https://github.com/kucherenko/jscpd) reads Markdown and compares words.
  It has not been run here.

## Cost of the whole repository

The live Markdown holds 104969 passages.
At the measured tokens per passage a first full run costs about 0.70 US dollars
at [Voyage's list price](https://docs.voyageai.com/docs/pricing).
Later runs need only the changed passages.
A judging model costs extra,
and that is not measured.

## Next step

The owner chooses what the first version does.
