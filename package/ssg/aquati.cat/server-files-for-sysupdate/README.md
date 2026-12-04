# Files the aquati.cat server installs for its updates

**Unapproved and non-final.**
These are the files the server's one-time setup fetches with `curl`,
so nothing has to be pasted or copied over SSH:
the owner may have only a virtual terminal on the server.
The runbook that installs them is `../HANDOVER.first-publish-setup-and-publish.md`,
steps 3 and 5.

## What each file is

- `70-aquati.cat.conf`:
  the `systemd-sysupdate` transfer definition,
  installed as `/etc/sysupdate.d/70-aquati.cat.conf`.
  Its name ends in `.conf` and not `.transfer`:
  systemd 255,
  the one Ubuntu 24.04 ships,
  reads only `.conf` files there
  (measured 2026-12-04:
  as `.transfer` it answers `No transfer definitions found.`),
  and later releases still read `.conf` when no `.transfer` file is present.
  It reads the newest release of `Aquaticats/aquati.cat-builds`,
  checks its signature,
  unpacks it under `/srv/aquati.cat/releases`,
  points `current` at it,
  and keeps three versions.
- `aquati.cat-sysupdate.service` and `aquati.cat-sysupdate.timer`:
  the unit that runs `systemd-sysupdate update` and the timer that starts it every five minutes,
  installed under `/etc/systemd/system/`.
- `import-pubring.pgp`:
  the public half of the build signing key,
  fingerprint `890E1591DEC6CCAE41F1C301D636EEEFA98CEAD6`,
  expiring 2028-12-02,
  as a binary export.
  It is installed as both `/etc/systemd/import-pubring.pgp` and `/etc/systemd/import-pubring.gpg`,
  because systemd before 258 reads only `.gpg` and 258 and later read `.pgp` first.
  It is binary because `systemd-pull` hands the keyring to `gpg --keyring=`,
  which reads no armored file
  (measured 2026-12-03:
  an armored export answers `Can't check signature: No public key`).
- `signature-check/`:
  one file signed with that key,
  its `SHA256SUMS` and the detached signature,
  so the server can prove it verifies with the installed keyring before any release exists.

## When these change

A new signing key
(every two years,
issue #6907) replaces `import-pubring.pgp` and `signature-check/`.
The other three change only with the design.
