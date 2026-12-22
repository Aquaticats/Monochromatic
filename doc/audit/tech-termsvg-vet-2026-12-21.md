# termsvg 0.13.0 for CLI README terminal recordings: technology vet (2026-12-21)

Not final and not approved (rule `SGO`).
This report vets `termsvg` 0.13.0,
the asciicast-to-animated-SVG converter for the accepted design
[`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md),
and compares it with `svg-term-cli` and other maintained converters found.
A Pi writer on the writer pool wrote and checked this report;
no independent reviewer has read it and the owner has not approved it.

## Status and what is open

- Status:
  hard-gate confirmed for the default unminified SVG export path,
  validated at the consumer boundary,
  and scored against one other validated finalist (`asg` 2.1.0).
- Lifecycle phase:
  validated and scored;
  recommendation and adoption are separate,
  and this run adopts nothing.
- Result:
  `termsvg` 0.13.0 is usable with named conditions,
  listed in section `Result`.
- What was done:
  read the Pi brief rules,
  the governing skill,
  and the accepted design whole;
  froze context,
  hard constraints,
  and scoring criteria;
  computed the compatibility fingerprint;
  checked prior reports;
  ran two targeted repository searches and checked repository mentions;
  cloned `termsvg` at tag `v0.13.0`,
  `svg-term-cli` 2.1.1,
  and `svg-term` 2.0.3,
  and cloned `svgcast` and `asg`,
  and checked the other search results only as far as screening required;
  inspected all `termsvg` paths for themes,
  CLI flags,
  terminal emulation,
  SVG escaping,
  release workflow and install script;
  downloaded and verified the Linux amd64 release archive and `go1.25.6`;
  ran the release binary in a bounded,
  credential-free container for theme,
  still-frame,
  v3,
  escaping and determinism probes;
  ran `go test -race -v ./...`,
  `go vet`,
  `go mod tidy` check,
  and cross-compiles in the same container;
  rebuilt the release binary from the tag and compared it byte for byte;
  validated `asg` 2.1.0 from its crates.io source at the same depth where applicable,
  including its tests,
  clippy,
  fmt,
  release build,
  consumer probes,
  and dependency-license metadata;
  wrote the execution manifests and this report.
- What is open:
  `golangci-lint` and the upstream pre-commit `gofumpt` hook were not run for `termsvg`
  because the container lacks the unversioned `latest` linter and `gofumpt`;
  `go vet` and `gofmt -l .` passed instead.
  The `termsvg` WebM tests were skipped because `ffmpeg` is absent from the container,
  and the SVG path does not call `ffmpeg`.
  `asg` npm and WASI tests and its `wasm32-wasip2` build were not run,
  because the validation container had no Node.js or wasm target;
  the native Linux path does not consume those artifacts.
  `asg`'s committed npm WASM files were not mapped back to source.
  No independent second-vendor review of this report was run.
  A live GitHub README render and browser matrix were outside this tool vet.

## Report metadata

- Subject:
  `termsvg` 0.13.0,
  Linux amd64 release archive.
- Scope:
  the `.cast` to animated SVG converter needed by
  [`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md):
  custom themes,
  bad theme failure,
  a single still frame,
  escaping terminal text into SVG,
  release provenance,
  and comparison with `svg-term-cli` and other maintained converters.
- Started:
  2026-12-22T00:03:28-05:00.
  The report path carries 2026-12-21 as the brief names it.
  Last updated:
  2026-12-22T00:55:00-05:00.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  The `.claude/skills/choosing-technology/SKILL.md` copy is byte-identical.
- Compatibility fingerprint:
  `70e69a4eec4ef8bfd97a2df2d2e6572b0f872e68aa4211bd4f4896f699bb5ac9`.
  It is the SHA-256 of the RFC 8785 canonical JSON of the input in section `Fingerprint input`.
  The input is ASCII,
  its set-valued arrays and object keys are in raw UTF-16 code-unit order,
  and it produced the printed hash.
- Active audit owner:
  the Pi run `vet-termsvg-for-readme-recordings-1`,
  in worktree `.claude/worktrees/pi-vet-termsvg-for-readme-recordings`
  on branch `docs/audit-vet-termsvg-for-readme-recordings`.
  No second agent wrote this report.
- Prior compatible report:
  none.
  No file under `doc/audit/` carries the subject slug `tech-termsvg`.
  Repository mentions of `termsvg` before this report are only the accepted design
  and no prior verdict.
- Report lock:
  `~/temp/agent/technology-vet-locks/dfe1647b811a479b6ef53e9466abfff0f0f053b3a33f564d4706f46b54676267.lock`,
  a create-new lock directory keyed by the SHA-256 of the absolute report path,
  holding one `owner.json` record.
  The report path is created with create-new semantics.

## Fingerprint input

```jsonc
// doc/audit/tech-termsvg-vet-2026-12-21.md
{
  "baseCategories": ["inspectable open-source local technology"],
  "decisionScope": "Vet termsvg 0.13.0 as the asciicast-to-animated-SVG converter for CLI README terminal recordings in doc/planning/terminal-recordings-in-every-cli-readme.md: custom themes, bad theme failure, single still frame, terminal text escaping into SVG, and release provenance, compared with svg-term-cli and other maintained converters",
  "deployment": {
    "architecture": "x86_64",
    "containerImage": "docker.io/cachyos/cachyos-v4:latest@sha256:a45d6c3d6ae6dda4cc700d5e29e9f56e9cd05159a5e7f061174b5c57fdfbe1a5",
    "os": "Linux",
    "recordingTool": "asciinema 3.2.1"
  },
  "hardConstraints": [
    "H1 converts asciicast v3 recordings from asciinema 3.2.1 on Linux x86_64 to animated SVG without requiring its own recorder",
    "H2 accepts the project's own colour theme palettes for light and dark README images, not only a fixed default",
    "H3 escapes terminal text into XML/SVG so recorded text cannot inject markup and XML special characters parse",
    "H4 release provenance maps the locked artifact to inspected source, with an exact version and SHA-256 checksum to lock",
    "H5 license is compatible with LGPL-3.0-or-later repository and separate-process build-tool use, and the tool is maintained within the last 12 months"
  ],
  "incumbent": null,
  "overlays": [
    "multi-platform or browser-baseline claim",
    "native, prebuilt binary, or generated-code boundary"
  ],
  "schemaVersion": 1,
  "subject": "termsvg",
  "trustBoundary": "Build and documentation tool converting local .cast recordings and theme JSON into local SVG; no credentials or network required for SVG export, and GIF/WebM with ffmpeg is not required by the design"
}
```

## Context and hard constraints

