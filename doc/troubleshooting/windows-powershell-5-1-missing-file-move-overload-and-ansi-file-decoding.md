# Windows PowerShell 5.1 has no three-argument File.Move and decodes a BOM-less file through the ANSI code page

## Symptom

On Windows PowerShell 5.1.26100.10248,
a host script that rewrites a note with
`[IO.File]::Move($temp, $path, $true)` fails with
`Exception calling "Move" with "3" argument(s): "Cannot find an overload for "Move" and the argument count: "3"."`,
and `mvm create` reports `writing C:\ProgramData\mvm\notes\<attempt>.json on host <alias> failed with status 1`.

A command whose streams `mvm` reads with `Get-Content -Raw`
comes back with bytes that are not UTF-8 replaced by U+FFFD (`EF BF BD`) when the host's ANSI code page is UTF-8,
and would come back changed for letters beyond ASCII on a host whose ANSI code page is a legacy code page.
On the tested host `[Text.Encoding]::Default.CodePage` and `[Console]::OutputEncoding.CodePage` were both `65001`,
so `é ü € 漢` already survived while a byte `0xFF` became `EF BF BD`.

## Root cause

Windows PowerShell 5.1 runs on .NET Framework,
whose `System.IO.File.Move` takes only two arguments.
The three-argument overwrite overload is absent,
so a note rewrite cannot use it (`package/mvm/cli/src/backend/hosts/host-note-files.ts:138` before the repair).

`Get-Content -Raw` chooses its decoding from the byte order mark,
falling back to the ANSI code page for a file without one.
`[Console]::Out.Write` then encodes the decoded string again for the console,
so bytes that are not valid text in the chosen code page cannot round trip
(`Get-Content -Raw` and `[Console]::Out.Write`,
before the repair of `package/mvm/cli/src/backend/hosts/host-files.ts`).

## Verification

The observations are from one real invocation on 2026-12-26 against Windows PowerShell 5.1.26100.10248 on host x13-win.

Patterns that failed:

```powershell
# file: probe.ps1
$PSVersionTable.PSVersion.ToString()
[System.IO.File]::WriteAllText('C:\ProgramData\mvm\probe-old.txt', 'x')
[System.IO.File]::WriteAllText('C:\ProgramData\mvm\probe-new.txt', 'y')
[IO.File]::Move('C:\ProgramData\mvm\probe-old.txt', 'C:\ProgramData\mvm\probe-new.txt', $true)
# Exception calling "Move" with "3" argument(s): "Cannot find an overload for "Move" and the argument count: "3"."

[IO.File]::Replace('C:\ProgramData\mvm\notes\note-probe.tmp', 'C:\ProgramData\mvm\notes\probe-test.json', $null)
# Exception calling "Replace" with "3" argument(s): "The path is not of a legal form."
```

Patterns that worked:

```powershell
# file: probe.ps1
[IO.File]::Replace('C:\ProgramData\mvm\notes\note-probe.tmp', 'C:\ProgramData\mvm\notes\probe-test.json', 'C:\ProgramData\mvm\notes\note-probe.tmp.bak')
Remove-Item -LiteralPath 'C:\ProgramData\mvm\notes\note-probe.tmp.bak' -Force
# The target held the new text when followed by [IO.File]::ReadAllText.
```

Reading a file as base64 of its bytes with
`[Convert]::ToBase64String([IO.File]::ReadAllBytes($path))`
and decoding in Node returned the exact bytes for `é ü € 漢` as UTF-8,
a byte `0xFF`,
output without a final newline and an empty file.
The checked repair is at `package/mvm/cli/src/backend/hosts/host-note-files.ts:138` and
`package/mvm/cli/src/backend/hosts/host-files.ts:307`.

## Verified workarounds

- Rewrite an existing note with
  `[IO.File]::Replace($temp, $path, "$temp.bak")`
  and remove the backup,
  and move a new note with the two-argument `[IO.File]::Move($temp, $path)`.
  Tradeoff:
  a crash between Replace and Remove leaves a `.bak` file beside the note,
  which no reader treats as a note.
- Read host files as base64 of their bytes and decode in Node.
  Tradeoff:
  text callers decode UTF-8 from the bytes,
  so a byte that is no UTF-8 text becomes U+FFFD for them,
  while a byte-exact caller such as Windows Sandbox stream capture keeps every byte.

## What does not work

- `[IO.File]::Move($temp, $path, $true)` on Windows PowerShell 5.1:
  no such overload.
- `[IO.File]::Replace($temp, $path, $null)` on Windows PowerShell 5.1:
  the null backup path is rejected as an illegal path.
- `Get-Content -Raw` followed by `[Console]::Out.Write` for byte-exact output:
  the file's bytes are decoded as text and re-encoded.

## Upstream filing decision

No upstream issue is filed.
Windows PowerShell 5.1 has no further development for these .NET Framework limits,
and the repository owns its host scripts and base64 read path.
