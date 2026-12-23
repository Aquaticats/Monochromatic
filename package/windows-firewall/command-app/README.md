# windows-firewall command app

The commands a person types,
`wfwc`,
of piece 5
([the build plan](../../../doc/planning/windows-firewall-wfwc-build-of-design-g.md)),
with their decisions kept apart from everything that touches Windows.

## The commands

- `wfwc` shows what was stopped today,
  most refused first,
  and is most often the first command.
- `wfwc allow <what>` lets a program,
  a folder or a numbered line of the last shown list use the internet.
- `wfwc block <what>` keeps a program,
  a folder or a numbered line of the last shown list off the internet.
- `wfwc open <port>` lets friends at home reach a server on this PC and names the rule that still blocks it.
- `wfwc rules [words]` shows your own answers,
  or finds a rule of Windows or another program to change or delete.
- `wfwc undo` takes back your last change,
  for one minute.
- `wfwc setup` installs or repairs the background part,
  the recording of refusals and the PATH entry.

`<what>` is a number from the list last shown,
a file name,
a full program path or a folder.
Programs and folders go through the same commands and the same list.

## What the person can rely on

- Enter alone never changes anything;
  a change needs `y`.
- The full path is always shown before a change.
- A number means the line the person last saw,
  even when the list changed since;
  the last list is kept per person.
- Looking needs no permission window.
- A change opens Windows' own permission window once,
  for the confirmed change only.
- The raised part receives what was confirmed as data in a file this command made,
  never a command line built from text,
  and checks it again.
- A "no" in that window means nothing was changed.
- In an already raised prompt no window opens.
- `wfwc setup` puts the programs in `C:\Program Files\wfwc`,
  which ordinary users cannot write to,
  installs and starts the service,
  switches on recording of refused connections,
  puts `wfwc` on PATH,
  and repairs each when wrong.
  It says what it will do,
  asks once,
  and says what holds at the end.
- An older version of wfwc is recognized and left alone;
  taking it over is piece 7.
- Rules of Windows and other programs can be found,
  changed and deleted;
  it asks first and names whose rule it is.
- Names and paths from other programs' files are escaped so no control character or direction mark reaches the terminal.
- A mistyped command or word gets the nearest real one.

## When output is not a terminal

- No colours and no questions.
- A change needs `--yes`,
  and without it the command says so and exits 1.
- Exit codes:
  0 for done or nothing to change,
  1 for nothing changed or a failure,
  2 for a mistyped command line.

## Limits

- It runs on Windows only,
  as a signed-in person;
  the background service must be installed by `wfwc setup`.
- The stopped list reads only today's refusals that Windows recorded while refusal recording was on.
- Undo works for one minute after a change.
- A rule owned by a company policy cannot be changed here;
  the command says so.
- Setup does not take over an older wfwc version;
  it only says one is installed.
- The raised permission window comes from Windows and is shown on its own screen.

## Building and testing

The decisions are tested on Linux without Windows or a running service:

```sh
# package/windows-firewall/command-app/
cargo nextest run
```

The Windows-only driver is built and checked for `x86_64-pc-windows-gnu`,
for example in the CachyOS container described in the windows-access crate's README.
