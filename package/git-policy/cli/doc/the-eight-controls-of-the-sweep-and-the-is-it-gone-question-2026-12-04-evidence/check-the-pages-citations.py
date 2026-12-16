#!/usr/bin/env python3
"""What:
  Checks every file-and-line citation of the page beside this folder against the tree it cites.

  Each entry of `CITATIONS` is a path, a line number and a needle. A needle must occur on the cited line, or, when the
  cited line starts an assertion, within that assertion's own lines: a Rust panic names the line its assertion macro
  starts on, and the message stands inside that macro.

Why:
  A page of evidence is worth nothing where a split or a reformat has moved the line it names, and nothing reports a
  citation that has slipped. On 2026-12-04 the first run of this check reported eight citations standing on the
  `assert!(` line instead of the message's, which is the convention and not a mistake, so the rule above is what the
  check reads.

In TS you'd write (pseudocode):
```ts
for (const [path, line, needle] of citations) assert(citedSpan(path, line).includes(needle));
```
"""
import pathlib
import sys

# The repository's own root: this file sits in `package/git-policy/cli/doc/<topic>-evidence/`.
ROOT = pathlib.Path(__file__).resolve().parents[5]
# The folder of the module this page is about.
SERVICE = 'package/git-policy/cli/src/native/service/'
# How many lines after a cited one an assertion's own message may stand.
ASSERTION_LINES = 7

# Every citation of the page, as (path below the root, line, text that line or its assertion must hold).
CITATIONS = [
    (SERVICE + 'service_units_of_removed_worktrees.rs', 199, 'end_the_service_the_note_names('),
    (SERVICE + 'service_ended_through_a_pinned_handle.rs', 209, 'matches!('),
    (SERVICE + 'service_units_of_removed_worktrees.rs', 286, 'if !worktree_is_gone('),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 188, 'born.as_deref() == Some(service.identity.as_str())'),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 104, 'if !a_service_is_there('),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 150, 'AddressState::Serves | AddressState::CannotTell => return true,'),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 141, 'if a_note_names_a_living_process('),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 109, 'if now >= deadline {'),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 249, '=> AddressState::CannotTell,'),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 303, 'Claim::Held(_held)) => false,'),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 305, 'Claim::AnotherProcessTakesOver) => true,'),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 239, 'Ok(_stream) => AddressState::Serves,'),
    (SERVICE + 'service_is_gone_after_a_stop.rs', 241, 'AddressState::Serves,'),
    (SERVICE + 'service_units_of_removed_worktrees_tests.rs', 1065, 'the sweep ended the service it found'),
    (SERVICE + 'service_units_of_removed_worktrees_tests.rs', 1128, 'the worktree is there again, so nothing was done'),
    (SERVICE + 'service_is_gone_after_a_stop_tests.rs', 92, 'a note of another birth names no service'),
    (SERVICE + 'service_is_gone_after_a_stop_tests.rs', 71, 'nothing names this instance, so its service is gone'),
    (SERVICE + 'service_is_gone_after_a_stop_tests.rs', 155, 'a bound address is a service that is there, note or no note'),
    (SERVICE + 'service_is_gone_after_a_stop_tests.rs', 112, 'the process the note names is this one'),
    (SERVICE + 'service_is_gone_after_a_stop_tests.rs', 203, 'an answer this command cannot read keeps the journal'),
    (SERVICE + 'service_is_gone_after_a_stop_tests.rs', 263, 'a claim another process holds is a service arriving'),
]

# Citations whose cited line did not hold their needle.
wrong = 0
for name, number, needle in CITATIONS:
    lines = (ROOT / name).read_text().splitlines()
    cited = lines[number - 1] if number <= len(lines) else ''
    # The cited line and the lines an assertion's message may stand on.
    span = '\n'.join(lines[number - 1:number + ASSERTION_LINES])
    held = needle in span
    if not held:
        wrong += 1
    print(('ok   ' if held else 'WRONG'), f'{name}:{number}', '|', cited.strip()[:110])

print('citations checked:', len(CITATIONS), 'wrong:', wrong)
sys.exit(1 if wrong else 0)
