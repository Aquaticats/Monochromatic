# @monochromatic-dev/fs-path-tool-folders

Says where one tool of this repository keeps its configuration,
state,
data and cache on Linux,
macOS and Windows.
It reads no disk and makes no folder.

```ts
// any package of this repository
import { toolFolders, } from '@monochromatic-dev/fs-path-tool-folders/ts';

const { config, cache, } = toolFolders({ tool: 'advisor', },);
```

`platform`,
`environment` and `home` may be given too,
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

macOS has the folders of Linux,
because the tools that asked before this package did it so.
Nothing else was decided for it.

## Where the rule comes from

The folders on Windows and the precedence of the XDG variables are the owner's decision,
in [the answers of 2026-12-20](../../../doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md)
and [issue 7146](https://github.com/Aquaticats/Monochromatic/issues/7146),
which lists the tools that still have to move.
The rest is **Written by Claude**.
`package/async-prompt/cli` holds the rule for Windows in Rust.

## Checks

```sh
# from the root of the repository
pants --no-pantsd export-codegen //package/fs-path/tool-folders:test.unit
pants --no-pantsd export-codegen //package/fs-path/tool-folders:lint.types
pants --no-pantsd export-codegen //package/fs-path/tool-folders:lint.oxlint
```
