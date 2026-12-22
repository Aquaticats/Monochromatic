# asciinema-player for README terminal recordings: technology vet (2026-12-21)

Not final and not approved (rule `SGO`).
This Pi run on the writer pool vetted `asciinema-player` 3.19.0 for the accepted design in
[`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md).
No independent reviewer has read this report,
the owner has not approved it,
and no product,
dependency,
lockfile,
package or design file was changed.
Only the project declares completion.
The final result is in section `Result`.

## Status and what is open

- Status:
  complete as a single-candidate scoped vet of the tool the accepted design names;
  no hard gate failed;
  the result is usable with the named conditions in section `Named conditions`.
- Lifecycle phase:
  hard-gate confirmed,
  consumer boundary validated in Chromium,
  source lint and non-browser tests passed;
  not scored,
  because the design already chose the tool and this run performs no broad discovery or ranking.
- What was done and checked:
  read the accepted design and the whole governing skill;
  cloned `asciinema-player` at tag `v3.19.0`;
  read its license,
  manifests,
  build and release workflows,
  production source,
  parser,
  rendering,
  themes,
  keyboard handling,
  tests and CI;
  downloaded and checked the npm package and GitHub release assets;
  decoded the npm SLSA provenance attestation;
  inspected the crate `avt` 0.21.0 used for the WASM terminal emulator;
  extracted and inspected the WASM module inside the published bundle;
  ran the upstream linter and the upstream non-browser tests in a bounded container;
  ran a bounded Chromium consumer test against the published bundle for asciicast v3,
  untrusted cast content,
  light and dark themes,
  keyboard access and autoplay-off behavior;
  checked maintenance records through the GitHub API.
- What is open:
  an independent byte-for-byte rebuild of the release assets from the Nix flake was not run;
  the upstream browser test suite and the WASM-only unit test were not run;
  only Chromium was run,
  not Firefox or WebKit,
  and no live GitHub Pages page or screen reader was exercised;
  the library has no resource cap for malicious cast dimensions or event counts,
  no built-in `prefers-color-scheme` switching,
  no reduced-motion handling and keyboard focus does not reveal the control bar;
  redistribution notices for `solid-js` are absent from the published bundle.

## Report metadata

- Subject:
  `asciinema-player` 3.19.0,
  npm package `asciinema-player` and GitHub release `v3.19.0`.
- Decision scope:
  the browser player for the one static GitHub Pages page that opens repository terminal recordings
  linked from CLI READMEs,
  per the accepted design in
  [`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md).
  The check covers WASM provenance,
  untrusted cast rendering,
  asciicast v3 support,
  light and dark themes,
  keyboard access,
  and behavior with autoplay off.
