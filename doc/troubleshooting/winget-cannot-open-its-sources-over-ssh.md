# winget 1.30.320 fails to open its sources over SSH, so `list` and `uninstall` do nothing

## Symptom

Observed on 2026-12-21 on Windows 11 (`10.0.26100.9974`),
in a PowerShell started through OpenSSH with a key login.
`winget` is not on that session's `PATH`,
so it was run by the full path under `(Get-AppxPackage Microsoft.DesktopAppInstaller).InstallLocation`.

`winget list` and `winget uninstall --product-code <code>` print this and exit `-1978335157` (`0x8A15004B`):

```text
# winget output
Failed when opening source(s); try the 'source reset' command if the problem persists.
```

`winget list --id <id> --source winget` adds this and exits `-1978335217`:

```text
# winget output
An unexpected error occurred while executing the command:
0x8a15000f : Data required by the source is missing
```

`winget source list` exits 0 and shows the three default sources.

## Root cause

Not established.
What the source shows,
read at commit `3cd30920bb9` (the default branch,
not the `v1.30.320` tag):

- [`WorkflowBase.cpp`](https://github.com/microsoft/winget-cli/blob/3cd30920bb9b603bf350f92ec8578a9be9d68543/src/AppInstallerCLICore/Workflows/WorkflowBase.cpp#L317-L325) prints the suggestion when opening a source throws:

  ```cpp
  // src/AppInstallerCLICore/Workflows/WorkflowBase.cpp:319
  context.Reporter.Error() << Resource::String::SourceOpenFailedSuggestion << std::endl;
  ```

- [`RepositorySource.cpp`](https://github.com/microsoft/winget-cli/blob/3cd30920bb9b603bf350f92ec8578a9be9d68543/src/AppInstallerRepositoryCore/RepositorySource.cpp#L897) raises `0x8A15004B` when no source is available:

  ```cpp
  // src/AppInstallerRepositoryCore/RepositorySource.cpp:897
  THROW_HR_IF(APPINSTALLER_CLI_ERROR_FAILED_TO_OPEN_ALL_SOURCES, !aggregatedSource->HasAvailableSource());
  ```

- `0x8A15000F` is "source data missing",
  raised from several places,
  for example [`PreIndexedPackageSourceFactory.cpp`](https://github.com/microsoft/winget-cli/blob/3cd30920bb9b603bf350f92ec8578a9be9d68543/src/AppInstallerRepositoryCore/Microsoft/PreIndexedPackageSourceFactory.cpp#L272-L276).

Unverified guess:
the `winget` source's index ships as an MSIX package that an SSH logon session cannot resolve.
A collaborator suspects the same in [winget-cli issue 4272](https://github.com/microsoft/winget-cli/issues/4272).

## Verification

Version under test:
`winget --version` printed `v1.30.320`.

```powershell
# run in an SSH session on the Windows machine
$w = (Get-AppxPackage Microsoft.DesktopAppInstaller).InstallLocation + '\winget.exe'
& $w source list --disable-interactivity
& $w list --id Rclone.Rclone --disable-interactivity
& $w list --id Rclone.Rclone --source winget --disable-interactivity --accept-source-agreements
```

Works:
`--version`,
`source list`.
Fails:
`list`,
`list --source winget`,
`uninstall --product-code`.
No run from the desktop session was made for comparison.

## Verified workaround: remove a portable package by hand

Only for a package whose uninstall registry entry says `WinGetInstallerType : portable`.
Used to remove `jdx.mise`:

1. Delete its links in `%LOCALAPPDATA%\Microsoft\WinGet\Links`.
2. Delete its folder in `%LOCALAPPDATA%\Microsoft\WinGet\Packages`.
3. Delete its key under `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall`.

Afterwards all of those paths were gone and `where mise` found nothing.

Tradeoffs:
`winget`'s own uninstall steps do not run,
so any record it keeps elsewhere stays,
and a `PATH` entry the package added would have to be removed by hand.
It does not apply to MSI or EXE installers.

## What does not work

- `--source winget`:
  fails with `0x8a15000f`.
- `--product-code` uninstall:
  still opens sources and fails.
- `winget source reset`:
  not tried,
  because it changes the machine's source settings.

## Upstream filing decision

Nothing is filed.
No file in `.out-of-scope/` mentions `winget`.
[Issue 4272](https://github.com/microsoft/winget-cli/issues/4272) (open on 2026-12-21)
already reports source failures over SSH,
so a new issue would be a duplicate.

- **Upstream's fault:**
  unknown;
  the cause is not established.
- **Fixable upstream:**
  unknown.
- **Use case supported:**
  not checked.
- **Contributions welcome:**
  not checked.
- **Likely to be fixed:**
  unknown.
- **Prototype:**
  none,
  because the failing step inside the source open is not identified.

The work-in-progress,
trust-list and readiness checks were not run.
Filing would be the poster's decision and puts their account in front of the maintainers,
who may run trust or block lists.
No recommendation is made.

Draft additive comment,
do not post as-is:

~~~markdown
Also on winget v1.30.320 over OpenSSH (Windows 10.0.26100):
`winget list` and `winget uninstall --product-code` for a portable package exit 0x8A15004B,
and with `--source winget` the error is 0x8a15000f (Data required by the source is missing),
while `winget source list` works.
~~~
