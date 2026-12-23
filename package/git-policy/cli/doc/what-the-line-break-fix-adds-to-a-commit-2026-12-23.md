# What the line-break fix adds to a commit

Codex ran these measurements on 2026-12-23.
The branch build was a release build of `f82e5451fdbbc76e4e0692d776ca2033537fddbf`.
The main comparison was a release build of `f830bf89390ef70e0f136faccbb5116d323775e6`.
These observations are unapproved and non-final.
No independent reviewer checked them,
and they are open for owner review.

## What the branch adds

The branch's `markdown/autofix` policy can run the `semantic-line-breaks` rule.
Its fixture configuration was:

```jsonc
// package/git-policy/cli: fixture root monochromatic-git-policy-cli.config.jsonc
{"policies":{"final-newline":"off","markdown/autofix":["warn",{"rules":["semantic-line-breaks"]}]}}
```

Main has no `semantic-line-breaks` rule.
A real commit through the main build with that configuration exited 2 with this message,
with the fixture path removed:

```text
# package/git-policy/cli: main build commit refusal, with the fixture path removed
{"schemaVersion":1,"sequence":0,"type":"engine-failure","code":"config-invalid","message":"Configuration key policies.markdown/autofix[1].rules[0] names an unknown Markdown rule \"semantic-line-breaks\"; the shipped rule is \"lfs-image-url\".","hint":"Hint: if you just edited monochromatic-git-policy-cli.config.jsonc, fix the key the message names or revert the edit; an unknown key, a wrong type or an unknown policy id fails before any policy runs."}
```

Main therefore ran `markdown/autofix` at its default `warn`:

```jsonc
// package/git-policy/cli: fixture root monochromatic-git-policy-cli.config.jsonc
{"policies":{"final-newline":"off","markdown/autofix":"warn"}}
```

Both configurations set `final-newline` to `off` so that unrelated policy work stayed out of the comparison.

## Cases and inputs

- The small Markdown file was `a.md`.
  Its needs-breaks text was `# Heading NN` followed by `One sentence. Two sentence.` on one line.
  Its needs-none text had `One sentence.` and `Two sentence.` on separate lines.
- The large Rust file was this source file:
  `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_commit_timing_tests.rs`.
  That file is 219,023 bytes and 5,109 lines.
  Its needs-breaks variant joined the doc-comment lines of each paragraph with a space.
  Consecutive `///` or `//!` lines with the same indent and marker became one line.
  Blank lines,
  headings,
  list items,
  numbered items and fenced-code lines started a new line.
  The joined file was 215,797 bytes,
  with 4,416 lines and a longest line of 2,162 bytes.
  Its needs-none variant was the original file.
- The many-files case took the 192 files changed by commit `df31eed056251a43bcb7b0311b225e5519d3b087`.
  That commit's subject is `style(*): prose and doc comments break where the linter wants a line break`.
  Its parent tree was the needs-breaks input and the commit tree was the needs-none input.
  The tree had 75 Markdown files and 117 Rust files,
  9,217 lines added and 3,854 lines removed.
  Each side was about 4.95 MB.
  Each path came from `git show --name-only --format= df31eed056251a43bcb7b0311b225e5519d3b087`.
  The two sides were written with `git show <parent>:<path>` and `git show <commit>:<path>`.
- The control file was `control.txt`.
  It had the same text as `a.md` without the Markdown heading marker.
  Neither build's Markdown policy touched it.

## How the rounds ran

Every arm ran in its own throwaway repository.
It had its own `HOME`,
`TMPDIR`,
`XDG_CACHE_HOME`,
`XDG_STATE_HOME` and `XDG_RUNTIME_DIR`.
It had `GIT_CONFIG_NOSYSTEM=1` and `GIT_CONFIG_GLOBAL=/nonexistent-global-config`.
It had a hard link of the chosen release executable at `bin/git`.
Setup used `/usr/bin/git` with `PATH=/usr/bin:/bin`.
The timed command was:

```sh
# package/git-policy/cli: fixture base with native Git
/usr/bin/git -C "$fixture/repo" init --quiet --initial-branch=main
/usr/bin/git -C "$fixture/repo" config maintenance.auto false
/usr/bin/git -C "$fixture/repo" config gc.auto 0
```

The timed commit was:

```sh
# package/git-policy/cli: one timed commit in a fixture
git -C "$repo" commit --no-only --quiet --message=round-NN
```

