# monochromatic-tool-folders

Says where one tool of this repository keeps its configuration,
state,
data and cache on Linux,
macOS and Windows.
It reads no disk and makes no folder.
It answers as `@monochromatic-dev/fs-path-tool-folders` does,
with the same folders for the same system and environment values.

## Use

```rust monochromatic-lint-skip-rustdoc
// any crate of this repository
use std::ffi::OsStr;
use std::path::PathBuf;
use monochromatic_tool_folders::{
    Environment,
    PublisherPlacement,
    System,
    tool_folders,
};

let folders = tool_folders(
    OsStr::new("advisor"),
    PublisherPlacement::Everywhere,
    System::Windows,
    &Environment {
        local_appdata: Some("C:\\Users\\owner\\AppData\\Local".into()),
        ..Environment::default()
    },
    Some(OsStr::new("C:\\Users\\owner")),
);
assert_eq!(
    folders.cache,
    Some(PathBuf::from(
        "C:\\Users\\owner\\AppData\\Local\\monochromatic-dev\\advisor"
    ))
);
```

`System`,
`Environment` and `home` are inputs,
so a test on Linux can ask for every system.

## Folders

Each folder is `monochromatic-dev/<tool>` below one of these:

- Configuration:
  `$XDG_CONFIG_HOME`,
  else `~/.config`,
  on Windows `%APPDATA%`.
- State:
  `$XDG_STATE_HOME`,
  else `~/.local/state`,
  on Windows `%LOCALAPPDATA%`.
- Data:
  `$XDG_DATA_HOME`,
  else `~/.local/share`,
  on Windows `%LOCALAPPDATA%`.
- Cache:
  `$XDG_CACHE_HOME`,
  else `~/.cache`,
  on Windows `%LOCALAPPDATA%`.

An XDG variable wins on Windows too.
Only an absolute path counts,
as [the XDG specification](https://specifications.freedesktop.org/basedir/latest/) says;
on Windows it also has to name a drive or a server.
When Windows names no folder,
the usual one below the home folder is taken:
`AppData\Roaming` or `AppData\Local`.
A folder is nothing when no absolute variable and no home folder name a root.

macOS has the folders of Linux,
because the tools that asked before this package did it so.
Nothing else was decided for it.

## What a caller chooses

- **The placement**:
  `PublisherPlacement::Everywhere` puts `monochromatic-dev/<tool>` on every system,
  as the TypeScript twin does;
  `PublisherPlacement::WindowsOnly` puts it there on Windows alone.
  `monochromatic-lint` chooses `WindowsOnly` for its cache,
  because its Linux and macOS folder
  `$XDG_CACHE_HOME/monochromatic-lint` or `~/.cache/monochromatic-lint`
  predates the publisher folder and must not move.
  On Windows that folder is `%LOCALAPPDATA%\monochromatic-dev\monochromatic-lint`.
- **The tool name**:
  the folder below `monochromatic-dev` is the name the caller gives.
- **Which kind**:
  the caller takes `config`,
  `state`,
  `data` or `cache` from the four folders.

## Where the rule comes from

The folders on Windows and the precedence of the XDG variables are the owner's decision,
in [the answers of 2026-12-20](../../../doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md)
and [issue 7146](https://github.com/Aquaticats/Monochromatic/issues/7146),
which lists the tools that still have to move.
The rest is **Written by Claude**.

Status:
unapproved and non-final;
written by Claude on 2026-12-31,
citing no owner acceptance and no review by another vendor.

## Checks

```sh
# from the root of the repository
pants --no-pantsd export-codegen //package/fs-path/tool-folders-rust:test
pants --no-pantsd export-codegen //package/fs-path/tool-folders-rust:lint.types
```
