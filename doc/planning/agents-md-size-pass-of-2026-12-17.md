# Size pass over `AGENTS.md`, started 2026-12-17T01:20:47-05:00

The user asked to "Optimize the size of my AGENTS.md" in a grilling session.
Nothing in `AGENTS.md` changes before the user confirms the result.

The first pass is [`AGENTS.md` optimization](agents-md-optimization.md).
This pass has a record of its own because that file quotes retired rule codes,
which the forbidden-strings guard now refuses in any commit of it.

## Regrowth is expected

The user,
during this session:
"Optimizing AGENTS.md irregularly is expected and it's okay for growth like this to recur,
because model quirks,
my setup,
goals,
and the like change all the time."
So this pass proposes no size cap,
no standing budget and no change to how rules are added.

## Measured before the pass

Opus 5.5 tokens via `mise run //package/llm/token-count:count`,
bytes via `wc --bytes`,
rules by their code lines.

- The text that landed in `d03ec673e` on 2026-09-29:
   204 rules,
   31214 bytes,
   12930 tokens.
- `AGENTS.md` at `0fc00ece152`:
   308 rules,
   50908 bytes,
   19695 tokens.
- Between the two:
   107 rules added (7222 tokens),
   52 reworded,
   149 unchanged,
   and three gone.
- Generated `CLAUDE.md`:
   21305 tokens,
   of which the Claude-only preamble is 1617.
- Joining the lines inside each rule,
   with no word changed:
   `CLAUDE.md` falls to 19782 tokens and `AGENTS.md` to 18259.
   The `concat` rule of file-enforcer joins parts end to end and has no option that changes text,
   read from `file-enforcer.schema.json`.
- Codex reads up to 65536 bytes (`project_doc_max_bytes` in `~/.codex/config.toml`),
   so it still sees the whole file.

## Carried over from September

Adopted without asking,
open to veto:
the goal ranking,
the deletion authority,
the destinations for narrow rules,
codes kept by moved rules,
compact principles that stand in for many lint rules,
no formal adherence check,
and approval of before and after text in batches.
Compression keeps every number,
tool name and condition of a rule.

## Answers of round 1: 2026-12-17T01:22:32-05:00

The user picked these in the question tool.

- Which rules the pass goes through:
   "Whole file",
   so all 308 rules are reviewed again,
   the 149 unchanged since September included.
   Recommended was only the added and reworded ones.
- Line breaks in the generated `CLAUDE.md`:
   "Leave as is".
   Recommended was joining lines in the generated copy.
- Rules about this computer:
   "Split by cost of a miss",
   as recommended.
   A rule stays if missing it can lose data,
   kill sessions or stall work;
   a rule that only helps diagnose or measure moves to the skill for that work with its code.
- The Claude-only preamble:
   "Leave it out",
   so `.config/file-enforcer/claude-preamble.md` is not touched.
   Recommended was including it.

## Lint rules that overlap rules in the file: 2026-12-17T01:24:16-05:00

Read from `monochromatic-lint.config.jsonc`,
`package/config/oxlint/src` and the diagnostics in their sources.

- `rust/folder-uses-links` and `rust/file-order-in-folder` enforce `LYD`,
   `LYL` and `LYF` in the crates that switched them on.
   Their help text names the fix,
   so those three are candidates for one compact rule.
- `no-restricted-syntax/catch-binding` refuses a `catch` with no binding.
   It does not check that the value is logged or rethrown,
   so `LG2` still says more than the linter.
- `no-restricted-syntax/no-system-tmpdir` refuses the system temporary directory in TypeScript.
   `XTD` also covers commands,
   so it is not a pure restatement.

## Answers of round 2: 2026-12-17T01:27:29-05:00

The user picked the recommended option each time.

- Rules about starting and reviewing other agents:
   "Move the delegation-only ones".
   They go to the `pi-as-subagent` skill with their codes,
   merged with what it already says;
   the ones that also guide a session that does not delegate stay.
- Rules that say what a model already does unprompted:
   "Any regular reader".
   Such a rule goes only if Claude,
   DeepSeek and Codex are all judged to do it unprompted.
- Approval:
   "Changed rules in full".
   Each batch shows before and after text of every rule that changes,
   moves or goes,
   and lists the codes that stay.

Measured for the first answer from the tool calls in this machine's Claude Code transcripts,
for sessions begun after the `pi-as-subagent` skill was added on 2026-11-08:
7 of 9 sessions that delegated had loaded it before their first delegation.
Among sessions active since that date,
0 of 20 that edited Rust had loaded `dum-dum-non-ts` before the first such edit,
so a rule about Rust that must hold does not move there.
The counts come from pattern matches on tool input and say nothing about Pi or Codex sessions.