The branch build needed `--no-only` because the commit named no path.
The `head-skip` arm added `--no-enforce-markdown/autofix` before `--no-only`.
Each fixture made two warm-up commits with needs-none text,
reset to its base commit,
and then ran the measured rounds.
Each round reset to the base commit,
staged fresh text,
and ran the arms in alternating order:

```python
# package/git-policy/cli: the measured round
ARM_ORDER = {0: ("head", "main", "head-dup", "main-dup"),
             1: ("main-dup", "head-dup", "main", "head")}
for r in range(1, rounds + 1):
    order = list(ARM_ORDER[(r - 1) % 2])
    if "head-skip" in arms:
        order.append("head-skip")
    for arm in order:
        fixture.reset_base()
        fixture.stage_round(r)
        args = ["git", "-C", str(fixture.repo), "commit"]
        if arm == "head-skip":
            args.append("--no-enforce-markdown/autofix")
        args.extend(["--no-only", "--quiet", f"--message=round-{r:02d}"])
        start = time.perf_counter()
        proc = subprocess.run(args, env=fixture.env, capture_output=True)
        wall_ms = round((time.perf_counter() - start) * 1000, 3)
        record = json.loads(
            (fixture.repo / ".git/monochromatic-git-policy-cli-commit-timing.jsonl")
            .read_text().splitlines()[-1])
```

The `head` and `head-dup` arms used the branch build and `main` and `main-dup` used the main build.
The duplicate arms have the same build and the same input,
so their ratio measures same-build spread.
A ratio is the median of the per-round ratios,
with the smallest and largest per-round ratio in brackets.
The wrapper's own record supplied `totalMs`,
`prepareMs`,
`gateMs` and the `policy markdown/autofix` spans.
Round one of each condition compared `git show HEAD:<path>` with the staged bytes.
The branch fixed the small Markdown file and the large Rust file.
It also fixed at least one Markdown and one Rust file of the many-files tree.
Main and every needs-none commit kept the staged bytes.

The two release executables were built outside the checkout from `git archive` copies.
The branch archive used `f82e5451fdbbc76e4e0692d776ca2033537fddbf`.
The main archive used `f830bf89390ef70e0f136faccbb5116d323775e6`.

```sh
# package/git-policy/cli: copy the two revisions into a temporary tree outside the checkout
mkdir -p "$work/head-src" "$work/main-src"
paths='.cargo package/git-policy/cli package/linter/monochromatic-lint'
paths="$paths package/forbidden-strings package/zfs/request-to-openzfs-kernel-device"
paths="$paths package/jsonc-edit/core-rust package/parallel-work-within-a-budget/core-rust"
paths="$paths package/starting-and-watching-programs/core-rust"
paths="$paths package/fix-packages-after-copying-a-folder/core-rust"
paths="$paths package/dependent-version-bump-check/core-rust"
paths="$paths package/catalog-specifier/core-rust"
paths="$paths package/disposable-test-folders/core-rust"
git archive f82e5451fdbbc76e4e0692d776ca2033537fddbf $paths | tar -x -C "$work/head-src"
git archive f830bf89390ef70e0f136faccbb5116d323775e6 $paths | tar -x -C "$work/main-src"
cargo build --release --locked --offline --bin monochromatic-git-policy-cli \
  --manifest-path "$work/head-src/package/git-policy/cli/Cargo.toml" \
  --target-dir "$work/target-head"
cargo build --release --locked --offline --bin monochromatic-git-policy-cli \
  --manifest-path "$work/main-src/package/git-policy/cli/Cargo.toml" \
  --target-dir "$work/target-main"
```

The measurement ran in this scope,
which allowed 800% CPU and 8 GiB of memory:

```sh
# package/git-policy/cli: the scope around the measurement harness
timeout 2400 systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=CPUQuota=800% --property=MemoryMax=8G --property=TasksMax=1024 \
  --property=RuntimeMaxSec=2400 --property=IOWeight=1 -- python3 "$work/measure.py"
```

The host was not held quiet.
The arms alternated inside every round,
and the duplicate arms show the spread of the host and the file system.

## Results

### Small Markdown file

For `a.md` needing breaks (15 rounds):

- The wall medians were 316 ms for head,
  369 ms for head-duplicate,
  359 ms for main and 378 ms for main-duplicate.