- Started and last updated:
  started 2026-12-21;
  evidence records last updated 2026-12-22T00:21:49-05:00.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14` dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  The `.claude/skills/choosing-technology/SKILL.md` copy is byte-identical:
  `cmp` printed nothing and both files hash to that value.
- Compatibility fingerprint:
  `f3f9ce38b91a72f19bfb3be66d16e96117cf0cc6d91a7cfb7c433b388cf76475`.
  It is the SHA-256 of the RFC 8785 canonical JSON of the input in section `Fingerprint input`.
  All strings are ASCII;
  set-valued arrays and object keys were sorted by raw UTF-16 code-unit order;
  no value repeats.
- Active audit owner:
  the Pi run `vet-asciinema-player-for-readme-recordings-1`
  in worktree `.claude/worktrees/pi-vet-asciinema-player-for-readme-recordings`
  on branch `docs/audit-vet-asciinema-player-for-readme-recordings`.
  No second agent wrote this report.
- Prior compatible report:
  none.
  No file under `doc/audit/` carries the subject slug `tech-asciinema-player`;
  the design document names the tool but contains no vet report.
- Report lock:
  create-new lock directory keyed by SHA-256 of the absolute report path
  (`01ba02a42d0118e7ed69fd8bdfafd6fd24b902659e04587ec50304c089de8319`) under `~/temp/agent/technology-vet-locks`,
  released after the report write.
- Unresolved preferences:
  none for the tool choice.
  The page owner still chooses the light and dark theme names and the accessible page controls
  described in section `Named conditions`.
- Frozen criteria and weights:
  not applicable;
  no scored comparison was run,
  as in the repository's scoped reports for owner-chosen `cargo_metadata` and `rustdoc-types`.

## Fingerprint input

```json
{
  "schemaVersion": 1,
  "subject": "asciinema-player",
  "decisionScope": "Vet asciinema-player 3.19.0 as the browser player for the one static GitHub Pages page that opens repository terminal recordings linked from CLI READMEs, for the accepted design in doc/planning/terminal-recordings-in-every-cli-readme.md; check WASM provenance, untrusted cast rendering, asciicast v3 support, light and dark themes, keyboard access, and behavior with autoplay off.",
  "hardConstraints": [
    "H1 license compatible with LGPL-3.0-or-later, the repository license",
    "H2 source inspectable and every WASM, JavaScript or prebuilt artifact maps to a published source commit and checksum",
    "H3 run from one static GitHub Pages page that loads only .cast files of this repository from its main branch",
    "H4 supports asciicast v3 recordings produced by asciinema",
    "H5 renders untrusted cast content without executing script, injecting HTML or applying injected CSS",
    "H6 offers light and dark themes selectable by the host page",
    "H7 never starts playback by itself for a reader who turns on reduced motion",
    "H8 gives keyboard access to play, pause, seek, help and fullscreen controls"
  ],
  "deployment": {
    "browser": "modern browser with WebAssembly support",
    "host": "one static GitHub Pages page of this repository",
    "repository": "Monochromatic checkout",
    "sources": "GitHub raw service on the repository main branch, accepting only repository files",
    "usage": "README terminal recording player linked from every CLI README"
  },
  "trustBoundary": "Static GitHub Pages page loading repository-held .cast files from GitHub raw service; cast data is untrusted input parsed and rendered inside the visitor's browser; no credentials, no server-side execution, no third-party network request in the consumed bundle",
  "incumbent": null,
  "baseCategories": [
    "inspectable open-source local technology"
  ],
  "overlays": [
    "multi-platform or browser-baseline claim",
    "native, Wasm, prebuilt binary, or generated-code boundary"
  ]
}
```

## Context and hard constraints

The accepted design on 2026-12-21 chose `asciinema-player` for the one static GitHub Pages page
that opens recordings linked from each CLI README.
The page names a recording,
loads its `.cast` from this repository's `main` branch,
and accepts only files of this repository.
The design requires every new tool to pass repository vetting before use.

Hard constraints applied:

- H1:
  the license is compatible with `LGPL-3.0-or-later`,
  the repository license.
- H2:
  the source is inspectable and every WASM,
  JavaScript or prebuilt artifact maps to a published source commit and checksum.
- H3:
  the player runs from one static GitHub Pages page and loads only `.cast` files of this repository
  from its `main` branch.
- H4:
  it supports asciicast v3 recordings produced by asciinema.
- H5:
  untrusted cast content renders without executing script,
  injecting HTML or applying injected CSS.
- H6:
  it offers light and dark themes selectable by the host page.
- H7:
  it never starts playback by itself for a reader who turns on reduced motion.
- H8:
  it gives keyboard access to play,
  pause,
  seek,
  help and fullscreen controls.

Base category:
inspectable open-source local technology.

Overlays applied:

- Native,
  Wasm,
  prebuilt binary or generated-code boundary:
  the published player bundle inlines a Rust-compiled WASM terminal emulator and bundles `solid-js` into JavaScript.
- Multi-platform or browser-baseline claim:
  the player is browser JavaScript and WASM,
  with a `browserslist` entry `defaults and supports wasm`;
  this vet validated Chromium only.

Overlays marked not applicable:

- Incumbent dependency replacement:
  no browser player exists in the repository;
  the design rejected animated SVG alone for lack of pause and seek,
  and rejected a hosted player and an own server as separate products.
- High-trust execution in an agent,
  plugin,
  hook,
  CI runner or credential boundary:
  the player runs in the visitor's browser on public repository recordings,
  handles no credentials and performs no privileged operation.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention or geography:
  the player stores nothing and sends no recording content to a third party;
  scanning recordings for private data belongs to the recorder pipeline in the design.
- Managed service or SaaS:
  no hosted component is proposed;
  the page is static and the recordings live in this repository.

## Discovery and candidate ledger

No broad discovery or saturation claim was run,
because the brief states that the candidates named by the design and general knowledge need no
broad discovery and the design already chose the player library.
The ledger records the chosen candidate and the alternatives met in the design or from the same release,
with the reason each is not the choice.

### `asciinema-player` 3.19.0 monolithic bundle

- Discovery source:
  named by the accepted design,
  and the npm registry package `asciinema-player` 3.19.0.
- Base category:
  inspectable open-source local technology.
- Overlays:
  native/WASM boundary and browser-baseline claim.
- Screening:
  pass;
  Apache-2.0 license,
  inspectable source at tag `v3.19.0`,
  npm package with SLSA provenance,
  published release assets,
  and no hard-gate failure found.
- Result:
  hard-gate confirmed and validated at the consumer boundary;
  recommended with the named conditions.

### `asciinema-player` 3.19.0 split UI and worker bundle

- Discovery source:
  the same upstream release's split build,
  described in its `README.md` under `Building`.
- Base category:
  inspectable open-source local technology.
- Screening:
  same source and license as the monolithic build.
- Exit reason:
  the split build needs a separate worker script URL and a different async core proxy;
  upstream `README.md` says its benefit is observed typically only for high frame-rate or
  high-bandwidth recordings and is not worth the setup hassle for typical demos.
  The design calls for one short recording per task,
  so the monolithic bundle fits better.

### Animated SVG only (`termsvg`), no browser player

- Discovery source:
  the accepted design's measured alternatives.
- Base category:
  local generated media rather than a browser player.
- Exit reason:
  the design records that an animated image in a README has no pause button,
  while the player it links to has pause,
  seek,
  speed and copy text.
  The owner required every image to open a recording in a player,
  so this does not meet the category fit.

### Hosted player on `aquati.cat`

- Discovery source:
  rejected alternative in the accepted design.
- Exit reason:
  the design rejected it because it ties a repository tool to the blog's publishing.
- Result:
  not vetted in this run.

### Own asciinema server

- Discovery source:
  rejected alternative in the accepted design.
- Exit reason:
  the design rejected it as a service to run and back up and a second place holding recordings.
- Result:
  not vetted in this run.

## Evidence records

All web and API facts were read on 2026-12-21 and 2026-12-22.
Labels state what each claim rests on:
registry metadata,
source read,
extracted artifact,
or real invocation.
No stand-in string was used for a behavior claim.

### License, package manifest and dependency surface

- Registry metadata:
  npm registry reports package `asciinema-player` version `3.19.0`,
  license `Apache-2.0`,
  dependency `solid-js: ^1.9.18`,
  tarball SHA-512 integrity
  `sha512-iS+5f8PPlCOPiMcoXBGXep0wwTc0xfjx0kL8xvgTRjev4oomfMR4tOXL44mB0PdVZbN5mTDOjYwEvjX5P0rUg==`
  (hex `892fb97fc3cf94238f88c7285c11977a9d30c13734c5f8f1d242fcc6f8134637afe28a267cc478b4e5cbe38981d0f75565b3799930ce8d8ef012f8d7e4fd2b52`),
  and SHA-1 `8bf1e312fd3fb68dc793f6a268ac684cc29d052b`.
- Real invocation:
  the downloaded npm tarball has SHA-256 `2967a6b2c00c8accec700a678f7596da2e6ec4ea69336b48fe168b2531ac98e5`
  and matches the registry SHA-512 integrity and SHA-1.
- Source read:
  the upstream repository license is Apache-2.0 in `LICENSE`;
  the npm tarball contains `LICENSE`,
  `README.md`,
  `package.json`,
  `index.d.ts` and `dist/`.
- Source read:
  the published `dist/bundle/asciinema-player.min.js` contains only a LibreJS Apache-2.0 header;
  the CSS starts with `.ap-default-term-ff` and carries no license header;
  neither bundle contains the MIT license text or copyright notice of `solid-js` 1.9.18,
  whose `package.json` declares `MIT` and whose `LICENSE` carries `Copyright (c) 2016-2025 Ryan Carniato`.
  The Apache-2.0 header is present in the JavaScript bundle but not in the CSS.
- Source read:
  `src/vt/Cargo.toml` declares `avt = "0.21.0"`,
  `serde-wasm-bindgen = "0.6.5"`,
  `talc = "5.0.3"` and `wasm-bindgen = "0.2.106"`;
  `src/vt/Cargo.lock` locks their versions and checksums.
- Real invocation:
  crates.io API license lookups for every package in `src/vt/Cargo.lock` returned permissive licenses:
  `MIT OR Apache-2.0`,
  `MIT/Apache-2.0`,
  `Apache-2.0`,
  `MIT`,
  `Apache-2.0 OR BSL-1.0` for `ryu` choosing Apache-2.0,
  and `(MIT OR Apache-2.0) AND Unicode-DFS-2016` for `unicode-ident`.
  `vt-js` is the local package `0.1.0` not on crates.io;
  its repository is Apache-2.0 as declared by the player `LICENSE`.
- Real invocation:
  the package lock scan reports only optional `fsevents` 2.3.3 with `hasInstallScript: true`;
  `fsevents` is not installed on Linux.
  `package.json` has no `preinstall`,
  `install`,
  `postinstall` or `prepare` script.
- Status:
  pass for license compatibility with `LGPL-3.0-or-later`;
  redistribution needs the named license-notice condition in section `Named conditions`.

### Version, provenance and release checksums

- Registry metadata:
  GitHub tag `v3.19.0` resolves to commit `c1ecc5c4b7c1b91eefb6838c2a04721e4f3c7dd5` dated 2026-11-22T16:03:12Z;
  GitHub release `v3.19.0` was published 2026-11-22T16:26:21Z.
- Real invocation:
  the shallow clone at tag `v3.19.0` has `HEAD` equal to that commit.
- Real invocation:
  GitHub release assets and the npm package contain byte-identical player bundles:
  `asciinema-player.min.js` SHA-256 `808731d0463da04f6426972a5f929f1030988e0a003444a83741d64a17a7f128`
  and `asciinema-player.css` SHA-256 `356c78feca80075c9f976a9cc078acd0b9ed02b4dba97718cc97d435f5d906e0`.
  The release API reports the same digests.
- Source read:
  `.github/workflows/release.yml` checks out the tag,
  installs through `nix develop`,
  runs `npm ci`,
  `npm run lint`,
  `npm run build`,
  `npm run test`,
  uploads `dist/bundle/asciinema-player.min.js` and `dist/bundle/asciinema-player.css` as release assets,
  publishes npm with `--provenance`,
  and attaches the same two files to the GitHub release.
- Registry metadata:
  the npm SLSA provenance attestation for `asciinema-player@3.19.0` has subject digest `sha512-892fb97f...fd2b52`,
  workflow `.github/workflows/release.yml` at `refs/tags/v3.19.0`,
  repository `https://github.com/asciinema/asciinema-player`,
  resolved dependency `gitCommit` `c1ecc5c4b7c1b91eefb6838c2a04721e4f3c7dd5`,
  builder `github-hosted`,
  and invocation `https://github.com/asciinema/asciinema-player/actions/runs/45043071994/attempts/1`.
