# `procps-ng` `sysctl --system` (4.0.7) silently ignores unknown keys with exit 0 and omits it from `sysctl(8)`

Recorded 2026-12-09T09:01:39-05:00.
Unapproved and non-final;
the owner declares completion.

## Symptom

When a sysctl configuration file under `/etc/sysctl.d/` contains a nonexistent or misspelled kernel parameter,
`sudo sysctl --system` prints `* Applying <file> ...`,
writes no diagnostic to stdout or stderr,
leaves the kernel parameter at its previous value,
and exits 0.

Observed incident with a misspelled key (`inotiy` missing the `f`) in `/etc/sysctl.d/10-inotify.conf`:

```ini
# /etc/sysctl.d/10-inotify.conf
fs.inotiy.max_user_watches = 8388608
```

Running `sudo sysctl --system` printed:

```console
$ sudo sysctl --system
* Applying /usr/lib/sysctl.d/10-arch.conf ...
* Applying /etc/sysctl.d/10-inotify.conf ...
...
fs.inotify.max_user_instances = 1024
fs.inotify.max_user_watches = 524288
...

$ sysctl fs.inotify.max_user_watches
fs.inotify.max_user_watches = 524288
```

The same silent skip happens in every mode that passes `--system`:

- Loading a `.conf` file containing an unknown key via `sysctl --system` or `sysctl --system --dry-run` prints
  `* Applying <file> ...`,
  emits no `key = value` line and no error,
  and exits 0.
- Passing a trailing command-line assignment with an unknown key after `--system`
  (for example `sysctl --system --dry-run --pattern '^fs\.inotiy' fs.inotiy.max_user_watches=8388608`)
  also emits no error and exits 0.

By contrast,
loading the same file or assignment without `--system` fails visibly:

- `sysctl --load=/etc/sysctl.d/10-typo.conf --dry-run` prints
  `sysctl: cannot stat /proc/sys/fs/inotiy/max_user_watches: No such file or directory`
  and exits 1.
- `sysctl --dry-run fs.inotiy.max_user_watches=8388608` prints the same `cannot stat` error and exits 1.
- `/usr/lib/systemd/systemd-sysctl /etc/sysctl.d/10-typo.conf` logs
  `Couldn't write '8388608' to 'fs/inotiy/max_user_watches', ignoring: No such file or directory`
  and exits 0,
  while adding `--strict` logs `Couldn't write '8388608' to 'fs/inotiy/max_user_watches': No such file or directory` and exits 1.

## Root cause

In `procps-ng` (`v4.0.7` at `79bba561bc798ab66cdef0ba2423253f04e3629a` and `master` at
`fe779c031ca20cb17039cb847e50f103732e4a1d`),
`--system` unconditionally sets the global `IgnoreError` flag to `true`,
identical to passing `-e` or `--ignore`.

The call chain walks four locations in `src/sysctl.c`:

1.  Parsing `--system` sets `IgnoreError = true` globally in [`src/sysctl.c:1028-1031`][sysctl-c-system-opt]:

    ```c
    // src/sysctl.c:1028-1031
    case SYSTEM_OPTION:
        IgnoreError = true;
        SystemOpt = true;
        break;
    ```

    Commit [`100959274c9d9fa66a570099d4d4a3d6c257fb1f`][commit-add-system] (`sysctl: add --system switch`,
    2011-10-07)
    introduced `IgnoreError = true` inside `case SYSTEM_OPTION` so boot scripts invoking `sysctl --system` would not
    fail when keys for unloaded kernel modules were absent.
    Commit `8e4aa656b90b1f3d326e9f01b8a7c60262cac363` (`sysctl: Use options after --system`,
    2025-04-23) later changed `SYSTEM_OPTION` from returning immediately to setting `SystemOpt = true`,
    which left `IgnoreError = true` active for any trailing command-line assignments as well.

2.  `PreloadSystem()` prints the `* Applying <path> ...` line and parses every `.conf` file into `setlist` without
    checking whether `/proc/sys/<key>` exists,
    in [`src/sysctl.c:902-906`][sysctl-c-preload-system]:

    ```c
    // src/sysctl.c:902-906
    for (i = 0; i < ncfgs; ++i) {
        if (!Quiet)
            printf(_("* Applying %s ...\n"), cfgs[i]->value);
        rc |= Preload(setlist, cfgs[i]->value);
    }
    ```

