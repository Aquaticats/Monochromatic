# README terminal recording pictures

Status:
unapproved and non-final.
Written by one Pi run on 2026-12-22 with no independent review.
The package type check,
oxlint,
unit tests,
real asg rendering tests,
the Chromium browser check,
the real recording determinism run and the GitHub Markdown API check passed in this worktree.
Open:
no live GitHub README page was rendered,
the browser check ran in Chromium only,
and no workflow runs this package yet.

## What the command does

`readme-images` turns one asciicast v3 recording into four SVG pictures beside the `.cast` file and prints the README snippet that shows them.

The four files are `<stem>-animated-light.svg`,
`<stem>-animated-dark.svg`,
`<stem>-still-light.svg` and `<stem>-still-dark.svg`.
`asg` 2.1.0 makes every picture from the locked crate in the package's `Containerfile`,
running offline in a bounded container.
The still picture uses the chosen second with `asg --at` and hides the cursor.

The printed `<picture>` snippet selects the still light or dark picture under `prefers-reduced-motion: reduce`,
the animated dark or light picture otherwise,
gives the SVG width and no height,
because GitHub narrows a picture to its column and a fixed height would leave empty bands,
escapes the description for the `alt` attribute,
and links the whole picture to the repository's terminal recording player at
`https://aquaticats.github.io/Monochromatic/?recording=<repository path of the .cast>`.
The cast path must satisfy the player page's own accepted path check,
so the snippet cannot link a file that the player refuses.

## Use

Build the local asg image once after a `Containerfile` change:

```sh
# Repository root
pants --no-pantsd export-codegen //package/terminal-recording/readme-images:image.build
```

Run the command on a cast already at `package/.../asset/readme/<stem>.cast`:

```sh
# Repository root
pants --no-pantsd run //:node -- package/terminal-recording/readme-images/bin/readme-images.ts package/example/cli/asset/readme/demo.cast 'Running the example command' 2.5
```

In place of the second,
`end` takes the last screen before the shell closes.

To draw every recording of a package and put the snippets into its README:

```sh
# Repository root
pants --no-pantsd run //:node -- package/terminal-recording/readme-images/bin/readme-images.ts --package package/example/cli
```

A scenario recorded in every shell shows zsh directly,
and bash,
fish and PowerShell in a collapsed section below it.
The descriptions come from the README,
so a new recording is first put there by hand with the snippet of one picture;
running the command again changes nothing.

The first command writes the four pictures beside the cast and prints the snippet to standard output.
The cast path may be repository-relative or absolute,
and a cast outside `package/.../asset/readme/` or malformed input is refused before the container starts.
The same cast,
description and still time produce the same picture bytes on every run,
as checked for the real 3.2.1 recording.

Paste the printed snippet into the package's README,
for example:

```html
<a href="https://aquaticats.github.io/Monochromatic/?recording=package/example/cli/asset/readme/demo.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/demo-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/demo-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/demo-still-light.svg">
<img src="asset/readme/demo-animated-light.svg" width="400" alt="Running the example command">
</picture>
</a>
```

`doc/planning/terminal-recordings-in-every-cli-readme.md` is the accepted design,
and the asg limits and crate checksum are in
[`doc/audit/tech-termsvg-vet-2026-12-21.md`](../../../doc/audit/tech-termsvg-vet-2026-12-21.md).

## Themes and the container image

The colors are the [Modus themes](https://github.com/protesilaos/modus-themes):
Operandi for the light pictures,
and Vivendi for the dark ones,
whose background is pure black.
The player page's `package/terminal-recording/player-page/src/page.css` holds the same colors,
so a new picture and the player agree.
Every color that prints text has a contrast of at least 7 to 1 against its background.
The command checks both themes for WCAG AA contrast on every run.

`Containerfile` builds asg from the crates.io archive `asg-2.1.0.crate`
whose SHA-256 `ed897d52065e0e89bcaf33a38ceb9b4bf80bf47d4a8c510fc3a4495f93cb2d58` is checked before unpacking.
The crate build is a separate layer for the two-minute Rust build,
and the runtime image carries only the asg binary.
The build omits asg's optional font embedding because README pictures use the viewer's monospace font.
The command mounts only the cast's folder read-write,
passes `--network=none`,
and applies the repository's shared container limits.
Every conversion ran under 512 MiB,
one CPU and 128 processes;
two CLI runs over the real 100-column by 30-row recording took 10.3 s and 12.4 s to render all four pictures.

## Plain text in Git

The `.cast` and `.svg` files are plain UTF-8 text.
`.gitattributes` sends only raster image extensions to Git LFS,
so these pictures stay in plain Git and can be compared and reviewed line by line.

## Checks

```sh
# Repository root
pants --no-pantsd export-codegen //package/terminal-recording/readme-images:lint
pants --no-pantsd export-codegen //package/terminal-recording/readme-images:lint.types
pants --no-pantsd export-codegen //package/terminal-recording/readme-images:test.unit
pants --no-pantsd run //:test.browser.chromium -- package/terminal-recording/readme-images/src/readme-picture.browser.test.ts
```

The unit suite covers refused paths,
malformed and version 2 casts,
hostile descriptions and terminal text,
palette colors,
wide characters,
and reversed text keeping its background in both themes.
Its real asg tests use `package/terminal-recording/player-page/src/fixtures/real-recording-by-asciinema-3.2.1.cast`
and the small casts in `src/fixtures/casts/`.
`src/fixtures/browser-pictures/` holds the four pictures the browser test serves;
they were generated from `colors.cast` by this package's command with asg 2.1.0.

The browser test loads a page holding only the printed snippet for each mix of light or dark scheme and reduced motion on or off,
checks the selected SVG file,
the player link and the alternative text,
and compares screenshots across animation frames to prove the still picture does not move and the animated one does.

The GitHub Markdown API check sent the same snippet with invented file names and kept the player link,
all three `<source>` elements and the `<img>` element.
The live README page on GitHub was not checked.