- Status:
  pass for source-to-artifact mapping through the release workflow and SLSA attestation;
  independent byte-for-byte rebuild was not run,
  see section `Validation results and omissions`.

### WASM provenance and host boundary

- Source read:
  `rollup.config.mjs:23-28` configures the Rust rollup plugin with `inlineWasm: true` and
  `wasmOpt: ["-O4", "--enable-bulk-memory", "--enable-sign-ext"]`;
  `src/vt/Cargo.toml:27-28` sets release `opt-level = "z"` and `strip = true`;
  `flake.nix:21-33` pins Rust stable `1.86.0` with target `wasm32-unknown-unknown`.
  The flake locks nixpkgs and rust-overlay revisions in `flake.lock`.
- Source read:
  `src/vt/src/lib.rs:100-124` exports `create` and `feed`;
  `:130` exports `resize`;
  `:144` exports `get_row`;
  `:316` exports `get_cursor`;
  the crate uses `avt::Terminal`,
  `avt::observer::DirtyRows`,
  `serde-wasm-bindgen` and a WASM `talc` allocator.
- Source read:
  `avt` 0.21.0 is Apache-2.0 and `Cargo.toml` sets `build = false`.
  The crates.io archive SHA-256 `5388f4bc60842cc41e641528a61f70bf7c5c01ac5b9665704d87c1d495a6eedc`
  matches `src/vt/Cargo.lock`;
  `.cargo_vcs_info.json` gives commit `eb5a8f47a23d929fdf7d0e942923052eac38ef04`;
  GitHub tag `v0.21.0` points to that commit;
  `diff -ru` between the extracted archive `src/` and the tag clone `src/` printed nothing.