3.  `write_setting_list()` calls `WriteSetting()`,
    whose `stat()` check in [`src/sysctl.c:566-572`][sysctl-c-write-stat]
    silently returns `EXIT_SUCCESS` whenever `IgnoreError` is `true`:

    ```c
    // src/sysctl.c:566-572
    if (stat(path, &ts) < 0) {
        if (!IgnoreError) {
            warn(_("cannot stat %s"), path);
            rc = EXIT_FAILURE;
        }
        return rc;
    }
    ```

    Because this `stat()` check runs before `if (!DryRun)` at [`src/sysctl.c:599-609`][sysctl-c-write-dryrun],
    `--dry-run` does not change the silent return either.
    The `stat()` failure guard also does not check `ignore_failure` (the per-line `-` prefix parsed by
    `parse_setting_line()`),
    only global `IgnoreError`.

4.  The manual page never states that `--system` implies `--ignore`.
    [`man/sysctl.8:54-55`][sysctl-8-ignore] documents `-e, --ignore` as an opt-in flag,
    and neither [`man/sysctl.8:87-90`][sysctl-8-system] nor
    [`man/sysctl.8:134-157`][sysctl-8-precedence] mentions that `--system` sets `IgnoreError = true`:

    ```roff
    .\" man/sysctl.8:87-90
    \fB\-\-system\fR
    Load settings from all system configuration files. See the
    .B SYSTEM FILE PRECEDENCE
    section below.
    ```

### Ruled-out cause: file ordering between `10-arch.conf` and `10-inotify.conf`

Filename precedence did not cause `fs.inotify.max_user_watches` to stay at `524288`.
`PreloadSystem()` sorts files lexicographically by basename (`10-arch.conf` before `10-inotify.conf`),
and the observed `* Applying` trace already showed `/etc/sysctl.d/10-inotify.conf` loading after
`/usr/lib/sysctl.d/10-arch.conf`.
Only the typo `fs.inotiy.max_user_watches` caused the override to be skipped.

## Verification

Versions under test,
checked 2026-12-09:

- `sysctl` from `procps-ng 4.0.7` (installed package `procps-ng 4.0.7-1.1` on CachyOS;
  upstream tag `v4.0.7` at `79bba561bc798ab66cdef0ba2423253f04e3629a`;
  upstream `master` at `fe779c031ca20cb17039cb847e50f103732e4a1d`,
  which differs from `v4.0.7` in `src/sysctl.c` only in two `EIO` lines inside `ReadSetting()` and has zero diff in
  `man/sysctl.8`).
- `/usr/lib/systemd/systemd-sysctl` from `systemd 262 (262.2-1-arch)`.

### Disposable-fixture harness

Because AppArmor on this host restricts `/usr/bin/sysctl` and `/usr/lib/systemd/systemd-sysctl` from reading files
under `${HOME}/temp/agent/`,
the harness tests both stdin (`--load=-`) and a mount namespace (`unshare --user --map-root-user --mount`) that
bind-mounts a disposable directory over `/etc/sysctl.d` without mutating host files:

```sh
# Disposable verification harness (no root privilege or host state changes)
mkdir --parents "${HOME}/temp/agent/sysctl-system-verify-2026-12-09"
chmod 700 "${HOME}/temp/agent/sysctl-system-verify-2026-12-09"
printf 'fs.inotiy.max_user_watches = 8388608\n' > "${HOME}/temp/agent/sysctl-system-verify-2026-12-09/10-typo.conf"
printf 'fs.inotify.max_user_watches = 8388608\n' > "${HOME}/temp/agent/sysctl-system-verify-2026-12-09/10-valid.conf"

printf 'fs.inotiy.max_user_watches = 8388608\n' | sysctl --load=- --dry-run
printf 'fs.inotify.max_user_watches = 8388608\n' | sysctl --load=- --dry-run
printf 'fs.inotiy.max_user_watches = 8388608\n' | sysctl --ignore --load=- --dry-run
printf -- '-fs.inotiy.max_user_watches = 8388608\n' | sysctl --load=- --dry-run

unshare --user --map-root-user --mount sh -c '
  mount --bind "$1" /etc/sysctl.d
  sysctl --load=/etc/sysctl.d/10-typo.conf --dry-run
  sysctl --load=/etc/sysctl.d/10-valid.conf --dry-run
  sysctl --system --dry-run --pattern "^fs\.inotiy"
  sysctl --system --dry-run --pattern "^fs\.inotify"
  /usr/lib/systemd/systemd-sysctl /etc/sysctl.d/10-typo.conf
  /usr/lib/systemd/systemd-sysctl --strict /etc/sysctl.d/10-typo.conf
' _ "${HOME}/temp/agent/sysctl-system-verify-2026-12-09"
```

