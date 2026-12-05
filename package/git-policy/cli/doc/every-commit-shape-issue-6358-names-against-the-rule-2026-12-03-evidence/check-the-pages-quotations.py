#!/usr/bin/env python3
"""What:
  Checks every quotation this round's page makes against the file it names, by reading the file and looking for the
  quoted words on the line the page names.

Why:
  A quotation that drifted from its file is a claim nothing supports, and a page about a rule is exactly where a
  drifted word does the most harm: `AGENTS.md` asks that a quotation be copied from its file and checked against it by
  a script before it is committed, and that no source be attributed to a file without grepping that file.

How:
  `python3 check-the-pages-quotations.py`

 In TS you'd write (pseudocode):
 ```ts
 for (const {file, line, quote} of QUOTATIONS) assert(readLines(file)[line - 1].includes(quote));
 ```

Unapproved and non-final: the owner declares completion.
"""

# `sys` carries the exit status: one drifted quotation ends the script nonzero.
import sys

# Every quotation the page makes, with the file and line it names. A quote is checked against that line and the four
# lines after it, because a quoted sentence may wrap in the file.
QUOTATIONS = (
    ("package/git-policy/cli/SPEC.md", 29672, "at most the larger of"),
    ("package/git-policy/cli/SPEC.md", 29673, "`5,000 ms` and twice native Git's own time for it"),
    ("package/git-policy/cli/SPEC.md", 29674, "a commit real Git takes 50 ms to make may gain five seconds"),
    ("package/git-policy/cli/SPEC.md", 29675, "one it takes 30 s to make under disk pressure may gain 60 s"),
    ("package/git-policy/cli/SPEC.md", 29676, "The bound holds for each commit"),
    ("package/git-policy/cli/SPEC.md", 29677, "not for a percentile of them"),
    ("package/git-policy/cli/SPEC.md", 29695, "each paired round's added time against `max(5,000 ms, 2 x that round's native time)`"),
    ("package/git-policy/cli/mise.toml", 252, "every paired round's added time under the larger of 5,000 ms and twice that round's native time"),
    ("package/git-policy/cli/bin/native-perf-judge.ts", 26, "COMMIT_DELTA_BOUND_MILLISECONDS = 5_000"),
    ("package/git-policy/cli/bin/native-perf-judge.ts", 32, "COMMIT_DELTA_NATIVE_FACTOR = 2"),
    ("package/git-policy/cli/bin/native-perf-judge.ts", 48, "export function commitDeltaBound"),
    ("package/git-policy/cli/bin/native-perf-judge.ts", 130, "const limit = commitDeltaBound(round.direct)"),
    ("package/git-policy/cli/bin/native-perf-judge.ts", 131, "if (added >= limit)"),
    ("package/git-policy/cli/bin/native-rented-machine-prepare.ts", 47, "Node is still left out"),
    (
        "doc/planning/cli-git-landing-tree-walk-read-once-and-the-control-that-counts-it.md",
        176,
        "The measurement after, as a ratio to the unmended build",
    ),
    ("doc/planning/cli-git-landing-tree-walk-read-once-and-the-control-that-counts-it.md", 187, "`git commit -a`"),
    ("doc/planning/cli-git-landing-tree-walk-read-once-and-the-control-that-counts-it.md", 188, "4,096 names:"),
    (
        "doc/planning/cli-git-landing-tree-walk-read-once-and-the-control-that-counts-it.md",
        219,
        "inside `max(5,000 ms, 2 x native time)` in 4 of 4 passes on every shape",
    ),
    ("doc/planning/cli-git-landing-tree-walk-read-once-and-the-control-that-counts-it.md", 405, "`native:perf`"),
    ("package/git-policy/cli/src/native/commit/commit_index.rs", 173, "An explicit-path commit stages its named paths with `git add --all`"),
    ("package/git-policy/cli/src/native/repo_read/repository_facts_entries_in_the_way.rs", 188, "\"ls-files\""),
    ("package/git-policy/cli/src/native/landing/service_prepare_changes_config_and_pathspec_steps.rs", 139, "if changes.len() > MAX_CHANGES"),
    ("package/git-policy/cli/src/native/service/service_protocol_messages_and_name_checks.rs", 123, "pub const MAX_CHANGES: usize = 4096;"),
    ("package/git-policy/cli/src/native/landing/service_prepare.rs", 338, "let forced: bool ="),
)


def main():
    """Checks every quotation and prints one line for each, then the count of the ones that drifted."""
    drifted = 0
    for path, line, quote in QUOTATIONS:
        with open(path, encoding="utf-8") as handle:
            lines = handle.read().split("\n")
        window = "\n".join(lines[line - 1:line + 4])
        found = quote in window
        if not found:
            drifted += 1
        print("{} {}:{} {}".format("OK  " if found else "DRIFT", path, line, quote[:70]))
    print("quotations checked: {}, drifted: {}".format(len(QUOTATIONS), drifted))
    return 0 if drifted == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
