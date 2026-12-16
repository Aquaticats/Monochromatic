This file holds the verdicts,
evidence,
run status and lost-class for the 20 open `documentation` issues of round 015 of 098,
read against `origin/main` at commit `b029a30ef9` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
no run has acted on its verdicts,
and nobody has checked it.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 2445

Verdict:
`holds`.
Evidence:
`package/test-harness/core-diagnostic/src/format-error.ts:308-345` documents `@param headerPrefix`,
`@param value`,
`@param visited` and `@param workspacePrefix`,
then the signature at line 339 has `sites,` and line 345 has `readonly sites: WeakMap<object, AssertionSite>;`,
with no `@param sites` entry.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot learn what `sites` holds or where it comes from from the TSDoc and must read `formatErrorDeep` to find out.

### Issue 2446

Verdict:
`holds`.
Evidence:
`package/test-harness/core-diagnostic/src/value-walk-collections.ts:169` reads `//endregion List walk` and the file's only region markers are lines 169,
171 (`//region Record walk`) and 308 (`//endregion Record walk`),
so the closer has no opener and the region below holds the map walk.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The unbalanced region marker departs from rule `ST2` and misleads nobody.

### Issue 2447

Verdict:
`holds`.
Evidence:
`package/test-harness/core-diagnostic/src/value-difference.ts:215` reads ``@mutates actual - `Object.is` reads no properties.``,
declaring an absent effect on `actual` and leaving `expected` without the symmetric tag.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tag breaks rule `JCH`,
and its own text states that no mutation occurs,
so nobody is misled.

### Issue 2452

Verdict:
`holds`.
Evidence:
`package/test-harness/core-expect/src/expect.ts:247` reads `@returns resolved value forwarded to sync matchers` on `buildResolvesMatchers` at line 249,
whose return type is `AsyncMatcherSet` and whose line 259 returns `buildAsyncMatchers(getResolution,)`,
while sibling builders at lines 107 and 165 document an object with async matcher methods.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Someone following the `@returns` line expects a resolved value where the function returns a matcher set.

### Issue 2454

Verdict:
`holds`.
Evidence:
`package/test-harness/core-expect/src/expect-matchers-core.ts:82-94` makes `toEqual` call `a.to.deep.equal(expected,)` and lines 340-352 make `toStrictEqual` call the same `a.to.deep.equal(expected,)`,
while line 342 still says `Compares deep strict equality through Chai.` with no alias note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A test using `toStrictEqual` expects strict comparisons such as undefined keys,
sparse arrays or prototypes to differ,
yet the code returns the same result as `toEqual`.

### Issue 2456

Verdict:
`holds`.
Evidence:
`doc/planning/extract-refactor-guardrail.md:90-91` still reads `Empirically verified in this repo (pnpm 11.0.0-rc.` on line 90 followed by `1):` on line 91,
splitting the version token across a line wrap.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wrap breaks rules `MD1` and `MD8` at a non-semantic boundary and misleads nobody about how to run the command.

### Issue 2457

Verdict:
`holds`.
Evidence:
`doc/planning/file-enforcer-rust-cutover.md:2189-2191` still reads `entry.request = REROUTE[id]!.request;`,
`entry.route = REROUTE[id]!.route;` and the `notes.push` line with `REROUTE[id]!.request`,
and line 2228 reads ``if (id in REROUTE) outLines.push(`    ${REROUTE[id]!.note}`,);``.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The appendix script still violates rule `PP5` with non-null assertions,
but its code runs and nobody is misled by it.

### Issue 2458

Verdict:
`holds`.
Evidence:
`doc/planning/file-manager.md:575-579` cites `src/drag_drop.rs`,
`ui/app.slint` and `src/drag_drop_tests.rs` under `package/file-manager/app/`,
while the tree has `package/file-manager/app/src/dnd.rs` and no `ui` directory.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the prototype paths reaches files and a directory that are not there.

### Issue 2459

Verdict:
`no longer holds`.
Evidence:
commit `e792b3595e` joined the lines the old hard wrap cut at no boundary,
and `doc/planning/file-manager.md:513-517` now reads `the first cut rebuilt the whole columns model on every scroll event,` followed by `   which stuttered on slow scroll,` and `   and (once the rebuild moved to a frame timer) capped a mousewheel gesture at the first column`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The old mid-word `which` and the split parenthetical are gone,
leaving only the line layout style.

### Issue 2460

