# Building wfwc to design G

[Design G](windows-firewall-wfwc-design-round-2026-12-22/design-g.md) is what gets built.
The owner accepted it on 2026-12-22.
This page says in what order,
and how each piece is shown to work.

## How it differs from the two builds that failed

- One small piece at a time.
  The next one starts when the last one was run,
  not only compiled.
- What the person sees is written first,
  as the exact screens of design G,
  and tests compare against them.
- Everything that is not Windows itself lives in a crate that is tested on Linux.
- The program on the owner's PC is replaced only when the owner says so.

## Pieces, in order

1.  **The rule.**
    A new crate,
    `package/windows-firewall/rule-core-rust`,
    without any Windows code.
    One kind of rule for a program,
    a folder or a port.
    Which rule wins,
    exceptions in a folder,
    answers that end,
    following an update,
    and which Windows rules must exist for a set of rules.
    Shown by:
    tests on Linux.
2.  **Finding what a word means.**
    Numbers,
    file names,
    paths and folders to exact files,
    from refused programs,
    running programs,
    App Paths and Start menu shortcuts.
    Same crate,
    with the sources passed in.
    Shown by:
    tests with the names measured on the owner's PC.
3.  **The screens.**
    One place that writes all text,
    in the same crate.
    Shown by:
    every screen of the recording as a test.
4.  **Windows.**
    Reading and changing rules,
    signatures,
    the refusal log and listening programs,
    taken from `core-rust` where it works today.
    Shown by:
    tests on a real Windows.
5.  **The commands and the service.**
    The service keeps folders and updates covered,
    removes answers that ended,
    and gives the signed-in person the list without a permission window.
    Shown by:
    the situations of the second brief on a real Windows.
6.  **The pop-up**,
    in Slint.
    Shown by:
    the fake click test of design G,
    on Windows 11 too.
7.  **Taking over.**
    Existing folder rules are read once and kept.
    Then the old code goes.
    The old version has the same service name,
    program folder,
    file names and data folder,
    so the new one takes its place and cannot stand beside it.
    Its folders are in `%ProgramData%\wfwc\watches.json`,
    its Windows rules carry the group `wfwc`,
    a name with an id of twelve hex digits,
    and JSON in the description that names the folder's id.
    To be taken over:
    folders that let their programs go out,
    single programs,
    and folders that are not there right now.
    Rules tied to a Windows service have no answer in the new version;
    they stay as they are and are named.
    New rules are added before old ones go,
    so nothing loses its connection in between.
    Until this is built,
    the new version refuses to install over the old one.
    Shown by:
    a copy of the owner's rules,
    before anything touches the PC.

## State

All seven pieces are built and in one tree,
and the three crates of the first `wfwc` are gone.
What they do and why stands with the code:
[the commands](../../package/windows-firewall/command-app/README.md)
with [how setting up, changing and removing work](../../package/windows-firewall/command-app/doc/how-setting-up-changing-and-removing-work.md),
[the service](../../package/windows-firewall/service-app/README.md)
with [what was measured on Windows](../../package/windows-firewall/service-app/doc/what-was-measured-on-windows.md),
[the window](../../package/windows-firewall/pop-up-app/README.md),
[the rules and the screens](../../package/windows-firewall/rule-core-rust/README.md)
and [everything that talks to Windows](../../package/windows-firewall/windows-access-rust/README.md).
What the owner decided is on [a page of its own](../decision/windows-firewall-wfwc-what-the-owner-decided.md).

It was tried on Windows Server 2025 as a person meets it,
in four rounds on 2026-12-23,
and each round's faults were mended before the next.

## What is left

- `wfwc allow` says that a program can use the internet
  while a rule of Windows or of another program still blocks it.
  It has to name that rule,
  delete it with the same yes,
  and bring it back on `wfwc undo`,
  as `wfwc open` does.
  Branch `fix/windows-firewall-allow-removes-the-rule-in-the-way`.
- After a restart near the end of taking over,
  `wfwc` without raised rights does not see that the taking over is unfinished.
  Blocked programs stay blocked meanwhile,
  but the words on the screen and in `wfwc doctor` are wrong.
  Branch `fix/windows-firewall-a-cut-off-take-over-is-recognised`.
- Blocking a folder that leads into the folder of Windows,
  or that folder itself,
  shows only a number.
  The question has to say that it is Windows itself.
- The program on the owner's PC is still the first `wfwc`.
  The owner says when it is replaced.
  Windows 11 is looked at then,
  with its fast startup and a finger on the screen.
- The README gets a true video from the session that records every README:
  [Terminal recordings in every CLI README](terminal-recordings-in-every-cli-readme.md).
- The programs are not signed.
  [The decision for the desktop app](../decision/desktop-app-code-signing.md) covers them,
  with the certificate bought later.
