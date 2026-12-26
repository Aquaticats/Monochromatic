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

## What follows from it

These are suggestions,
not decisions.

- Meaning search is good at proposing pairs and poor at judging them.
  A language model has to read each proposed pair and say whether both state the same idea.
- slopo 0.9.1 embeds code only:
  it has no Markdown parser and refuses other file extensions.
- [jscpd](https://github.com/kucherenko/jscpd) reads Markdown and compares words.
  It would be a cheap first pass for pasted text,
  and it has not been run here.

## Next step

Run the same twelve rewordings through `voyage-4-large` when the owner's key arrives,
and compare it with the offline model.
[Voyage's price](https://docs.voyageai.com/docs/pricing) is 0.12 US dollars per million tokens,
so the test costs about 0.03 dollars.
The test script writes the tokens and cost of every request to a file.
