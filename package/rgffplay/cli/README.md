# rgffplay

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Music player that finds files by case-insensitive name via ripgrep and plays them with ffplay.

## What it does

Before the first prompt,
the invented home's `.bashrc` sets `XDG_MUSIC_DIR` to `~/Music`;
in the first recording it also puts a labelled `ffplay` stand-in at `~/bin/ffplay` on `PATH`.
The stand-in is the TypeScript file `asset/readme/files/ffplay-stand-in.ts`,
which prints the ffplay arguments it receives and plays no sound;
the songs under `~/Music` are tiny invented files.

Give it the words of a song name:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/rgffplay/cli/asset/readme/play-a-song.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/play-a-song-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/play-a-song-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/play-a-song-still-light.svg">
<img src="asset/readme/play-a-song-animated-light.svg" width="1024" height="420" alt="Terminal recording: ls Music shows three invented songs, then rgffplay sweet devil matches Sweet Devil.mp3 and the ffplay stand-in prints the ffplay command line that would play it.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

**Known issue**:
the line that starts with `logger file sink:` is an internal notice.
It appears in a folder with no `node_modules` in it or in a parent folder,
and nothing is wrong when you see it
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

A name that matches more than one song is refused,
and the matched paths are listed:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/rgffplay/cli/asset/readme/ambiguous-name.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/ambiguous-name-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/ambiguous-name-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/ambiguous-name-still-light.svg">
<img src="asset/readme/ambiguous-name-animated-light.svg" width="1024" height="508" alt="Terminal recording: ls Music shows three invented songs, and rgffplay sweet refuses the name with an Ambiguous match error listing Sweet Devil.mp3 and Sweet Angel.mp3, followed by a Node.js stack trace.">
</picture>
</a>

**Known issue**:
the `[info]` log lines on standard output,
the bundled source line and the Node.js stack trace after the refusal are
tracked in [issue 7219](https://github.com/Aquaticats/Monochromatic/issues/7219).

## Usage

```sh
rgffplay <name...>
```

Positional arguments form the search query.
Each word's first letter is converted to a case-insensitive bracket expression,
any glob metacharacter in the word is escaped so it matches literally,
then the words are joined with `*` wildcards to produce a ripgrep glob.

```sh
rgffplay sweet devil
# glob: *[Ss]weet*[Dd]evil*

rgffplay "Sweet Devil"
# glob: *[Ss]weet*[Dd]evil*
```

## How it works

1. Builds a glob pattern from the name words
2. Resolves the music directory from `$XDG_MUSIC_DIR` or `xdg-user-dir MUSIC`
3. Runs `rg --files -g <glob> <music_dir> --null` to find matching files
4. Plays matched files with `ffplay -loop 0 -nodisp` (loops indefinitely,
    no video window)

## Why not a bash function?

The equivalent bash function is ~6 lines:

```bash
rgffplay() {
  local glob="*" c
  for w in "$@"; do
    c="${w:0:1}"
    glob+="[${c^^}${c,,}]${w:1}*"
  done
  rg --files -g "$glob" "${XDG_MUSIC_DIR:-$(xdg-user-dir MUSIC)}" --null | xargs -0 ffplay -loop 0 -nodisp
}
```

The bracket-case loop with substring extraction and parameter expansion
(`${c^^}`,
`${c,,}`,
`${w:1}`) reads like line noise to anyone not fluent in bash-isms.
Add error handling for zero or ambiguous matches and it gets worse fast.

Bash `${c^^}` and `${c,,}` also rely on the C locale's `toupper`/`tolower`,
so accented characters (`é`,
`ç`,
`ü`) may not case-fold correctly depending on locale settings.
JavaScript's `toUpperCase()`/`toLowerCase()` uses Unicode-aware case mapping by default.

The TypeScript version is more verbose,
but `bracketFirst`,
`buildGlob`,
`findFiles` are self-documenting.
You can skim the function names and understand the pipeline without parsing cryptic sigils.

## Known limitations

ffplay suppresses its in-place progress line (the `\r`-updating time position) when it is not attached to a terminal.
`rgffplay` runs on Node and spawns ffplay through nano-spawn with stdin,
stdout,
and stderr set to `inherit`,
so ffplay shares `rgffplay`'s own streams.
The banner,
metadata,
and audio playback work normally.

## Dependencies

- **ripgrep** (`rg`) for fast file search
- **ffplay** (from FFmpeg) for audio playback
- **xdg-user-dir** (optional) as fallback when `$XDG_MUSIC_DIR` is unset