- Real invocation:
  the inline WASM extracted from `asciinema-player.min.js` is 88,167 bytes with SHA-256
  `97fc2caeae385573fddf614ed1596237ecc2977539b9e9ee7e9a6f1be855c499`
  and magic `0061736d01000000`.
  Its producers section names `walrus 0.24.4` and `wasm-bindgen 0.2.106 (11831fb89)`.
  Embedded path strings name the Nix Rust `1.86.0` toolchain and
  `wasm-bindgen-0.2.106` and `serde-wasm-bindgen-0.6.5` registry sources.
- Real invocation:
  the WASM module imports exactly 12 functions from module `wbg`:
  array and object creation,
  property set by dynamic key and index,
  object clone and drop references,
  `Error` construction,
  string and BigInt casts,
  debug string and throw helpers.
  It imports no `fetch`,
  no DOM,
  no filesystem,
  no process and no network function.
  Its exports are `memory`,
  `create`,
  `vt_feed`,
  `vt_resize`,
  `vt_getSize`,
  `vt_getRow`,
  `vt_getCursor` and wasm-bindgen helpers.
- Source read:
  `avt` `src/` contains no `unsafe` occurrences,
  no filesystem,
  process or network imports,
  and no build script.
  Its `src/ansi.rs:21` bounds the OSC buffer at 1024 bytes,
  `src/ansi.rs:1771-1801` recognizes only OSC 133 shell integration markers,
  and `src/ansi/dcs.rs:6,32` bounds a cursor report payload at 128 bytes.
- Status:
  pass;
  WASM source maps to the published release tag and checksum,
  and the module has no host capability beyond `wbg` glue.

