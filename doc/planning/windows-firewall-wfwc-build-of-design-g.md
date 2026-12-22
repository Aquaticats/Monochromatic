# Building wfwc to design G

[Design G](windows-firewall-wfwc-design-round-2026-12-22/design-g.md) is what gets built.
The owner accepted it on 2026-12-22.
This page says in what order, and how each piece is shown to work.

## How it differs from the two builds that failed

- One small piece at a time. The next one starts when the last one was run, not only compiled.
- What the person sees is written first, as the exact screens of design G, and tests compare against them.
- Everything that is not Windows itself lives in a crate that is tested on Linux.
- The program on the owner's PC is replaced only when the owner says so.

## Pieces, in order

1.  **The rule.** A new crate, `package/windows-firewall/rule-core-rust`, without any Windows code.
    One kind of rule for a program, a folder or a port. Which rule wins, exceptions in a folder,
    answers that end, following an update, and which Windows rules must exist for a set of rules.
    Shown by: tests on Linux.
2.  **Finding what a word means.** Numbers, file names, paths and folders to exact files,
    from refused programs, running programs, App Paths and Start menu shortcuts. Same crate, with the sources passed in.
    Shown by: tests with the names measured on the owner's PC.
3.  **The screens.** One place that writes all text, in the same crate.
    Shown by: every screen of the recording as a test.
4.  **Windows.** Reading and changing rules, signatures, the refusal log and listening programs,
    taken from `core-rust` where it works today.
    Shown by: tests on a real Windows.
5.  **The commands and the service.** The service keeps folders and updates covered, removes answers that ended,
    and gives the signed-in person the list without a permission window.
    Shown by: the situations of the second brief on a real Windows.
6.  **The pop-up**, in Slint.
    Shown by: the fake click test of design G, on Windows 11 too.
7.  **Taking over.** Existing folder rules are read once and kept. Then the old code goes.
    Shown by: a copy of the owner's rules, before anything touches the PC.

## Open

- Whether the throwaway Windows machine may be used for all of this work.
  The owner allowed it for the pop-up test.
