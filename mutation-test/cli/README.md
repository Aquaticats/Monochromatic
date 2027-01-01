# @monochromatic-dev/mutation-test-cli

Container-native mutation testing framework built on yuku.

Replaces the StrykerJS-based `dev-script-mutation-test`:
mutants are enumerated host-side with `yuku` and applied by span splicing,
then executed in sharded disposable Podman containers with taint-aware re-runs.

## What it does

The command typed in these recordings is `mutation-test`,
the package's bin name;
in this repository run it from source as `node package/mutation-test/cli/src/cli.ts`.
The recordings use an invented repository at `~/Projects/ring-size` holding a tiny
package with one test that misses a mutant,
a labelled `podman` stand-in that returns sample shard results,
and `MONOCHROMATIC_LOG_CONSOLE=off`,
which leaves out the shared logger's console lines about the base image chosen for the machine's processor.
Run the mutation test on one package:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli/asset/readme/run-a-package-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-a-package-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-a-package-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-a-package-in-zsh-still-light.svg">
<img src="asset/readme/run-a-package-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: mutation-test runs a tiny package through a labelled podman stand-in, shows its source and test, and reports one survived mutant with six killed.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli/asset/readme/run-a-package-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-a-package-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-a-package-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-a-package-in-bash-still-light.svg">
<img src="asset/readme/run-a-package-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: mutation-test runs a tiny package through a labelled podman stand-in, shows its source and test, and reports one survived mutant with six killed.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli/asset/readme/run-a-package-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-a-package-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-a-package-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-a-package-in-fish-still-light.svg">
<img src="asset/readme/run-a-package-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: mutation-test runs a tiny package through a labelled podman stand-in, shows its source and test, and reports one survived mutant with six killed.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli/asset/readme/run-a-package-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-a-package-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-a-package-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-a-package-in-pwsh-still-light.svg">
<img src="asset/readme/run-a-package-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: mutation-test runs a tiny package through a labelled podman stand-in, shows its source and test, and reports one survived mutant with six killed.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

List the mutants and selected test without starting any container,
and count an equivalent mutant suppressed by a `mutation-test-disable-next-line` directive:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli/asset/readme/preview-mutants-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-mutants-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-mutants-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-mutants-in-zsh-still-light.svg">
<img src="asset/readme/preview-mutants-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: mutation-test --dry-run shows four mutants and the selected test, and reports one equivalent mutant suppressed by a directive.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli/asset/readme/preview-mutants-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-mutants-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-mutants-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-mutants-in-bash-still-light.svg">
<img src="asset/readme/preview-mutants-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: mutation-test --dry-run shows four mutants and the selected test, and reports one equivalent mutant suppressed by a directive.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli/asset/readme/preview-mutants-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-mutants-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-mutants-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-mutants-in-fish-still-light.svg">
<img src="asset/readme/preview-mutants-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: mutation-test --dry-run shows four mutants and the selected test, and reports one equivalent mutant suppressed by a directive.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mutation-test/cli/asset/readme/preview-mutants-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/preview-mutants-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/preview-mutants-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/preview-mutants-in-pwsh-still-light.svg">
<img src="asset/readme/preview-mutants-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: mutation-test --dry-run shows four mutants and the selected test, and reports one equivalent mutant suppressed by a directive.">
</picture>
</a>

</details>

The suppressed `>` to `>=` swap in this invented function changes no result:
at equality both branches return the same number.

The result goes to standard output and the tagged log lines go to standard error.
`MONOCHROMATIC_LOG_CONSOLE=off` leaves the log lines out.

## Trust model

A mutant is arbitrary bad code.
Once the first mutant executes in a container,
that container is untrusted:

- Mutants are grouped into shards,
   one disposable container per shard,
  bounding how many results share a tainted container.
- Any anomaly (per-mutant timeout,
   runtime error,
   restore failure,
   container failure) re-runs the shard remainder in fresh half-size shards;
   bisection bottoms out at single-mutant shards,
   so every mutant eventually gets an untainted position-1 run
  if needed.
- Every Survived and final Timeout result is confirmed as the first mutant in a fresh container before being reported.
   Killed results are accepted from any shard position.

## Statuses and reporting

Native versioned JSON report;
no mutation score.
Statuses:
killed,
survived,
untested,
timeout,
compileError,
runtimeError.
A test process that could not start is reported as `runtimeError`,
never `killed`:
the shard aborts its remainder,
and the run carries the spawn diagnostic in its infrastructure errors.
Mutants of a file no selected test reaches are reported as `untested`,
counted apart from `survived`,
and named by the terminal summary;
they never enter a container.
Each mutant record carries its `detail` and provenance:
position,
rerun count,
confirmed flag.
Exit code is zero when the run completes (survivors included);
nonzero only on infrastructure failure.

## Work-tree copy

Each shard container runs in a tmpfs work tree (`--work-tmpfs-size`,
default 2g),
so the container must not copy the whole checkout:
ignored build output and nested agent worktrees can be gigabytes.
The host runs `git ls-files -z --cached --others --exclude-standard` once per run
(tracked plus untracked-not-ignored,
so uncommitted edits are still tested),
writes the NUL-separated list next to each shard manifest,
and the container copies exactly those paths with `rsync --files-from`.
A tracked file deleted in the working tree is skipped,
and generated directories such as `node_modules` and `dist` stay excluded as a second guard.
A listed path under one of those excluded directory names stops the run with an error naming the path,
so a tracked source file is never silently dropped from the shard work tree.

