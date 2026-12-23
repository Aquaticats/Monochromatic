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

## GitHub checks the closure rule and installs the libraries its packages need

Asked on 2026-12-23 how GitHub should handle `rust/avoidable-closure`,
which its check skipped while staying green,
the owner chose "A:
Install the libraries":
a job of its own checks the changed Rust packages on GitHub and installs the system libraries they need first;
a package that still cannot be built turns the check red.

What was known then:
three errors of the rule had stood on `main` since 2026-12-21,
all in `package/music-player/desktop-app`,
because the runner has no `cargo-dylint` (job 158567418169 of run 51307735579).
On a rented machine with 4 processors and 16 GiB and Rust installed by rustup,
the driver and the library took 43 seconds once,
a small package 33 to 52 seconds,
`package/git-policy/cli` 267 seconds and a repeat 1 to 6 seconds.
The longest job of the check took 46 minutes.
The repository had 63 Rust packages;
at least 7 desktop programs among them need system libraries,
and the music player failed for want of `cmake`.

The other choices were a daily run on this computer,
which reports an error up to a day late,
and a job that skips packages without their libraries,
which leaves out the packages the three errors were in.

A driver built by a `cargo` that is no rustup proxy fails;
see `doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md`.
