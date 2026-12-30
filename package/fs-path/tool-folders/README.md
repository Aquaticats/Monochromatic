# @monochromatic-dev/fs-path-tool-folders

Resolves where one tool of this repository keeps its configuration,
state,
data and cache folders on Linux,
macOS and Windows.
It reads no disk,
and the system,
environment and home folder are inputs so every system is tested on Linux.

## Folders

`toolFolders({ tool, platform, environment, home })` returns the four folders below `monochromatic-dev/<tool>`.
`platform` defaults to `process.platform`,
`environment` to `process.env` and `home` to the runtime's home folder.

Linux and macOS use the XDG Base Directory Specification folders:

- configuration in `$XDG_CONFIG_HOME` when set and non-empty,
   else `~/.config`;
- state in `$XDG_STATE_HOME` when set and non-empty,
   else `~/.local/state`;
- data in `$XDG_DATA_HOME` when set and non-empty,
   else `~/.local/share`;
- cache in `$XDG_CACHE_HOME` when set and non-empty,
   else `~/.cache`.

Each base folder gets `monochromatic-dev/<tool>` below it.
A set non-empty XDG variable wins even when it is relative,
and an empty variable counts as unset.
A missing or empty home folder with no XDG variable yields no folder for that kind.

Windows uses the Windows folders:

- configuration in `%APPDATA%\monochromatic-dev\<tool>`;
- state,
   data and cache in `%LOCALAPPDATA%\monochromatic-dev\<tool>`.

A set non-empty XDG variable that is an absolute Windows path wins on Windows too.
A relative or empty XDG variable falls back to the Windows folder.
A missing or empty `APPDATA` or `LOCALAPPDATA` with no usable XDG variable yields no folder for that kind.
Windows paths use backslashes and a trailing separator on a base folder is joined once.

## macOS

Nothing was decided for macOS.
The packages that resolve their own folders today mostly keep the XDG layout there:
`package/advisor/claude-code-mcp` uses `~/.config` and `~/.local/state`,
`package/scratch/parent` and `package/wg/core-allowedips` use `~/.cache`,
and `package/env-local-json/core` uses `~/.config`.
`package/logger/core` is the exception,
keeping logs in `~/Library/Logs/monochromatic`.
This package keeps the Linux XDG rule on macOS.

## Verification

`pants --no-pantsd export-codegen //package/fs-path/tool-folders:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/fs-path/tool-folders:lint.types` type-checks them.
`pants --no-pantsd export-codegen //package/fs-path/tool-folders:lint.oxlint` lints them.

Status:
unapproved and non-final,
written by Claude on 2026-12-30,
citing no owner acceptance and no review by another vendor.
The Windows layout and the XDG precedence come from issue 7146.
The decision record is
`doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md`,
in its section about where async-prompt keeps its files on Windows.
The edge cases follow the Rust rule here:
`package/async-prompt/cli/src/keeping_what_a_folder_needed/where_the_state_of_a_folder_lives.rs`,
and its tests.