### Untrusted cast content rendering

- Source read:
  `src/parser/asciicast.js:7-41` parses JSONL headers and arrays;
  `:118-126` passes header theme fields to `normalizeTheme`;
  `src/theme.js:3-26` accepts only normalized hex colors from
  `src/colors.js:1-22` and returns `undefined` if any required field is invalid.
- Source read:
  `src/components/Terminal.js:408-442` renders terminal text with
  `document.createElement("span")` and `el.textContent = text` at `:430`.
  Colors come from `rgbToHex` or normalized theme values at `:487-509`.
  The only `innerHTML` assignment is `:650` inside `ensureVectorSymbolDef`;
  its `content` comes from the hardcoded switch in `getVectorSymbolDef` at `:1356`,
  keyed by a numeric codepoint,
  and never contains cast text.
- Source read:
  `avt` has no OSC 8 hyperlink,
  OSC 52 clipboard,
  OSC 1337 image,
  window title or desktop notification implementation;
  unsupported OSC and DCS sequences are ignored or bounded.
  The player has no `document.write`,
  `eval` or dynamic HTML from cast data.
- Real invocation:
  a Chromium page loaded a cast containing `<script>`,
  `<img onerror>`,
  `<svg onload>`,
  OSC 0 and 2 title escapes,
  OSC 52 clipboard,
  OSC 8 hyperlink,
  OSC 1337 image and a DCS sequence,
  plus a malicious theme foreground and palette.
  The result had no `window.__xss`,
  document title remained `player fixture`,
  only the fixture bundle script tag existed,
  the terminal text contained zero child `script`,
  `img`,
  `svg`,
  `a`,
  `iframe` or `object` elements,
  zero `on*` attributes,
  zero `javascript:` attribute values,
  no external requests,
  no page errors and no console errors;
  the malicious theme fell back to the default background `rgb(18, 19, 20)` with `background-image: none`.
  The literal payload strings appeared as terminal text.
- Status:
  pass for HTML,
  script and CSS injection;
  malformed or oversized cast dimensions and event counts have no built-in resource cap,
  so the host page must restrict cast sources and should cap sizes or dimensions.

### Asciicast v3 support

- Source read:
  `src/parser/asciicast.js:17-20` and `:35-39` dispatch version 3 to `parseAsciicastV3`;
  `:97-116` reads `header.term.cols`,
  `header.term.rows`,
  `header.term.theme`,
  `idle_time_limit`,
  and converts v3 relative event times into cumulative millisecond times.
- Source read:
  `src/driver/recording.js:970-982` handles event codes `o` output,
  `i` input,
  `r` resize and `m` marker;
  `src/components/Terminal.js` applies resets,
  resizes and output events.
  Upstream `tests/parser/asciicast.spec.js` covers v2,
  v3 direct and Response inputs,
  theme parsing and relative timing.
- Real invocation:
  a v3 cast with term `40x6`,
  embedded theme foreground `#123456` and background `#abcdef`,
  output,
  input `a`,
  marker `marker-v3`,
  resize `20x4` and final output produced duration `1`,
  terminal size `20x4`,
  text containing `hello v3` and `after resize`,
  input event data `a`,
  marker event at time `0.6` with label `marker-v3`,
  embedded colors `rgb(18, 52, 86)` and `rgb(171, 205, 239)`,
  and no page or console errors.
- Status:
  pass for asciicast v3 features used by README recordings;
  other header metadata such as title,
  environment or command is ignored,
  and unknown event codes are not surfaced as an error.

### Light and dark themes

- Source read:
  `src/less/asciinema-player.less` imports themes `asciinema`,
  `dracula`,
  `monokai`,
  `nord`,
  `seti`,
  `solarized-dark`,
  `solarized-light`,
  `tango` and `gruvbox-dark`.
  `solarized-light` has background `#fdf6e3` and foreground `#657b83`;
  the other named themes measured have dark backgrounds.
  `src/components/Player.js:23-26` defaults to `auto/asciinema`;
  the `auto/` prefix prefers an embedded cast theme and otherwise falls back to the named theme class at `:560`.
- Source read:
  `rg` over `src/` and `tests/` finds no `prefers-color-scheme`,
  `matchMedia` or `@media` rule;
  theme selection is only the `theme` option or a CSS class.
- Real invocation:
  in Chromium the computed background and foreground were:
  `solarized-light` `rgb(253, 246, 227)` and `rgb(101, 123, 131)`;
  `solarized-dark` `rgb(0, 43, 54)` and `rgb(131, 148, 150)`;
  `asciinema` `rgb(18, 19, 20)` and `rgb(204, 204, 204)`;
  `dracula` `rgb(40, 42, 54)` and `rgb(248, 248, 242)`;
  `gruvbox-dark` `rgb(40, 40, 40)` and `rgb(251, 241, 199)`.
  Each had the expected `asciinema-player-theme-<name>` class.
  With `prefers-reduced-motion: reduce` emulated and `autoPlay: true`,
  the player still emitted `playing` and removed the start overlay.
