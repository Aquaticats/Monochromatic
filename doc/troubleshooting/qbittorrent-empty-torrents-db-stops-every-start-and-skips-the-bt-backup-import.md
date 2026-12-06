# qBittorrent 5.3.1 and `master`: an empty `torrents.db` stops every start and skips the `BT_backup` import

Diagnosis recorded on `2026-12-06T05:40:00-05:00`.
The host's own empty file was removed by hand;
the reproduction repository is private;
nothing was posted upstream.
This record is unapproved.

## Symptom

With qBittorrent's resume data storage set to SQLite
(`Session\ResumeDataStorageType=SQLite`,
`SQLite database (experimental)` on the Advanced page of its options),
a 0-byte `~/.local/share/qBittorrent/torrents.db` makes every start end with:

```text
qBittorrent has encountered an unrecoverable error.
no such table: torrents Unable to execute statement
```

The GUI shows the same text under "An unrecoverable error occurred.",
and the file stays 0 bytes,
so no later start gets past it.
Three shapes meet it:

- a start with SQLite selected and the empty file present;
- the first start after switching from "Fastresume files" to SQLite,
  where the torrents in `BT_backup` are then not imported either;
- a start with "Fastresume files" selected while the empty file is still there.

This host produced the empty file itself on 2026-12-06T04:09:42-05:00:
an AppArmor profile refused every lock on the new database,
so the first start failed after the file existed
(`doc/troubleshooting/apparmor-d-qbittorrent-denies-sqlite-locks-and-the-rss-feeds-save.md`).

## Root cause

### SQLite creates the file before its first lock

SQLite's Unix layer opens the database with `O_CREAT` when the connection may create it,
so the file exists as soon as the connection opens,
before any page is written or any lock is taken.
[SQLite 3.54.1 source][sqliteopen]

```c
// src/os_unix.c:6670 (SQLite version-3.54.1)
  if( isCreate )    openFlags |= O_CREAT;
```

Any failure between that open and the first committed write,
such as the refused locks on this host,
leaves a 0-byte file behind.

### The storage decides "create or upgrade" by existence alone

`DBResumeDataStorage` creates the schema only when the file is missing,
and otherwise reads the schema version from the file.
An empty database has no `torrents` table,
so the record check finds no `download_path` column and calls it version 1.
[Constructor][need]

```cpp
// src/base/bittorrent/dbresumedatastorage.cpp:261-276 (qBittorrent master 8791497b4d)
    const bool needCreateDB = !dbPath.exists();
    ...
    if (needCreateDB)
    {
        createDB();
    }
    else
    {
        const int dbVersion = (!db.record(DB_TABLE_TORRENTS).contains(DB_COLUMN_DOWNLOAD_PATH.name) ? 1 : currentDBVersion());
        if (dbVersion < DB_VERSION)
            updateDB(dbVersion);
```

The version 1 step adds a column to `torrents`.
Its probe query fails on the missing table,
so it runs `ALTER TABLE`,
which fails the same way and throws.
[Upgrade][upd]

```cpp
// src/base/bittorrent/dbresumedatastorage.cpp:529-539 (qBittorrent master 8791497b4d)
            const auto testQuery = u"SELECT COUNT(%1) FROM %2;"_s.arg(quoted(column.name), quoted(table));
            if (query.exec(testQuery))
                return;

            const auto alterTableQuery = u"ALTER TABLE %1 ADD %2"_s.arg(quoted(table), makeColumnDefinition(column, definition));
            if (!query.exec(alterTableQuery))
                throw RuntimeError(query.lastError().text());
        };

        if (fromVersion <= 1)
            addColumn(DB_TABLE_TORRENTS, DB_COLUMN_DOWNLOAD_PATH, u"TEXT"_s);
```

The thrown text is the `no such table: torrents Unable to execute statement` in "Symptom".
Nothing is written,
so the file stays empty.

### Session start uses the same test for the `BT_backup` import

`SessionImpl` imports `BT_backup` into a new database only when no database file existed,
and in "Fastresume files" mode it opens an existing one to import from it.
[Session setup][ses]

```cpp
// src/base/bittorrent/sessionimpl.cpp:1477-1491 (qBittorrent master 8791497b4d)
    const Path dbPath = specialFolderLocation(SpecialFolder::Data) / Path(u"torrents.db"_s);
    const bool dbStorageExists = dbPath.exists();
    ...
    if (context->currentStorageType == ResumeDataStorageType::SQLite)
    {
        m_resumeDataStorage = new DBResumeDataStorage(dbPath, this);

        if (!dbStorageExists)
        {
            const Path dataPath = specialFolderLocation(SpecialFolder::Data) / Path(u"BT_backup"_s);
            context->startupStorage = new BencodeResumeDataStorage(dataPath, this);
        }
```