### Patterns that report the unknown key cleanly

- `printf 'fs.inotiy.max_user_watches = 8388608\n' | sysctl --load=- --dry-run`:
  prints `sysctl: cannot stat /proc/sys/fs/inotiy/max_user_watches: No such file or directory`,
  exits 1.
- `sysctl --load=/etc/sysctl.d/10-typo.conf --dry-run` (inside the bind-mounted namespace):
  prints `sysctl: cannot stat /proc/sys/fs/inotiy/max_user_watches: No such file or directory`,
  exits 1.
- `sysctl --dry-run fs.inotiy.max_user_watches=8388608`:
  prints `sysctl: cannot stat /proc/sys/fs/inotiy/max_user_watches: No such file or directory`,
  exits 1.
- `sysctl --load=/etc/sysctl.d/10-valid.conf --dry-run` (inside the bind-mounted namespace):
  prints `fs.inotify.max_user_watches = 8388608`,
  exits 0.
- `/usr/lib/systemd/systemd-sysctl /etc/sysctl.d/10-typo.conf` (inside the bind-mounted namespace):
  prints `Couldn't write '8388608' to 'fs/inotiy/max_user_watches', ignoring: No such file or directory`,
  exits 0.
- `/usr/lib/systemd/systemd-sysctl --strict /etc/sysctl.d/10-typo.conf` (inside the bind-mounted namespace):
  prints `Couldn't write '8388608' to 'fs/inotiy/max_user_watches': No such file or directory`,
  exits 1.

### Patterns that fail silently (exit 0, no diagnostic)

- `sysctl --system --dry-run --pattern "^fs\.inotiy"` (inside the bind-mounted namespace with `10-typo.conf`):
  prints `* Applying /etc/sysctl.d/10-typo.conf ...` alongside the other system files,
  emits no error and no setting line,
  exits 0.
- `sysctl --system --dry-run --pattern '^fs\.inotiy' fs.inotiy.max_user_watches=8388608`:
  prints `* Applying ...` lines,
  emits no error for the trailing unknown CLI key,
  exits 0.
- `printf 'fs.inotiy.max_user_watches = 8388608\n' | sysctl --ignore --load=- --dry-run`:
  prints nothing,
  exits 0 (confirming `--system` behaves identically to `--ignore`).

## Verified workarounds

### Validate and apply individual files with `sysctl --load`

```sh
# Dry-run check without root, then apply with root
sysctl --load=/etc/sysctl.d/90-inotify.conf --dry-run
sudo sysctl --load=/etc/sysctl.d/90-inotify.conf
```

Tradeoffs:

- Does not evaluate precedence across `/etc/sysctl.d/` and `/usr/lib/sysctl.d/`,
  so a higher-numbered file elsewhere can still override the same key at boot.
- Fails with exit 1 on any intentionally optional key whose `/proc/sys` path does not exist,
  even when the line is prefixed with `-` (because `WriteSetting()` checks `!IgnoreError`,
  not `ignore_failure`,
  at `stat()`).

### Apply with `systemd-sysctl --strict` (and `--verify` for targeted prefixes)

```sh
# Apply one file strictly, or apply and read back a targeted prefix across all sysctl.d directories
sudo /usr/lib/systemd/systemd-sysctl --strict /etc/sysctl.d/90-inotify.conf
sudo /usr/lib/systemd/systemd-sysctl --strict --verify --prefix=/fs/inotify
```

Tradeoffs:

- Specific to systemd hosts;
  not available on non-systemd distributions.