- Status:
  pass for explicit light and dark themes;
  automatic system color-scheme and reduced-motion selection are host-page responsibilities,
  not player features.

### Keyboard access and autoplay off

- Source read:
  `src/components/Player.js:50` shows the start overlay when `autoPlay` is false;
  `src/core.js:86,104` omits poster handling and does not call `driver.play()` when autoplay is off;
  `src/driver/recording.js:149-153` loads a cast only for `preload` or an `npt` poster.
  The player does not check `prefers-reduced-motion`.
- Source read:
  `src/components/Player.js:417-469` handles keyboard shortcuts on the wrapper,
  including Space,
  arrows,
  markers,
  digits,
  `?`,
  `Escape`,
  `k`,
  `m` and `f`.
  The wrapper is `tabIndex="-1"` at `:566-567`;
  the terminal `pre` is `tabindex="0"` and `aria-live="off"` at `src/components/Terminal.js:680-685`.
  `src/components/ControlBar.js:151-249` uses real `button` elements with `aria-label`s,
  while `src/components/StartOverlay.js:4-9` and `HelpOverlay.js:6-15` are clickable `div`s with no role,
  label or focus.
  `src/less/partials/_control-bar.less:14` sets control bar opacity to zero and `:204-205` reveals
  it only through the `ap-hud` wrapper class.
- Real invocation:
  with default options and autoplay off,
  the start overlay was displayed with `display: flex`,
  its role was null,
  its `tabIndex` was `-1`,
  and its `aria-label` was null;
  the server received no cast request before play,
  and `getDuration()` was undefined until playback.
  Clicking the start overlay started playback and removed the overlay.
  Pressing Tab first focused `pre.ap-term-text` with computed `outline-style: none`;
  the control bar had opacity `0` and the wrapper had no `ap-hud` class.
  Pressing Tab again focused the play button with `aria-label="Play"`,
  while the control bar still had opacity `0`.
  Space on the focused terminal pre started playback and Space paused it.
  With `controls: false`,
  Space on the terminal pre still started playback,
  no buttons existed,
  and the start overlay was removed.
  `?` opened the help overlay,
  Escape closed it,
  and the help overlay had no role and `tabIndex` `-1`.
  The three control buttons had type `button` and accessible names `Play`,
  `Show keyboard shortcuts` and `Toggle fullscreen mode`.
- Status:
  pass for keyboard shortcuts and explicit autoplay-off behavior;
  partial for keyboard-only visible focus and accessible overlay semantics,
  with the conditions in section `Named conditions`.

### Source quality, tests, CI and maintenance

- Source read:
  player production source is split across small modules;
  the largest file is `src/components/Terminal.js` at 1,826 lines,
  and `src/vt/src/lib.rs` is 680 lines.
  Linting uses ESLint 10 with `eslint-plugin-solid`;
  formatting uses Prettier 3.9.10;
  the player package is ESM JavaScript with `index.d.ts` types.
- Source read:
  upstream CI `.github/workflows/build.yml` runs `npm ci`,
  `npm run lint`,
  `npm run build`,
  and `npm run test` under `nix develop`;
  Playwright config runs Chromium and Firefox browser tests plus driver,
  parser and unit projects.
  Tests cover parsers,
  recording driver,
  rendering,
  themes,
  keyboard shortcuts,
  autoplay,
  markers,
  posters,
  worker mode and segment loading.
  No mutation campaign or fuzzing harness exists in the player repository.
- Source read:
  `avt` 0.21.0 contains 307 test annotations,
  six `proptest!` blocks covering parser,
  terminal,
  engine and anchors,
  and a `fuzz.sh` loop over property tests;
  its CI runs default and MSRV matrices plus cross-target checks including `wasm32-unknown-unknown`.
  `src/vt/tests/web.rs` is a WASM browser test stub that checks `1 + 1 = 2`,
  not exercised by native `cargo test`.
- Real invocation:
  the upstream linter `npm run lint` exited 0;
  the upstream non-browser test projects passed `204` tests in `16.9s` with `tests_rc:0`;
  `tests/unit/vt.spec.js` and browser tests were omitted,
  see section `Validation results and omissions`.