Verdict:
`holds`.
Evidence:
`doc/planning/file-manager.md:613` still reads `the winit-vs-Qt choice does NOT resolve file drag-and-drop.` with mid-sentence capitals.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The capitals break rule `WR3` and mislead nobody.

### Issue 2462

Verdict:
`holds`.
Evidence:
`doc/planning/forbidden-strings-engine-migration.md:8-9` still reads `not yet enacted;` and `implementation starts on explicit request.`,
while `package/forbidden-strings/cli/Cargo.toml:77` depends on `forbidden-regex = { path = "../../forbidden-strings/core", version = "=0.1.2" }` and the scanner has released through 0.6.x.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Status block tells a reader the migration is pending and waits for a request,
so following it yields the wrong state and the wrong next action.

### Issue 2463

Verdict:
`holds`.
Evidence:
`doc/planning/forbidden-strings-em-dash.md:190` still cites `is_skipped_file` at `package/forbidden-strings/cli/src/main.rs:171-193`,
while `package/forbidden-strings/cli/src/main.rs` has 101 lines and no such function,
and the name survives only as history in `package/forbidden-strings/cli/src/lib.rs:308` and `lib.rs:455`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the citation reaches a line range that does not exist and a function that has moved.

### Issue 2464

Verdict:
`holds`.
Evidence:
`doc/planning/forbidden-strings-rule-identity-ux.md:193` still heads `## Open forks awaiting the maintainer` despite line 4 reading `RESOLVED 2026-07-20 by maintainer instruction`,
and lines 206-207 still say `the local gate and CI still run 0.2.0.` while the scanner has released through 0.6.x.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stale heading and 0.2.0 release state tell a reader the forks and gate are still pending when both have moved on.

### Issue 2465

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/Cargo.toml:85` still says `the scan findings stay on stdout`,
while `package/forbidden-strings/cli/src/lib.rs:1034-1037` locks `std::io::stderr()` and writes every hit to it,
and `package/forbidden-strings/cli/README.md:650-651` says `Hits go to **stderr**, not stdout;`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader piping stdout to collect findings,
as the comment says they are there,
gets nothing.

### Issue 2468

Verdict:
`no longer holds`.
Evidence:
commit `9bd54516b0` corrected the manifest metadata,
and `package/forbidden-strings/cli/package.json:17` now reads `"url": "https://github.com/Aquaticats/Monochromatic.git"`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The misspelled org URL 404s,
though the present manifest no longer holds it.

### Issue 2469

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/src/frx_scan.rs:152` still reads `/// In TS you\'d write (pseudocode):` with a literal backslash before the apostrophe.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The escaping artifact is a doc-comment typo that misleads nobody.

### Issue 2470

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/src/lib.rs:175-177` still calls `frx_load::load` and says `These are the live load-path construction functions`,
and line 844-845 says `frx_load::load(rules_path, builtin_rules, explicit, BUILTIN_PRECOMPILED)` `is the stage-two engine loader`,
while `package/forbidden-strings/cli/src/frx_load.rs:206-207` gates `pub fn load` under `#[cfg(any(test, feature = "fuzzing"))]` and production reaches `load_listed` at `frx_load.rs:256` through `startup_work.rs:77` and `load_request.rs:72`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A maintainer tracing production loading through these comments lands on a function that does not exist in production builds.

### Issue 2471

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/src/lib.rs:594-598` has inside `read_with_binary_check` the two doc comments `/// Imports dependencies used by this module.` on lines 595 and 597 above `use std::fs::File;` and `use std::io::Read;` at lines 596 and 598.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The doc-comment syntax on statements breaks rule `TD2`,
and its module wording misleads nobody who reads the imports.

### Issue 2483

Verdict:
`holds`.
Evidence:
`package/test-harness/core-matrix/src/distro.ts:206-208` says ``Creates a user named `testuser` (uid 1000)`` and `package/test-harness/core-matrix/README.md:60` says `'user' creates a non-root user (uid 1000)`,
while `distro.ts:236-238` builds `adduser -D testuser` or `useradd -m testuser` with no uid argument.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
On an image where uid 1000 is taken the created user gets another uid and no longer matches the host uid that owns the bind-mounted workspace the documentation promises.

### Issue 2484

Verdict:
`holds`.
Evidence:
`package/test-harness/core-matrix/src/distro.ts:18-22` says `Known distro prefixes`,
`Matches the beginning of the image name` and `Order matters: more specific entries should come first`,
while `distro.ts:63-65` looks up `if (baseName === prefix)` by exact equality.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A maintainer following the comment expects a name such as `ubuntu-server` to match and gets the `Unknown distro` error instead.
