# apparmor.d `qbittorrent` denies SQLite's file locks and the RSS feed list's atomic save

Diagnosis recorded on `2026-12-06T04:44:00-05:00`.
The local workaround is applied on this host;
the reproduction repository is public;
nothing was posted upstream.
This record is unapproved.

## Symptom

qBittorrent 5.3.1 with its resume data storage set to SQLite
(`Session\ResumeDataStorageType=SQLite` in `qBittorrent.conf`,
shown on the Advanced page of qBittorrent's options as `SQLite database (experimental)`)
stopped at every start while apparmor.d's `qbittorrent` profile enforced.
The dialog said:

```text
An unrecoverable error occurred.
database is locked Unable to execute statement.
```

The first such start at 2026-12-06T04:09:42-05:00 also logged
in `~/.local/share/qBittorrent/logs/qbittorrent.log`:

```text
(W) 2026-12-06T04:09:47 - Couldn't enable Write-Ahead Logging (WAL) journaling mode. Error: database is locked Unable to execute statement.
```

It left a 0-byte `torrents.db`.
The two later starts,
at 04:10:23 and 04:12:08,
showed the same dialog without the WAL line.
A fourth start in the log,
at 04:13:26,
was this investigation's own `qbittorrent --version`.

Separately,
every start that got past the database
(2026-11-26T01:41:33-05:00 with the default storage,
and 2026-12-06T04:19:30-05:00 with only the lock fixed)
logged:

```text
(W) 2026-12-06T04:19:30 - Couldn't save RSS session configuration. File: "/home/<user>/.config/qBittorrent/rss/feeds.json". Error: "Permission denied"
```

The audit log (`/var/log/audit/audit.log`) held one denial shape for each symptom:

```text
apparmor="DENIED" operation="file_lock" class="file" profile="qbittorrent" name="/home/<user>/.local/share/qBittorrent/torrents.db" comm="qbittorrent" requested_mask="k" denied_mask="k"
apparmor="DENIED" operation="link" class="file" info="target restricted" error=-13 profile="qbittorrent" name="/home/<user>/.config/qBittorrent/rss/feeds.json" requested_mask="l" denied_mask="l" target="/home/<user>/.config/qBittorrent/rss/#<number>"
```

The three failed starts logged 481 `file_lock` denials,
with growing gaps between attempts:
121 over 10 seconds from the 04:09:42 start,
180 over 16 seconds from 04:10:23
and 180 over 15 seconds from 04:12:08
(grouped by process ID).
They also logged denials for the PulseAudio runtime folder,
`/etc/pulse/client.conf`,
`/dev/shm/`,
the canberra event-sound cache and the Ocean sound theme:
the error dialog's sound,
not part of either bug.

## Root cause

### The data folder rule has no `k`

The profile grants qBittorrent's data folder `rwl`,
and the configuration folder `rwlk`.
[Profile lines 59 to 62][prof]

```text
# apparmor.d/profiles-m-r/qbittorrent:59-62 (apparmor.d main b1512d3f62)
  owner @{user_config_dirs}/qBittorrent/** rwlk -> @{user_config_dirs}/qBittorrent/#@{int},

  owner @{user_share_dirs}/{,data/}qBittorrent/ rw,
  owner @{user_share_dirs}/{,data/}qBittorrent/** rwl -> @{user_share_dirs}/{,data/}qBittorrent/**/#@{int},
```

Both rules go back to the profile's first commit in this repository,
[`244b2c88`][hist] (2020-09-12),
where the data folder rule read `owner @{HOME}/.local/share/data/qBittorrent/** rwl`
and the configuration rule `rwkl` with a top-level link target.
[`7f38dd25`][move] (2023-12-01) moved both and switched them to the `@{user_*_dirs}` variables,
and `ed6866d3` (2026-07-26) reordered `rwkl` to `rwlk`.
The data folder rule has never had `k`,
and no commit message gives a reason.

qBittorrent keeps `torrents.db` in that data folder.
[Session setup][qsel]

```cpp
// src/base/bittorrent/sessionimpl.cpp:1468-1476 (qBittorrent release-5.3.1)
    const Path dbPath = specialFolderLocation(SpecialFolder::Data) / Path(u"torrents.db"_s);
    const bool dbStorageExists = dbPath.exists();
    ...
    if (context->currentStorageType == ResumeDataStorageType::SQLite)
    {
        m_resumeDataStorage = new DBResumeDataStorage(dbPath, this);
```

SQLite locks its database with `fcntl`.
Creating the file needs only `w`,
so the empty `torrents.db` appeared,
and each lock then returned `EACCES`
(the audit records show `syscall=72`,
which is `fcntl`,
and `exit=-13`).
SQLite reports `EACCES` from a lock call as `SQLITE_BUSY`,
because NFS uses it for a held lock.
[SQLite 3.54.1 source][sqlite]

```c
// src/os_unix.c:1029-1038 (SQLite version-3.54.1)
  switch (posixError) {
  case EACCES:
  case EAGAIN:
  case ETIMEDOUT:
  case EBUSY:
  case EINTR:
  case ENOLCK:
    /* random NFS retry error, unless during file system support
     * introspection, in which it actually means what it says */
    return SQLITE_BUSY;
```

So the message reads `database is locked`,
though no other process held a lock and the kernel said permission denied.
qBittorrent logs the failed switch to WAL mode as a warning
and throws on the next statement,
the transaction start.
[Database creation][qcreate]

```cpp
// src/base/bittorrent/dbresumedatastorage.cpp:424-439 (qBittorrent release-5.3.1)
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

The thrown error reaches the dialog.
[Error dialog][qmain]

```cpp
// src/app/main.cpp:114-117 (qBittorrent release-5.3.1)
            QMessageBox msgBox;
            msgBox.setIcon(QMessageBox::Critical);
            msgBox.setText(QCoreApplication::translate("Main", "An unrecoverable error occurred."));
            msgBox.setInformativeText(message);
```

SQLite storage is not qBittorrent's default:
[`ResumeDataStorageType::Legacy`][qdefault],
one `.fastresume` file per torrent,
needs no lock,
and the settings dialog labels the SQLite choice [experimental][qadv].
On this host the setting changed at 2026-11-26T02:27:20-05:00
(the `Options saved.` log line and the hourly ZFS snapshots of `qBittorrent.conf`),
and the first restart after it was the 04:09:42 one.

### The empty file left behind breaks the next start too

Reproduced since in a container,
with the fix prototyped
(`doc/troubleshooting/qbittorrent-empty-torrents-db-stops-every-start-and-skips-the-bt-backup-import.md`):
once `torrents.db` exists,
the constructor skips creation,
reads the empty database as schema version 1 because it lacks the `download_path` column,
and upgrades it.
[Constructor][qctor]

```cpp
// src/base/bittorrent/dbresumedatastorage.cpp:261-276 (qBittorrent release-5.3.1)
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

The upgrade from version 1 alters a `torrents` table that an empty file does not have,
and throws.
[Upgrade][qupdate]

```cpp
// src/base/bittorrent/dbresumedatastorage.cpp:529-539 (qBittorrent release-5.3.1)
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

The existing file also stops the one-time import of `BT_backup`,
which runs only when `dbStorageExists` was false
(lines 1478 to 1482 of [session setup][qsel]).
The two later starts logged no WAL warning,
which fits this branch:
they never called `createDB`.
qBittorrent's `master` still decides on `!dbPath.exists()` alone
(the [constructor at `master`][qctormaster] as checked on 2026-12-06),
and searches of its tracker for `torrents.db`,
`database is locked` and `SQLite resume` on 2026-12-06 found no report of the empty-file case.
So the empty file has to go before the next start,
lock rule or not.

### The configuration folder rule limits link targets to its top level

The configuration rule quoted in the first subsection names one link target shape,
`@{user_config_dirs}/qBittorrent/#@{int}`.
qBittorrent saves its RSS feed list through `AsyncFileStorage`,
whose failure signal is the logged warning.
[RSS session][qrss]

```cpp
// src/base/rss/rss_session.cpp:78-81 (qBittorrent release-5.3.1)
    connect(m_confFileStorage, &AsyncFileStorage::failed, this, [](const Path &fileName, const QString &errorString)
    {
        LogMsg(tr("Couldn't save RSS session configuration. File: \"%1\". Error: \"%2\"")
               .arg(fileName.toString(), errorString), Log::WARNING);
```

The storage writes each file with `QSaveFile`.
[File save][qio]

```cpp
// src/base/utils/io.cpp:135-137 (qBittorrent release-5.3.1)
    QSaveFile file {path.data()};
    if (!file.open(QIODevice::WriteOnly) || (file.write(data) != data.size()) || !file.flush() || !file.commit())
        return nonstd::make_unexpected(file.errorString());
```

On Linux,
Qt opens the temporary file with `O_TMPFILE`,
so it has no name until commit.
[Unnamed file][qttmp]

```cpp
// src/corelib/io/qtemporaryfile.cpp:256-257 (Qt v6.12.1)
    file = QT_OPEN(p, O_TMPFILE | QT_OPEN_RDWR | QT_OPEN_LARGEFILE,
            static_cast<mode_t>(mode));
```

`QSaveFile::commit` gives it a name with `linkat`:
straight to the final name,
or,
when that name exists,
to a temporary name that is then renamed over it.
[Materialization][qtlink]

```cpp
// src/corelib/io/qtemporaryfile.cpp:440-442 and 471-479 (Qt v6.12.1)
    const QByteArray src = "/proc/self/fd/" + QByteArray::number(d->fd);
    auto materializeAt = [=](const QFileSystemEntry &dst) {
        return ::linkat(AT_FDCWD, src, AT_FDCWD, dst.nativeFilePath(), AT_SYMLINK_FOLLOW) == 0;
    ...
        // Use linkat to materialize the file
        QFileSystemEntry dst(newName);
        if (materializeAt(dst))
            return success(dst);

        if (errno == EEXIST && mode == Overwrite) {
            // retry by first creating a temporary file in the right dir
            if (!materializeAsTemplate(templateName))
```

AppArmor names the unnamed file `#<inode number>` in its folder,
so the link's target is `rss/#<number>`,
one folder below the only allowed target,
and the link fails with `info="target restricted"`,
as the denial in "Symptom" shows.
The runs here covered only the first path,
a save with no `feeds.json` present;
the second path,
a link to a temporary name and a rename,
has the same target and was not exercised.

### An earlier record overstated the RSS timeline

The first version of this record,
in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
said the RSS save failed at every start since 2026-11-26.
Only the two starts that got past the database reached it;
the four failed starts in between stopped earlier.

## Verification

Versions:
`qbittorrent` 5.3.1-1 (tag `release-5.3.1` at commit `f3cfbccd42`),
`apparmor` 4.1.8-2.1,
`apparmor.d-git` v0.4916.0.r38.g4c4fec7-1
(upstream `4c4fec70fc`;
the `qbittorrent` profile is unchanged from release `v0.4916.0` to `main` `b1512d3f62`,
per the GitHub compare of each pair),
`sqlite` 3.54.1-2,
`qt6-base` 6.12.1-1,
kernel 7.3.6-3-cachyos,
`/home` on ZFS.

### Harness

Two test copies of the installed profile,
loaded under names with no attachment,
differ only in the two rules the patch changes;
both add the same harness lines so the probe programs can run.
The probes run outside any profile first,
as a control.

```sh
# Working directory: a scratch folder holding the two test profiles and nothing else
# qbittorrent-stock-probe: /etc/apparmor.d/qbittorrent renamed, attachment and local includes removed, plus:
#   /usr/bin/sqlite3 mr,
#   include <abstractions/python>
#   @{python_path} mr,
# qbittorrent-patched-probe: the same, with the patch in "Upstream filing decision" applied.
sudo apparmor_parser --replace --skip-cache qbittorrent-stock-probe qbittorrent-patched-probe

for profile in qbittorrent-stock-probe qbittorrent-patched-probe; do
  aa-exec --profile "$profile" -- sqlite3 ~/.local/share/qBittorrent/"lock-probe-$profile.db" \
    'PRAGMA journal_mode=WAL;' 'CREATE TABLE t(x);'; echo "exit=$?"
  aa-exec --profile "$profile" -- python3 -I -c '
import os, sys
fd = os.open(sys.argv[1], os.O_TMPFILE | os.O_WRONLY, 0o600)
os.link(f"/proc/self/fd/{fd}", os.path.join(sys.argv[1], sys.argv[2]))
print("link ok")' ~/.config/qBittorrent/rss "link-probe-$profile.json"; echo "exit=$?"
done

sudo apparmor_parser --remove qbittorrent-stock-probe qbittorrent-patched-probe
```

The [reproduction repository][repo] runs the same two probes on a clean Ubuntu 26.04 runner
against apparmor.d built at `b1512d3f62`,
once with the stock `qbittorrent` profile and once with the patch.

### Fails

Lock variant,
SQLite under the stock profile:

- Test copy on this host:
  `Parse error in 2nd command line argument: database is locked (5)`,
  `exit=1`,
  one `file_lock` denial,
  and a 0-byte database file left behind,
  the same shape as qBittorrent's failed start.
- Reproduction runs [47634193777][run1] and [47634231080][run2]:
  `Error: in prepare, database is locked (5)`,
  exit code 5,
  on the step `Expected behaviour, SQLite creates torrents.db in WAL mode under qbittorrent`.
- qBittorrent itself under the stock profile:
  the dialog in "Symptom".

Link variant,
the `O_TMPFILE` link into `rss/` under the stock profile:

- Test copy on this host:
  `[Errno 13] Permission denied: '/proc/self/fd/3' -> '/home/<user>/.config/qBittorrent/rss/link-probe-stock.json'`,
  `exit=1`,
  one `link` denial with `target=".../rss/#<number>"`.
- Both reproduction runs:
  `link failed: [Errno 13] Permission denied: '/proc/self/fd/3' -> '/home/runner/.config/qBittorrent/rss/feeds.json'`,
  exit code 1.
- qBittorrent itself:
  the `Couldn't save RSS session configuration` line in "Symptom".

### Works

- Both probes outside any profile,
  on this host and on the runners:
  `wal` and `link ok` (`linked control.json` on the runners).
- Both probes under `qbittorrent-patched-probe`:
  `wal`,
  `link ok`,
  `exit=0`,
  no denial.
- The patched job of both reproduction runs:
  the patch applied cleanly,
  `qbittorrent` enforced,
  and both asserting steps passed (`linked feeds.json`).
- qBittorrent 5.3.1 started with `aa-exec --profile qbittorrent-patched-probe` and `QT_QPA_PLATFORM=offscreen`
  at 2026-12-06T04:32:12-05:00 and again at 04:32:46,
  the second time with the empty `rss/feeds.json` moved aside:
  it ran as `qbittorrent-patched-probe (enforce)`,
  opened `torrents.db`,
  recreated `feeds.json` with the same content,
  logged no warning,
  met no denial,
  and exited through its SIGTERM handler with `Saving resume data completed.`
- The local rules in "Verified workarounds",
  with the empty `torrents.db` removed:
  a desktop start at 04:19:30 created `torrents.db` in WAL mode
  (`meta` version 10,
  tables `meta` and `torrents`),
  and a start at 04:21:21 wrote `feeds.json`;
  `PRAGMA integrity_check` then returned `ok`.

Not exercised:
a torrent saved into the SQLite store and loaded again after a restart,
an RSS feed with entries,
and the `data/` variant of the data folder path.

## Verified workarounds

### Local rules, and removing the empty database

```text
# /etc/apparmor.d/local/qbittorrent
owner @{user_share_dirs}/{,data/}qBittorrent/torrents.db{,-shm} k,
owner @{user_config_dirs}/qBittorrent/** l -> @{user_config_dirs}/qBittorrent/**/#@{int},
```

Load with `sudo apparmor_parser --replace /etc/apparmor.d/qbittorrent`,
then,
with qBittorrent stopped and `torrents.db` still 0 bytes,
remove that file so the next start creates it.
`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md` logs these two rules with their deployment;
the live file adds a comment block that points there.
Tradeoffs:
the lock grant names only the database and its WAL shared-memory file
(`torrents.db-shm` had no measured denial;
SQLite locks it in WAL mode,
and no run reached WAL mode before the rule),
so any other SQLite file qBittorrent might add there stays unlockable;
the link grant reaches only `#<number>` temporary names inside qBittorrent's own configuration folder.
No package owns `local/qbittorrent`,
so package updates leave it in place,
and it must be kept in step if upstream renames the folders.

### The default storage

Setting `Resume data storage type` on the Advanced page back to `Fastresume files` avoids SQLite's locks,
with one condition found by reading:
a start in that mode with a `torrents.db` present imports it through the SQLite code first
([session setup][qlegacy]),
which needs the lock,
and deletes it afterwards ([`endStartup`][qend]).
So remove an empty `torrents.db` first,
or keep the lock rule until one start has imported a real one.
qBittorrent's own log shows no storage error for its run of 2026-11-26 to 2026-11-29,
which used this mode under the same enforced profile;
the audit log no longer reaches back that far
(its oldest rotated file begins on 2026-12-04),
and this mode was not run after the incident.
Tradeoffs:
it gives up the SQLite store,
and it does nothing for the RSS save.
For this host's download-and-delete use it also leaves behind an open SQLite-store report:
[#25424][q25424] says the file keeps growing and keeps deleted torrents' names,
trackers and paths in free pages,
and a maintainer [answered][q25424c] that the store "could indeed" be improved there and that pull requests are welcome.

## What does not work

- Looking for another process that holds the lock:
  none existed;
  `database is locked` here is SQLite's reading of `EACCES`.
- Restarting qBittorrent:
  each start meets the same denial,
  and from the second start the empty file sends it down the upgrade path.
- Quieting the sound denials:
  they come only with the error dialog and leave both bugs as they are.

## Upstream filing decision

Target:
`roddhjav/apparmor.d`.
No `.out-of-scope/` entry covers apparmor.d,
AppArmor or qBittorrent.

Searches on 2026-12-06:
`gh search issues --include-prs` for `qbittorrent`,
`torrents.db`,
`database is locked`,
`sqlite lock` and `feeds.json`.
Only `qbittorrent` returned hits:
open [pull request #1308][pr1308],
open draft #1228 (file dialogs and printing),
closed #1185 (Fedora support),
and closed issues #464,
#610,
#630 and #631,
none about locks,
SQLite or RSS.

Work in progress:
#1308 (`Set of fixes: firefox, qbittorrent and pacman`,
updated 2026-12-02) is the only open pull request that touches the profile;
its `qbittorrent` hunks change the search-engine `python` child profile and remove a signal rule,
and leave lines 59 and 62 alone.
The file's last commit is `b0972ddcda` (2026-08-22,
abstraction renames).
No branch or comment claims this fix.

### Is it really upstream's fault?

Yes:
the shipped rules stop a qBittorrent setting and its RSS feature on every system that enforces them,
and the error text is SQLite's reading of the denial,
not a qBittorrent defect.

### Can upstream fix it?

Yes;
the patch changes two rules.

### Are they supporting this use case?

Yes:
they ship the profile with explicit rules for both folders,
and their project rules say
"A profile **should not break a normal usage of the confined software**".
[Project rules][rules]

### Would the repo welcome our contribution?

`docs/report.md` asks for "an issue on Github" with a paste of `aa-log -R`.
[Report docs][report]
`docs/development/index.md` says "All contributions are welcome no matter how small"
and describes forking and opening a pull request.
[Development docs][devdocs]
There are no issue or pull request templates (`.github` holds `FUNDING.yml` and `workflows`),
and `docs/` has no rule on AI-assisted reports;
no ban was found.

### Will they likely fix it?

Likely:
the owner commented on issues and pull requests as recently as 2026-12-01
and merged a contributor's profile fixes on 2026-11-28.
Our own issue #1328 and pull request #1329 of 2026-11-26 have no maintainer reply yet,
which is silence,
not a refusal.

### Have we prototyped a minimal fix compatible with their architecture?

Yes;
see "Verification".
The patch is against `main` `b1512d3f62`;
the host's parser lacks `abi/5.0`,
so on this host it was compiled into test copies of the installed abi 4.0 build,
while the reproduction workflow applies it to the upstream file with `git apply`.

```diff
--- a/apparmor.d/profiles-m-r/qbittorrent
+++ b/apparmor.d/profiles-m-r/qbittorrent
@@ -56,10 +56,10 @@
   owner @{user_cache_dirs}/qBittorrent/{,**} rw,

   owner @{user_config_dirs}/qBittorrent/ rw,
-  owner @{user_config_dirs}/qBittorrent/** rwlk -> @{user_config_dirs}/qBittorrent/#@{int},
+  owner @{user_config_dirs}/qBittorrent/** rwlk -> @{user_config_dirs}/qBittorrent/{,**/}#@{int},

   owner @{user_share_dirs}/{,data/}qBittorrent/ rw,
-  owner @{user_share_dirs}/{,data/}qBittorrent/** rwl -> @{user_share_dirs}/{,data/}qBittorrent/**/#@{int},
+  owner @{user_share_dirs}/{,data/}qBittorrent/** rwlk -> @{user_share_dirs}/{,data/}qBittorrent/**/#@{int},
   owner @{user_share_dirs}/data/ rw,

   owner @{user_torrents_dirs}/ r,
```

This repository's commit hook strips the space from blank context lines,
so this copy applies with GNU `patch --strip=1`;
`git apply` needs [the copy in the reproduction repository][patch].
The upstream fix grants `k` to the whole data folder,
as the configuration folder rule already does,
where the local workaround names only `torrents.db`;
the project's "only what is explicitly required" rule could argue for the narrower form,
and the draft leaves that choice to the maintainer.

### Readiness on 2026-12-06

- Release lines:
  apparmor.d ships rolling releases from `main`;
  the profile is the same at the installed `4c4fec7`,
  at the latest release `v0.4916.0` and at `main` `b1512d3f62`,
  and the bug reproduced on the installed build here and on `main` in the runner.
- Prior art:
  the rule history back to `244b2c88` and #1308 are read;
  no maintainer decision against `k` exists.
- Intake:
  no templates;
  `docs/report.md` wants an `aa-log -R` paste on a paste site,
  which the draft replaces with trimmed audit lines and the public workflow logs.
  Labels on the tracker:
  `bug`,
  `enhancement` and the usual set;
  no field needs an answer only the poster has.
- Automation:
  `.github/workflows/main.yml` lints and builds on pushes and pull requests;
  no triage bot,
  auto-close or trust-list workflow;
  pull request #1329 got an automatic Copilot review attempt.
- Trust systems:
  no `VOUCHED` or similar file and no trust workflow at `b1512d3f62`.
- Reproduction:
  [the repository][repo],
  created private in the owner's account on 2026-12-06,
  author `Aquaticat` with the account's noreply address;
  runs [47634193777][run1] (push) and [47634231080][run2] (manual) on its final commit failed only on the stock job's two asserting steps,
  for the reasons in "Fails",
  and passed the patched job.
  The first run,
  47634023839,
  on the previous commit,
  failed the same way but printed Ubuntu's Python error hook noise,
  which the final commit replaces with one line;
  a manual run of that commit was cancelled.
  On the owner's choice it was made public at 2026-12-06T05:03:02-05:00;
  the repository page and run 47634193777 then returned HTTP 200 to an anonymous `curl`.
- Still open:
  the day-of-posting recheck of the tracker.

Verdict:
every item the agent can close is closed,
and the evidence supports a report.
Filing carries risk for the poster:
the issue,
the pull request and the reproduction repository all carry the owner's GitHub account,
our earlier report from that account (#1328) still has no reply,
and a second AI-assisted filing from the same account could read as volume.
Whether to file is the owner's decision.
If filed,
the patch goes as a pull request together with the issue,
since the contribution docs ask for nothing first.
On 2026-12-06 the owner chose not to file for now;
the draft stays here,
and a later filing reruns the duplicate,
work-in-progress and trust-system searches on its day.

Issue title:
`qbittorrent: SQLite resume storage cannot lock torrents.db, and saving rss/feeds.json is denied`.
Label:
`bug`.

~~~md
With qBittorrent's resume data storage set to "SQLite database (experimental)", qBittorrent 5.3.1 under the enforced `qbittorrent` profile stops at every start with "An unrecoverable error occurred." and "database is locked Unable to execute statement.", and it never manages to save its RSS feed list.

## Cause

The profile grants qBittorrent's data folder [`rwl` without `k`][share], next to a configuration folder rule with [`rwlk`][config], and the data folder rule has had `rwl` since [the profile's first commit in the repository][hist]. qBittorrent keeps `torrents.db` in the data folder ([session setup][qsel]), so every `fcntl` lock SQLite takes on it fails with `EACCES`, which SQLite [reports as `SQLITE_BUSY`][sqlite], "database is locked". qBittorrent's [database creation][qcreate] then throws, and the app [shows that as an unrecoverable error][qmain].

The configuration folder rule allows link targets only [directly inside `qBittorrent/`][config]. qBittorrent saves `rss/feeds.json` with `QSaveFile`, which on Linux [opens an unnamed `O_TMPFILE` file][qttmp] and on commit [links it into place with `linkat`][qtlink]. AppArmor names that file `rss/#<number>`, one folder below the allowed target, so the link is denied with `info="target restricted"` and qBittorrent logs "Couldn't save RSS session configuration ... Permission denied".

## Logs

One line of each kind from `aa-log -R qbittorrent`, with the home folder masked:

```text
apparmor="DENIED" operation="file_lock" class="file" profile="qbittorrent" name="/home/<user>/.local/share/qBittorrent/torrents.db"  comm="qbittorrent" requested_mask="k" denied_mask="k" fsuid=1000 ouid=1000
apparmor="DENIED" operation="link" class="file" info="target restricted" error=-13 profile="qbittorrent" name="/home/<user>/.config/qBittorrent/rss/feeds.json"  comm="RSS::Session m_" requested_mask="l" denied_mask="l" fsuid=1000 ouid=1000 target="/home/<user>/.config/qBittorrent/rss/#3984150"
```

## Reproduction

[This workflow][repo] builds apparmor.d at [`b1512d3`][commit] on a clean Ubuntu 26.04 runner with [`just build`][jbuild] and [`prebuild`][jprebuild], installs only `qbittorrent` with [`just local`][jlocal], puts it in enforce mode and adds [three harness lines][harness] so `sqlite3` and `python3` can run under it. It then runs `sqlite3 torrents.db 'PRAGMA journal_mode=WAL;' 'CREATE TABLE t(x);'` in `~/.local/share/qBittorrent`, and a Python program that opens an `O_TMPFILE` file in `~/.config/qBittorrent/rss` and links it to `feeds.json`. Both work outside the profile and fail under it, with `database is locked (5)` and `Permission denied` ([run 1][run1], [run 2][run2]).

## Proposed fix

The [patch][patch] changes two rules in [`apparmor.d/profiles-m-r/qbittorrent`][file]:

- `rwl` becomes `rwlk` on the data folder rule, as the configuration folder rule already has;
- the configuration folder's link target becomes `@{user_config_dirs}/qBittorrent/{,**/}#@{int}`, so atomic saves in its subfolders work.

The same workflow applies the patch, and both probes then pass. On Arch-based CachyOS (AppArmor 4.1.8, apparmor.d built from `4c4fec7`, whose `qbittorrent` profile matches `b1512d3`), qBittorrent 5.3.1 under a copy of the profile with the patch opened `torrents.db` in WAL mode and recreated `rss/feeds.json`, with no denial. A narrower lock rule naming only `torrents.db{,-shm}` also works, if you prefer it.

This report was prepared with an AI assistant; the commands and results above were run on the reporter's machine and in the linked workflow.

[share]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/apparmor.d/profiles-m-r/qbittorrent#L62
[config]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/apparmor.d/profiles-m-r/qbittorrent#L59
[hist]: https://github.com/roddhjav/apparmor.d/blob/244b2c88a2ccdc631c4034579809b1ccd05147ab/apparmor.d/qbittorrent#L46-L49
[qsel]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/sessionimpl.cpp#L1468-L1476
[sqlite]: https://github.com/sqlite/sqlite/blob/57520227c95396ce39ba6ecaac8d475b78dd3964/src/os_unix.c#L1029-L1038
[qcreate]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/dbresumedatastorage.cpp#L424-L439
[qmain]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/app/main.cpp#L114-L117
[repo]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction
[commit]: https://github.com/roddhjav/apparmor.d/commit/b1512d3f62af608e67144fc225c7e1eaa6597bc8
[jbuild]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/Justfile#L88-L94
[jprebuild]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/Justfile#L101-L104
[jlocal]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/Justfile#L180-L203
[harness]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction/blob/2591cb67881ee9972e25add17895dab7aa1f7601/harness-local-qbittorrent
[run1]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction/actions/runs/47634193777
[run2]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction/actions/runs/47634231080
[patch]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction/blob/2591cb67881ee9972e25add17895dab7aa1f7601/qbittorrent-sqlite-lock-and-rss-link.patch
[file]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/apparmor.d/profiles-m-r/qbittorrent
[qttmp]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L256-L257
[qtlink]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L434-L483
~~~

Pull request title:
`fix(profile): qbittorrent: allow SQLite locks in the data folder and atomic saves in config subfolders`,
one commit with the patch,
body `Closes #<issue>.` plus the "Proposed fix" section.

[prof]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/apparmor.d/profiles-m-r/qbittorrent#L59-L62
[move]: https://github.com/roddhjav/apparmor.d/commit/7f38dd255e89851cd657b028268dc4c6fcbf4e7f
[hist]: https://github.com/roddhjav/apparmor.d/blob/244b2c88a2ccdc631c4034579809b1ccd05147ab/apparmor.d/qbittorrent#L46-L49
[qsel]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/sessionimpl.cpp#L1468-L1483
[sqlite]: https://github.com/sqlite/sqlite/blob/57520227c95396ce39ba6ecaac8d475b78dd3964/src/os_unix.c#L1029-L1038
[qcreate]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/dbresumedatastorage.cpp#L424-L439
[qmain]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/app/main.cpp#L114-L117
[qdefault]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/sessionimpl.cpp#L631
[qadv]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/gui/advancedsettings.cpp#L526
[qctor]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/dbresumedatastorage.cpp#L261-L276
[qupdate]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/dbresumedatastorage.cpp#L529-L539
[qrss]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/rss/rss_session.cpp#L78-L81
[qio]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/utils/io.cpp#L135-L137
[qttmp]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L256-L257
[qtlink]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L434-L483
[qlegacy]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/sessionimpl.cpp#L1484-L1491
[qend]: https://github.com/qbittorrent/qBittorrent/blob/f3cfbccd42dc07e7aa174b525f6d6dfd2d0595a0/src/base/bittorrent/sessionimpl.cpp#L1745-L1761
[qctormaster]: https://github.com/qbittorrent/qBittorrent/blob/8791497b4d60b705838c8c3dfc696a6ce0768dcf/src/base/bittorrent/dbresumedatastorage.cpp#L261-L270
[q25424]: https://github.com/qbittorrent/qBittorrent/issues/25424
[q25424c]: https://github.com/qbittorrent/qBittorrent/issues/25424#issuecomment-7235122079
[repo]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction
[run1]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction/actions/runs/47634193777
[run2]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction/actions/runs/47634231080
[patch]: https://github.com/Aquaticat/apparmor-d-qbittorrent-sqlite-lock-and-rss-link-reproduction/blob/2591cb67881ee9972e25add17895dab7aa1f7601/qbittorrent-sqlite-lock-and-rss-link.patch
[pr1308]: https://github.com/roddhjav/apparmor.d/pull/1308
[rules]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/docs/development/index.md?plain=1#L48-L52
[report]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/docs/report.md?plain=1#L9-L12
[devdocs]: https://github.com/roddhjav/apparmor.d/blob/b1512d3f62af608e67144fc225c7e1eaa6597bc8/docs/development/index.md?plain=1#L5

Every link outside the draft and inside it was opened in `agent-browser` on 2026-12-06 and landed on its quoted text
(page text checked for the quote,
line anchors kept,
and each line range checked against the raw file at the same commit),
including the links into the reproduction repository,
which `gh api` checked while it was private
and `agent-browser` opened after it went public.
`lint:monochromatic-lint` on `# <title>` plus the draft body reports only `markdown/semantic-line-breaks` (34 findings),
which the one-paragraph-per-line form GitHub needs produces;
it reports no heading finding.