- Maintenance:
  GitHub API shows the latest commits and releases all authored by Marcin Kulik,
  with latest release `3.19.0` on 2026-11-22 and prior releases in November and June 2026;
  recent issues received maintainer replies and fixes in releases
  (`#341` fixed in `3.18.0`,
  `#326` in `3.17.0`,
  `#300` in `3.16.0`,
  `#302` in `3.14.0`);
  open issue `#332` emoji variation selectors is acknowledged and prioritized;
  open pull requests `#339` terminal backend hook and `#310` runtime speed control await maintainer decisions,
  and recent Dependabot pull requests are open;
  the repository search returned no security advisories,
  and OSV queries for npm `asciinema-player` 3.19.0 and crates.io `avt` 0.21.0 returned no entries.
- Risk:
  maintainer concentration is high and open issues are few;
  the issue tracker is low-signal but releases and fixes are active,
  which fits an actively maintained single-maintainer project rather than abandonment.

### Validation results and omissions

- Container:
  `localhost/monochromatic-playwright:latest`,
  image ID `sha256:985a15c237c10dd7683726a38cc329f48f65f1e91b78cc646941cf13c3be1811`,
  digest `sha256:7f4f97160abdec13f3956001ae2d12f32436efe45bee8cbc1164f7c40ae53993`,
  label version `1.66.0`,
  Node `v26.15.0`,
  Chromium browser revision `1259`.
- Browser consumer test invocation:
  ran `browser-test.ts` against the published release bundle and CSS over a loopback
  fixture server in a `--network none`,
  2 CPU,
  2 GiB,
  256 process,
  read-only root filesystem container with no host home or repository mount;
  all fixture checks in sections `Untrusted cast content rendering`,
  `Asciicast v3 support`,
  `Light and dark themes` and `Keyboard access and autoplay off` passed,
  with zero page errors and zero console errors.
  The first run logged a fixture favicon 404;
  the second run added a 204 favicon response and produced the clean log named in section `Retained run evidence`.
- Dependency fetch invocation:
  `npm ci --ignore-scripts --no-audit --no-fund` in the bounded container added 218 packages in 15 s
  with exit 0 and wrote its log;
  the only lifecycle-script entry in the lock is optional `fsevents`,
  which is not installed on Linux.
- Source lint and tests invocation:
  the bounded network-disabled container ran `npm run lint` (exit 0) and Playwright test runner on `tests/driver`,
  `tests/parser` and `tests/unit` except `tests/unit/vt.spec.js`,
  reporting `204 passed (16.9s)` and `tests_rc:0`.
- Omitted build suite:
  exact command `nix develop --command npm run build`;
  reason:
  the repository build requires the Nix flake with Rust `1.86.0` and target `wasm32-unknown-unknown` plus `binaryen`;
  no local `nix` command exists and the bounded container image has no Rust toolchain;
  running Rust or Nix on the host would break the brief's bounded-container requirement.
  Source-to-artifact mapping was checked instead through the release workflow,
  npm SLSA provenance,
  matching checksums and `avt` tag mapping.
- Omitted browser test suite:
  exact command `nix develop --command npm run test`;
  reason:
  the upstream lock pins Playwright `1.64.1`,
  while the available browser image contains revision `1259` for the repository's
  Playwright `1.66.x` and has no `python3` for the upstream test `webServer` command.
  The run exercised the same published bundle in Chromium with its own bounded consumer test
  and listed the exact assertions in section `Untrusted cast content rendering`.
- Omitted WASM unit test suite:
  exact command `nix develop --command npm run test -- --project=unit tests/unit/vt.spec.js`;
  reason:
  it imports `src/vt/target/rollup-plugin-rust/vt_js/index.js`,
  which exists only after the omitted build;
  the published inline WASM was exercised through the browser consumer test and inspected
  statically with its producer metadata and imports.
- Omitted platforms:
  Firefox,
  WebKit,
  macOS,
  Windows and a live GitHub Pages deployment were not run;
  the design only needs a static page for readers and the upstream release supports browsers with WASM,
  but this vet's runtime evidence is Chromium only.
- Omitted assistive-technology check:
  no screen reader or real keyboard-only user session was run;
  the keyboard findings rest on source and Chromium DOM/focus measurements.

## Named conditions

The player is usable for the static page only when the adopting change meets these conditions.

1. Pin `asciinema-player` `3.19.0` and verify the exact asset checksums in section `Result`
   before copying the bundle into the repository;
   do not use an unpinned `latest` download.
2. Include the license notices when redistributing the copied bundle and CSS:
   Apache-2.0 for `asciinema-player` and `avt` (the license text and attribution),
   and the MIT license and copyright notice for bundled `solid-js` 1.9.18,
   which the upstream published files omit.
3. Always create the player with `autoPlay` omitted or `false`,
   or gate any autoplay on `prefers-reduced-motion: no-preference` in the host page.
   The library ignores `prefers-reduced-motion` and starts when `autoPlay: true`.
