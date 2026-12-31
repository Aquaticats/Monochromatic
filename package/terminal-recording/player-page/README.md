# Terminal recording player page

Status:
unapproved and non-final.
Written by one Pi run on 2026-12-22,
with no independent review.
The build,
type check,
lint,
unit tests and browser tests in Chromium,
Firefox and WebKit passed in this worktree.
Open:
the GitHub Pages workflow has not run,
so the live page and its address are unchecked;
the repository's Pages source must be set to GitHub Actions before the first deployment.

## What the page does

The page is one static site for this repository's GitHub Pages project site,
expected at `https://aquaticats.github.io/Monochromatic/`.
A reader arrives from a CLI README link that names one recording.
The page accepts only a `.cast` file under `package/.../asset/readme/` in this repository's `main` branch,
loads it from `raw.githubusercontent.com`,
checks its format and limits,
and hands the checked text to the pinned `asciinema-player`.
It never requests `asciinema.org`.

The page never starts playback by itself.
Every player is created without an `autoPlay` or `autoplay` option,
so playback starts only from the real **Play recording** button or the player's own keyboard shortcut.
A reader with reduced motion on sees the same stopped first state,
and the page also removes player transitions and animations under `prefers-reduced-motion: reduce`.

A reader can pause and resume,
seek with the progress bar or keyboard,
change playback speed with the `0.5x`,
`1x` and `2x` buttons,
and copy the visible terminal text with **Copy visible text**.
Because `asciinema-player` 3.19.0 reads speed only when it creates a player,
a speed change rebuilds the player at the same position and keeps a running recording playing.
Keyboard shortcuts are listed in the page's **Keyboard shortcuts** section,
and the page's stylesheet reveals the player control bar when keyboard focus enters the player.

The page follows the viewer's colour scheme through `prefers-color-scheme`.
Its colours are the [Modus themes](https://github.com/protesilaos/modus-themes):
Operandi in light mode,
and Vivendi in dark mode,
whose background is pure black,
so an OLED screen turns those pixels off.
Every colour that prints text has a contrast of at least 7 to 1 against its background.
The browser test checks that the dark background is pure black,
computes the rendered contrast in both schemes and requires at least 4.5 to 1.

## Link a recording

Put the recording at `package/<path>/asset/readme/<name>.cast` on `main`,
then link the page with its repository-relative path in the `recording` query parameter:

```md
[Watch the recording](https://aquaticats.github.io/Monochromatic/?recording=package/page-weight/cli/asset/readme/weigh-built-site-in-zsh.cast)
```

The path check is a linear scan over these rules:

- The path starts with `package/` and ends with `.cast`.
- The folders between `package/` and `/asset/readme/` are one or more lowercase package segments.
- The file name starts with a lowercase letter or digit and contains only lowercase letters,
  digits,
  dots,
  hyphens and underscores.
- The path contains no `..`,
  percent escape,
  backslash,
  colon,
  question mark,
  hash,
  empty segment or repeated slash.

Any percent sign is refused before decoding,
so an encoded separator or dot cannot pass.
The raw URL base is fixed in the page to this repository's `main` branch,
and a query can never choose another host.

## Cast checks and limits

The page reads the response as a stream and checks the cast before passing it to the player.
A refused path,
a missing recording,
an HTTP failure,
a malformed cast and an oversized cast each show a plain-text message with a link back to the repository.

The limits are measured against the sample recordings in
[the accepted design](../../../doc/planning/terminal-recordings-in-every-cli-readme.md):

- **File size:
  512 KiB**.
  The three measured sample recordings were 3.8 kB,
  95 kB and 154 kB at 100 columns by 30 rows,
  so 512 KiB leaves more than three times the largest sample.
- **Columns:
  200**.
  The measured samples are 100 columns wide;
  200 gives twice that width in the header and in resize events.
- **Rows:
  60**.
  The measured samples are 30 rows tall;
  60 gives twice that height in the header and in resize events.
- **Events:
  20000**.
  The largest measured sample is 154 kB,
  and the shortest ASCII event line `[0,"o",""]` is nine bytes,
  so fewer than 17500 events fit in that sample;
  20000 cannot refuse a cast the byte cap accepts.

The cast must be asciicast version 3 (`term.cols` and `term.rows`) or version 2 (`width` and `height`).
After the header line,
comment lines starting with `#` are ignored,
and every other non-empty line must be a `[time, code, data]` event.
Exit code `x` and unknown codes are accepted and passed through,
and a resize event's `cols`x`rows` text is bounded too.

## Pinned player and notices

The page redistributes the standalone `asciinema-player` 3.19.0 script and stylesheet copied under `src/vendor/`.
The build computes their SHA-256 digests and refuses to write the site when either differs from
the two digests recorded in section "Result" of
[the asciinema-player vet report](../../../doc/audit/tech-asciinema-player-vet-2026-12-21.md).
The player is created without autoplay,
with the page's chosen theme and with the checked cast passed as in-memory text,
so the player makes no recording request of its own.

`src/vendor/third-party-notices.txt` carries the notices the published upstream files omit:
the Apache License text and attributions for `asciinema-player` and `avt`,
and the MIT license and copyright notice for `solid-js` 1.9.18.
The build copies it beside the site and the page footer links to it.

## Build and check

```sh
pants --no-pantsd export-codegen //package/terminal-recording/player-page:build
pants --no-pantsd export-codegen //package/terminal-recording/player-page:test.unit
pants --no-pantsd export-codegen //package/terminal-recording/player-page:lint.types
pants --no-pantsd export-codegen //package/terminal-recording/player-page:lint.oxlint
pants --no-pantsd run //:test.browser.chromium -- package/terminal-recording/player-page/src/page.browser.test.ts
```

The build writes the static site to `dist/site/`.
The GitHub Actions workflow `.github/workflows/player-page.yml` builds that site from `main`
when this package or the workflow changes,
runs the unit tests and the browser tests in Chromium,
Firefox and WebKit,
uploads the site with `actions/upload-pages-artifact`,
and deploys it with `actions/deploy-pages`.
A failed test ends the build job,
so the page is not deployed.
A manual run with `dry-run` builds and tests any branch and stops before the deploy:

```sh
# package/terminal-recording/player-page/README.md, build and test a branch's page without deploying it
gh workflow run player-page.yml --ref <branch> --field dry-run=true
```

Its build job has `contents: read`;
its deploy job has `pages: write` and `id-token: write` under the `github-pages` environment.
Every action is pinned to a full commit SHA.
The workflow was not run by this round:
the coordinating session merges the branch and checks the live page.