- Running `--strict` across all files without `--prefix` or explicit file paths also fails on any unprefixed optional
  key shipped by vendor packages.
- As [`systemd-sysctl(8)`][systemd-sysctl-strict] notes,
  `--verify` can report false failures on keys whose input the kernel normalizes when read back.

### Read back the key after `sysctl --system`

```sh
sudo sysctl --system
sysctl fs.inotify.max_user_watches
```

Tradeoffs:

- Manual per-key check;
  detects a silent no-op only for keys explicitly queried afterward,
  not typos in other entries of the edited file.

### Prefix local drop-ins with `90-` or `99-`

Per `sysctl.d(5)`,
naming local overrides `/etc/sysctl.d/90-<topic>.conf` or `99-<topic>.conf` keeps them lexicographically after vendor
files such as `/usr/lib/sysctl.d/70-cachyos-settings.conf`.

Tradeoffs:

- Protects only against future vendor-file ordering overrides;
  does not detect unknown or misspelled keys.

## What does not work

- Running `sysctl --system --dry-run`:
  still exits 0 silently on unknown keys because `stat()` returns early under `IgnoreError = true` before `if (!DryRun)`.
- Appending the key on the command line after `--system`
  (`sysctl --system --dry-run --pattern '^fs\.inotiy' fs.inotiy.max_user_watches=8388608`):
  still exits 0 silently because `IgnoreError = true` remains set for trailing CLI arguments.
- Prefixing a missing key with `-` under `sysctl --load`
  (`printf -- '-fs.inotiy.max_user_watches = 8388608\n' | sysctl --load=- --dry-run`):
  still prints `cannot stat` and exits 1 because `src/sysctl.c:566-572` gates `stat()` only on `!IgnoreError`,
  not on `ignore_failure`.
- Passing a strictness toggle to `procps-ng` `sysctl`:
  no `--strict` or `--no-ignore` option exists in `longopts[]` (`src/sysctl.c:943-959`).

## Upstream filing decision

### Out-of-scope check

Checked every file under `.out-of-scope/` on 2026-12-09 (`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`).
No exemption covers `procps-ng` or `sysctl`.

### Scope of the upstream defect

Two distinct changes could be proposed upstream:

- Removing `IgnoreError = true` from `case SYSTEM_OPTION` in `src/sysctl.c` (attempted in closed merge request
  [`!100`][mr-100],
  `sysctl: show error messages when --system is used`,
  2020-03-31) would break init scripts that
  depend on `sysctl --system` exiting 0 when optional kernel modules are unloaded.
- Documenting in `man/sysctl.8` that `--system` implies `--ignore` (and pointing to `--load` for strict checking)
  fixes the undocumented trap without breaking existing boot scripts.

The "Six-constraint audit" section evaluates the `man/sysctl.8` documentation defect.

### Six-constraint audit

1.  Is it really upstream's fault?
    Yes.
    `src/sysctl.c:1028-1031` unconditionally sets `IgnoreError = true` when `--system` is given,
    while `man/sysctl.8:87-90` and `man/sysctl.8:134-157` omit that behavior entirely.
    Leaving `IgnoreError = true` in place is intentional boot-script behavior since 2011;
    leaving it undocumented in `man/sysctl.8` is upstream's omission.
2.  Can upstream fix it?
    Yes.
    `man/sysctl.8` is the editable source (translations in `po-man/` are generated from it by `create-man-pot.sh` and
    `translate-man.sh`),
    and adding one sentence under `--system` is self-contained.
3.  Are they supporting this use case?
    Yes.
    `man/sysctl.8` explicitly documents `--system` and its precedence rules,
    and upstream previously accepted `man/sysctl.8` clarifications for `--system` in
    [`#200`][issue-200] and [`#340`][issue-340].
4.  Would the repo welcome our contribution?
    Yes.
    `README.md:40-41` and [`doc/bugs.md:14-22`][bugs-md] invite GitLab issues and merge requests.
    Checked the repository at `fe779c031ca20cb17039cb847e50f103732e4a1d` on 2026-12-09:
    no `CONTRIBUTING.md`,
    no `.gitlab/` templates,
    no `.github/` directory,
    no `VOUCHED` or trust/blocklist workflow,
    and no AI-assistance ban were found.
