#!/usr/bin/env python3
"""What:
  Checks every file-and-line citation of the page beside this folder against the tree it cites,
  and checks the page for a citation no entry below holds.

  Each entry of `CITATIONS` is a path, a line number and a needle. A needle must occur on the cited line, or, when the
  cited line starts an assertion, within that assertion's own lines: a Rust panic names the line its assertion macro
  starts on, and the message stands inside that macro.

Why:
  A page of evidence is worth nothing where a split or a reformat has moved the line it names, and nothing reports a
  citation that has slipped. The second pass reads the page itself, so a citation written there and left out of the
  list below is reported rather than passing unread.

In TS you'd write (pseudocode):
```ts
for (const [path, line, needle] of citations) assert(citedSpan(path, line).includes(needle));
for (const [path, line] of citationsOnThePage()) assert(citations.some((c) => c.path === path && c.line === line));
process.exit(wrong === 0 ? 0 : 1);
```
"""
import pathlib
import re
import sys

# The repository's own root: this file sits in `package/git-policy/cli/doc/<topic>-evidence/`, five folders below it.
ROOT = pathlib.Path(__file__).resolve().parents[5]
# The page whose citations are read back in the second pass, below the same root.
PAGE = ROOT / 'package/git-policy/cli/doc/the-five-controls-of-the-typed-unforced-removals-nested-worktree-round-shown-red.md'
# How many lines after a cited one an assertion's own message may stand.
ASSERTION_LINES = 7
# What a cited line must hold for that window to be read at all: a panic names the macro's line, and its message stands
# inside the macro. Any other cited line is read alone, so a citation that slipped by one line is reported.
ASSERTION_STARTS = ('assert!(', 'assert_eq!(', 'assert_ne!(', 'panic!(', '.expect(', 'assert_matches!(')
# What a citation looks like on the page: a path ending in `.rs` or `.md`, a colon, and a line number.
CITATION_SHAPE = re.compile(r'([A-Za-z0-9_./-]+\.(?:rs|md)):([0-9]+)')
# The folder of the module this page is about, which every source citation below starts with.
# The crate's sources lost the `native/` level in the merge `9741d0e94d` of 2026-12-08T06:06:18-05:00.
MODULE = 'package/git-policy/cli/src/worktree/'
# The folder of the executable's own controls.
BINARY = 'package/git-policy/cli/src/binary/'

# Every citation of the page, as (path below the root, line, text that line or its assertion must hold).
CITATIONS = [
    ('AGENTS.md', 1686, 'GFP:'),
    ('package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md', 1286, '## Show that a guard works'),
    (MODULE + 'worktree_remove_the_conditions_before_the_destroy.rs', 404, 'a_worktree_inside_the_one_named('),
    (MODULE + 'worktree_remove_the_conditions_before_the_destroy.rs', 432, 'a_worktree_inside_the_one_named('),
    (MODULE + 'worktree_remove_the_conditions_before_the_destroy.rs', 591, 'if request.plan.force {'),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one.rs', 201, 'fn a_worktree_inside_keeps_the_outer_one('),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one.rs', 228, 'return Some(format!('),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one.rs', 233, 'if inside.is_empty() {'),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one.rs', 241, 'return None;'),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one.rs', 260, 'return Some(nested_worktree_reason_of_every_registration('),
    (MODULE + 'worktree_landed_registrations.rs', 183, 'return Ok(inside);'),
    (MODULE + 'worktree_landed_registrations.rs', 205, 'read_record_here('),
    (MODULE + 'worktree_landed_registrations.rs', 206, 'admin.join("gitdir")'),
    (MODULE + 'worktree_landed_registrations.rs', 242, 'if parent == admin {'),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one.rs', 164, 'fn nested_worktree_reason_of_every_registration('),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one.rs', 171, 'whose HEAD is on no branch'),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one.rs', 179, 'another worktree this repository registers is inside it'),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs', 139, 'a worktree registered inside the one being removed keeps it'),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs', 166, 'a registration that cannot be read keeps the outer worktree'),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs', 182, 'assert_eq!('),
    (MODULE + 'worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs', 262, 'a worktree registered inside the one being removed keeps it'),
    (BINARY + 'binary_worktree_removal_around_a_volume_tests.rs', 667, 'assert_eq!('),
]

# Citations whose cited line did not hold their needle, or whose page citation no entry holds.
wrong = 0
for name, number, needle in CITATIONS:
    lines = (ROOT / name).read_text().splitlines()
    cited = lines[number - 1] if number <= len(lines) else ''
    # The cited line alone, or it with the lines an assertion's own message may stand on.
    if any(start in cited for start in ASSERTION_STARTS):
        span = '\n'.join(lines[number - 1:number + ASSERTION_LINES])
    else:
        span = cited
    held = needle in span
    if not held:
        wrong += 1
    print(('ok   ' if held else 'WRONG'), f'{name}:{number}', '|', cited.strip()[:110])

# The citations the page itself writes, each of which an entry above must hold.
listed = {(name, number) for name, number, _needle in CITATIONS}
for found in CITATION_SHAPE.finditer(PAGE.read_text()):
    name = found.group(1)
    number = int(found.group(2))
    held = (name, number) in listed
    if not held:
        wrong += 1
    print(('ok   ' if held else 'WRONG'), f'{name}:{number}', '| cited on the page')

print('citations checked:', len(CITATIONS), 'wrong:', wrong)
sys.exit(1 if wrong else 0)
