# qBittorrent 5.3.1 and `master`: a `torrents.db` without tables stops every start and skips the `BT_backup` import

Diagnosis recorded on `2026-12-06T05:40:00-05:00`,
revised at `2026-12-06T06:07:00-05:00` after the first prototype missed a case.
The host's own empty file was removed by hand;
the reproduction repository is public;
the report was filed upstream as [issue #25496][i25496] with [pull request #25497][pr25497]
("Filed").
This record is unapproved.

## Symptom

With qBittorrent's resume data storage set to SQLite
(`Session\ResumeDataStorageType=SQLite`,
`SQLite database (experimental)` on the Advanced page of its options),
a `~/.local/share/qBittorrent/torrents.db` that holds no tables makes every start of `qbittorrent-nox` end with:

```text
qBittorrent has encountered an unrecoverable error.
no such table: torrents Unable to execute statement
```

The GUI build shows the same message under "An unrecoverable error occurred."
by reading [its error dialog][qmain];
the GUI was not run with such a file.
The file keeps its state,
so no later start gets past it.
Two file states were tested:
0 bytes,
and one page made by `sqlite3 torrents.db 'PRAGMA journal_mode=WAL;'`.
Three shapes meet them:

- a start with SQLite selected;
- the first start after switching from "Fastresume files" to SQLite,
  where the torrents in `BT_backup` are then not imported either;
- a start with "Fastresume files" selected while the file is still there.

This host produced a 0-byte file itself on 2026-12-06T04:09:42-05:00:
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

qBittorrent's schema creation switches the file to WAL mode first
and creates the tables in a transaction after that.
[Database creation][create]

```cpp
// src/base/bittorrent/dbresumedatastorage.cpp:424-439 (qBittorrent master 8791497b4d)
void BitTorrent::DBResumeDataStorage::createDB() const
{
    try
    {
        enableWALMode();
    }
    catch (const RuntimeError &err)
    {
        LogMsg(tr("Couldn't enable Write-Ahead Logging (WAL) journaling mode. Error: %1.")
               .arg(err.message()), Log::WARNING);
    }

    auto db = QSqlDatabase::database(DB_CONNECTION_NAME);

    if (!db.transaction())
        throw RuntimeError(db.lastError().text());
```

So a first creation that fails before the switch leaves 0 bytes,
as the refused locks did on this host,
and one that fails after the switch but before the commit leaves one page that holds only that setting.
The second state was made by hand with `sqlite3`;
no natural run producing it was observed.

### The storage decides "create or upgrade" by existence alone

`DBResumeDataStorage` creates the schema only when the file is missing,
and otherwise reads the schema version from the file.
A database with no tables has no `download_path` column in `torrents`,
so the check calls it version 1.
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
so the file keeps its state.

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

So such a file both blocks the start and,
once anything lets the start through,
would skip the import.
A fix in the constructor alone would therefore start with no torrents
and leave the `BT_backup` ones unloaded;
that variant was reasoned from this code,
not built.
The same lines are at `release-5.3.1` and at the head of `v5_3_x`,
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

Each binary runs six scenarios in fresh home folders,
for 12 seconds each,
under `podman run --network=none`:
`missing-db` (control),
`empty-db`,
`wal-only-db`,
`legacy-empty-db` ("Fastresume files" selected),
`import-missing-db` (control)
and `import-empty-db`.
The import cases first run with "Fastresume files" and a generated one-file torrent
(infohash `412665f900f7137065fbbe9a0cf06f7154c1428d`),
so `BT_backup` holds it.
`exit=124` means the program was still running when the time ran out,
and `exit=1` means it stopped on the error.
One case,
run inside the test image:

```sh
# Inside the test image, as root in the container
export HOME=/work/case-empty-db
mkdir -p "$HOME/.config/qBittorrent" "$HOME/.local/share/qBittorrent"
printf '[BitTorrent]\nSession\\ResumeDataStorageType=SQLite\n[LegalNotice]\nAccepted=true\n' \
  > "$HOME/.config/qBittorrent/qBittorrent.conf"
: > "$HOME/.local/share/qBittorrent/torrents.db"
timeout --signal=TERM --kill-after=15 12 qbittorrent-nox --confirm-legal-notice; echo "exit=$?"
sqlite3 "$HOME/.local/share/qBittorrent/torrents.db" .tables
```

The whole scenario script,
the other five cases included,
is the "Run the scenarios" step of the [reproduction workflow][repo],
which runs it on a clean GitHub runner in the `cachyos/cachyos` image.

### Fails

All with `no such table: torrents Unable to execute statement`,
`exit=1`,
and `torrents.db` unchanged:

- 5.3.1 and stock `master`,
  SQLite selected,
  0-byte file;
  and the same with the one-page WAL-only file (4096 bytes).
- 5.3.1 and stock `master`,
  first SQLite start after a "Fastresume files" run,
  0-byte file:
  the torrent in `BT_backup` is not imported.
- 5.3.1 and stock `master`,
  "Fastresume files" selected,
  0-byte file.
- Reproduction runs [47642037231][run1] and [47642082593][run2] on a clean runner:
  the stock job failed exactly its eight asserting steps,
  the empty,
  WAL-only,
  Fastresume and import cases for each of 5.3.1 and `master`,
  while its version step (`qBittorrent v5.3.1`) and both control steps passed.

### Works

- Controls on all three binaries,
  no `torrents.db`:
  `exit=124`,
  tables `meta` and `torrents`;
  after a "Fastresume files" run,
  the SQLite start imports the torrent (one row).
- Patched `master`:
  from the 0-byte and from the WAL-only file,
  `exit=124` with the tables created in the existing file;
  the first SQLite start after a "Fastresume files" run imports the torrent (one row);
  with "Fastresume files" selected it starts,
  creates the schema,
  imports nothing,
  and removes the file as that mode does.
- The patched job of both reproduction runs passed every step.
- The patched `qbittorrent-nox` build passes with qBittorrent's CI flags,
  `-D_FORTIFY_SOURCE=3 -D_GLIBCXX_ASSERTIONS -DQT_FORCE_ASSERTS -Werror`,
  which appear in the generated `build.ninja`;
  the GUI build was not compiled.

Not exercised:
the GUI build,
Windows and macOS,
libtorrent 1.2 and 2.0,
and a natural run that leaves a WAL-only file.

## Verified workarounds

### Remove the file

With qBittorrent stopped,
check that `torrents.db` holds no tables
(`sqlite3 torrents.db .tables` prints nothing,
or the file is 0 bytes),
then delete it;
the next start creates it,
and imports `BT_backup` if SQLite is selected.
This host did that for its 0-byte file at 2026-12-06T04:19:30-05:00 after fixing the lock denial,
and the start created the database in WAL mode.
Tradeoffs:
none for a file without tables,
which holds no torrents;
a file with tables is not this bug and holds the torrent list.

## What does not work

- Restarting:
  every start meets the same file.
- Switching back to "Fastresume files" while the file exists:
  5.3.1 and `master` open it to import from it and stop with the same error.
- Fixing only the constructor:
  by reading,
  the start would succeed with no torrents,
  because session start would still skip the `BT_backup` import.
- The first prototype,
  which treated a 0-byte file as missing with `Utils::Fs::computePathSize`:
  it fixed the 0-byte cases,
  but the WAL-only file (4096 bytes,
  no tables) still failed with the same error,
  so it was replaced by the schema check in "Have we prototyped a minimal fix compatible with their architecture?".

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
The nearest:
[#23362][i23362],
a `NOT NULL constraint` error after switching storage,
which a maintainer traced to Qt 6.8 enum handling
and where a maintainer suggested deleting `torrents.db` to recover;
and [#17882][i17882],
a crash on a corrupted database (`database disk image is malformed`) in 4.4.5,
where a maintainer floated renaming a corrupted database and creating a new one.

Work in progress:
the open pull requests were listed with the files they change;
36 touch `dbresumedatastorage.cpp` or `sessionimpl.cpp`,
and each diff was searched for `needCreateDB`,
`dbStorageExists` and `new DBResumeDataStorage(dbPath`.
Only the maintainer's draft [#18612][pr18612] shows them,
as unchanged context next to its own constructor changes;
the patch would need a rebase over it.
The file's latest commits are `451246cd6c` (2026-11-30) and `d049bdbd8a` (2026-11-09),
neither in these lines.

### Is it really upstream's fault?

Yes:
qBittorrent's state check misreads a file that its own failed first creation can leave,
and once the file exists,
every start fails with no outside cause.

### Can upstream fix it?

Yes;
the patch changes the constructor's condition,
adds one accessor,
and changes the session's import condition.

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
also in [the reproduction repository][patch].
The constructor creates the schema whenever the `torrents` table is missing
(`!db.tables().contains(DB_TABLE_TORRENTS)`),
whatever the file holds,
and keeps that answer for a new `isNewlyCreated()`;
session setup imports `BT_backup` when it is true.
`createDB` creates both tables in one transaction,
so a database with `torrents` has its schema.
See "Verification".
The committed copy is byte-identical to the one the workflow applies
and applies with both `git apply` and GNU `patch --strip=1`.
A commit for it would follow `CODING_GUIDELINES.md` section 10:
subject `Create resume database when its schema is missing`,
body wrapped at 72 characters,
and `Closes #<issue>.`

### Readiness on 2026-12-06

- Release lines:
  5.3.1 (the current series,
  equal to the `v5_3_x` head) and `master` reproduced here,
  and the workflow reproduces both on a clean runner.
- Prior art:
  #23362,
  #17882 and #18612 read;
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
  trust or `CODEOWNERS` file in the repository root or `.github` at `8791497b4d`;
  deeper folders were not searched.
- The draft's steps were run as the harness,
  locally and in the workflow.
- Reproduction:
  [the repository][repo],
  created private in the owner's account on 2026-12-06,
  author `Aquaticat` with the account's noreply address.
  Runs 47639496954 and 47639540231 on its first commit `a9ef89bee1` covered four scenarios and the first patch;
  runs [47642037231][run1] (push) and [47642082593][run2] (manual) on `ab9f93691d` cover all six and the schema patch,
  and add a step that checks the packaged binary reports 5.3.1.
- Still open:
  making the repository public,
  which needs the owner's leave,
  and the day-of-posting recheck of the tracker.

Verdict:
the six constraints hold,
and the evidence is complete apart from the repository's visibility.
Filing carries risk for the poster.
The largest is that the draft makes the empty file by hand,
the only natural cause observed is this host's AppArmor denial,
and `CONTRIBUTING.md` asks a reporter to show the issue is "not something else on your side";
the draft answers with the source trace and the clean-runner reproduction,
but a maintainer can still call the cause local.
The issue and the pull request also carry the owner's GitHub account,
and the account's apparmor.d reports from 2026-11-26 are still unanswered.
Whether to file is the owner's decision.
If filed,
the pull request goes with the issue,
as `CONTRIBUTING.md` asks for nothing first.

Issue title:
`SQLite resume storage: a torrents.db without tables stops every start and skips the BT_backup import`.

~~~md
## qBittorrent & operating system versions

qBittorrent: 5.3.1 (Arch Linux package 5.3.1-1), also master at 8791497b4d
Operating system: CachyOS (Arch Linux based), Linux 7.3.6
Qt: 6.12.1
libtorrent-rasterbar: 2.1.3

## What is the problem?

With the resume data storage set to "SQLite database (experimental)", a `torrents.db` that holds no tables stops every start with "qBittorrent has encountered an unrecoverable error. no such table: torrents Unable to execute statement", and the file keeps its state, so no later start gets past it. A failed first creation leaves such a file: SQLite [creates the file when it opens it][sqliteopen], so a failure before the first write leaves 0 bytes, and [database creation][create] switches the file to WAL mode before it creates the tables, so a failure between the two leaves one page that holds only that setting. On the reporter's machine the first lock was refused by a security profile, and the start left 0 bytes behind.

The storage chooses between creating the schema and upgrading it by whether the file exists ([constructor][need]). Such a file exists, so it takes the upgrade path, reads the database as schema version 1 because there is no `download_path` column, and the version 1 step alters a `torrents` table that is not there ([upgrade][upd]). The same existence test decides whether session start imports `BT_backup` ([session setup][ses]), so the import is skipped as well, and a start with "Fastresume files" selected fails the same way, because it opens the file to import from it.

## Steps to reproduce

1. Quit qBittorrent and set Tools > Options > Advanced > "Resume data storage type" to "SQLite database (experimental)" (or `Session\ResumeDataStorageType=SQLite` under `[BitTorrent]` in `qBittorrent.conf`).
2. Make `torrents.db` in the data folder an empty file, as a failed first creation leaves it (on Linux: `: > ~/.local/share/qBittorrent/torrents.db`), or a one-page file with `sqlite3 torrents.db 'PRAGMA journal_mode=WAL;'`.
3. Start qBittorrent. It reports the unrecoverable error above and exits, and `torrents.db` is unchanged.
4. For the import: with "Fastresume files" selected, add a torrent and quit, so `BT_backup` holds it; switch to SQLite and make `torrents.db` empty as in step 2; start. The same error, and the torrent is not imported. Without that file, the same switch imports it.

[This workflow][repo] runs these steps with `qbittorrent-nox` on a clean runner, for Arch's 5.3.1 package and for master, next to controls without the file ([run 1][run1], [run 2][run2]).

## Additional context

[The patch][patch] makes the storage constructor decide by the schema: it creates the schema whenever the `torrents` table is missing, whatever the file holds, and reports that through a new `isNewlyCreated()`, which session setup then uses to import `BT_backup`. With it, the same workflow starts from an empty and from a WAL-only file, imports `BT_backup`, and starts with "Fastresume files" selected. It also builds `qbittorrent-nox` with `-Werror -DQT_FORCE_ASSERTS -D_FORTIFY_SOURCE=3 -D_GLIBCXX_ASSERTIONS`. A pull request with it follows this issue.

This report was prepared with an AI assistant; the commands and results above were run on the reporter's machine and in the linked workflow.

## Log(s) & preferences file(s)

```text
WebUI will be started shortly after internal preparations. Please wait...
qBittorrent has encountered an unrecoverable error.
no such table: torrents Unable to execute statement
```

Preferences: only `Session\ResumeDataStorageType=SQLite` and the accepted legal notice; the rest are defaults.

[sqliteopen]: https://github.com/sqlite/sqlite/blob/57520227c95396ce39ba6ecaac8d475b78dd3964/src/os_unix.c#L6670
[create]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L424-L439
[need]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L261-L276
[upd]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L527-L539
[ses]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/sessionimpl.cpp#L1477-L1491
[repo]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction
[run1]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/actions/runs/47642037231
[run2]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/actions/runs/47642082593
[patch]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/blob/ab9f93691d9f17a796fc8cf27d7edc88a0a0a5b5/resume-database-is-created-when-its-schema-is-missing.patch
~~~

## Filed (2026-12-06T06:41:17-05:00)

On the owner's choice,
the reproduction repository was made public at 2026-12-06T06:40:04-05:00;
the repository page and run 47642037231 then returned HTTP 200 to an anonymous `curl`,
and its four links in the draft were opened in `agent-browser` and landed on their quoted text.
Same-day checks before posting:
`master` was still `8791497b4d`,
the patch applied to it,
and the six searches in "Upstream filing decision" found no new report.

The draft went out under the owner's account as [issue #25496][i25496] at 2026-12-06T06:41:17-05:00.
The fix went to the fork `Aquaticat/qBittorrent` (created that day),
branch `fix-empty-resume-database`,
as one commit `7b40a029b2` on top of `8791497b4d`,
authored as `Aquaticat` with the account's noreply address,
subject `Create resume database when its schema is missing` and `Closes #25496.` in its body.
[Pull request #25497][pr25497] opened at 2026-12-06T06:42:22-05:00;
GitHub lists it as closing #25496 and mergeable,
and its six CI workflows wait at `action_required` for a maintainer to approve a first-time contributor's runs.
The clone it was made in had its `origin` push address set to `DISABLED`,
so only the fork received a push.

The risk stays the owner's:
both posts carry the owner's GitHub account.
What happens next is the maintainers' call;
follow-ups are the owner's decision.

[qmain]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/app/main.cpp#L114-L117
[sqliteopen]: https://github.com/sqlite/sqlite/blob/57520227c95396ce39ba6ecaac8d475b78dd3964/src/os_unix.c#L6670
[create]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L424-L439
[need]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L261-L276
[upd]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L529-L539
[ses]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/sessionimpl.cpp#L1477-L1491
[need531]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/dbresumedatastorage.cpp#L261-L276
[repo]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction
[run1]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/actions/runs/47642037231
[run2]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/actions/runs/47642082593
[patch]: https://github.com/Aquaticat/qbittorrent-empty-torrents-db-reproduction/blob/ab9f93691d9f17a796fc8cf27d7edc88a0a0a5b5/resume-database-is-created-when-its-schema-is-missing.patch
[patchdoc]: qbittorrent-empty-torrents-db-stops-every-start-and-skips-the-bt-backup-import.patch
[i23362]: https://github.com/qbittorrent/qBittorrent/issues/23362
[i17882]: https://github.com/qbittorrent/qBittorrent/issues/17882
[pr18612]: https://github.com/qbittorrent/qBittorrent/pull/18612
[contrib]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/CONTRIBUTING.md?plain=1#L55-L57
[form]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/.github/ISSUE_TEMPLATE/bug_report.yml#L8-L26
[stale]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/.github/workflows/stale_bot.yaml#L21-L24
[i25496]: https://github.com/qbittorrent/qBittorrent/issues/25496
[pr25497]: https://github.com/qbittorrent/qBittorrent/pull/25497

Every link outside the draft and inside it was opened in `agent-browser` on 2026-12-06 and landed on its quoted text
(page text checked for the quote,
line anchors kept,
and each line range checked against the raw file at the same commit),
except the links into the reproduction repository,
which is private:
`gh api` confirmed its files at `ab9f93691d` and the runs.
`lint:monochromatic-lint` on `# <title>` plus the draft body reports only `markdown/semantic-line-breaks`,
which the one-paragraph-per-line form GitHub needs produces;
it reports no heading finding.