So an empty file both blocks the start and,
once anything lets the start through,
would skip the import.
A fix in the constructor alone would therefore start with no torrents
and leave the `BT_backup` ones unloaded,
which is why the fix changes both places;
that variant was reasoned from this code,
not built.
The same two lines are at `release-5.3.1` and at the head of `v5_3_x`,
both commit `f3cfbccd42`
([constructor at 5.3.1][need531]).

## Verification

Versions:
`qbittorrent-nox` 5.3.1 from Arch's package 5.3.1-1,
and `master` at `8791497b4d60b705838c8c3dfc696a6ce0768dcf` (`v5.4.0alpha1`),
built with Qt 6.12.1,
libtorrent-rasterbar 2.1.3 and SQLite 3.54.1
in the `cachyos/cachyos-v4` container image,
`-DGUI=OFF`.

### Harness

Each binary runs in a fresh home folder,
for 12 seconds,
under `podman run --network=none`;
`exit=124` means it was still running when the time ran out,
and `exit=1` means it stopped on the error.
The import cases first run with "Fastresume files" and a generated one-file torrent
(infohash `412665f900f7137065fbbe9a0cf06f7154c1428d`),
so `BT_backup` holds it.

```sh
# Inside the test image; HOME points at a fresh folder for each case
printf '[BitTorrent]\nSession\\ResumeDataStorageType=SQLite\n[LegalNotice]\nAccepted=true\n' \
  > "$HOME/.config/qBittorrent/qBittorrent.conf"
: > "$HOME/.local/share/qBittorrent/torrents.db"
timeout --signal=TERM --kill-after=15 12 qbittorrent-nox --confirm-legal-notice; echo "exit=$?"
sqlite3 "$HOME/.local/share/qBittorrent/torrents.db" .tables 'select count(*) from torrents'
```

The [reproduction repository][repo] holds the whole scenario script in its workflow
and runs it on a clean GitHub runner in the `cachyos/cachyos` image.

### Fails

All with `no such table: torrents Unable to execute statement`,
`exit=1`,
and `torrents.db` still 0 bytes:

- 5.3.1 and stock `master`,
  SQLite selected,
  empty file.
- 5.3.1 and stock `master`,
  first SQLite start after a "Fastresume files" run,
  empty file:
  the torrent in `BT_backup` is not imported.
- 5.3.1,
  "Fastresume files" selected,
  empty file.
- Reproduction runs [47639496954][run1] and [47639540231][run2]:
  the stock job fails on the asserting steps for both binaries.

### Works

- Controls on all three binaries,
  no `torrents.db`:
  `exit=124`,
  tables `meta` and `torrents`;
  after a "Fastresume files" run,
  the SQLite start imports the torrent (one row).
- Patched `master` with the empty file:
  `exit=124`,
  the tables are created in the existing file,
  and the first SQLite start after a "Fastresume files" run imports the torrent (one row);
  with "Fastresume files" selected it starts and leaves the empty file alone.
- The patched tree builds with qBittorrent's CI flags,
  `-D_FORTIFY_SOURCE=3 -D_GLIBCXX_ASSERTIONS -DQT_FORCE_ASSERTS -Werror`,
  307 of 307 targets.
- The patched job of both reproduction runs passes.

Not exercised:
the GUI build,
Windows and macOS,
and libtorrent 1.2 and 2.0.

## Verified workarounds

### Remove the empty file

With qBittorrent stopped,
delete `torrents.db` if it is 0 bytes;
the next start creates it,
and imports `BT_backup` if SQLite is selected.
This host did that at 2026-12-06T04:19:30-05:00 after fixing the lock denial,
and the start created the database in WAL mode.
Tradeoffs:
none for a 0-byte file,
which holds nothing;
a non-empty `torrents.db` is not this bug and holds the torrent list,
so check the size first.

## What does not work

- Restarting:
  every start meets the same empty file.
- Switching back to "Fastresume files" while the empty file exists:
  5.3.1 opens it to import from it and stops with the same error.
- Fixing only the constructor:
  by reading,
  the start would succeed with no torrents,
  because session start would still skip the `BT_backup` import.

## Upstream filing decision

Target:
`qbittorrent/qBittorrent`.
No `.out-of-scope/` entry covers qBittorrent.