4. Choose the theme in the host page,
   for example from `matchMedia("(prefers-color-scheme: dark)")`,
   and pass `theme` such as `solarized-light`,
   `solarized-dark` or `asciinema`;
   the library has no built-in system color-scheme switch.
   Verify foreground and background contrast for the chosen pair.
5. Provide an accessible start control and visible keyboard focus on the page,
   for example a real button or text link that calls the player API,
   visible instructions for the keyboard shortcuts,
   and CSS or script that reveals the control bar on keyboard focus;
   the built-in start overlay and help overlay are non-focusable `div`s,
   the terminal `pre` has no focus outline,
   and the control bar stays at opacity zero on keyboard focus alone.
6. Restrict the page to repository `.cast` files from `main` as designed,
   and validate or cap cast file size,
   columns,
   rows and event count before passing a file to the player;
   untrusted content is rendered safely as text,
   but the player has no resource limit against a hostile or malformed cast.
7. Keep the `asciinema-player.min.js` and `asciinema-player.css` dependency on the repository's own static page;
   do not add the split worker bundle unless a measured recording needs it.

## Pros, cons and ranking

### `asciinema-player` 3.19.0 monolithic bundle

- Pros:
  purpose-built for asciicast v3 with input,
  resize and marker events;
  text is rendered through `textContent` and CSP-safe DOM APIs;
  embedded WASM has no host capability beyond `wbg` glue;
  permissive licenses and verified release provenance;
  built-in light and dark themes;
  works with autoplay off and keyboard shortcuts;
  active upstream releases and maintainer responses.
- Cons:
  no reduced-motion check and no automatic color-scheme switch;
  keyboard-only focus does not reveal the control bar and overlay semantics are weak;
  no resource cap for hostile cast dimensions or event counts;
  published assets omit needed third-party license notices;
  single-maintainer project;
  only Chromium was validated by this run;
  byte-for-byte source rebuild was not performed.

### Other candidates

The split bundle shares the same pros and cons but adds a worker URL and async API for a benefit
upstream says is limited to high frame-rate or high bandwidth recordings.
Animated SVG only lacks pause,
seek,
speed and copy,
which the design requires.
Hosted `aquati.cat` and an own server were rejected by the design for maintenance and repository
ownership reasons and were not vetted here.

### Ranking

1. `asciinema-player` 3.19.0 monolithic bundle.
2. `asciinema-player` 3.19.0 split UI and worker bundle.
3. Animated SVG only without a player.

The monolithic bundle ranks above the split bundle because both satisfy the behavior checks,
while the split bundle adds worker setup for a benefit the upstream documentation limits to unusual recordings.
The split bundle ranks above animated SVG only because it retains the required player controls,
pause,
seek,
speed and copy,
which SVG-only lacks.

## Weighted scoring

`score: not applicable`.
This is a scoped vet of one tool already chosen by the accepted design,
like the repository's single-dependency `cargo_metadata` and `rustdoc-types` reports.
No alternate finalist was validated and no frozen weighted comparison was requested.
The sensitivity matrix is not applicable for the same reason.

## Recommendation

Use `asciinema-player` 3.19.0 with the conditions in section `Named conditions`.
No hard gate failed;
the remaining items are host-page responsibilities and redistribution conditions,
not blockers of the library choice.

## Retained run evidence

The run kept these logs and manifests in its `keep/` folder for a reader of this report:
`keep/browser-validation-2026-12-22.log`,
`keep/browser-validation-run2-2026-12-22.log`,
`keep/source-lint-and-tests-2026-12-22.log`,
`keep/npm-ci-2026-12-22.log`,
`keep/execution-manifest-browser-test.txt` and `keep/execution-manifest-upstream-source-tests.txt`.
The measurements quoted in this report are repeated inline so no claim rests on a scratch path.

## Result

**Usable with named conditions.**

Lock version `asciinema-player` `3.19.0` with these exact artifacts:

- `asciinema-player.min.js` SHA-256:
  `808731d0463da04f6426972a5f929f1030988e0a003444a83741d64a17a7f128`.
- `asciinema-player.css` SHA-256:
  `356c78feca80075c9f976a9cc078acd0b9ed02b4dba97718cc97d435f5d906e0`.
- npm tarball `asciinema-player-3.19.0.tgz` SHA-256:
  `2967a6b2c00c8accec700a678f7596da2e6ec4ea69336b48fe168b2531ac98e5`,
  matching registry integrity
  `sha512-iS+5f8PPlCOPiMcoXBGXep0wwTc0xfjx0kL8xvgTRjev4oomfMR4tOXL44mB0PdVZbN5mTDOjYwEvjX5P0rUg==`.

Apply the named conditions before use:
pin and verify those checksums,
include Apache-2.0 and `solid-js` MIT notices,
never enable autoplay by itself,
select the light or dark theme in the host page,
provide accessible start and focus handling,
and restrict and bound cast inputs.