- The same-build ratios were head/head-duplicate 0.90 (range 0.24 to 2.10).
  Main/main-duplicate was 0.88 (range 0.12 to 2.66).
- The branch/main ratio was 0.96 (range 0.09 to 1.81).
- The wrapper's pre-forward `markdown/autofix` span was 6 ms for head and 5 ms for main.
  The post-commit span was 2 ms for both.
- The `head-skip` arm's wall median was 257 ms.
  Head/head-skip was 1.074 (range 0.371 to 2.247).
- The wall time stays within the same-build spread,
  and the policy span differs by about 1 ms.

For `a.md` needing none (15 rounds):

- The wall medians were 165 ms for head,
  162 ms for head-duplicate,
  171 ms for main and 168 ms for main-duplicate.
- The same-build ratios were head/head-duplicate 0.99 (range 0.26 to 1.98).
  Main/main-duplicate was 0.94 (range 0.42 to 3.48).
- The branch/main ratio was 1.007 (range 0.483 to 1.271).
- The pre-forward `markdown/autofix` span was 4 ms for both builds.
- The wall time stays within the same-build spread.

### Large Rust file

For `large.rs` needing breaks (5 rounds):

- The wall medians were 14,277 ms for head,
  14,483 ms for head-duplicate,
  548 ms for main and 208 ms for main-duplicate.
- The same-build ratios were head/head-duplicate 0.957 (range 0.937 to 0.999).
  Main/main-duplicate was 3.195 (range 0.530 to 5.012).
  Main's wall time is small enough that its duplicate fixtures differed by more than three times.
- The branch/main ratio was 24.738 (range 11.155 to 47.333).
  Every round's ratio stayed larger than 11,
  outside both same-build ranges.
- The wrapper's total median was 13,934 ms for head and 181 ms for main.
  The branch's `prepareMs` median was 13,849 ms.
  Its pre-forward `markdown/autofix` span was 13,827 ms (range 13,047 to 14,622).
  Its post-commit `markdown/autofix` span was 50 ms,
  and its `gateMs` median was 50 ms.
  Main's pre-forward span was 3 ms and its `gateMs` median was 0 ms.
- The branch/main wall ratio is the positive control.
  The measurement sees a large difference where the rule has work to do.

For `large.rs` needing none (15 rounds):

- The wall medians were 267 ms for head,
  269 ms for head-duplicate,
  174 ms for main and 196 ms for main-duplicate.
- The same-build ratios were head/head-duplicate 0.98 (range 0.70 to 1.09).
  Main/main-duplicate was 0.88 (range 0.74 to 1.43).
- The branch/main ratio was 1.518 (range 1.096 to 1.849).
- The wrapper's total median was 155 ms for head and 54 ms for main.
  The branch's pre-forward `markdown/autofix` span was 50 ms against main's 3 ms.
  Its post-commit span was 46 ms against main's 0 ms.
  Its prepare median was 54 ms against main's 7 ms.
  Its `gateMs` median was 47 ms against main's 0 ms.
- Even with no break to insert,
  the branch still pays for the rule over the Rust doc comments.
  The median wall time is about half again as long,
  and the ratio range is greater than 1.

### Many changed files

For the 192 files needing breaks (12 rounds):

- The wall medians were 1,910 ms for head,
  2,570 ms for head-duplicate.
  They were 1,624 ms for main and 1,084 ms for main-duplicate.
- The same-build ratios were head/head-duplicate 0.78 (range 0.16 to 1.07).
  Main/main-duplicate was 1.37 (range 0.22 to 5.51).
- The branch/main ratio was 1.457 (range 0.336 to 3.112).
  The wall ratio range overlaps both same-build ranges,
  so wall time alone does not separate them here.
- The wrapper's prepare median was 1,086 ms for head and 164 ms for main.
  The pre-forward `markdown/autofix` span was 906 ms for head (range 728 to 1,236).
  Main's pre-forward span was 152 ms (range 115 to 244).
  The duplicate fixtures were 913 ms (range 639 to 1,854) and 148 ms (range 115 to 510).
  Head also wrote corrected blobs in a median 84 ms and entries in 3 ms.
  The post-commit span was 126 ms for head and 139 ms for main.
- The wrapper's own spans separate the added pre-forward policy work consistently.
  The commit landing waits in wall time obscure it.

For the 192 files needing none (12 rounds):