5.  Will they likely fix it?
    Yes (likely).
    Maintainer `@csmall` closed `#200` within three days and `#340` the same day by updating `man/sysctl.8`,
    and `master` shows active recent manual-page edits (`pidof.1`,
    `sysctl.8`).
    Closed merge request [`!100`][mr-100] proposed changing code behavior (`IgnoreError = true`),
    received no maintainer reply for seventeen months,
    and was closed by its author ("Who cares?");
    there is no maintainer rejection on record for documenting `--system` implying `--ignore`.
6.  Have we prototyped a minimal fix compatible with their architecture?
    Yes.
    Prototyped in a fresh disposable clone of `https://gitlab.com/procps-ng/procps` at
    `fe779c031ca20cb17039cb847e50f103732e4a1d` on 2026-12-09.

#### Prototype diff and verification

```diff
diff --git a/man/sysctl.8 b/man/sysctl.8
index 0009501..5e55a34 100644
--- a/man/sysctl.8
+++ b/man/sysctl.8
@@ -85,7 +85,10 @@ values listing.
 Print value without new line.
 .TP
 \fB\-\-system\fR
-Load settings from all system configuration files. See the
+Load settings from all system configuration files.
+Implies \fB\-\-ignore\fR, so unknown keys are silently skipped without
+failing; use \fB\-\-load\fR on individual files to report unknown keys.
+See the
 .B SYSTEM FILE PRECEDENCE
 section below.
 .TP
```

Verified against upstream's own `check-man` command from [`Makefile.am:462-463`][makefile-check-man] and plain UTF-8
rendering:

```console
$ groff -t -z -ww -rCHECKSTYLE=2 -man man/sysctl.8
(exit 0, no warnings)

$ GROFF_NO_SGR=1 groff -t -Tutf8 -man man/sysctl.8 | col -b | rg --context 4 -- '--system'
     --system
            Load  settings  from  all system configuration files.  Implies --ig‐
            nore, so unknown keys are  silently  skipped  without  failing;  use
            --load  on  individual files to report unknown keys.  See the SYSTEM
            FILE PRECEDENCE section below.
```

Pre-patch,
the same command rendered only:

```text
     --system
            Load  settings  from  all system configuration files. See the SYSTEM
            FILE PRECEDENCE section below.
```

### Duplicate and work-in-progress search

Searched `https://gitlab.com/api/v4/projects/procps-ng%2Fprocps/` on 2026-12-09:

- `issues?search=sysctl+--system&state=all`:
  returned `#410`,
  `#340`,
  `#200`,
  `#191`,
  `#173`,
  `#138`,
  `#25`,
  `#20`.
  None covers `man/sysctl.8` omitting `--ignore` under `--system`.
- `issues?search=IgnoreError&state=all`:
  zero hits.
- `issues?search=unknown+key+sysctl&state=all`:
  returned `#410` (about `-`-prefixed lines failing on `close_stream()`),
  unrelated to `--system` documentation.
- `issues?search=sysctl.8&state=all`:
  returned `#173`,
  `#147` (both closed,
  unrelated).
- `merge_requests?search=sysctl&state=all`:
  returned closed [`!100`][mr-100] (`sysctl: show error messages when --system is used`,
  2020-03-31,
  closed by author 2021-09-14 with zero maintainer responses),
  which noted in passing that `--system` implying `--ignore` is
  undocumented while proposing to remove `IgnoreError = true`.
- `merge_requests?state=opened`:
  zero open merge requests touch `man/sysctl.8` or `--system` error handling (`!314` covers deprecated parameters;
  `!93` covers min/max values).
- Recent commits on `src/sysctl.c` and `man/sysctl.8` on `master` (`fe779c0`):
  most recent `man/sysctl.8` commit is `39aab8c` (`.TH` style alignment);
  no in-progress work touches `--system` documentation.

### Readiness check

Checked 2026-12-09 against `v4.0.7` (`79bba561bc798ab66cdef0ba2423253f04e3629a`) and `master`
(`fe779c031ca20cb17039cb847e50f103732e4a1d`):

