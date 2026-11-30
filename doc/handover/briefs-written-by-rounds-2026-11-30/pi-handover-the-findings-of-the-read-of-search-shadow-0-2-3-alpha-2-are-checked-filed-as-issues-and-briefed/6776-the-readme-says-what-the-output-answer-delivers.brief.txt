```text
NAME: search-shadow-the-readme-says-what-the-output-answer-does-and-does-not-deliver
KIND: docs
ISSUES: 6776
TITLE: The README's record of the owner's output answer says what the crate does today and what the answer still asks for, and no reader takes a cap for built
PROCESSOR: 400
MEMORY: 24G
QUOTE: package/search-shadow/cli/README.md :: So the shadow caps
REPORT: the probe that shows no cap, quoted; the sentence you wrote and the owner's answer it keeps; each other sentence about output you found and left or changed; what you did not verify, and why
```

BODY:
## What this is

`package/search-shadow/cli` builds `search-shadow`, a program that stands in front of the tools that walk many files: `rg`, the grep family, the finders and the whole-tree counters. Started under one of those names it lowers its own disk priority and replaces itself with the real tool, so it adds no process and keeps the tool's exit codes, signals and terminal behaviour. Read `package/search-shadow/cli/README.md` whole first, especially "What it does" and the last section, "Owner answers of 2026-11-10".

GitHub issue 6776 is open. That section records the owner's answer of 2026-11-10T08:23:02-05:00 to the closing question of issue 3474, "Cap its output (Recommended)", and then reads `So the shadow caps its own output, rather than treating known scratch roots as a repository root.` Nothing in the crate caps anything: the search is a process replacement (`src/launch.rs`, `Command::exec`), there is no child to write through and no output of the shadow's own, and a search of 100 files holding 20,000 matching lines in a folder with no `.git` prints the same 20,000 lines and 485,000 bytes through the shadow as through the real `rg`.

The record of the answer is right and stays. What is wrong is the sentence that says the answer is built. Whether the cap is built is the owner's to decide: a cap needs a child process, a pipe and a partial read of the real tool's output, and the README's "So it adds no process" rules that out, so building it changes the crate's design and is not this round's to choose silently.

## Your task

One thing: the README's record of the output answer says what the crate does today and what the answer still asks for, and no reader takes a cap for built.

1. Show it red first: in a fixture with its own `HOME` and `PATH`, count the lines and bytes a search prints through the shadow and through the real tool for a tree of your own with no `.git`, and quote both counts as equal. Keep it small: a few hundred files and a few thousand matching lines are enough, and the fixture is deleted with your scratch folder.
2. Rewrite the entry so that it records the owner's answer as it was given, with its time and the issue it came from, and says in the same breath what the crate does today: it replaces itself with the real tool and has no output to cap, so a search outside a repository root is not limited, and the answer is not built. Say what stops the harm today, which is the pipe refusal and the repository-root refusals, and what does not.
3. Say what building it would cost, in one sentence a reader can act on: a child process and a pipe, the exit codes and signals that then have to be kept by the shadow, and the README promise the change would replace. Do not promise it in the owner's name.
4. The issue number of this work is not quoted in the README: say what the answer is waiting on, not which ticket tracks it, unless a sentence of the crate's own docs already names issues.
5. Search the crate's README and `src` for any other sentence that claims an output limit, a truncation or a cut, and say in your report what you found and left.

## What the build has to meet

- The red first, quoted: the counts a search prints through the shadow and through the real tool for the same tree, equal.
- After the change: no sentence of `package/search-shadow/cli/README.md` states as built a cap the code does not implement; the owner's answer keeps its time, its words and its issue; and a person who reads the section knows that a large search outside a repository root is not limited and why.
- The Markdown renders: `pandoc --from=gfm --to=html5 package/search-shadow/cli/README.md` and read it.
- Once each after your last change, from your worktree's root: `mise run //package/search-shadow/cli:lint` and `mise run //package/search-shadow/cli:lint:clippy`, since a doc change still has to leave the crate building.
- The crate's code and tests are written as `.agents/skills/dum-dum-non-ts/SKILL.md` says; read it whole before your first change, in case the round needs a line of code. The crate has no further guide to its code.

## What the report must say

The red, quoted, with the counts and the fixture that gave them. The section before and after, quoted whole. Every other sentence about output you found, with its file and line, and what you did with it. What building the cap would cost, in the words you wrote. What you did not verify, and why.