The accepted design
[`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md)
chooses `termsvg` from measurements and requires it to pass repository vetting before use.
The design records these requirements that bind this vet:

- "Animated SVG made by `termsvg`."
- "The still image is made from one chosen screen of the recording,
  because `termsvg` has no option for a single frame."
- "An own color theme:
  the default purple of `termsvg` is hard to read on its dark background."
- "Light and dark versions of each image,
  picked by the same `<picture>` element as the still image."
- "The recorded program is built from the current source."
- `asciinema` 3.2.1 was measured with `termsvg` 0.13.0 on three recordings.

Hard constraints applied:

- H1:
  converts asciicast v3 recordings from `asciinema` 3.2.1 on Linux x86_64 to animated SVG
  without requiring its own recorder.
- H2:
  accepts the project's own colour theme palettes for light and dark README images,
  not only a fixed default.
- H3:
  escapes terminal text into XML/SVG so recorded text cannot inject markup and XML special characters parse.
- H4:
  release provenance maps the locked artifact to inspected source,
  with an exact version and SHA-256 checksum to lock.
- H5:
  license is compatible with the repository's `LGPL-3.0-or-later` license
  (`package.json:55`) and separate-process build-tool use,
  and the tool is maintained within the last 12 months.

Base category:
inspectable open-source local technology.

Overlays:

- Native,
  prebuilt binary,
  or generated-code boundary:
  `termsvg` is executed as a prebuilt Go binary and builds a static binary from Go source.
- Multi-platform or browser-baseline claim:
  the design embeds SVG in GitHub Markdown and links a browser player;
  the converter output is rendered by browsers and GitHub.
- Incumbent replacement:
  not applicable;
  no converter owns this responsibility today (`incumbent: null`).
- High-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary:
  not applicable;
  the converter reads local `.cast` and theme files,
  has no credential or network path in SVG export,
  and runs in the replay job without secrets.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention,
  or geography:
  not applicable to the converter's own execution;
  the design scans and reviews the recorded inputs and outputs separately.

## Frozen scoring criteria and weights

These criteria were frozen from the design before the finalist ratings.
Weight 1 means lowest priority and 5 highest.

- C1 Release provenance and lockability,
  weight 5:
  the locked artifact maps to inspected source with verifiable checksums.
- C2 Escaping correctness and theme failure behavior,
  weight 4:
  terminal text cannot inject markup or produce invalid XML,
  and a bad theme does not silently produce a wrong-colour image.
- C3 Feature fit for the design workflow,
  weight 4:
  v3 input,
  custom light and dark palettes,
  and a practical still-frame path.
- C4 Maintenance and maturity,
  weight 4:
  recent releases and fixes,
  issue responsiveness,
  and project age or adoption.
- C5 Human auditability and supply-chain surface,
  weight 4:
  source and dependency surface a reviewer can follow.
- C6 Integration and runtime cost,
  weight 2:
  how the tool installs and runs in developer and CI environments.

No preference was unresolved at the time criteria were frozen.
`svg-term-cli`,
`termtosvg`,
`svgcast`,
`nemasvg`,
`ttysvg`,
and `scenetake` did not pass screening,
so only `termsvg` and `asg` are rated.

## Discovery and candidate ledger

Discovery was scoped to the accepted design,
general knowledge of the named alternatives,
repository mentions,
and two GitHub repository searches.
No broad saturation claim is made.
Literal queries and recorded results are in `keep/discovery-queries.log`.

Required source classes checked:

- Repository host search:
  `gh api --method GET search/repositories --field q='asciinema svg' --field per_page=30` returned 23 of 23 results;
  `gh api --method GET search/repositories --field q='asciicast svg' --field per_page=30` returned 14 of 14 results.
- Repository records:
  `rg` over the checkout for `termsvg`,
  `svg-term`,
  `svg-term-cli`,
  `asciinema-player`,
  `termtosvg` found 6 matching lines,
  all in the accepted design.
- Category registry and source hosts:
  GitHub releases,
  tags,
  issues,
  pull requests,
  commits and contributors via `gh api`;
  crates.io and npm metadata via `curl` and `npm view`.
- Incumbent and hand-rolled alternatives:
  none exist in this repository.

### `termsvg` 0.13.0

- Discovery source:
  accepted design,
  plus `asciinema svg` search rank 1.
- Base category:
  inspectable open-source local technology.
- Overlays:
  native prebuilt binary,
  browser baseline.
- Screening:
  pass;
  GPL-3.0-or-later source available,
  matches release artifact,
  Linux amd64 archive and source build,
  v3 support,
  custom JSON themes,
  maintained in 2026.
- Result:
  finalist,
  validated,
  scored.

### `asg` 2.1.0

- Discovery source:
  `asciinema svg` search,
  `kingsword09/asg`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  native and Wasm prebuilt boundary,
  browser baseline.
- Screening:
  pass;
  Apache-2.0,
  Rust source,
  v3 input,
  custom 18-colour palette,
  still frame `--at`,
  source crate on crates.io maps to tag `v2.1.0`,
  maintained September 2026.
- Result:
  finalist,
  validated,
  scored.

### `svg-term-cli` 2.1.1

- Discovery source:
  general knowledge and accepted design comparison target.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail on H1 and maintenance;
  `svg-term-cli` 2.1.1 depends on `svg-term` 1.1.3
  and `load-asciicast` 1.x,
  which reject asciicast v3
  (`src/cli.test.ts:72-77` expects "only asciicast v1 and v2 formats can be opened";
  GitHub issue 103 records that asciinema 3.x is unsupported).
  Its default branch last changed 2019-07-14,
  npm 2.1.1 shows modification metadata from 2022,
  and open issues include "Is this project abandoned?"
  (issue 96).
- Result:
  not a finalist.

### `termtosvg` 1.1.0

- Discovery source:
  general knowledge.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail on H1 and maintenance;
  repository is archived since 2020,
  last release 2020-01-18,
  and its active life predates asciicast v3.
- Result:
  not a finalist.

### `svgcast` 0.2.0 (`co2water/svgcast`)

- Discovery source:
  `asciinema svg` and `asciicast svg` searches.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail on H1 and H2;
  `internal/cast/cast.go` accepts only asciicast v2
  ("only asciicast v2 is supported"),
  and `cmd/svgcast/main.go:116-120` accepts only `--theme auto`,
  `light` or `dark`,
  with no custom palette.
- Result:
  not a finalist.

### `nemasvg` 0.2.0 (`Quasiflo/nemasvg`)

- Discovery source:
  `asciinema svg` search.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail on H2;
  README documents `--theme <NAME>` with six built-in themes only,
  with no custom palette or theme file.
  The project is also new (created 2026-09-15,
  one star,
  five open issues at access).
- Result:
  not a finalist.

### `ttysvg` 0.1.2 (`shellcell/ttysvg`)

- Discovery source:
  `asciinema svg` and `asciicast svg` searches.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail on H2;
  README lists `-theme name` as `auto`,
  `dark` or `light` only,
  with no custom palette.
  It is an early release (created 2026-07-14,
  two stars).
- Result:
  not a finalist.

### `scenetake` 1.5.1 (`guitarrapc/scenetake`)

- Discovery source:
  `asciinema svg` search.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail on category fit and H1 workflow;
  it records YAML scenarios itself rather than converting an existing `.cast` file,
  and is a C#/.NET tool,
  while the design already fixed `asciinema` plus scenario typing for recording.
- Result:
  not a finalist.

### `asciicast-to-svg`, `asciicast2vector`, `asciinema2svg`, `svgembed`, `cast2svg`, and `svg-reel`

- Discovery source:
  both repository searches.
- Screening:
  fail on maintenance;
  all last changed between 2017 and 2020,
  and none is a maintained asciicast v3 animated-SVG converter for this use.
- Result:
  not finalists.

## Evidence records for `termsvg` 0.13.0

All accessed or run on 2026-12-22 unless stated.

### Version, provenance and artifact

- Registry and release metadata:
  GitHub API reports tag `v0.13.0` at commit `2af3376a5434267e765773311f67085ee44b9322`,
  release published 2026-11-09T23:28:47Z,
  with 13 assets.
  The linux amd64 asset `termsvg-0.13.0-linux-amd64.tar.gz` is 3,698,302 bytes with GitHub digest
  `sha256:712e0736c3fb495e7c363af799b2e3f9c65c84c8bbf265b7cf80817176f74464`;
  `termsvg-0.13.0-checksums.txt` has digest `sha256:34f2e85424cf3015e26e51d443554b607ae28e64f02d3f58ce57ecfeeccdd19e`.
- Real invocation:
  downloaded both files,
  `sha256sum` matched the GitHub digests and the checksums file,
  and the tar listing contains only `LICENSE`,
  `README.md`,
  and `termsvg` under `termsvg-0.13.0-linux-amd64/`.
  Logs:
  `keep/termsvg-release-checksums.log` and `keep/termsvg-0.13.0-checksums.txt`.
- Real invocation:
  the extracted binary reports `termsvg 0.13.0 (2af3376) built on 2026-11-09T23:19:31Z`
  and has SHA-256 `f422a09cf3d4003066457c2f15f79f53ee59420d4d412101d504ce2c30a88273`
  (`keep/termsvg-release-probes.log`).
- Source read:
  the release workflow runs `actions/checkout@v4` and `actions/setup-go@v5` with `go-version-file: go.mod`,
  then `goreleaser/goreleaser-action@v6` with `version: '~> v2'`
  (`.github/workflows/release.yml:15-32`).
  `.goreleaser.yml:43-49` sets `CGO_ENABLED=0`,
  `-trimpath`,
  `-gcflags=all=-l -B`,
  and the `main.version`,
  `main.commit`,
  `main.date` ldflags.
  `.goreleaser.yml:5-7` runs `go mod tidy` before building.
- Real invocation:
  `go mod download all` and `go mod verify` passed with Go 1.25.6
  (`keep/termsvg-go-module-fetch.log`).
  Note:
  `go mod download all` added test-only sums in the build copy,
  so `keep/termsvg-go-tests.log` shows `tidy_gosum_cmp=1`.
  Resetting to the tagged files and running `go mod tidy` produced no diff:
  `keep/termsvg-go-rebuild.log` records `mod_cmp=0`,
  `sum_cmp=0`,
  `tidy2_mod_cmp=0`,
  `tidy2_sum_cmp=0`.
- Real invocation:
  rebuilding from tag `v0.13.0` with Go 1.25.6 and the goreleaser flags `-trimpath -buildvcs=true -gcflags='all=-l -B'`
  and ldflags `-s -w -X main.version=0.13.0 -X main.commit=2af3376 -X main.date=2026-11-09T23:19:31Z`
  produced a byte-identical binary,
  SHA-256 `f422a09cf3d4003066457c2f15f79f53ee59420d4d412101d504ce2c30a88273`
  (`keep/termsvg-go-rebuild.log`).
  `go version -m` on the release binary shows Go 1.25.6,
  `CGO_ENABLED=0`,
  `GOOS=linux`,
  `GOARCH=amd64`,
  `vcs=git`,
  `vcs.revision=2af3376a5434267e765773311f67085ee44b9322`,
  `vcs.time=2026-11-09T23:19:31Z`,
  `vcs.modified=false`,
  and the 12 module checksums.
- Metadata:
  the annotated tag object `v0.13.0` is unsigned
  (GitHub API verification reason `unsigned`);
  the tag commit is GitHub-verified (`verified=true`,
  reason `valid`).
  GitHub API `/repos/MrMarble/termsvg/attestations` returned HTTP 404.
  Release workflow actions are pinned by major tag rather than commit SHA,
  and goreleaser is floating on `~> v2`,
  so the exact rebuild is the strongest provenance check here.
- Source read:
  `scripts/install-termsvg.sh:15-16,76-94,110-111` resolves the latest release from GitHub,
  downloads and extracts it without a checksum check,
  and installs to `/usr/local/bin` as root.
  Conditions rely on the pinned archive checksum or an exact rebuild,
  not this script.

### Custom themes and bad theme failure

- Source read:
  `cmd/termsvg/export/export.go:36` defines `--theme` as "Theme name (built-in) or path to theme JSON file".
  `internal/theme/loader.go:13-18` loads a file when the value contains `/` or ends in `.json`,
  otherwise a built-in;
  `internal/theme/loader.go:25-48` looks up a direct path,
  then `TERMSVG_THEME_PATH` directories,
  then fails with `theme file not found`;
  `internal/theme/loader.go:74-79` normalizes built-in names by lowercasing and replacing spaces with dashes.
  `internal/theme/theme.go:46-84` parses `fg`,
  `bg`,
  and a palette of 8 or 16 colon-separated hex colours,
  repeating the first eight for the bright colours.
- Source read:
  `internal/theme/builtin.go:12-24` lists 11 built-in themes:
  `dracula`,
  `frappe`,
  `gruvbox-dark`,
  `gruvbox-light`,
  `latte`,
  `macchiato`,
  `mocha`,
  `monokai`,
  `nord`,
  `solarized-dark`,
  and `solarized-light`.
  A custom theme sets foreground,
  background,
  palette,
  and window background to `bg`;
  window buttons remain the fixed defaults
  (`internal/theme/theme.go:76-81`,
  `internal/renderer/svg/canvas.go:151-158`).
- Real invocation:
  a 16-colour theme JSON changed the window background to `#445566`,
  text fill to `#EEEEEE`,
  and ANSI green to `#00CC00`;
  an 8-colour theme changed the window background to `#112233`;
  `--theme dracula` gave `#282A36`;
  `--theme 'Gruvbox Dark'` gave `#282828`;
  the command exited 0 in each case
  (`keep/termsvg-release-probes.log`).
- Real invocation:
  a bad built-in name,
  a missing theme file,
  invalid JSON,
  an invalid colour,
  and a seven-colour palette each printed a `Warning: failed to load theme ... Falling back to default theme`
  line on stderr,
  still exited 0,
  and produced SVG with the default `#282D35` window background
  (`keep/termsvg-release-probes.log`,
  `keep/termsvg-release-probes-2.log`).
  A bad `--theme` therefore does not fail the command;
  a condition is to reject any stderr line starting `Warning: failed to load theme`
  or verify the expected theme colour before accepting the output.
- Real invocation:
  with `TERMSVG_THEME_PATH` set,
  a bare `--theme theme16` failed as an unknown built-in,
  while `--theme theme16.json` found the file and applied it
  (`keep/termsvg-release-probes.log`).
  Use a file path or a `.json` suffix for custom files.

### Single still frame

- Source read:
  `cmd/termsvg/export/export.go:24-44` has no `--at`,
  `--from`,
  `--to`,
  or frame-selection flag.
  `internal/ir/processor.go:60-96` captures a frame after every output or resize event,
  then deduplicates identical frames;
  `internal/renderer/svg/write_content.go:17-24` emits a single static state only when one state remains.
- Real invocation:
  `termsvg export --help` lists no frame-selection option;
  `--at` fails with `termsvg: error: unknown flag --at` and exit 1
  (`keep/termsvg-release-probes-3.log`).
  `--svg-max-fps=1` on a three-event cast still emitted three `@keyframes`
  and three `animation:` declarations,
  because the events are more than one second apart
  (`keep/termsvg-release-probes.log`,
  `keep/termsvg-release-probes-3.log`).
- Real invocation:
  a one-event cast at time 0 containing the full screen output produces valid static SVG with no `@keyframes`,
  `animation:`,
  or `<animate>` when `--no-cursor` is passed:
  `keep/termsvg-oneframe-still.svg` and `keep/termsvg-release-probes-3.log`.
  A one-event cast with the cursor left on keeps only the cursor blink animation
  (`keep/termsvg-oneframe-with-cursor.svg`,
  `keep/termsvg-release-probes-4.log`).
  An intermediate chosen screen was tested the same way by placing its output in one event.
  This is a preprocessing workaround,
  not a single-frame flag.

### Escaping terminal text into SVG

- Source read:
  `internal/renderer/svg/write_rows.go:31` escapes `&`,
  `<`,
  and `>` in text nodes.
  Quotes are not escaped there because the text is not written into an attribute.
  `internal/renderer/svg/write_rows.go:114-147` applies that escaper after optional minify space protection.
  Theme colours are parsed into RGBA values and formatted as `#rrggbb`
  (`internal/color/hex.go:11-40`),
  so theme values cannot inject CSS or markup.
- Real invocation:
  a cast containing `A&B <tag> "quoted" 'single' ]]> </text><script>alert(1)</script>`
  and `<svg onload=alert(2)>` produced valid XML with `xmllint --noout`,
  zero raw `<script` occurrences,
  escaped `&lt;script&gt;`,
  and escaped `]]&gt;`
  (`keep/termsvg-hostile-valid.svg`,
  `keep/termsvg-release-probes.log`).
  Unminified output is valid XML.
- Real invocation defect:
  with `--minify`,
  that same hostile cast produced invalid XML:
  `xmllint` failed with `Sequence ']]>' not allowed in content` at the unescaped `]]>` text node
  (`keep/termsvg-hostile-min-invalid.svg`,
  `keep/termsvg-release-probes.log`).
  Source path:
  `internal/svgoutput/svgoutput.go:18-24` streams output through `tdewolff/minify/v2` v2.23.8,
  which rewrites `&gt;` to `>` and creates literal `]]>` in content.
  Condition:
  do not pass `--minify` until this is fixed or filtered.
- Real invocation defect:
  a cast containing XML-forbidden noncharacters U+FFFE and U+FFFF
  produced valid-looking text nodes that `xmllint` rejects with `PCDATA invalid Char value 65534` and `65535`
  (`keep/termsvg-noncharacters-invalid.svg`,
  `keep/termsvg-release-probes-2.log`).
  C0 controls from the control cast were consumed by the terminal emulator
  and the output parsed validly
  (`keep/termsvg-release-probes.log`,
  `keep/termsvg-release-probes-2.log`).
  Condition:
  reject or replace XML-forbidden code points in recordings before export,
  or patch the renderer to replace them as `asg` does.
- Real invocation:
  two exports of the same cast produced identical SHA-256
  `bfa262fdd441b250b3ff4e7ef0c35b376b7c3245271fe1cf02085945b3dcfb7c`
  (`keep/termsvg-release-probes.log`).
  The default SVG contains no `<script`,
  `onload=`,
  or external `href`.
  `--svg-style=auto` can inherit host CSS as its README states;
  the default `legacy` style is the compatibility path.

### Input parsing, limits and source quality

- Source read:
  `internal/asciicast/asciicast.go:261-306` accepts asciicast v2 and v3,
  converting v3 relative times to absolute times
  (`internal/asciicast/asciicast.go:240-256`),
  with `asciicast_test.go:19-32` recording the v3 example shape.
  `internal/ir/processor.go:36-38,60-63` limits both terminal dimensions to 4,096.
  `internal/ir/processor.go:308-325` merges same-time output events.
- Real invocation:
  the v3 probe with a header theme converted with exit 0,
  parsed as XML,
  and applied the header theme background `#101010`,
  foreground `#EEEEEE`,
  and palette red `#FF0000`
  (`keep/termsvg-release-probes.log`).
- Source measurements:
  production Go source is 65 files and 11,788 lines;
  test Go source is 66 files and 14,198 lines
  (`keep/termsvg-line-counts.txt`).
  The CLI entry point is `cmd/termsvg/main.go`;
  the SVG renderer is split across 32 production files under `internal/renderer`,
  with `style_plan.go` at 541 lines and `candidate_metrics.go` at 583 lines.
  The build compiles the recording,
  playback,
  GIF,
  WebM and font-raster paths even though the design consumes only `export -f svg`.
  Source uses `anyhow`-less Go error returns,
  generated `internal/theme/builtin.go`,
  and tests in 66 `_test.go` files.
  No fuzzing,
  property tests,
  or mutation tests were found by searching `func Fuzz`,
  `testing/quick`,
  `rapid`,
  `pgregory` and `gopter` in `.go` and workflow files.

### Tests and continuous integration

- Source read:
  `.github/workflows/golangci-lint.yml:17-53` runs `go mod tidy` with a porcelain check,
  `golangci-lint-action@v8` with `version: latest`,
  `go test -race -v ./...`,
  and cross-compiles `windows`,
  `darwin` and `freebsd` with `GOOS=$os go build ./...`.
- Real invocation:
  in a Go 1.25.6 container,
  `go mod tidy` on restored tagged files made no diff,
  `gofmt -l .` printed nothing,
  `go vet ./...` passed,
  `go test -race -v ./...` reported 19 packages
  and passed with 1,723 passing test or subtest lines,
  10 environment skips,
  and no failures
  (`keep/termsvg-go-tests.log`).
  The skips were the WebM `ffmpeg` tests and cases needing a TTY or colour emoji font;
  the SVG path does not call `ffmpeg`.
  Cross-compiles for windows,
  darwin and freebsd returned 0.
  The combined run reached its 850 second deadline during the final rebuild step,
  after all tests and cross-compiles had passed;
  the rebuild was rerun separately and succeeded in `keep/termsvg-go-rebuild.log`.
- Omission:
  `golangci-lint` itself and the pre-commit `gofumpt` hook were not run;
  the action uses an unpinned `latest` version,
  and the container had neither binary.
  `go vet` and `gofmt` passed.

### Maintenance audit

- Registry metadata:
  repository created 2020-08-28,
  397 stars,
  24 forks,
  0 open issues at access,
  last push 2026-11-09.
  Contributors:
  `MrMarble` 155 commits,
  four other accounts with 4,
  3,
  1 and 1 commits.
- Issues updated in the last 12 months:
  five,
  all closed on 2026-11-09:
  issue 23 (missing binaries,
  3 comments),
  issue 22 (asciinema 3.x failure,
  0 comments),
  issue 21 (idle time request,
  1 comment),
  issue 10 (playback speed,
  2 comments),
  and issue 6 (missing cursor,
  8 comments).
  All were answered or closed in one maintainer burst on 2026-11-09.
- Pull requests updated in the last 12 months:
  25,
  all closed.
  Ten most recently updated are #46,
  #45,
  #44,
  #43,
  #42,
  #41,
  #19,
  #40,
  #38 and #37;
  nine are by `MrMarble`;
  #19 by `danshick` (a colour override fix from 2026-01-07) was closed without merge on 2026-11-09.
  Recent fixes are consolidated into the v0.13.0 release on 2026-11-09.
- Release:
  v0.13.0 published 2026-11-09,
  with v3 asciicast support,
  font fallback,
  SVG layout and renderer refactors,
  and release assets for 13 platforms;
  the version is current as of access 2026-12-22.
- Security:
  OSV query for Go module `github.com/mrmarble/termsvg` returned `{}` on 2026-12-22;
  GitHub repository advisories returned no entries.
  This is weak evidence of no advisory,
  not proof,
  and no dependency vulnerability scan (`govulncheck`) was run.
- Classification:
  mature small project,
  single primary maintainer,
  recent burst of closed issues and release,
  no hard-gate failure.

### License and dependency surface

- Source read:
  `README.md:193-195` says "All code is licensed under the GPL,
  v3 or later";
  `LICENSE` is the GNU GPL version 3 text.
  The repository license is `LGPL-3.0-or-later AND CC-BY-SA-4.0`
  (`package.json:55`).
  `termsvg` is used as a separate build and documentation process and produces SVG output;
  no source linking into the repository occurs.
  If a GPL binary is redistributed with project artifacts,
  its license text and source-offer obligations follow it.
- Dependency surface:
  `go.mod:5-21` declares 10 direct and 2 indirect modules:
  `alecthomas/kong`,
  `creack/pty`,
  `hinshun/vt10x`,
  `rivo/uniseg`,
  `schollz/progressbar/v3`,
  `tdewolff/minify/v2`,
  `tdewolff/parse/v2`,
  `golang.org/x/image`,
  `golang.org/x/term`,
  `golang.org/x/text`,
  `mitchellh/colorstring`,
  and `golang.org/x/sys`.
  The runtime dependency list from `go list -deps` matches those 12 modules
  (`keep/termsvg-go-rebuild.log`).
- License read:
  all 12 runtime modules carry permissive MIT or BSD-3-Clause terms in their module cache license files:
  `kong`,
  `creack/pty`,
  `vt10x`,
  `uniseg`,
  `progressbar`,
  `minify`,
  `parse`,
  and `colorstring` are MIT;
  the four `golang.org/x` modules are BSD-3-Clause.
  No CGO,
  build script,
  native library,
  Wasm artifact,
  or lifecycle script exists in this Go module graph;
  `CGO_ENABLED=0` is set in release builds.
- Registry metadata:
  `go mod verify` passed for all fetched modules.
  `go.mod` is at Go 1.25.6 and the release binary and rebuild match with Go 1.25.6.

### Human auditability and browser baseline

- Real measurements:
  production source is 11,788 lines across 65 files;
  test source is 14,198 lines across 66 files.
  The runtime takes 12 external Go modules.
  The SVG renderer is 32 production files and uses multiple layout and animation modes
  (`frames`,
  `bands`,
  `regions`,
  `scroll`,
  `auto`,
  CSS and SMIL),
  while the design uses the default `frames`,
  CSS and translate path.
  A reviewer must read the generated theme table and the SVG planner files,
  but there is no event bus,
  plugin protocol,
  network client,
  or credential store.
- Trade-off:
  the tool carries recording,
  playback,
  GIF,
  WebM and font raster features that this design does not use;
  the consumed SVG path is still a pure Go standard stream writer with inspectable tests.
- Browser and multi-platform claim:
  the SVG uses inline CSS and text with the viewer's monospace fonts;
  the design's reduced motion relies on the README `<picture>` element and a still image,
  not on the SVG media query.
  The probes confirmed valid standalone SVG and no script,
  event attribute,
  or external URL in default output.
  This run did not render the SVG in a live browser or GitHub page.

## Evidence records for `asg` 2.1.0

- Version and source:
  tag `v2.1.0` at commit `1a0b036f0c4e5e384dfff0f1e26daf98e8b69a1e`,
  crate `asg` 2.1.0 with checksum `ed897d52065e0e89bcaf33a38ceb9b4bf80bf47d4a8c510fc3a4495f93cb2d58`,
  npm `@kingsword/asg` 2.1.0 with integrity
  `sha512-kg+ZzSSSYVRvgMDDARW2mWbB5soUdvB7veeoLxn6m2h4AKAJ9UmaZTdlzP6oqyQF3Fm2WIu3rA8Ve+onApGGvQ==`.
  GitHub release v2.1.0 has no release assets (`assets: []`).
- Provenance:
  the crates.io record contains trust-publication data for GitHub run 34181081301
  at commit `1a0b036f0c4e5e384dfff0f1e26daf98e8b69a1e`.
  The downloaded `.crate` matches the published SHA-256;
  its `.cargo_vcs_info.json` names the tag commit;
  `diff -qr` of `asg/src` and `asg/tests` against the tag clone reported no differences,
  and root `README.md` matched
  (`keep/asg-fetch.log`).
  The tag commit is GitHub-verified (`verified=true`,
  reason `valid`).
  The published crate archive contains 22 files and no `LICENSE` file;
  the repository and npm package list `LICENSE`.
- Real invocation:
  validation used a copied host nightly toolchain `rustc 1.103.0-nightly (bd0fb336e 2026-12-21)`,
  not the CI's unpinned `nightly` of Sep 2026 and not `rust-toolchain.toml`'s 1.91.0.
  `cargo test --workspace --locked --offline` passed 69 library tests,
  3 binary tests,
  and 0 doc tests;
  `cargo test -p asg --no-default-features --locked --offline` passed 48 library tests and 3 binary tests.
  `cargo clippy --tests --all-features --all-targets --workspace --locked --offline -- -D warnings`
  passed after manifest warnings;
  `cargo fmt --all --check` passed;
  `cargo build --release -p asg --locked --offline` produced an 8,661,904-byte binary with SHA-256
  `4023317fc1cee17defb56cdfd40003609714b36799b5a4ca58a41bfc1fea8393`
  (`keep/asg-build-tests.log`).
- Real invocation probes:
  `asg --version` printed `asg 2.1.0`.
  A v3 multi-event cast produced valid SVG with one CSS reel keyframe.
  `--at 0.5 --no-cursor` produced one static frame with no reel keyframes.
  A v2 cast failed with exit 1 and `unsupported asciicast version 2; only version 3 is supported`.
  A custom 18-colour comma palette changed the background to `#112233` and foreground to `#f8f8f2`;
  an unknown named theme and a two-colour custom palette both failed with exit 2.
  Header theme `#101010` and `#eeeeee` applied.
  A hostile cast with `]]>`,
  quotes,
  `<script>` and `<svg onload=...>` parsed validly as XML,
  had zero raw `<script`,
  escaped `&lt;script&gt;` and `]]&gt;`.
  A noncharacter cast produced valid XML with two U+FFFD replacements
  (`keep/asg-build-tests.log`,
  `keep/asg-hostile-valid.svg`,
  `keep/asg-noncharacters-valid.svg`,
  `keep/asg-nonchar-replacement-check.txt`).
  Two exports of the same cast produced identical SHA-256
  `1c50d7a08038f97a7325408268e5eb70b7d6dd3dc064780c90560f8d2e915b9b`.
- Source read:
  `asg/src/theme.rs` parses named themes and the 18-colour custom form,
  and `asg/src/renderer.rs:2015-2055` escapes `&`,
  `<`,
  `>` and attributes,
  and replaces XML-forbidden characters with U+FFFD through `xml_character`.
  `asg/src/timeline.rs:199-215` implements `--at` as one static frame,
  and `asg/src/input.rs:14-32` chooses local file,
  URL,
  or asciinema.org ID.
  `asg/src/input.rs` includes a reqwest HTTP client and `ruzstd` decompression,
  which are compiled into the native binary even though the design uses local plain casts.
- Dependency surface:
  the native Linux normal/build dependency tree from `cargo tree` lists 144 package names,
  143 external packages plus `asg`,
  at `--edges normal,build --target x86_64-unknown-linux-gnu`
  (`keep/asg-tree.log`);
  `Cargo.lock` has 245 package entries including Windows and wasm graph entries.
  `cargo metadata` reports 245 packages and 25 license expressions.
  The license set is permissive:
  MIT,
  Apache-2.0,
  Unicode-3.0,
  BSD-2-Clause,
  BSD-3-Clause,
  ISC,
  Zlib,
  0BSD,
  CDLA-Permissive-2.0,
  and `Unlicense`;
  `r-efi` offers `MIT OR Apache-2.0 OR LGPL-2.1-or-later`,
  and `ring` is `Apache-2.0 AND ISC`
  (`keep/asg-dependency-licenses-summary.txt`).
  No GPL-only crate is present.
  The default `embed-fonts` feature brings `skrifa`,
  `skera`,
  `ttf2woff2` and `base64` into the build,
  although the design does not embed fonts in SVG.
- Maintenance:
  repository created 2025-08-28,
  3 stars,
  0 forks,
  0 open issues,
  one contributor (`kingsword09`,
  36 commits),
  last push 2026-09-08.
  Releases v0.1.2 in Sep 2025 and v2.0.0 through v2.1.0 from Jul to Sep 2026.
  Issues updated in the last 12 months:
  four (#16 to #19,
  all opened by `dimk90` in Aug 2026),
  all closed in Sep 2026,
  each closed by a maintainer PR (#20 to #23).
  The ten most recently updated PRs are all by `kingsword09`;
  PRs #20 to #24 were opened and merged on 2026-09-07 and 2026-09-08.
  No stale open issue was found at access.
  crates.io reports 36 downloads at access.
  OSV query for crates.io package `asg` returned `{}`.
- Human auditability:
  production Rust is about 3,432 lines across 9 files in `asg/src`,
  with `renderer.rs` at 2,154 production lines;
  the whole crate is 4,614 lines including inline tests
  (`keep/asg-line-counts.txt`).
  Tests are inline `#[cfg(test)]` modules with `roxmltree` XML parsing;
  no fuzz,
  property,
  or mutation tests were found.
  The native binary compiles 143 external normal/build packages including a full TLS HTTP stack,
  plus font/subsetting crates not needed by the design.
- Integration:
  `chromapm` supports `cargo:` and `npm:` routes,
  so `asg` can in principle be locked by version and crate checksum.
  No native Linux binary is published as a GitHub release asset,
  so use needs either a Rust build or Node/WASI;
  this validation's release build took about 5 minutes with 2 CPUs and a 3 GiB container.
  The npm/WASI tests and wasm build were not run,
  and the committed npm `asg.core*.wasm` files were not verified against source.

## Execution manifests and limits

### `termsvg` execution manifest

- Candidate and revision:
  `termsvg` 0.13.0,
  tag `v0.13.0` commit `2af3376a5434267e765773311f67085ee44b9322`,
  release archive SHA-256 `712e0736c3fb495e7c363af799b2e3f9c65c84c8bbf265b7cf80817176f74464`,
  extracted binary SHA-256 `f422a09cf3d4003066457c2f15f79f53ee59420d4d412101d504ce2c30a88273`.
- Inspected before execution:
  upstream `README.md`,
  `go.mod`,
  `go.sum`,
  `cmd/termsvg/**`,
  `internal/asciicast/**`,
  `internal/theme/**`,
  `internal/ir/**`,
  `internal/renderer/svg/**`,
  `internal/svgoutput/**`,
  `.github/workflows/**`,
  `.goreleaser.yml`,
  `scripts/install-termsvg.sh`,
  and test files.
- Container and bounds:
  `docker.io/cachyos/cachyos-v4:latest@sha256:a45d6c3d6ae6dda4cc700d5e29e9f56e9cd05159a5e7f061174b5c57fdfbe1a5`,
  `--cpus 2 --memory 2g --pids-limit 256 --blkio-weight 10`,
  read-only rootfs with tmpfs `/tmp`,
  `--userns=keep-id`,
  container uid 1000,
  `--cap-drop=ALL --security-opt no-new-privileges`,
  `--network none` for probes,
  Go tests and rebuild,
  read-only source and release mounts,
  writable `/work` scratch only,
  no host home mount,
  no credentials,
  no ambient token.
  Host commands used a `systemd-run` user scope with `--scope --slice=agent-work.slice --expand-environment=no` and `CPUQuota`,
  `MemoryMax`,
  `TasksMax`,
  `RuntimeMaxSec` and `IOWeight`.
- Commands run:
  host download of the release assets and Go 1.25.6 toolchain;
  `sha256sum`;
  container `sha256sum --check --ignore-missing`,
  `termsvg --version`,
  `termsvg export --help`,
  probes for default/theme/v3/hostile/control/noncharacter/minified/tie/determinism/still,
  `go mod download all`,
  `go mod verify`,
  `go mod tidy`,
  `gofmt -l .`,
  `go vet ./...`,
  `go test -race -v ./...`,
  three `GOOS` cross builds,
  and the exact rebuild.
  Logs:
  `keep/termsvg-release-probes.log`,
  `keep/termsvg-release-probes-2.log`,
  `keep/termsvg-release-probes-3.log`,
  `keep/termsvg-release-probes-4.log`,
  `keep/termsvg-go-module-fetch.log`,
  `keep/termsvg-go-tests.log`,
  `keep/termsvg-go-rebuild.log`.
- Network phase:
  host `curl` downloaded GitHub release assets and `go1.25.6.linux-amd64.tar.gz` from `go.dev`
  (SHA-256 `f022b6aad78e362bcba9b0b94d09ad58c5a70c6ba3b7582905fababf5fe0181a`);
  a network-enabled container ran `go mod download all` from `proxy.golang.org` and `sum.golang.org`;
  all later tests and probes ran with `--network none`.
- Deviations:
  the test probe container had 2 GiB memory and 2 CPUs;
  the combined test run hit its 850 second timeout after tests and cross-compiles passed,
  so exact rebuild ran separately under a 280 second deadline;
  `go mod download all` added sums to the build copy before `go mod tidy` restored the tagged files;
  `golangci-lint` and `gofumpt` were unavailable;
  the container had `xmllint` but not `ffmpeg`.
- Cleanup:
  all containers used `--rm`;
  no `vet-termsvg` podman container or systemd scope was left.

### `asg` execution manifest

- Candidate and revision:
  `asg` 2.1.0,
  tag `v2.1.0` commit `1a0b036f0c4e5e384dfff0f1e26daf98e8b69a1e`,
  crate SHA-256 `ed897d52065e0e89bcaf33a38ceb9b4bf80bf47d4a8c510fc3a4495f93cb2d58`.
- Inspected before execution:
  `Cargo.toml`,
  `Cargo.lock`,
  `asg/Cargo.toml`,
  `asg/src/*.rs`,
  `.github/workflows/ci.yml`,
  `npm/package.json`,
  `xtask/src/main.rs`,
  and tests.
- Container and bounds:
  same CachyOS image and digest,
  `--cpus 2 --memory 3g --pids-limit 1024 --blkio-weight 10`,
  read-only rootfs,
  `--network none` after the fetch phase,
  no home mount or credentials.
  Workspace `TasksMax` was 2048 for Rust compiler threads.
  Rust toolchain was copied into scratch from the host's `nightly-2026-12-22-x86_64-unknown-linux-gnu` toolchain,
  containing `cargo`,
  `rustc`,
  `rustfmt` and `clippy`.
- Commands run:
  network fetch phase copied the tag tree and extracted the crate,
  compared `src` and `tests` with `diff -qr`,
  and ran `cargo fetch --locked` against crates.io;
  offline phase ran `cargo test --workspace --locked --offline`,
  `cargo test -p asg --no-default-features --locked --offline`,
  `cargo clippy --tests --all-features --all-targets --workspace --locked --offline -- -D warnings`,
  `cargo fmt --all --check`,
  `cargo build --release -p asg --locked --offline`,
  `cargo metadata --locked --offline --format-version 1`,
  `cargo tree -p asg --locked --offline --edges normal,build --target x86_64-unknown-linux-gnu`,
  and the consumer probes.
  Logs:
  `keep/asg-fetch.log`,
  `keep/asg-build-tests.log`,
  `keep/asg-tree.log`,
  `keep/asg-dependency-licenses-summary.txt`.
- Network endpoints:
  `index.crates.io`,
  `static.crates.io`,
  and `crates.io` during `cargo fetch`;
  offline thereafter.
- Deviations:
  npm/WASI tests and wasm32-wasip2 build were not run (no Node or wasm target in container);
  `cargo +nightly x lint` was replaced with direct clippy and fmt,
  because `taplo-cli` and `typos-cli` were not installed;
  container memory was 3 GiB and pids limit 1,024 for the release link and test runner;
  validation used a newer nightly than the September CI run.
  A first auxiliary shell license scan timed out after 50 seconds;
  its partial output is `keep/asg-dependency-licenses.tsv`,
  and the completed `cargo metadata` scan is the cited result.
- Cleanup:
  all containers used `--rm`;
  no `vet-termsvg` container or systemd scope was left.

## Hard-gate outcomes

`termsvg` 0.13.0:

- H1 v3 input:
  pass;
  real v3 probe and source parser.
- H2 custom theme palettes:
  pass;
  real 8-colour and 16-colour theme JSON probes.
- H3 escaping:
  pass on the default unminified path for markup injection and ordinary XML characters
  (hostile probe parsed),
  with two named conditions:
  no `--minify` until the `]]>` XML defect is fixed,
  and reject or replace XML-forbidden noncharacters before export.
- H4 provenance:
  pass;
  exact rebuild matches the release binary,
  and the archive checksum matches the GitHub digest.
  Tag is unsigned,
  the commit is GitHub-verified,
  and GitHub attestations are absent;
  this is a condition/soft concern,
  not a failure of source-to-artifact mapping.
- H5 license and maintenance:
  pass;
  GPL-3.0-or-later separate-process use,
  permissive dependencies,
  maintained with a November 2026 release and closed issues.

`asg` 2.1.0:

- H1 v3 input:
  pass on v3;
  v2 is rejected by design and would need `asciinema convert`.
- H2 custom palette:
  pass;
  18-colour comma palette and named themes.
- H3 escaping:
  pass;
  hostile and XML-forbidden noncharacter casts parsed validly.
- H4 provenance:
  pass for crates.io source to tag mapping;
  no native binary release asset and npm WASM mapping is unverified.
- H5 license and maintenance:
  pass;
  Apache-2.0 and September 2026 release.

`svg-term-cli`,
`termtosvg`,
`svgcast`,
`nemasvg`,
`ttysvg`,
`scenetake`,
and the older search results failed screening as recorded in the candidate ledger.

## Scoring, sensitivity and ranking

Frozen criteria and weights are in section `Frozen scoring criteria and weights`.
Only validated finalists are rated,
from 0 through 4.

### Ratings

`termsvg` 0.13.0:

- C1 provenance,
  weight 5,
  rating 4:
  strong exact rebuild and checksum chain;
  deductions for unsigned tag,
  floating release action,
  and unsafe install script.
- C2 escaping and theme failure,
  weight 4,
  rating 2:
  default markup escaping passes,
  but minify XML defect,
  noncharacter XML defect,
  and silent bad-theme fallback are real.
- C3 feature fit,
  weight 4,
  rating 3:
  v3 and custom themes pass;
  still frame needs a one-event cast workaround,
  and built-in/custom themes cover light and dark.
- C4 maintenance and maturity,
  weight 4,
  rating 4:
  long history,
  397 stars,
  recent release and closed issue burst;
  single primary maintainer.
- C5 auditability and supply chain,
  weight 4,
  rating 3:
  12 Go modules and no build scripts or network in export;
  large extra GIF/WebM/record/raster surface.
- C6 integration and runtime cost,
  weight 2,
  rating 4:
  static Linux binary and simple `export` command;
  one binary download.

`asg` 2.1.0:

- C1 provenance,
  weight 5,
  rating 2:
  crate source maps to tag and checksum,
  but no native release binary and npm WASM mapping is unverified.
- C2 escaping and theme failure,
  weight 4,
  rating 4:
  escaping and XML-forbidden replacement pass,
  bad theme and palette exit nonzero.
- C3 feature fit,
  weight 4,
  rating 4:
  v3,
  custom 18-colour palette and direct `--at` still frame;
  v2 requires conversion.
- C4 maintenance and maturity,
  weight 4,
  rating 2:
  active burst in 2026 and closed issues,
  but young project with three stars,
  one contributor and 36 crate downloads.
- C5 auditability and supply chain,
  weight 4,
  rating 2:
  3,432 production lines and small core,
  but 144 normal/build packages including TLS and font stacks
  and prebuilt WASM files committed in the repo.
- C6 integration and runtime cost,
  weight 2,
  rating 2:
  no native release binary;
  needs a Rust build or Node/WASI,
  with a 5 minute release build measured locally.

All ratings are high confidence.

### Arithmetic

```text # doc/audit/tech-termsvg-vet-2026-12-21.md
termsvg: (5*4 + 4*2 + 4*3 + 4*4 + 4*3 + 2*4) = 20+8+12+16+12+8 = 76
maximum:  (5+4+4+4+4+2) * 4 = 23 * 4 = 92
normalized: 76 / 92 * 100 = 82.6

asg:      (5*2 + 4*4 + 4*4 + 4*2 + 4*2 + 2*2) = 10+16+16+8+8+4 = 62
normalized: 62 / 92 * 100 = 67.4
```

### Sensitivity

One-input-at-a-time tests were run on the baseline:

- Every exact rating moved one step down and up within 0 through 4;
  the largest possible swing is one weight unit of 5 on C1 or 4 on C2 to C5.
- Every weight was set to 1 and to 5 in turn while the other weights stayed fixed,
  because the baseline has no equal-default weight 1.
- No single test reverses the order or ties the finalists;
  the smallest margin under any single input is still positive for `termsvg`.
- This stability does not cover simultaneous multi-input changes.

### Pros, cons and ranking

`termsvg` pros:
- exact byte-identical rebuild of the release binary from tag with Go 1.25.6;
- static Linux binary,
  12 permissive Go modules,
  no CGO or build scripts;
- long history,
  397 stars,
  current release and responsive issue closure;
- v3 input,
  custom 8/16-colour JSON themes,
  deterministic output.
`termsvg` cons:
- `--minify` produces invalid XML for `]]>`;
- XML-forbidden noncharacters pass through invalidly;
- bad theme names and files silently fall back with exit 0;
- no single-frame option;
- unsigned tag,
  floating release action versions,
  and no attestations.

`asg` pros:
- direct `--at` still frame;
- custom 18-colour palette and named themes;
- robust XML escaping and XML-invalid replacement;
- bad theme and palette fail nonzero;
- Apache-2.0 and compact core.
`asg` cons:
- no native release binary and no verified npm WASM mapping;
- 144 normal/build packages including TLS and font crates,
  plus committed WASM;
- much younger project with low adoption and one contributor;
- only v3 input;
- network URL/ID input path compiled into the binary.

Ranking:
`termsvg` > `asg`.

- `termsvg` ranks above `asg` because its exact source-to-artifact provenance,
  much smaller runtime dependency surface,
  and mature maintenance record outweigh `asg`'s better escaping and still-frame ergonomics under the frozen weights.
  The order holds under every single-input sensitivity test.

## Evidence limits and what was not done

- No live browser or GitHub Markdown rendering of `termsvg` or `asg` SVG was performed;
  the design measured Chromium and GitHub Markdown separately.
- No `golangci-lint`,
  `gofumpt`,
  `govulncheck`,
  or npm/WASI validation was run;
  exact reasons are in the status section and manifests.
- No fuzzing,
  property,
  or mutation campaign was run for either candidate;
  neither project ships fuzz tests in the inspected trees.
  `svgcast` has a fuzz test,
  but it failed screening on v2-only input and themes.
- No macOS or Windows build of either tool was tested;
  Linux x86_64 is the deployed target and Windows and macOS are out of scope.
- No independent second-vendor review of this report was run.
- Open questions:
  whether the owner wants a patched `termsvg` fork for the `]]>` minify and
  noncharacter escaping defects or accepts the named conditions;
  whether the still image will be produced by a one-event cast preprocessing step
  or by a second tool such as `asg --at`;
  whether a future `termsvg` release is awaited or the current release is locked.

## Result

`termsvg` 0.13.0 is usable with named conditions for the README terminal recordings design.

Lock `termsvg` 0.13.0 Linux amd64 at:

- version:
  `0.13.0`
- release tag and commit:
  `v0.13.0`,
  `2af3376a5434267e765773311f67085ee44b9322`
- archive `termsvg-0.13.0-linux-amd64.tar.gz` SHA-256:
  `712e0736c3fb495e7c363af799b2e3f9c65c84c8bbf265b7cf80817176f74464`
- extracted binary `termsvg` SHA-256:
  `f422a09cf3d4003066457c2f15f79f53ee59420d4d412101d504ce2c30a88273`
- checksums file `termsvg-0.13.0-checksums.txt` SHA-256:
  `34f2e85424cf3015e26e51d443554b607ae28e64f02d3f58ce57ecfeeccdd19e`

Named conditions:

1. Lock and verify the archive checksum or binary checksum above;
   do not use `scripts/install-termsvg.sh`,
   which installs as root without a checksum check.
2. Do not pass `--minify` until the `]]>` XML escaping defect is fixed;
   use the default unminified SVG path.
3. Reject or replace XML-forbidden code points such as U+FFFE and U+FFFF in recordings
   before export,
   or patch the renderer to replace them.
4. Check theme loading:
   fail the step when stderr contains `Warning: failed to load theme`,
   or assert the expected background colour in the output.
   Use a path or `.json` suffix for custom theme files.
5. Produce the still image from a one-event cast at time 0 with `--no-cursor`
   (or from another renderer) because `termsvg` has no single-frame flag.
6. Use the pinned release archive or an exact rebuild with Go 1.25.6;
   the annotated tag is unsigned and GitHub attestations are absent.

This is a vetting result,
not a product change.
No dependency,
lockfile,
package,
or design document was edited,
and the report is unapproved and non-final.
