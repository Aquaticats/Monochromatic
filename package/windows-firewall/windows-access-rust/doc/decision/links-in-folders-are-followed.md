# Links in folders are followed, and rules name the real file

A link here is a junction or a symbolic link of Windows.

## What was measured

Windows Firewall does not match a rule whose path goes through a link.
Tried on Windows 11 IoT Enterprise LTSC 2024 with a copy of `curl.exe`,
a junction `link` that leads to `real`,
and one blocking rule at a time:

- The rule names `link\curl.exe`:
  nothing is blocked,
  neither when the program is started as `link\curl.exe` nor as `real\curl.exe`.
- The rule names `real\curl.exe`:
  both are blocked.

Windows accepts the first rule and shows it like any other.
So a wrong path is the worst kind of failure:
everything looks right and nothing is blocked.
A test in `src/firewall_windows_tests.rs` shows the same on Windows Server 2025.

## Why links are followed

Programs that manage versions put everything behind a link.
`mise` makes `installs\claude\2.1.220` a junction into a folder with a hash for a name,
and `scoop`,
`nvm` and `pnpm` do similar things.
A folder rule that passed links by would cover nothing there,
although the person asked for it.

An option for it was tried and taken out.
Whoever does not know that their tools use links cannot answer the question,
and either default fails without a word for somebody.

## What is not followed

A link that leads out of the decided folder into the folder of Windows,
or to a whole drive or network share.
Blocking a folder with such a link would block Windows' own programs,
and every program that may write to the folder can make one.
Somebody who decides on the folder of Windows itself,
or on a whole drive,
named it,
so links inside it are followed.

Other folders outside are followed on purpose,
also `C:\Users` and `C:\ProgramData`,
because that is where the version managers keep the programs.

## What follows

- The search returns both paths of a program.
  Folder rules are judged by the path as found,
  because the real one lies outside the folder and no decision would cover it.
  Rules in Windows name the real one.
- When a version manager points a link at a new folder,
  the next search finds the new real path,
  adds its rule and removes the old one.
  Until then the new version has no rule.
