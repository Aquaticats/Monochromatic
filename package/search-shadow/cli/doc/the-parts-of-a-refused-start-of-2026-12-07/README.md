# The parts of a refused start, read on 2026-12-07

What a start `search-shadow` cannot make prints,
and the readings that show it,
from the round that gave the last part the sentence about the status `126`
(`src/refused_start.rs`,
`exit_status_part`,
commit `663511afaa`).

Before it,
a refused start printed one line that named the cause and the repair and no status,
which the second-pass read of `0.2.3-alpha.6` recorded as its L1
(`doc/second-pass-read-of-0.2.3-alpha.6-of-2026-12-06.md`),
and the owner took the choice that read left open on 2026-12-07
(`doc/handover/questions-for-the-owner.md`,
"Four choices from the read-only rounds of 2026-12-07 on open tasks").

## What each reading holds

- `red-before-the-change-three-controls.txt`:
  `mise run //package/search-shadow/cli:test -- --no-fail-fast -E ...`,
  the three controls that ask for the parts,
  run against the crate at `8bc4e263a2` before the sentence existed.
  Three failed assertions and no build error:
  the message names the missing third part.
- `green-after-the-change-five-controls.txt`:
  the same three controls,
  the arm with no repair sentence,
  and the path that holds a line break,
  run against `663511afaa`.
- `the-line-break-control-with-the-escape-removed.txt`:
  the same single control with `shown_on_one_line` made to answer its input unchanged,
  which is the plant that shows the control fails when the escape is gone.
  The failing message shows the path's own line break standing in the part.
- `a-real-invocation-at-both-start-paths.txt`:
  the built program started through a link named `rg`,
  with a corrupt ELF program named `rg` behind the shadow link on `PATH`,
  once as a search and once as `--version`.
  Both print the same three parts and end with status 126.
  Both of its streams were captured into a file,
  so the search arm of that reading took the capped child path too,
  and not the path that replaces the process:
  the control that reaches the replacing start,
  with a terminal on both streams,
  is `a_refused_start_at_a_terminal_prints_the_three_parts_the_replacing_start_writes`
  in `tests/shim.rs` (added 2026-12-07,
  `doc/the-parts-of-a-refused-start-pinned-on-every-start-path-of-2026-12-07.md`).
- `the-crates-whole-suite-after-the-change.txt`:
  `mise run //package/search-shadow/cli:test` over the whole crate,
  run after the merge of `origin/main` and after the last change to `src`,
  334 tests run,
  334 passed,
  1 skipped.

## What the readings leave out

Two values are masked in the readings below:
each test runner's run ID is `<nextest run id>`,
and each path under this account's build scratch folder is `<build scratch path>`,
because neither belongs in a committed file:
the runner's ID names a run of one machine,
and the path names a folder of the account's own outside the checkout,
while the sentence around each one keeps what it proves.
Nothing else of the machine that ran them is kept beyond the account and build folders a build prints in its own paths,
and every reading was taken on that machine only.
The colon the program prints between a `<build scratch path>` and the words that follow it
was inside the masked span of `red-before-the-change-three-controls.txt`,
so it is put back there (2026-12-07),
and each first part of that reading now reads as the program printed it.
No test of this crate read or wrote a folder of the account's own:
each fixture states the folders it uses.