- The wall medians were 2,452 ms for head,
  2,836 ms for head-duplicate.
  They were 2,391 ms for main and 3,280 ms for main-duplicate.
- The same-build ratios were head/head-duplicate 1.10 (range 0.31 to 4.45).
  Main/main-duplicate was 0.90 (range 0.40 to 1.52).
- The branch/main ratio was 1.079 (range 0.391 to 3.351).
- The pre-forward `markdown/autofix` span was 145 ms for head and 178 ms for main.
  The post-commit span was 208 ms for head and 199 ms for main.
- No added cost shows outside the spread on already compliant files.

### Control file

For `control.txt` needing breaks (15 rounds):

- The wall medians were 219 ms for head,
  207 ms for head-duplicate,
  217 ms for main and 199 ms for main-duplicate.
- The same-build ratios were head/head-duplicate 1.01 (range 0.57 to 4.31).
  Main/main-duplicate was 1.03 (range 0.52 to 2.17).
- The branch/main ratio was 1.168 (range 0.861 to 3.831).
- The pre-forward `markdown/autofix` span was 3 ms for both builds.

For `control.txt` needing none (15 rounds):

- The wall medians were 224 ms for head,
  208 ms for head-duplicate,
  238 ms for main and 190 ms for main-duplicate.
- The same-build ratios were head/head-duplicate 1.12 (range 0.17 to 6.63).
  Main/main-duplicate was 1.41 (range 0.38 to 4.07).
- The branch/main ratio was 1.103 (range 0.475 to 4.334).
- The pre-forward `markdown/autofix` span was 4 ms for head and 3 ms for main.
- The control file shows no difference.
  The large Rust file needing breaks shows the measurement can see one.

## Where the slow case spends its time

The branch's own record for one `large.rs` needing-breaks commit had these fields.
This was a separate probe fixture commit,
not one of the round medians in Results.

- `totalMs` 14,061,
  `prepareMs` 13,966,
  `buildMs` 11,
  `submitMs` 28 and `gateMs` 50.
- The pre-forward `markdown/autofix` span was 13,943 ms with two calls.
- The post-commit `markdown/autofix` span was 49 ms.
- Blob write took 7 ms and entry write took 2 ms.

So the pre-forward policy holds almost all of the added time.
The Git landing steps stay near tens of milliseconds.
The rule itself is in [markdown_semantic_breaks.rs](../../../linter/monochromatic-lint/src/markdown_semantic_breaks.rs).
Its `semantic_line_breaks` function starts at line 110 and plans breaks and joins for every paragraph.
The linter's fix loop reports a change on its first pass and then stops on the unchanged source.
That loop is in [run_file.rs](../../../linter/monochromatic-lint/src/run_file.rs),
with the message at line 148.

On the same joined `large.rs`,
the installed `monochromatic-lint 0.5.2-alpha.35` tool took:
This is the version the branch's linter crate declares.

- 11,742 ms wall and 11,227 ms user CPU for a check that printed 651 `markdown/semantic-line-breaks` findings.
- 11,806 ms wall and 11,711 ms user CPU for a fix.
  The fix reported `fix loop changed the source in 1 pass(es) and stopped as Unchanged`.
- `strace -c` recorded 0.248 seconds of syscall time over the check,
  mostly one `futex` wait.
  The rest is user CPU.

No profile inside the rule was taken.
Hardware counters are blocked on this machine (`perf_event_paranoid=2`).
The attribution stops at the policy span,
the linter check,
the fix loop and the absence of file-system or syscall time.
The rule's cost on a large rustdoc-bearing file is the open finding for a follow-up change.

## What a reader should take from this

- On a tiny Markdown commit,
  the line-break fix adds about 1 ms of policy time.
  It makes no distinguishable wall-time change;
  `head-skip` shows the same wall result within its spread.
- On the 219 KB Rust file with text needing breaks,
  the commit takes about 24 times as long as main by wall median.
  The range was 11 to 47,
  almost all in the pre-forward `markdown/autofix` policy.
- On the same Rust file with text already broken,
  the branch still pays about 96 ms of policy spans.
  It shows about half again the wall median.
- On the real 192-file commit needing breaks,
  the wall ratio is masked by landing waits.
  The wrapper's pre-forward policy span is consistently about six times main's,
  906 ms against 152 ms.
- The `.txt` control shows no difference.
  The large Rust file needing breaks shows the measurement can see a large one.
