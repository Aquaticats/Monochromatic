# The owner's answers of 2026-12-23 on the repository linter

Asked through the question tool on the owner's words "Ask me on #6267",
and answered at about 2026-12-23T02:01-05:00.
They replace the answer of 2026-11-07,
"None for now.
Focus on the git wrapper.
Open a gh issue about this instead."
([issue 6267](https://github.com/Aquaticats/Monochromatic/issues/6267)).

## What was measured before the question

- The push check of `aa3a388d40c` found 6,617 errors in 310 files outside `package/git-policy`:
  6,134 of `markdown/semantic-line-breaks`,
  411 of `rust/require-rustdoc` and 72 of other rules.
- `monochromatic-lint --fix` on a copy of the 79 Markdown files among them left 50 errors of 4,638,
  none of them a line break,
  and every file kept its words.
- `doc/` held 10 errors at `d9a9a1e47b`,
  the clean-up of 2026-12-15,
  and over 4,400 eight days later,
  both read with `0.5.2-alpha.35`.
  So new commits brought them,
  not a stricter linter.

## Errors are always cleaned up, all of them

The question offered to clean up everything,
only the line breaks,
to report only new errors,
or to leave it.
The owner wrote:

```text
Cleanup everything, and always cleanup everything, so next time this happens everyone knows what to do.
```

So this is a standing answer and nobody asks again.
The rule is `LN0` in `AGENTS.md`,
and the steps are in [the runbook](../runbook/clean-up-every-repository-linter-error.md).

## The commit sets the line breaks

The question offered a fix at commit,
a fix once a day and GitHub's check alone,
and let the owner combine them.
Chosen:

```text
Fix at commit (Recommended)
```

The option's text:
"git commit sets missing line breaks in the Markdown files and Rust comments being committed,
the way the Git wrapper already repairs image links.
It never refuses a commit.
Pro:
this kind made up 93% of the errors;
one Markdown file took 8 to 32 ms.
Con:
the committed file can differ from what was typed,
in whitespace and in the > of quotations;
needs a new release of the wrapper;
the time for Rust files is not measured."

The daily fix was not chosen.
