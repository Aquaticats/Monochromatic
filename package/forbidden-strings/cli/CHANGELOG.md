# Changelog

What changes for users of the `forbidden-strings` crate,
newest first,
for every version published on crates.io.

## Unreleased

`--all` now honors `.gitignore` in a directory with no Git repository above it,
instead of scanning files the ignore file excludes.
With no `--rules` or `FORBIDDEN_STRINGS_RULES`,
a repository root holding `forbidden-strings.append.txt` now loads that file and,
when present,
`forbidden-strings.append.local.txt`,
instead of `forbidden-strings.local.txt`;
if you keep the old single file beside a shared appendix,
pass it explicitly or move its rules into the appendix pair.

A tail-format section whose several significant lines hold a `/PATTERN/FLAGS` line,
or are all plain text,
now fails to load with exit 2 and names the line,
instead of joining into a pattern that matches nothing.
Give each rule its own `==> name <==` header;
inside one multi-line pattern,
write a leading `/` as `[/]`,
and for one long literal over lines,
put part of it in a `(?:...)` group.

A one-line `/PATTERN/` with a plain space or raw tab,
or with a `#` comment after its closing slash,
now fails to load with exit 2 and names the line,
instead of matching something other than what was written or never running.
Write `[ ]` or `\ ` for a space,
`\t` for a tab,
and put comments on a line of their own;
a space beside `&` or `|` is still allowed.
The refusals are checked before the runtime cache is read,
so an artifact cached for the file does not bypass them.

Compiling a rule file now compiles the whole set first and tries single rules only to name a failing one,
so the 259-rule baseline takes 13.8 s instead of 103.3 s on eight processors (2026-12-30).
On Windows the cache of compiled rules moves from `%LOCALAPPDATA%\forbidden-strings`
to `%LOCALAPPDATA%\monochromatic-dev\forbidden-strings`,
and an absolute `XDG_CACHE_HOME` wins there too.
The old folder may be deleted.

Building the crate no longer runs a build script that compiles the built-in rules,
which removes that script's 4.1 GB memory and 16.7 s on eight processors (2026-12-30).

The README's links outside the crate now use absolute URLs that work on docs.rs,
and the README documents installing from crates.io and from the release archives,
including checksum and attestation verification;
the crate package includes this changelog.

## 0.7.0

Unreadable inputs and rule files now fail the scan instead of being skipped,
wrong or conflicting options are refused,
and rule and `--all` resolution start from the repository root.
The walker follows Git's own index rules,
library loads state whether they may write the compiled-rules cache,
and large NUL-free files are streamed through the line scanner.

## 0.6.2

Documentation,
lint,
and dependency metadata updates only;
scanner behaviour is unchanged from 0.6.1.

## 0.6.1

Generated rule source files named as positional arguments are skipped,
so a changed-file scan no longer matches the scanner's own rule data.

## 0.6.0

`--rules`,
`compile-rules --rules`,
and `FORBIDDEN_STRINGS_RULES` accept a comma-separated list of rule files with optional `?` entries,
exposed to Rust callers as `RulesEntry`,
`parse_rules_list`,
and `Scanner::load_entries`.
A path containing a comma can no longer be named as one path.

## 0.5.0

Adds the public in-process scanner API (`Scanner`,
`CandidateScan`,
`ScanFinding`,
and `CacheWarning`) for scanning candidate bytes without opening worktree files.
Always-on pathname scanning reports `PATH:name:SEGMENT rule=N` findings and redacts matching path segments.

## 0.4.1

Ships the first `aarch64-pc-windows-msvc` release archive,
fixes the curl user-option rule boundary,
and speeds the baseline build;
the crate now requires `forbidden-regex` 0.1.1.

## 0.4.0

Adds the content-addressed runtime rule cache and hybrid matcher,
which reloads compiled rules and meets the measured sub-100 ms pre-commit startup budget.
`compile-rules` compiles a rules file into the cache ahead of time,
and cache misses,
rejected artifacts,
and failed writes emit compact warnings.

## 0.3.0

Introduces tail-format rule files with named `==> name <==` sections and named findings (`rule=<name>`),
including betterleaks ids for baseline rules.
Bare literals shorter than eight bytes are now gated at word boundaries on word-byte edges,
changing some matches.

## 0.2.0

Breaking change:
replaces the rule engine with `forbidden-regex`,
a restricted regex dialect with plain-substring literals,
columnless `PATH:LINE rule=N` output,
and redacted load errors.
Adds the opt-in `--builtin-rules` baseline compiled into the binary at build time.

## 0.1.9

Skips `forbidden-strings.*.txt` rule files at the working directory root in both `--all` and positional scans,
rejects deeply nested rules before the regex engine overflows its stack,
and updates the regex engine to resharp 0.6.11 with fixes for negated classes,
zero-width matches,
and the no-match sentinel.

## 0.1.8

Updates the regex engine to resharp 0.6.3,
re-verifies the rule pre-validators against it,
and clarifies diagnostics for the upstream engine faults;
no public API changes.

## 0.1.7

Release tooling only;
scanner behaviour is unchanged from 0.1.6.

## 0.1.6

Publishes prebuilt release archives for seven targets with build-provenance attestations,
and moves crates.io publishing to OIDC trusted publishing;
scanner behaviour is unchanged from 0.1.5.

## 0.1.5

Fixes the self-match skip set so `--all` no longer flags the example rules file or the set-algebra test fixture.

## 0.1.4

Fixes the example rules' FOOTER demonstration rule so its placeholder exclusion matches the full 32-character value.

## 0.1.3

Adds fail-closed read and engine errors as exit-1 findings,
SHA-256 repository support,
and the 8 KiB probe for binary files.
Replaces the `git ls-files` subprocess with an in-process index read,
adds panic guards and rule pre-validators,
anchors the self-match skip set to repository paths,
and aligns the documentation with the source.

## 0.1.2

Fixes the Aho-Corasick literal gate around set-algebra complements so rule complements no longer hide matches,
and refreshes the betterleaks-port example rules,
including placeholder credential exclusions.

## 0.1.1

Documentation and comments only:
rewrites the README with a betterleaks performance comparison and adds missing comment docs.
No scanner behaviour change.

## 0.1.0

Initial published release:
a native Rust deny-list scanner with literal and set-algebra regex rules,
out-of-band rule files through `--rules` or `FORBIDDEN_STRINGS_RULES`,
and redacted failure output.