Searches on 2026-12-06,
`gh search issues --include-prs`:
`torrents.db`,
`database is locked`,
`SQLite resume`,
`no such table torrents`,
`Database is corrupted`,
`empty torrents.db`.
None reports this case.
The nearest,
[#23362][i23362],
is a `NOT NULL constraint` error after switching storage,
which a maintainer traced to Qt 6.8 enum handling;
there a maintainer also suggested deleting `torrents.db` to recover.

Work in progress:
`gh search prs` for `needCreateDB` and `dbStorageExists` returned nothing.
Of the open pull requests touching resume storage
(#17929,
#25084,
#18612,
#25367),
only the maintainer's draft [#18612][pr18612] touches the constructor,
and it keeps `needCreateDB = !dbPath.exists()` as unchanged context;
the patch would need a trivial rebase over it.
The file's latest commits are `451246cd6c` (2026-11-30) and `d049bdbd8a` (2026-11-09),
neither in these lines.

### Is it really upstream's fault?

Yes:
qBittorrent's own state check misreads a file that its own failed start can leave,
and reproduces it with no outside cause once the file exists.

### Can upstream fix it?

Yes;
the patch changes one condition in each of two files and adds one include.

### Are they supporting this use case?

Yes:
SQLite storage is a shipped option in the Advanced settings,
labelled experimental,
with a migration path from `BT_backup` that this bug defeats.

### Would the repo welcome our contribution?

`CONTRIBUTING.md` says
"The issue tracker is for provable issues only"
and asks for "detailed steps so that anybody can reproduce the issue".
[Contribution rules][contrib]
The bug form requires the qBittorrent,
operating system,
Qt and libtorrent versions on Linux,
and supports only the current release series.
[Bug form][form]
Neither file nor `.github` has a rule on AI-assisted reports;
no ban was found.

### Will they likely fix it?

Likely:
maintainers answered #23362 within days and asked for the database file to analyse,
and the SQLite store's code is under active work (#18612 updated 2026-11-23).

### Have we prototyped a minimal fix compatible with their architecture?

Yes;
[the patch beside this file][patchdoc],
also in [the reproduction repository][patch],
treats a 0-byte `torrents.db` as missing with qBittorrent's own `Utils::Fs::computePathSize`,
which returns -1 for a missing file and the size for a file.
See "Verification".
This repository's commit hook strips the space from blank context lines,
so the copy beside this file applies with GNU `patch --strip=1`;
`git apply` needs the reproduction repository's copy.
A commit for it would follow `CODING_GUIDELINES.md` section 10:
subject `Treat empty resume database as missing`,
body wrapped at 72 characters,
and `Closes #<issue>.`

### Readiness on 2026-12-06

- Release lines:
  5.3.1 (the current series,
  equal to the `v5_3_x` head) and `master` reproduced here;
  the clean-runner workflow reproduces both.
- Prior art:
  read as recorded in "Upstream filing decision";
  no maintainer decision bears on these lines.
- Intake:
  the bug form's five fields are filled in the draft,
  blank issues are off,
  and the pull request template only asks to read `CONTRIBUTING.md` and delete its comment.
- Automation:
  `stale_bot.yaml` marks pull requests stale after 30 days without activity and closes them 7 days later,
  and leaves issues alone;
  CI builds every pull request.
  [Stale bot][stale]
- Trust systems:
  no `VOUCHED`,
  trust or `CODEOWNERS` file at `8791497b4d`.
- The draft's steps were run as the harness,
  locally and in the workflow.
- Reproduction:
  [the repository][repo],
  created private in the owner's account on 2026-12-06,
  author `Aquaticat` with the account's noreply address.
  Runs [47639496954][run1] (push) and [47639540231][run2] (manual) on its only commit,
  on an Ubuntu 26.04.1 runner in the `cachyos/cachyos` container,
  printed the same scenario lines as the local harness:
  both stock binaries ended the empty-file cases with `exit=1` and `no such table: torrents`,
  their controls passed,
  and the stock job failed only on its four asserting steps while the patched job passed.
- Still open:
  making the repository public,
  which needs the owner's leave,
  and the day-of-posting recheck of the tracker.

Verdict:
the six constraints hold and the evidence is complete,
apart from the repository's visibility.
Filing carries risk for the poster:
the issue and the pull request carry the owner's GitHub account,
`CONTRIBUTING.md` promises to close reports it judges unproven,
and the account's apparmor.d reports from 2026-11-26 are still unanswered.
Whether to file is the owner's decision.
If filed,
the pull request goes with the issue,
as `CONTRIBUTING.md` asks for nothing first.

Issue title:
`SQLite resume storage: an empty torrents.db stops every start and skips the BT_backup import`.

~~~md
## qBittorrent & operating system versions

qBittorrent: 5.3.1 (Arch Linux package 5.3.1-1), also master at 8791497b4d
Operating system: CachyOS (Arch Linux based), Linux 7.3.6
Qt: 6.12.1
libtorrent-rasterbar: 2.1.3

## What is the problem?

With the resume data storage set to "SQLite database (experimental)", a 0-byte `torrents.db` stops every start with "qBittorrent has encountered an unrecoverable error. no such table: torrents Unable to execute statement", and the file stays empty, so no later start gets past it. A failed first creation of the database leaves exactly such a file: SQLite [creates the file when it opens it][sqliteopen], before its first lock, and here the first lock was refused by a security profile, so the start failed and left 0 bytes behind.

The storage chooses between creating the database and upgrading it by whether the file exists ([constructor][need]). An empty file exists, so it takes the upgrade path, reads the empty database as schema version 1 because there is no `download_path` column, and the version 1 step alters a `torrents` table that is not there ([upgrade][upd]). The same existence test decides whether session start imports `BT_backup` ([session setup][ses]), so with an empty file present the import is skipped as well, and a start with "Fastresume files" selected fails the same way, because it opens the empty file to import from it.

## Steps to reproduce

1. Quit qBittorrent and set Tools > Options > Advanced > "Resume data storage type" to "SQLite database (experimental)" (or `Session\ResumeDataStorageType=SQLite` under `[BitTorrent]` in `qBittorrent.conf`).
2. Make `torrents.db` in the data folder an empty file, as a failed first creation leaves it (on Linux: `: > ~/.local/share/qBittorrent/torrents.db`).
3. Start qBittorrent. It reports the unrecoverable error above and exits, and `torrents.db` is still 0 bytes.
4. For the import: with "Fastresume files" selected, add a torrent and quit, so `BT_backup` holds it; switch to SQLite and make `torrents.db` empty as in step 2; start. The same error, and the torrent is not imported. Without the empty file, the same switch imports it.

[This workflow][repo] runs these steps with `qbittorrent-nox` on a clean runner, for Arch's 5.3.1 package and for master, next to controls without the empty file ([run 1][run1], [run 2][run2]).

## Additional context

Treating an empty `torrents.db` as missing in both places fixes it: [the patch][patch] uses `Utils::Fs::computePathSize` in the storage constructor and in session setup. With it, the same workflow creates the database from the empty file, imports `BT_backup` into it, and starts normally with "Fastresume files". It also builds with the CI flags `-Werror -DQT_FORCE_ASSERTS -D_FORTIFY_SOURCE=3 -D_GLIBCXX_ASSERTIONS`. A pull request with it follows this issue.

This report was prepared with an AI assistant; the commands and results above were run on the reporter's machine and in the linked workflow.

## Log(s) & preferences file(s)

```text
WebUI will be started shortly after internal preparations. Please wait...
qBittorrent has encountered an unrecoverable error.
no such table: torrents Unable to execute statement
```

Preferences: only `Session\ResumeDataStorageType=SQLite` and the accepted legal notice; the rest are defaults.

[sqliteopen]: https://github.com/sqlite/sqlite/blob/57520227c95396ce39ba6ecaac8d475b78dd3964/src/os_unix.c#L6670
[need]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L261-L276
[upd]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L527-L539
[ses]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/sessionimpl.cpp#L1477-L1491
[repo]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction
[run1]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/actions/runs/47639496954
[run2]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/actions/runs/47639540231
[patch]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/blob/a9ef89bee1544e702b409129e9359dff9909a79e/empty-torrents-db-is-treated-as-missing.patch
~~~

[sqliteopen]: https://github.com/sqlite/sqlite/blob/57520227c95396ce39ba6ecaac8d475b78dd3964/src/os_unix.c#L6670
[need]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L261-L276
[upd]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L529-L539
[ses]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/sessionimpl.cpp#L1477-L1491
[need531]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/dbresumedatastorage.cpp#L261-L276
[repo]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction
[run1]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/actions/runs/47639496954
[run2]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/actions/runs/47639540231
[patch]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/blob/a9ef89bee1544e702b409129e9359dff9909a79e/empty-torrents-db-is-treated-as-missing.patch
[patchdoc]: qbittorrent-empty-torrents-db-stops-every-start-and-skips-the-bt-backup-import.patch
[i23362]: https://github.com/qbittorrent/qBittorrent/issues/23362
[pr18612]: https://github.com/qbittorrent/qBittorrent/pull/18612
[contrib]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/CONTRIBUTING.md?plain=1#L55-L57
[form]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/.github/ISSUE_TEMPLATE/bug_report.yml#L8-L26
[stale]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/.github/workflows/stale_bot.yaml#L21-L24
