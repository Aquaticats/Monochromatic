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
  The service ends an update after four minutes.
  It had no limit until 2026-12-17:
  a download that stopped in the middle on 2026-12-15 kept it starting for two days,
  and in that time neither the timer nor the webhook could start another (issue 7026).
  A server with the older file shows this as a journal whose last line is days old;
  `sudo systemctl stop aquati.cat-sysupdate.service` frees it,
  and the file from here keeps it from coming back.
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
- `aquati.cat-sysupdate-webhook.json`,
  `aquati.cat-sysupdate-webhook.service` and `50-aquati.cat-sysupdate-webhook.rules`:
  the release webhook that starts the update at once instead of at the timer's next tick
  (the owner,
  2026-12-05:
  "Webhook through Caddy").
  The first is the hooks file of Ubuntu's `webhook` program (2.8.0 on Ubuntu 24.04),
  installed as `/etc/webhook/aquati.cat-sysupdate.json`:
  it needs a valid `X-Hub-Signature-256`,
  the event `release`,
  the action `published` and a tag in the shape of a build id
  (`BUILD_PATTERN` in `.github/workflows/site-publish.yml`,
  kept equal by `publish/server-files-build-id-pattern.unit.test.ts`),
  and reads its secret from the environment through `-template`.
  The second runs it as `aquati-cat-webhook` on `127.0.0.1:9741`;
  the third is the polkit rule that lets that user start `aquati.cat-sysupdate-release@<build>.service` and nothing else.
  Under Ubuntu 24.04's `webhook` this hooks file answered an unsigned request and a signed `ping` with `403`,
  a wrong signature with `500`,
  a signed published release with `200` and `fetch requested`,
  and a `GET` with `405` (measured 2026-12-05 in an `ubuntu:24.04` container).
  On the server a publish sends one delivery per release action:
  at publish run 47640041787 (2026-12-06T10:50:49Z) `published` answered `200`,
  and `created`,
  `edited` and `released` each answered `403`,
  which GitHub's **Recent Deliveries** marks failed by design.
  The runbook that installs them is `../HANDOVER.origin-webhook-setup.md`.
- `aquati.cat-sysupdate-release@.service`:
  what the webhook starts,
  with the build id as its instance
  (the owner,
  2026-12-06:
  "Retry until it lands (Recommended)").
  GitHub's `releases/latest` can still name the previous release for some seconds after a publish,
  so one update right away can find nothing new,
  as in publish run 47641525550.
  Each run starts `aquati.cat-sysupdate.service`,
  so only that unit runs `systemd-sysupdate`,
  and succeeds once `/srv/aquati.cat/releases` holds the build;
  until then systemd runs it again 15 seconds later,
  eight runs at most.
- `signature-check/`:
  one file signed with that key,
  its `SHA256SUMS` and the detached signature,
  so the server can prove it verifies with the installed keyring before any release exists.

## When these change

A new signing key
(every two years,
issue #6907) replaces `import-pubring.pgp` and `signature-check/`.
The other three change only with the design.