## Type-check filter

Each mutant is checked with `/baked/node_modules/.bin/tsrs --noEmit --project .` inside the
shard container (incrementality comes from the package tsconfig's build-info settings,
warmed by the baseline check);
non-compiling mutants are reported as compileError and skip test execution.
Only tsrs exit status 2,
its diagnostics status,
marks a mutant as a compileError.
Any other failure of the check,
including the Rust panic status 5 documented in
[the tsrs panic page](../../../doc/troubleshooting/tsrs-rust-panic-exits-as-not-implemented.md),
is a tool failure:
the shard records runtimeError and aborts its remainder,
never reporting a killed mutant.

## Usage

```bash
# Full run against one package (report JSON lands beside the cwd by default)
node package/mutation-test/cli/src/cli.ts --package package/fs-path/core

# Enumerate mutants and selected tests without any containers
node package/mutation-test/cli/src/cli.ts --package package/fs-path/core --dry-run

# Narrow to specific source files (positional, package-relative)
node package/mutation-test/cli/src/cli.ts --package package/fs-path/core src/trim.ts
```

Flags:
`--full-suite` (every unit test instead of stem-related selection),
`--shard-size` (default 16),
`--containers` (concurrent shard containers,
default 2),
`--memory`/`--cpus`/`--pids-limit`/`--work-tmpfs-size`/ `--session-timeout-seconds` (per-container caps),
`--timeout-ms` (per-mutant floor) and `--timeout-factor` (multiple of baseline test time),
`--selinux-relabel`
(off by default,
which turns SELinux label separation off with `--security-opt=label=disable`;
on,
it keeps label separation and adds `,z` to every mount so podman relabels them),
`--skip-image-build`,
`--report <file>`.

Every shard container also starts at the lowest disk weight,
`--blkio-weight=10` and `--cgroup-conf=io.weight=10` (`LOWEST_DISK_WEIGHT` from `@monochromatic-dev/container-limit-core`,
re-exported by `src/host/podman.ts`),
and no flag raises it:
a rootless container sits outside the launcher's unit and ignores the launcher's `IOWeight`.
The runtime image build runs through the repository's shared image builder (`container-image-build-if-inputs-changed`),
which mounts the mirror-retrying `pacman` wrapper.
An image whose content-derived name already exists is used as it is.
Its `podman build` has no weight option and is bounded to 4 GiB and 4 CPUs
(`RUNTIME_IMAGE_BUILD_LIMITS` in `src/host/image.ts`).

Test selection:
`<stem>.unit.test.ts` plus dot-sidecars
(`<stem>.regression.unit.test.ts`) plus package-level `src/integration.unit.test.ts` when present.
Files no test selects skip containers entirely;
their mutants report as confirmed `untested` mutants.

## Suppression

```ts
// mutation-test-disable-next-line string, boolean -- filler noise
export const label = 'exact copy matters here';
```

`mutation-test-disable-next-line [families] [-- reason]` suppresses the next line;
`mutation-test-disable-file [families] [-- reason]` suppresses the whole file.
Bare directives suppress every family;
unknown family names throw at enumeration.
Suppressed mutants land in the report's `ignored` bucket with their reasons.

### Suppressing one replacement

A family name followed by a colon and a replacement hides only the mutants
that replace the code with exactly that text,
so an equivalent mutant can be suppressed without hiding its siblings:

```ts
// mutation-test-disable-next-line equality:>= -- the tie cannot happen
if (index > stopIndex) return;
// mutation-test-disable-next-line conditional:false, block -- the guard only skips work
if (!isNeeded) return;
```

The text is compared to the mutant's `replacement` field in the report,
character for character.
A bare family name keeps meaning every replacement of that family,
and a bare mention wins over restricted mentions of the same family.
Listing the same family with several replacements hides each of them,
and repeating an entry changes nothing.

A replacement is written bare,
as a run of characters without whitespace,
commas,
or double quotes (`equality:>=`,
`update:--`),
or as a JSON string literal that can hold any text:
`string:"a, b: c -- d"` holds commas,
a colon,
spaces,
and the reason separator,
`method:"x.slice(\n  0,\n  1,\n)"` holds newlines,
and `optional-chaining:""` is the empty string.
These are rejected at enumeration with a message that says what to change:
a colon with nothing after it
(write `""` for the empty string),
a bare replacement with a double quote,
an unterminated or non-JSON quoted literal,
text after a replacement that is neither a comma nor the reason separator
(for example a bare replacement with a space),
and an empty or trailing family entry.

Families:
arithmetic,
equality,
logical,
conditional,
boolean,
string,
unary,
update,
array,
object,
optional-chaining,
block,
method,
arrow,
regex.
The regex family is a reduced-scope token mutator (quantifier swaps,
anchor drops,
escape-class negations),
not a weapon-regex port.
Conditional is likewise narrower than Stryker's ConditionalExpression mutator:
it leaves out emptying non-fallthrough `switch` cases,
inserting `test: false` into a `for (;;)` loop with no test,
and trimming subsumed logical mutants such as `true || y`.
Those omissions are deliberate for the packages this engine runs on;
`src/engine/operator/conditional.ts` says what it covers.

## Design record

<https://github.com/Aquaticat/Monochromatic/issues/247#issuecomment-4887670850>
(one correction:
parser JS bindings,
oxc-parser then and yuku now,
return UTF-16 string offsets,
so the splicer works on JS string slices,
not Buffers).
Integration expectations live in `package/mutation-test/cli.fixture`.
