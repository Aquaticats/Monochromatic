# `pdfunite` 26.12.0 under AppArmor cannot open PDFs outside the XDG user folders

## Symptom

Observed 2026-12-21 on CachyOS with poppler `26.12.0-1.1`, apparmor `5.0.2-2` and apparmor.d `0.4918.0-2`.
Joining PDFs that the current user owns, in a folder under `~/Plain`, failed:

```text
# terminal
I/O Error: Couldn't open file '<first>.pdf': Permission denied.
Syntax Error: Could not merge damaged documents ('<first>.pdf')
```

The file is not damaged: `pdfinfo` read it and reported its pages.
The second line is what `pdfunite` prints after the failed open.
`/var/log/audit/audit.log` held:

```text
# /var/log/audit/audit.log, path masked
apparmor="DENIED" operation="open" class="file" profile="pdfunite"
name="@{HOME}/Plain/<folder>/<first>.pdf" comm="pdfunite" requested_mask="r" denied_mask="r"
```

## Root cause

The profile grants file access through the `user-read-strict` and `user-write-strict` abstractions.
[Upstream's profile](https://github.com/roddhjav/apparmor.d/blob/5c86da22a0b40270c1cb5b3ae8174acc21ef8b18/apparmor.d/profiles-m-r/pdfunite#L9-L20):

```text
# apparmor.d/profiles-m-r/pdfunite
  include <abstractions/user-read-strict>
  include <abstractions/user-write-strict>
```

The installed `/etc/apparmor.d/abstractions/user-read-strict` lists folders one by one:

```text
# /etc/apparmor.d/abstractions/user-read-strict
  owner @{HOME}/[^.]* rk,
  owner @{user_documents_dirs}/{,**} rk,
  owner @{user_sync_dirs}/{,**} rk,
```

`@{HOME}/[^.]*` matches entries directly in the home folder, not anything deeper.
The denial shows that no listed folder variable covers `~/Plain` on this machine.

The installed profile differs from upstream's in its base include and ABI line
(`base-strict` and `abi/4.0` installed, `base` and `abi/5.0` upstream);
both include the same user-folder abstractions.
`pacman -Qo` reports that no package owns the installed file.

## Verification

Before the change, `pdfunite` failed twice on files under `~/Plain`, with one audit line each.
After it, the same command wrote the joined file, and `pdfinfo` reported `Pages: 2`.

Works, run after the change:

```sh
# any shell, inputs under ~/temp/agent
pdfunite one.pdf one.pdf two.pdf
pdfinfo two.pdf
```

Fails without the local rule: inputs under `~/Plain`.
Not run: a path outside both `~/Plain` and `~/temp/agent` after the change.

## Workaround

`/etc/apparmor.d/local/pdfunite`, installed with `sudo install --mode=0644`
and loaded with `sudo apparmor_parser --replace /etc/apparmor.d/pdfunite`:

```text
# /etc/apparmor.d/local/pdfunite
owner @{HOME}/Plain/** rw,
owner @{HOME}/temp/agent/** rw,
```

Tradeoff: `pdfunite`, which parses files that may come from elsewhere,
can now read and overwrite any file of this user under those two trees.
To undo, delete the file and reload the profile.

## What does not work

Using another joiner leaves `pdfunite` broken for the next caller, so it was not done.

## Upstream filing decision

Nothing to add; no draft.
`.out-of-scope/` has no AppArmor entry.
`gh search issues --repo roddhjav/apparmor.d pdfunite` returned no issue on 2026-12-21;
`gh search prs` returned only merged pull request `#847`, "add poppler tools".

1.  Upstream's fault: no. `~/Plain` is this machine's own folder layout, and a strict profile leaving it out is intended.
2.  Upstream can fix it: not applicable to a private folder name.
3.  Supported use case: the profile supports the XDG user folders, not arbitrary ones.
4.  Contribution welcome: not checked, since constraint 1 fails.
5.  Likely to fix: not checked, for the same reason.
6.  Prototyped fix: the local rule is the supported extension point; no upstream patch.

The readiness check was not run, since nothing is to be filed.