1.  Maintained release lines:
    checked `git branch --remotes` and `git tag --sort=-creatordate`.
    `origin/oldlib` has had no commits since `6eba357` (2022-10-20);
    `master` (4.0.x,
    latest release `v4.0.7`) is the only actively maintained line.
    `man/sysctl.8` is identical between `v4.0.7` and `master`,
    and is the editable source (`Makefile.am:97,104`).
2.  Prior art in touched code:
    read commit [`100959274c`][commit-add-system] (introduced `IgnoreError = true` for boot scripts in 2011),
    commit `8e4aa656b9` (`sysctl: Use options after --system`,
    2025),
    closed MR [`!100`][mr-100],
    and closed issues [`#200`][issue-200] and [`#340`][issue-340].
    The draft cites `100959274c` and `!100` and proposes documenting the behavior rather than changing exit codes.
3.  Target intake:
    read `README.md` and `doc/bugs.md`;
    verified no `.gitlab/issue_templates` or `.gitlab/merge_request_templates` directory exists at `fe779c0`.
    `doc/bugs.md:38-45` notes that GitLab issues and merge requests require a GitLab login and suggests sending a
    follow-up note to `procps@freelists.org` after opening a merge request.
4.  Target automation:
    read `.gitlab-ci.yml` at `fe779c0`.
    CI runs `.makecheck` (`./autogen.sh`,
    `./configure`,
    `make -j8 --shuffle`,
    `make check`) on Debian and Alpine
    plus GitLab SAST;
    no triage bot,
    auto-closer,
    or trust-list workflow exists.
5.  Same-day duplicate,
    work-in-progress,
    and trust-system search:
    completed 2026-12-09 (recorded in "Duplicate and work-in-progress search");
    all cited lines confirmed present on `master` (`fe779c0`).
6.  Exact draft reproduction run:
    ran the draft's `sysctl --load=- --dry-run`,
    `sysctl --system --dry-run --pattern '^fs\.inotiy'`,
    and `groff -t -z -ww -rCHECKSTYLE=2 -man man/sysctl.8` commands on 2026-12-09 and confirmed outputs match.
7.  External link browser verification and clean-runner reproduction repository:
    not completed.
    Opening `https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/src/sysctl.c#L1028-1031`
    in `agent-browser` on 2026-12-09 hit Cloudflare's "Performing security verification" anti-bot gate,
    so `gitlab.com` selection links could not be browser-verified (exact paths,
    commits,
    and line numbers were verified locally in the upstream clone,
    and `systemd-sysctl.service.html` was browser-verified on `freedesktop.org`).
    No standalone CI reproduction repository was created for this documentation-only patch.
8.  Verdict:
    no recommendation to file is made yet because `gitlab.com` selection links could not be verified in `agent-browser`
    past Cloudflare's anti-bot verification and no clean-runner CI reproduction repository was built.
    The draft in "Upstream filing artifact" is kept ready for human review.

### Risk to the poster

Public issue trackers and project ecosystems can maintain contributor trust lists or blocklists (such as Vouch or
similar mechanisms) whose denouncements can be aggregated across projects and remain visible to future maintainers,
colleagues,
and employers.
No trust-list,
Vouch file,
or blocklist workflow was found in `procps-ng/procps` at `fe779c031ca20cb17039cb847e50f103732e4a1d` on 2026-12-09,
but the filer should re-check the live repository on the day of posting.
Whether to open a GitLab issue or merge request (or email `procps@freelists.org`) is solely the poster's decision.

### Upstream filing artifact

Target:
`https://gitlab.com/procps-ng/procps/-/issues/new` (or merge request against `master`).
Status:
held for human review (see "Readiness check" item 7 for the Cloudflare browser-verification blocker on
`gitlab.com` links).

Title:
`sysctl.8: document that --system implies --ignore (silently skips unknown keys)`

~~~md
## Summary

`sysctl --system` unconditionally enables `IgnoreError = true` (the same effect as `-e` / `--ignore`), so unknown or misspelled keys in `/etc/sysctl.d/*.conf` are silently skipped with exit code `0`.

`man/sysctl.8` documents `-e, --ignore` separately and does not mention that `--system` implies `--ignore`. When editing a file under `/etc/sysctl.d/` and reloading with `sudo sysctl --system`, a misspelled key prints `* Applying /etc/sysctl.d/...` and exits `0` with no warning, making typos easy to miss.

## Source trace (`master` at `fe779c031ca20cb17039cb847e50f103732e4a1d`, same in `v4.0.7`)

- [`src/sysctl.c:1028-1031`](https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/src/sysctl.c#L1028-1031) sets `IgnoreError = true` when `--system` is parsed (introduced in commit [`100959274c`](https://gitlab.com/procps-ng/procps/-/commit/100959274c9d9fa66a570099d4d4a3d6c257fb1f) for boot scripts).
- [`src/sysctl.c:566-572`](https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/src/sysctl.c#L566-572) returns `EXIT_SUCCESS` without calling `warn()` when `stat(path, &ts) < 0` and `IgnoreError` is `true` (including under `--dry-run`, which is checked later at [`src/sysctl.c:599`](https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/src/sysctl.c#L599-609)).
- [`man/sysctl.8:87-90`](https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/man/sysctl.8#L87-90) and [`man/sysctl.8:134-157`](https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/man/sysctl.8#L134-157) describe `--system` and file precedence without mentioning `--ignore`.

Closed MR [`!100`](https://gitlab.com/procps-ng/procps/-/merge_requests/100) previously noted that this behavior is undocumented while proposing to remove `IgnoreError = true` from `--system`. Keeping the existing exit-`0` boot-script behavior and documenting it in `man/sysctl.8` avoids breaking existing scripts while making the behavior discoverable.

## Reproduction

```sh
# Without --system, unknown keys fail with exit 1:
printf 'fs.inotiy.max_user_watches = 8388608\n' | sysctl --load=- --dry-run
# sysctl: cannot stat /proc/sys/fs/inotiy/max_user_watches: No such file or directory (exit 1)

# With --system (even with --dry-run), unknown keys are silently skipped with exit 0:
sysctl --system --dry-run --pattern '^fs\.inotiy' fs.inotiy.max_user_watches=8388608
# * Applying ... (no error, exit 0)
```

## Suggested fix

Update `--system` in [`man/sysctl.8:87-90`](https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/man/sysctl.8#L87-90):

```diff
diff --git a/man/sysctl.8 b/man/sysctl.8
index 0009501..5e55a34 100644
--- a/man/sysctl.8
+++ b/man/sysctl.8
@@ -85,7 +85,10 @@ values listing.
 Print value without new line.
 .TP
 \fB\-\-system\fR
-Load settings from all system configuration files. See the
+Load settings from all system configuration files.
+Implies \fB\-\-ignore\fR, so unknown keys are silently skipped without
+failing; use \fB\-\-load\fR on individual files to report unknown keys.
+See the
 .B SYSTEM FILE PRECEDENCE
 section in section `Applying ... (no error, exit 0)`.
 .TP
```

Verified with `groff -t -z -ww -rCHECKSTYLE=2 -man man/sysctl.8` (exit `0`, zero warnings).
~~~

[sysctl-c-system-opt]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/src/sysctl.c#L1028-1031
[sysctl-c-preload-system]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/src/sysctl.c#L902-906
[sysctl-c-write-stat]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/src/sysctl.c#L566-572
[sysctl-c-write-dryrun]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/src/sysctl.c#L599-609
[sysctl-8-ignore]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/man/sysctl.8#L54-55
[sysctl-8-system]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/man/sysctl.8#L87-90
[sysctl-8-precedence]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/man/sysctl.8#L134-157
[commit-add-system]: https://gitlab.com/procps-ng/procps/-/commit/100959274c9d9fa66a570099d4d4a3d6c257fb1f
[mr-100]: https://gitlab.com/procps-ng/procps/-/merge_requests/100
[issue-200]: https://gitlab.com/procps-ng/procps/-/issues/200
[issue-340]: https://gitlab.com/procps-ng/procps/-/issues/340
[bugs-md]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/doc/bugs.md#L14-22
[makefile-check-man]: https://gitlab.com/procps-ng/procps/-/blob/fe779c031ca20cb17039cb847e50f103732e4a1d/Makefile.am#L462-463
[systemd-sysctl-strict]: https://www.freedesktop.org/software/systemd/man/latest/systemd-sysctl.service.html#:~:text=Always%20return%20non-zero%20exit%20code%20on%20failure
