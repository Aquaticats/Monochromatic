# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.35, read on 2026-12-06

Unapproved and non-final.
One Claude Sonnet reader wrote this for the coordinating session,
which is an agent and not the owner.
The reader is of the same vendor as the code's writers,
so this is a second pass and never an independent review,
and the owner declares completion.
Every finding says whether I read it (the source or a text says so),
ran it (a released binary or a tool showed it),
or reasoned it (a consequence I drew and did not see happen).
Nothing was built,
no test suite was run,
and nothing was published,
filed or pushed.

The unit names this record quotes are the pair an earlier release wrote,
`mpm-shadow-prune.path` and `mpm-shadow-prune.service`,
whose names carried no store word.
Since commit `0b1280d8f6` (2026-12-07T06:00:00-05:00) the pair is named for its store:
`mpm-shadow-prune-repo.path` and `mpm-shadow-prune-repo.service` for a checkout's,
`mpm-shadow-prune-global.path` and `mpm-shadow-prune-global.service` for the machine-wide one
(`package/mpm-shadow/cli/README.md`,
"Commands").
The quotations themselves are left as they were captured.

## How I read

- Older tag:
  `monochromatic-mpm-shadow-v0.2.7-alpha.33`,
  commit `213af73ce335ddc2e6a42730ec0249bfe6a0d04c`.
  Middle tag:
  alpha.34,
  commit `c7cd7099878a714b49e603aa4fd36a3ec18b39e0`.
  Newer tag:
  `monochromatic-mpm-shadow-v0.2.7-alpha.35`,
  commit `7a7acfc32d85e21a0bc5f796560dc2dfb6c3a635`
  (the release bot's commit;
  its parent is `f0b711b4afb8e910b90c9a46de71cf76d2df6867`).
- `git diff <alpha.33> <alpha.35> -- package/mpm-shadow` is 61 files,
  13,194 insertions and 639 deletions,
  which is the brief's count.
  `git diff <alpha.35> HEAD -- package/mpm-shadow` is empty,
  so every path and line below is the alpha.35 text,
  read from the working tree.
- Source read whole:
  `toolchain/commands/the_service_install_verb.rs`,
  `toolchain/the_units_that_start_the_pass.rs`,
  `toolchain/the_unit_grammar_a_path_goes_into.rs`,
  `toolchain/the_marker_an_install_leaves.rs`,
  `toolchain/prune_cargo/the_marker_the_pass_removes.rs`,
  `.../the_versions_the_pass_keeps.rs`,
  `.../the_rule_that_decides_what_goes.rs`,
  `.../the_flat_downloads_a_finished_install_left.rs`,
  `.../what_the_running_processes_hold.rs`.
  Read in part:
  `.../the_prune_itself.rs` (lines 1 to 545 of 615),
  `.../the_prune_itself/the_release_archives.rs` (60 to 165),
  `.../the_prune_itself/the_hidden_installs_it_names.rs` (395 to 489,
  and the diff),
  `.../the_version_directories_under_the_toolchain_root.rs` (196 to 262 and 340 to 915),
  `.../the_known_locks_read_again.rs` (1 to 140),
  `.../what_the_running_processes_hold/one_version_directories_answer.rs` (1 to 310),
  `.../what_the_running_processes_hold/the_walk_over_the_process_table.rs` (1 to 80,
  340 to 402 and 529 to 550),
  `toolchain/update/the_update_itself.rs` and `what_an_update_did.rs` (the alpha.33 to alpha.34 diff),
  `.../the_update_report.rs` (20 to 110),
  `toolchain/update_resolve.rs` (225 to 300),
  `src/version.rs` (200 to 345 and 453 to 507),
  and the marker write in `toolchain/commands/the_install_verb.rs`.
- README (5,253 lines at the tag,
  not read end to end):
  lines 130 to 170,
  925 to 1100,
  1421 to 1466,
  3049 to 3560 and 5137 to 5253.
- Decision record `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`:
  lines 7160 to 7300 and 8285 to 8360.
- Container record `doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md`:
  lines 540 to 720 and a search for the start limit.
- Man pages on this workstation (systemd 262.2-1-arch,
  `systemctl --version`):
  `systemd.unit(5)`,
  `systemd.service(5)`,
  `systemd.path(5)`,
  `systemd.exec(5)`,
  `systemd.syntax(7)`,
  `systemd-analyze(1)`,
  `systemctl(1)`,
  `systemd-system.conf(5)`.
- The shape comes from `second-pass-read-of-0.2.7-alpha.32-of-2026-12-01.md`;
  I did not re-confirm what the earlier reads confirmed,
  except where the diff touched it.

What I ran,
all under `env -i` with a disposable `HOME` and `XDG_*` folders in the scratch folder
`~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.35-2026-12-06/`:

- the downloaded release binary:
  `--version`,
  `prune --help`,
  `service-install --help`,
  `update --help`,
  about thirty `service-install` runs (always with `--unit-directory` into scratch),
  `prune --global --toolchain` against disposable stores,
  and one `update` against a copy of this repository's plan and lock with no network
  (inside `bwrap --unshare-net`;
  `bwrap` is this repository's own `.cache/toolchain-bin/bwrap`);
- `systemd-analyze --user verify` on the units those runs wrote,
  inside a `bwrap` sandbox whose `/run` is an empty
  tmpfs,
  so no socket of this account's manager is reachable from it;
- the manager's own source at tag `v262` (`src/core/path.c`,
  `unit.c`,
  `load-fragment.c`,
  `src/basic/string-util.c`,
  `src/fundamental/string-util.h`),
  fetched read-only with `gh api` into the scratch folder;
- read-only on the real account:
  two `prune ... --dry-run` runs (one per scope) and `ls` and
  `systemctl --user --no-ask-password list-unit-files` and `list-units` listings,
  bracketing the work:
  `keep/real-state-before-any-run.txt` (2026-12-06T05:20:58-05:00) and `keep/real-state-after-all-runs.txt`
  (2026-12-06T05:34:55-05:00).

Real account,
bracketed:
no unit file naming `mpm-shadow` appears in `~/.config/systemd/user`
(its own modification time,
2026-12-04 09:00:21,
is the same before and after),
`list-unit-files 'mpm-shadow*'` and `list-units --all 'mpm-shadow*'` list none both times,
and the only other `systemctl` call was `systemctl --version`,
which asks no manager and which I ran without the
two flags.
After the second bracket I only read (`ls`,
`stat`,
`du`,
`/proc`,
`jq`).
The real marker `~/.local/share/monochromatic-dev/toolchain/an-install-finished` changed its time from 05:19:23 to 05:31:22
between the brackets;
my only runs against the real stores were the two dry runs at 05:27:37,
which write nothing
(`the_marker_the_pass_removes.rs`,
the `if dry_run` arm,
and `the_prune_itself.rs:225`),
so another session's install wrote it (reasoned;
I did not trace which).

## Summary

High 0,
medium 3,
low 8.

What held (details under the five checks):

- The archive is what `main` built (check 1).
- `service-install --no-enable` wrote the two unit files into scratch and made no `systemctl` call;
  without `--no-enable` it made exactly the two calls the README names (check 2).
- The pass keeps the two newest finished versions and every pinned version for names the version order can sort,
  keeps a version a running process holds,
  and judges it again at the next pass (check 3).
- The README's "Exit codes" and the line for each held tool match the code (check 4).

The three medium findings:

- M1:
  a store or checkout path holding `$`,
  a backslash,
  a quote,
  a single quote,
  `*`,
  `?` or `[` (or a checkout path
  ending in a backslash) is written into the unit,
  and the manager will not run it.
  The merge owner's state is real for all seven characters and for the trailing backslash,
  and I read the manager's
  source for it.
  The man pages bear out the backslash that joins a line and,
  in part,
  the dollar sign,
  and say nothing of the refusal of the other six characters.
  Only `$` ends with the command's success sentence;
  the others are refused at `start` (reasoned from the source).
- M2:
  the keep rule's "two newest" is the directory order,
  not the version order,
  for names the order cannot sort
  (`b1399` and a git revision).
  A real dry listing on this machine met it:
  it would delete `b1398` and keep `b1392`,
  which is older.
- M3:
  while any process that hides its record is running,
  a pass deletes only what was born after the newest such
  process started,
  so on an account with a login session,
  nothing older than the last login is removed while that session lives.
  A real dry listing met it:
  four old entries,
  about 1.7 GiB,
  stay by it alone.

The five checks,
in a line each:

1. Archive,
   sums,
   attestation and README all agree with the tag;
   the binary's help matches the README except for
   `prune --toolchain` (L6).
2. `--no-enable` asks no manager (stand-in control shown);
   both unit texts are quoted;
   the man pages and the manager's
   source are read against the named state (M1).
3. The pass keeps what the code says for names the order can sort,
   keeps a held version,
   and removes the marker
   before it reads a lock,
   which a refusal's sentence does not say (L1);
   the four dry-listing entries are explained (M2,
   M3).
4. Exit codes and the held line match the code,
   except that a plan with an exact request ends 3 and not 1 with no
   network (L2).
5. The note is accurate for what it says and leaves out what a person needs;
   the README's own pre-release rule is not
   met (L7).

## Check 1: the published archive is what `main` built

All of this I ran,
from files I downloaded with `gh release download` into
`~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.35-2026-12-06/downloaded-release-assets-untrusted/`
and extracted into a folder of its own;
the binary was started by absolute path with another folder as its working
directory.

- The release `mpm-shadow v0.2.7-alpha.35` is published at 2026-12-06T10:07:40Z,
  not a draft,
  `targetCommitish`
  `7a7acfc32d85e21a0bc5f796560dc2dfb6c3a635`,
  three assets:
  the x86_64 and aarch64 archives and the sums file.
- `sha256sum --check --ignore-missing` against the sums file:
  `...x86_64-unknown-linux-gnu.tar.gz: OK`,
  exit 0.
  The hash is `9db5dabebb34a8d2daf810a0179f757ea46b899aa20c2e244f438d9d416ff823`.
  The same hash is the `linux-x64` row's `sha256` in `toolchain.lock.json` at `18da70448e`
  (the lock row was written from the release,
  so it is the same source as the sums file and no second witness).
- `gh attestation verify <archive> --repo Aquaticats/Monochromatic` exits 0 and printed nothing in either of two runs (the second to a file).
  Read as JSON (`keep/attestation-verify-json-summary.txt`):
  subject sha256 `9db5dabe...`,
  builder `.github/workflows/cargo-publish.yml@refs/heads/main`,
  source digest `7a7acfc32d85e21a0bc5f796560dc2dfb6c3a635`,
  trigger `workflow_dispatch`.
  `git merge-base --is-ancestor 7a7acfc32d main` answers yes.
  So the archive is what the repository's own publish workflow built from the tagged commit on `main`.
  I did not rebuild the crate,
  so "byte for byte what a local build gives" is not checked.
- The archive's `README.md` is byte-identical to `git show <tag>:package/mpm-shadow/cli/README.md`
  (`cmp` exit 0;
  sha256 `221a3571...`).
- `mpm-shadow --version` prints `mpm-shadow 0.2.7-alpha.35` (`keep/run-version.txt`).
- `prune --help` and `service-install --help` against the README:
  `service-install`'s options and sentences match
  the README's bullet (README:986 to 1058).
  `prune --toolchain` does not,
  in several ways;
  see L6.
  `update --help` matches "Exit codes" (see check 4).

## Check 2: `service-install` asks no manager when told not to

### What the runs showed

Ran,
in `cases/global-plain-no-enable` and `cases/repo-plain-no-enable` (a machine-wide run and a checkout run),
with `PATH` holding only a stand-in `systemctl` that appends its arguments to a log named inside the stand-in itself:

- `service-install --global --no-enable --unit-directory <scratch>/units` exit 0,
  wrote the two files there,
  printed `wrote <path>` twice and `wrote the two units and enabled nothing (--no-enable); a person enables
  mpm-shadow-prune.path with 'systemctl --user enable mpm-shadow-prune.path', and nothing starts the pass until then`.
  The stand-in's log file does not exist:
  no `systemctl` call was made.
  The same holds for every other `--no-enable` run in `cases/` (about thirty);
  the only cases with a log are the two
  I ran without `--no-enable` (the control below and the refusing stand-in).
- The control,
  `cases/global-plain-with-enable-standin`,
  the same run without `--no-enable`:
  exit 0,
  and the log holds
  exactly the two calls the README names (README:1031),
  in order (`keep/standin-systemctl-calls-of-the-control-run.txt`):

```text
systemctl --user --no-ask-password enable --no-reload mpm-shadow-prune.path
systemctl --user --no-ask-password start mpm-shadow-prune.path
```

- The runner starts the program by the bare name `systemctl` with the process's own environment
  (`toolchain/runner/the_runner_that_starts_a_real_program.rs:65`,
  and `RunRequest::new` sets no `env`),
  so `PATH` decides which one runs,
  and the control shows the stand-in is the one found.
- Two refusals the README names,
  ran:
  with no farm link the command ends 1 with
  `<store>/exposure/mpm-shadow is not there, so the unit would run nothing; run 'mpm-shadow install' first, ...`
  (see L4 for its words),
  and with a manager that refuses (a stand-in exiting 1 with
  `Failed to connect to user scope bus via local transport: Connection refused`) it ends 1 with
  `'systemctl --user --no-ask-password enable --no-reload mpm-shadow-prune.path' failed: ...; the two unit files are
  written, so a person can enable mpm-shadow-prune.path on a machine whose user manager answers, and nothing cleans
  this store until one does`.

### The two unit texts

The machine-wide pair,
as written by the downloaded binary
(`keep/unit-texts/global-scope-mpm-shadow-prune.path`;
the folder in the path is the scratch fixture's,
and `~` stands
for the home folder in this page,
where the files on disk hold the absolute path):

```ini
# A marker an install leaves in the store starts the cleanup pass of that store.
# Written and enabled by `mpm-shadow service-install`; see `mpm-shadow prune --toolchain`.
[Path]
PathExists=~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.35-2026-12-06/cases/global-plain-no-enable/data/monochromatic-dev/toolchain-global/an-install-finished

[Install]
WantedBy=default.target
```

```ini
# The cleanup pass of one store, started by the marker an install leaves in it.
# Written and enabled by `mpm-shadow service-install`; one pass runs, prints to the journal, and ends.
[Service]
Type=oneshot
ExecStart="~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.35-2026-12-06/cases/global-plain-no-enable/data/monochromatic-dev/toolchain-global/exposure/mpm-shadow" prune --global --toolchain
```

The checkout pair differs in two lines of the service (`keep/unit-texts/checkout-scope-mpm-shadow-prune.service`):
a `WorkingDirectory=` line holding the checkout,
and `prune --toolchain` without `--global`;
its `ExecStart=` program is `<checkout>/.cache/toolchain-bin/mpm-shadow`.

```ini
# The cleanup pass of one store, started by the marker an install leaves in it.
# Written and enabled by `mpm-shadow service-install`; one pass runs, prints to the journal, and ends.
[Service]
Type=oneshot
WorkingDirectory=~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.35-2026-12-06/cases/repo-plain-no-enable/checkout
ExecStart="~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.35-2026-12-06/cases/repo-plain-no-enable/checkout/.cache/toolchain-bin/mpm-shadow" prune --toolchain
```

### What the three man pages say of them

Read in `man 5 systemd.path`,
`man 5 systemd.service` and `man 5 systemd.unit` on this workstation:

- `PathExists=`:
  "The arguments of these directives must be absolute file system paths."
  "If the file specified exists,
  the configured unit is activated."
  "If a path already exists ... at the time the path unit is activated,
  then the configured unit is immediately
  activated as well."
  "Note that files whose name starts with a dot (i.e. hidden files) are generally ignored when monitoring these paths":
  the marker's name `an-install-finished` starts with no dot,
  so this does not touch it.
  `Unit=` "defaults to a service that has the same name as the path unit,
  except for the suffix",
  so the two names
  need no `Unit=` line.
- `[Install] WantedBy=default.target`:
  `systemd.unit(5)` says `WantedBy=` makes a link in the `.wants/` folder of the
  listed unit when `systemctl enable` runs;
  `default.target` is a target of the user manager.
- `Type=oneshot` with no `TimeoutStartSec=`:
  `systemd.service(5)` says the start timeout "is disabled by default"
  for it.
  Start limits:
  `systemd.unit(5)` says `StartLimitIntervalSec=` and `StartLimitBurst=` "apply to all kinds of
  starts (including manual),
  not just those triggered by the Restart= logic",
  and `systemd-system.conf(5)` gives the
  defaults,
  10 s and 5.
  `systemd.path(5)` says a hit start limit of the triggered service "causes the path unit to fail as well".
- `ExecStart=`:
  "Each command line is unquoted using the rules described in 'Quoting' section in systemd.syntax(7).
  The first item becomes the command to execute";
  "the first argument must be either an absolute path to an
  executable or a simple file name without any slashes";
  "The command line accepts '%' specifiers";
  "to pass a literal dollar sign,
  use '`$$`'" and "the first argument (i.e. the program to execute) may not be a variable".
  `systemd.syntax(7)`,
  "QUOTING":
  "any backslashes should be doubled";
  and in its introduction,
  "Lines ending in a
  backslash are concatenated with the following line while reading and the backslash is replaced by a space character".
- The two unit files the tool wrote for a plain path load without a word from the manager's own loader:
  `systemd-analyze --user verify` on both files of each plain case printed nothing and exited 0
  (`keep/verify-plain-cases.txt`),
  and the same call on a unit with a misspelt key and a program that is not there
  printed both complaints (`Unknown key 'WhatIsThis' in section [Service]` and `Command ... is not executable`),
  so the probe can fail.
  `systemd-analyze` ran inside the sandbox of "How I read";
  the manual does not say whether `verify` contacts the
  running manager,
  and the sandbox is what makes that question moot:
  no manager socket was reachable from it.

## Medium

### M1: a path the manager refuses is written and enabled, and for `$` reported as working

The merge owner of `0dec684d35` named one state nobody had met (the merge message,
"NAMED,
NOT HELD"):
by the manager's own rules the program word of `ExecStart=` cannot carry a dollar sign,
a backslash,
a quote,
a single quote,
a star,
a question mark or an open bracket,
and a `WorkingDirectory=` value ending in a backslash joins the next line.
All of it is real:
I ran each against the manager's own loader and read the manager's source at tag `v262`,
and the man pages bear out only part of it.

What the tool writes,
read in `toolchain/the_unit_grammar_a_path_goes_into.rs`:

- `:86-126` refuses only a control character (below 0x20 and 0x7f),
  a space at either end of the whole path,
  and bytes that are not text (`:140-148`).
- `:194-221` (`as_a_command_word`) writes the program path inside double quotes with `\` doubled,
  `"` escaped,
  `%` doubled and `$` doubled;
  `'`,
  `*`,
  `?` and `[` pass through unchanged.
- `:161-174` (`as_a_single_value`,
  used for `PathExists=` and `WorkingDirectory=`) doubles `%` and nothing else.
- `the_units_that_start_the_pass.rs:187-231` builds the program word from `exposure_link(scope)`
  (`:100-109`),
  which is `<store>/exposure/mpm-shadow` for `--global`
  and `<checkout>/.cache/toolchain-bin/mpm-shadow` for a checkout,
  so the characters come from `XDG_DATA_HOME` or
  `HOME` (machine-wide) or from the checkout's own path.

What the loader said,
ran:
each case is a service-install run with `--no-enable` whose folder name holds the character,
then `systemd-analyze --user verify` on both written files (`keep/verify-global-character-cases.txt`,
`keep/verify-repo-character-cases.txt`,
`keep/verify-remedy-variants.txt`):

- space and percent sign:
  written quoted and doubled;
  the loader printed nothing,
  exit 0.
  This is the arm the container run covered.
- dollar sign in the program word:
  written `$$`;
  the loader printed
  `mpm-shadow-prune.service: Command <path with $$> is not executable: No such file or directory`.
  So the doubled sign stays doubled and the program is not found,
  as the merge owner read in the manager's source.
- backslash (written `\\`),
  double quote (written `\"`),
  single quote,
  `*`,
  `?`,
  `[` (written as they are):
  the loader printed `Executable path contains special characters: <the path>`,
  then `Unit configuration has fatal error, unit will not be started.`,
  exit 1,
  for each of the six.
- a checkout whose path ends in a backslash:
  the tool wrote `WorkingDirectory=<checkout>\` and the next line;
  the loader printed `Service has no ExecStart=, ExecStop=, or SuccessAction=. Refusing.`,
  exit 1.
- The same six characters,
  and `$`,
  in the middle of a `PathExists=` or `WorkingDirectory=` value:
  the loader printed
  nothing about the path unit or those lines.
- Two ways out I tried by hand-editing the written service:
  `$` written undoubled loads (exit 0);
  a backslash written inside single quotes,
  or as the escape `\x5c`,
  is still refused.

What the man pages bear out,
and what they do not,
read in the three pages and `systemd.syntax(7)`:

- Bear out:
  the trailing backslash.
  `systemd.syntax(7)`:
  "Lines ending in a backslash are concatenated with the following line while reading and the
  backslash is replaced by a space character."
  The `$`:
  `systemd.service(5)` says "to pass a literal dollar sign,
  use '`$$`'" and also "the first argument (i.e. the
  program to execute) may not be a variable",
  which points at the program word being left alone,
  but the page never says whether `$$` collapses there;
  the loader's output above is what says it does not.
- Do not bear out:
  the refusal of the backslash,
  the double quote,
  the single quote,
  `*`,
  `?` and `[`.
  `grep -i` over the five rendered pages for "special characters",
  "glob" and "backslash" finds "special characters"
  only for the prefix table of `ExecStart=` (`@`,
  `-`,
  `:`,
  `+`,
  `!`,
  `|`) in `systemd.service(5)` and for
  `StandardInputText=` in `systemd.exec(5)`,
  "glob" only for condition operators and `PathExistsGlob=`,
  "backslash" only for quoting and environment-file escapes,
  and no sentence about a character refused in the program
  path.
  The pages tell a writer to double a backslash and escape a quote,
  which is what the tool does,
  and the manager then refuses the path anyway.
  That refusal rests on the manager's loader (observed above) and its source,
  which I read (below).

What follows the write,
read in the manager's source at tag `v262` (fetched with `gh api` into the scratch folder;
this workstation runs 262.2):

- `src/core/load-fragment.c`,
  `config_parse_exec` (lines 1006 to 1010):
  `string_is_safe(path, 0)`,
  and on a miss
  `Executable path contains special characters`,
  returning `-ENOEXEC`.
  `src/basic/string-util.c:1157-1189`:
  with flags 0,
  `string_is_safe` refuses a backslash,
  a character of `QUOTES`
  (`"` and `'`) and a character of `GLOB_CHARS` (`*?[`),
  both defined at `src/fundamental/string-util.h:17,19`.
  So the loader's refusal is the source's own,
  for exactly the six characters.
- `src/core/unit.c:1761-1766`:
  `-ENOEXEC` makes the unit `UNIT_BAD_SETTING`,
  not loaded.
  `unit.c:2012` makes `unit_start` call the path unit's `path_test_startable` (`src/core/path.c:897`),
  which calls
  `unit_test_trigger_loaded` (`unit.c:6436-6450`):
  "Refusing to start,
  unit %s to trigger not loaded."
  with `-ENOENT`.
- So,
  reasoned and not run (the bound):
  for the six characters and the trailing backslash,
  `start` of the path unit is
  refused after `enable --no-reload` made its link,
  and the command ends 1 with the manager's words,
  not with the
  success sentence.
  Its own sentence then says "a person can enable mpm-shadow-prune.path on a machine whose user manager answers",
  which is the wrong remedy,
  and the path unit stays enabled and is refused again at every login.
- For `$` the service loads,
  `start` succeeds,
  and `the_service_install_verb.rs:196-201` prints the success sentence;
  the first trigger starts a service whose program is not there,
  which is the state README:3290 to 3297 says a
  container run measured:
  the start limit,
  then the path unit `failed`.

Met by a real run:
no;
each state is reproduced at the manager's loader,
and none by a manager starting the unit.
What is lost when it meets:
the pass never runs;
for `$` the person is told it will;
nothing is deleted and no wrong folder is entered.
A path with `'` or `[` in a checkout's name is the likeliest meeting (a folder such as `Bob's repos/`).

Cheapest change:
refuse the six characters and a trailing backslash of the `WorkingDirectory=` value in
`the_character_no_unit_file_carries` with the sentence it already uses for a line break,
and write `$` undoubled in the program word (or refuse it too);
one control per character that runs `systemd-analyze verify` on the written text rather than comparing with a copy
of the encoder,
which is how the merge owner said the existing controls work.

### M2: for names the version order cannot sort, "the two newest" is whatever the directory lists first

The README says any tool keeps "its two newest finished versions and every version a known lock pins" (README:3056)
and the owner's answer of 2026-11-15 is "Only keep the newest 2 of any tool" with "Newest two plus pinned".
The code keeps the first two finished names of a list it sorts with `compare_versions`,
and for a name that is not made of numbers and dots `compare_versions` answers Equal.

Read:

- `the_versions_the_pass_keeps.rs:113` sorts the finished names with
  `ordered.sort_by(|left, right| return compare_versions(right, left))` and `:122` takes the first two.
- `src/version.rs:229-247` (`numeric_core`):
  a core piece that does not parse as a number becomes 0
  (`piece.parse::<u64>().unwrap_or(0)`),
  so `b1391` and `b1399` are both `[0, 0, 0]`;
  `pre_release` (`:263`) finds no hyphen;
  `compare_versions` (`:473-507`) then returns Equal.
  `sort_by` is stable,
  so Equal names keep the order the listing gave:
  `version_names` (`published_archive.rs:205-230`,
  `cargo_installs.rs:176-196`) lists with `read_dir` and sorts with the
  same comparator,
  so that order is the file system's.
- This repository's own locks hold such names today (ran,
  `jq` over the two locks):
  `llama.cpp` `b9829` and `github:lemonade-sdk/llamacpp-rocm` `b1399`,
  and a git revision for `cargo:https://github.com/slint-ui/slint` (a 40-digit hex name has the same shape).

Ran,
with the downloaded binary on disposable stores (`keep/archive-order-fixtures.txt`),
the same four finished
versions each time,
one of them pinned by the machine-wide lock:

- Control,
  names the order can sort (`1.0.1 1.0.2 1.0.8 1.0.9`,
  `1.0.9` pinned):
  a dry run would delete `1.0.1` and
  `1.0.2`,
  which is the rule as written.
- `b1391 b1392 b1398 b1399`,
  `b1399` pinned,
  listed by the file system as `b1391 b1398 b1392 b1399`:
  it would delete `b1392`,
  keep `b1391` and `b1398` as "the two newest",
  and keep `b1399` as pinned.
- The same names,
  `b1391` pinned,
  listed as `b1399 b1398 b1392 b1391`:
  it would delete `b1392` and keep `b1399`
  and `b1398`.
  The result follows the listing order and not the numbers.

The real store met it,
without my doing anything:
the dry listing of the machine-wide store
(`keep/real-store-dry-run-machine-wide-scope.raw`) names `toolchain-global/github-lemonade-sdk-llamacpp-rocm/b1398`
for deletion,
while `b1391` and `b1392`,
older and unpinned,
are not named.
All four folders carry the completion marker (`.mpm-shadow-installed`),
and only `b1399` is pinned
(`jq` over the 35 lock files that exist among the worktrees `git worktree list` names and the machine-wide config).
Why `b1391` and `b1392` stay is a second matter (a version born before the newest unreadable process started stays,
see check 3),
and that rule explains `b1391` and not `b1392`,
which was born after it (2026-11-30T01:48:21).
`b1392` stays only because the file system listed it among the first two (inferred from the fixtures;
I did not trace
the real run through a debugger).

What is lost when it meets:
one old,
unpinned version is kept in place of a newer one,
and the newer is deleted:
here a folder that uses
1452 MiB (`du --summarize --block-size=1M` of `b1398`) which a worktree wanting `b1398` downloads again.
Reasoned,
not met:
where the newest version is not pinned when a pass runs (a lock that moved back,
an install whose
lock row is not yet written),
the newest can be the one deleted.

Cheapest change:
when two finished names of one tool compare Equal and differ,
keep both and say so in one line
(the pass already says one line for a copy it cannot judge),
or order Equal names by the completion marker's time;
one control with the four names above.

### M3: while any process that hides its record is running, a pass deletes only what was born after the newest such process started

The owner's rule (decision record lines 8219 to 8225;
README:3136 to 3162):
"a process that hides what it runs keeps a
version unless that process started before the version existed".
The code keeps a version when any such process started at or after the version's birth,
not when it started before it.

Read:

- `what_the_running_processes_hold/one_version_directories_answer.rs:147-220` (`keeps`):
  for each process whose record
  was refused,
  `if started + 1 <= born { continue }`,
  otherwise `return true`,
  so one hidden process that started
  after the version was born keeps it.
- `the_walk_over_the_process_table.rs:340-402` and `:529-550`:
  a process counts as hidden when a read of its `exe`,
  `cwd`,
  `fd` or `maps` fails with any error but "no such file";
  a process whose `/proc/<pid>` is another account's is
  skipped (`:712-734`).
  A zombie's `exe` link answers "no such file" (ran,
  `os.readlink` gives errno 2),
  so it is read as ended and does not count.

What it does,
ran on a disposable store with the downloaded binary and a process that sets `PR_SET_DUMPABLE` to 0 on
itself (`keep/hidden-process-age-rule-fixture.txt`):
versions `1.0.0` and `1.1.0` born,
two seconds,
the hidden process
started,
two seconds,
`1.2.0`,
`1.3.0` and `1.4.0` born (`1.4.0` pinned),
so `1.0.0`,
`1.1.0` and `1.2.0` are outside
the two newest and unpinned:

- with the process alive:
  the dry run names `1.2.0` only;
- after it ended:
  it names `1.2.0`,
  `1.0.0` and `1.1.0`;
- with a second such process started after all five were born:
  "nothing to delete".

A real run met it,
on this machine:
this account has five running processes whose record is refused
(a user service manager and its helper,
the desktop compositor,
an authentication agent and a password manager;
all started 2026-11-29T05:19:17 to 05:19:26,
the last login) and two zombies that do not count.
Four entries that the two-newest rule would let go are kept,
and each was born before that moment
(`stat --format=%w`):

- `cargo/md-viewer/0.3.15`,
  28 MiB,
  born 2026-11-28T18:26:13;
- `aws/2.42.5`,
  136 MiB,
  born 2026-11-28T18:24:10 (the lock pins `2.43.3`,
  and `2.42.6` is the second newest);
- `github-lemonade-sdk-llamacpp-rocm/b1391`,
  1429 MiB,
  born 2026-11-28T18:24:51;
- `downloads/android-sdk-23.0-commandlinetools-linux-16111833_latest.zip`,
  181,052,239 bytes,
  born 2026-11-18T22:07:41.

The three entries the dry listing does name were all born after that moment
(`md-viewer/0.3.19` 2026-11-30T01:48:44,
`b1398` 2026-12-04T17:34:08,
the 24.0 zip 2026-12-03T02:14:29).
Seven of seven fall on the side the rule predicts;
the real pass was not traced through a debugger (inferred from the
births and the fixture).

The consequence follows from the comparison and from the order of logins,
so it is reasoned:
each login starts such processes after every version then on disk was born,
so a version that outlives the session it
was born in is kept while any later session lives,
and the next session is later still.
Only a version installed in this session,
after its processes started,
can be removed,
and only until the next login.
So on this account the "at most two newest finished versions" of README:3056 holds for what was installed since the last
login,
and not for anything older.
What is lost:
disk,
not work,
and the amount grows by every superseded version at every login:
about 1.7 GiB in the four entries above today.
The README states the rule and the owner's words,
and not this effect.

Cheapest change:
put the effect and the four entries to the owner as one question (whether a login session's own
unreadable processes should hold a version),
since the rule is the owner's words and the code obeys them;
the code change cannot be sized before the answer.

## Low

Each Low is stated in the fewest words that carry its evidence,
whether a real run met it,
and the cheapest change.

### L1: a pass that refuses after it removed the marker says "nothing was deleted"

Read:
`prune_cargo/the_prune_itself.rs:225` removes the marker first;
the refusals at `:266` (`known_locks(...)?`),
`:299-301` (an unreadable known lock),
the missing-lock refusal after it
and `:318` (`named_by_all(...)?`,
a row this build cannot read) return without `after_removing`,
while `prune_cargo/what_a_failed_run_says_it_removed.rs:9` and `:47` say "a failure after a removal must name what is
gone and never say that nothing was deleted".
Ran,
on the disposable machine-wide store (`keep/prune-fixture-step2-refused-run.txt`):
`prune --global --toolchain --lock <a file that is not there>` ended 1 with
`the --lock file <path> cannot be read: No such file or directory (os error 2); nothing was deleted`,
and afterwards `an-install-finished` was gone and every version was still there.
The README says what the order costs in its own words (README:3307,
"a pass that removes the marker and then refuses
leaves none,
so nothing starts that pass again until the next install leaves a marker"),
so the behaviour is stated;
the printed sentence is the part that is not true.
No real run has met it (my two real dry runs read all locks without a refusal).
What is lost:
no version;
one retry,
and the journal's sentence hides that.
Cheapest change:
pass `&removed` through `after_removing` at those four returns,
so the sentence names the marker;
whether a refused pass should leave the marker for a retry is the owner's,
and the start-limit loop the owner's answer
describes is what leaving it would cost.

### L2: an update on a night with no network ends 3 and says "already current"

README:1432 says "A run that could resolve nothing at all is a failure and writes nothing,
which is what an
unreachable registry met before this rule existed",
and `update --help` says "1 means nothing was written (... the
run could resolve no tool at all ...)".
Read:
`update/the_update_itself.rs:308` counts a run as resolved when any outcome is not `Failed`,
and an entry whose
request is exact and already in the lock is kept "without a lookup" (`update_resolve.rs:257-262`,
`resolve_origin`),
which is outcome `Pinned`;
this repository's lock has one such row,
`llama.cpp` at `b9829`.
Ran:
a copy of this repository's `toolchain.plan.jsonc` and `toolchain.lock.json` in a scratch checkout,
a plain `mpm-shadow update` inside `bwrap --unshare-net` ended 3 and printed 68 `held` lines,
one `pinned` line and
`toolchain update: toolchain.lock.json is already current (0 tools moved, 68 tools held)`;
the lock was byte-identical afterwards (`keep/update-offline-night-stdout.txt`).
The daily update's own reader documents this night and tells it apart by the `pinned` line
(`package/monorepo-task/core-exec/src/daily-update-update-report.ts`,
the paragraph "One night looks like a night of
many holds without being one"),
so the caller is not caught out;
the README sentence and the last line are.
What is lost:
nothing is written;
a person reading only the last line is told the lock is current.
Cheapest change:
one sentence in the README that a kept exact request counts as a resolution,
and a last line that
does not say "already current" when every other tool was held.

### L3: the `--no-enable` sentence names a command that does not start the unit

`the_service_install_verb.rs:171-175` says "a person enables mpm-shadow-prune.path with `systemctl --user enable
mpm-shadow-prune.path`,
and nothing starts the pass until then",
and `man systemctl` says `enable` "does not have the
effect of also starting any of the units being enabled",
so the pass waits for the next session start (read,
not run;
nobody has met it;
nothing is lost);
print `enable --now` or name `start` as well.

### L4: the refusal for a machine-wide run names the checkout's install

Ran:
`service-install --global --unit-directory <scratch>` with no exposure link printed
`<store>/exposure/mpm-shadow is not there, so the unit would run nothing; run 'mpm-shadow install' first, which links
the installed program into this scope's exposure folder` and ended 1.
README:1068 to 1100 ("The scope word of a printed command") says a machine-wide run's command carries `-g` after its
verb,
and gives the issue-6402 case:
the plain command,
pasted outside a checkout,
is a second refusal.
The listing that excuses this sentence,
`tests/printed_remedy/every_command_the_source_prints_is_a_listed_site.rs:189-194`,
says the plain `mpm-shadow install` is "the install of the scope this command was asked for",
which is false for
`--global`.
Source:
`the_service_install_verb.rs:107-113`.
Met by a run (this one);
lost:
one wrong paste.
Cheapest change:
build the sentence with `the_command(scope.kind, "install", ...)` as `prune` does,
and drop the listing.

### L5: a checkout's unit belongs to the checkout it was written from, and a second run is read only at a reload

For a checkout scope `ExecStart=` is under `<checkout>/.cache/toolchain-bin` (`toolchain/scope.rs:499`) and
`WorkingDirectory=` is that checkout,
so once this repository removes that worktree each trigger fails to start
(README:3290 to 3297:
the start limit,
then the path unit `failed`),
and a second run replaces the files in place
(`the_service_install_verb.rs:151-169`) under `enable --no-reload`,
which leaves a loaded unit's text as it was until a
reload (the container record's own log,
line 652,
shows the "changed on disk" warning).
Read and reasoned,
not met,
nothing deleted;
say in the README and in the last line which checkout the pair is bound to
and that a replaced pair is read at the next reload or login.

### L6: the help text and two README sentences say less, or something else, than the code does

- `prune --help` for `--toolchain` (`keep/run-prune-help.txt`) says it deletes versions "no known lock names";
  the code keeps the two newest finished versions,
  every pinned one and every version a running process holds,
  and also removes the marker (`the_marker_the_pass_removes.rs`),
  the flat downloads
  (`the_flat_downloads_a_finished_install_left.rs`) and hidden installs.
  The README's own `prune --toolchain` bullet (README:948 to 968) names none of the marker and the flat downloads.
- README:3126 says the process answer is asked "at each of its three deletion sites";
  the code asks it at four
  (the cargo versions `the_prune_itself.rs:387`,
  the release archives,
  the walk,
  and the flat downloads,
  `:518-538`) and not at the hidden names (`prune_hidden_siblings` takes no process argument).
  README:3180 counts "all four deletion sites" for the lock read taken again,
  which matches (cargo,
  archives,
  walk,
  hidden names).
- `service-install --global`'s help is the generic "Act on the machine-global toolchain";
  the flag also decides the
  command in the unit (`prune --global --toolchain`) and the store whose marker it watches.
Read and ran (the two help texts);
  no real run depends on any of it.
Cheapest change:
  three edits of words.

### L7: the README's own pre-release rule is not met for alpha.35

See check 5:
the file the README says holds a section for every round has none after alpha.29,
and the note names neither the newest round nor that file.

### L8: three small states

- The refusal's "(at byte N of the path)" counts characters (`the_unit_grammar_a_path_goes_into.rs:87,105`,
  `chars().enumerate()`):
  for a checkout named `cé<newline>x` it printed `byte 107` and the byte offset is 108 (ran).
- A relative `XDG_DATA_HOME` is written as it is,
  and the loader refuses both units (`PathExists= path is not
  absolute`,
  `Neither a valid executable name nor an absolute path`;
  ran);
  nobody has met it and nothing is deleted;
  refuse a path that is not absolute where the control characters are refused.
- Successful passes count toward the service's start limit (`systemd.unit(5)`:
  "all kinds of starts"),
  and the
  container record measured a failing pass only;
  I did not measure how long a pass takes or how close installs end here.

## Check 3: what the pass removes and what it keeps

### The order of one pass, and each deleting site

Read in `prune_cargo/the_prune_itself.rs` (`prune_toolchain`,
lines 193 to 540):

- `:225` removes the marker (a dry run lists it and leaves it:
  `the_marker_the_pass_removes.rs`,
  the `if dry_run` arm).
  Then the versions are listed,
  the process table is read once,
  the version directories are listed,
  every known lock is read (`:266`),
  an unreadable known lock (`:299`),
  a missing own lock and a row this build cannot
  read (`:318`) refuse,
  and only then does a deletion begin.
- Deleting sites,
  with what each asks (read;
  the dry-run guard is `if !dry_run` in each):
  - cargo versions (`:361-516`):
    process hold asked (`:387`);
    lock read again (`a_known_lock_names_this_now`).
  - release archives of this repository (`the_release_archives.rs:86-165`):
    process hold (`:124`),
    lock read again.
  - the walk over the archive,
    git-build,
    go and Android directories
    (`the_version_directories_under_the_toolchain_root.rs:763-905`):
    process hold first,
    then the finish shown twice,
    then the lock read again;
    the copy is renamed to a hidden name before anything in it is unlinked.
  - hidden installs (`the_hidden_installs_it_names.rs:~430-480`):
    no process hold;
    lock read again;
    judged by whether the installer has provably ended.
  - flat downloads (`the_flat_downloads_a_finished_install_left.rs:165-283`):
    process hold;
    no lock read (a download is
    no version);
    keeps a name ending `.download` and a folder.
  - the empty crate folder (`the_prune_itself.rs:498-516`):
    `remove_dir`,
    which refuses a folder that is no longer empty.
- Every site's order was checked by reading;
  the dry-run behaviour was ran (below).

### What it keeps for each kind of tool (read, and ran on a disposable store with the released binary)

- A crate or tool this repository does not publish:
  the two newest finished versions and every version a known lock
  names (`the_versions_the_pass_keeps.rs:95-139`,
  called from `plan_prune` and the walk).
  Control,
  ran:
  `cargo/fd-find` with four finished versions,
  `1.3.0` pinned,
  listed by the dry run as
  `an-install-finished`,
  `1.0.0` and `1.1.0` to delete (`keep/prune-fixture-step1-dry-run.txt`);
  the real runs deleted the same two versions over two passes and kept `1.2.0` and `1.3.0` (`step3`,
  `step4`).
  This is the rule the README states (README:3056),
  for names the version order can sort;
  for others see M2.
- A crate this repository publishes:
  while a known lock names it,
  every version not older than its newest finished one;
  every older one goes,
  pinned or not;
  none is kept when no lock names it (`plan_prune`,
  `the_rule_that_decides_what_goes.rs:81-150`,
  and the sentence in `the_known_locks_read_again.rs`).
  The README says the same (README:3065-3080);
  the "pinned" half is the stricter record the README cites.
- A tool directory no known lock names still keeps its two newest finished versions,
  and the pass prints a line for
  the folder (`the_tool_folders_no_known_lock_names.rs:102`);
  a copy with no completion marker is kept and named in a line on standard error.
- A version a running process holds stays.
  Ran:
  a `sleep` standing in `cargo/fd-find/1.0.0` (outside the two newest,
  unpinned):
  the real pass deleted the
  marker and `1.1.0`,
  kept `1.0.0`;
  after the process ended,
  the next pass (with a marker left again) deleted `1.0.0`
  (`keep/prune-fixture-step3-real-run-with-a-held-version.txt`,
  `step4`).
  So a held version "is looked at again at the next pass",
  as README:3162 says.
  A process whose record this account cannot read is judged by two times:
  `the_walk_over_the_process_table.rs` keeps only processes whose `/proc/<pid>` is this account's (`:712-734`),
  and
  `one_version_directories_answer.rs:147-220` keeps a version unless every such process started a whole second before the
  version was born (`:212`,
  `started + 1 <= born`,
  else `return true`).
  The effect of that comparison is M3.
- When a lock cannot be read:
  the first read refuses the run (see L1 for the marker),
  a row this build cannot read
  refuses it too,
  and the read taken again before each deletion keeps the version it cannot rule out.
  Ran,
  the refusal and the marker;
  not ran,
  the read taken again (the controls named
  `a_version_a_lock_cannot_be_read_for_when_the_deletion_comes_stays` and
  `a_version_a_lock_gains_a_row_for_while_the_prune_runs_stays` exist;
  I did not run them).

### The real dry listing, and whether the code bears out "keeps everything else"

Ran,
with the downloaded binary at 2026-12-06T05:27:37-05:00,
exit 0 both times,
no line on standard error
(`keep/real-store-dry-run-repository-scope.raw`,
`keep/real-store-dry-run-machine-wide-scope.raw`):

```text
would delete ~/.local/share/monochromatic-dev/toolchain/an-install-finished
would delete ~/.local/share/monochromatic-dev/toolchain/downloads/android-sdk-24.0-commandlinetools-linux-17093898_latest.zip
would delete ~/.local/share/monochromatic-dev/toolchain-global/cargo/md-viewer/0.3.19
would delete ~/.local/share/monochromatic-dev/toolchain-global/github-lemonade-sdk-llamacpp-rocm/b1398
```

These are the four entries the session saw.
Sizes (ran,
`du`/`stat`):
the zip is 172,115,615 bytes,
`md-viewer/0.3.19` is 28 MiB,
`b1398` is 1452 MiB.

Does the code bear out that a pass keeps everything else?
Yes for every entry I traced,
and by three rules,
one of which makes the README's "at most two" untrue here (M3):

- `md-viewer`:
  `0.3.21` and `0.3.22` are the two newest and `0.3.22` is pinned;
  `0.3.15` stays by the age rule of M3.
- `aws`:
  `2.43.3` is pinned and `2.42.6` is second newest;
  `2.42.5` stays by the age rule.
- `llamacpp-rocm`:
  `b1399` is pinned;
  `b1391` stays by the age rule;
  `b1392` stays only by the listing order of M2.
- The Android archive `android-sdk-23.0-...zip` stays by the age rule (it is a flat download,
  kept when a hidden
  process may hold it).
- Every entry the listing names was born after the newest unreadable process of this account started,
  and each entry
  it does not name,
  though outside the two newest and unpinned,
  was born before (M3 holds the births).
  I inferred this from the births and the disposable fixture;
  I did not trace the real pass through a debugger.

What a pass does to this machine when the unit is first enabled:
a marker exists now in the repository store
(`~/.local/share/monochromatic-dev/toolchain/an-install-finished`),
and a path unit started with its file in place starts
the service at once (`the_units_that_start_the_pass.rs:15-16`;
the container record),
so the first `service-install`
here runs one pass and removes the four entries above.

## Check 4: the exit codes and the held tool (alpha.34)

Read the README's "Exit codes" (README:5137 to 5185) and "A tool whose lookup fails is held" (README:1421 to 1464)
against `update/what_an_update_did.rs:163-185`,
`update/the_update_itself.rs:180-300`,
`update/the_update_report.rs`,
`update/the_update_entry_points.rs`,
`commands/the_update_and_outdated_verbs.rs`,
`sync/preparing_the_lock.rs` and
`constants.rs` (the alpha.33 to alpha.34 diff),
and ran `update --help` (`keep/run-update-help.txt`) and one offline
`update` (L2):

- Status 3:
  `the_status_of_the_work(check)` answers 1 for a failure or (for `outdated`) a movement,
  3 (`THE_UPDATE_HELD_TOOLS_EXIT_CODE`) when `!check` and a tool was held,
  else 0.
  So 3 comes even when nothing moved,
  `outdated` never answers it,
  and a failure still wins:
  as README:5161 to 5170 says.
- Which runs hold:
  only a plain `update` (`failed_lookups` is `Fails` when `check` or names were given,
  and `preparing_the_lock.rs` passes `Fails` for `install`),
  as README:1455-1458 says.
- What a hold keeps:
  the lock's own row,
  declaration included,
  and none for a tool the lock has no row for
  (`the_update_itself.rs:~206-222`);
  the lock is written only when its text differs (`:~243`),
  which is why a night with
  only holds prints `is already current (N tools moved, M tools held)` and writes nothing,
  as the README says.
- The line per held tool:
  `held      <id>  <reason>` (`the_update_report.rs`),
  on standard output,
  one per tool,
  and the
  last line carries `{moved} tools moved, {held} tools held`;
  ran,
  the offline night printed exactly that shape,
  with the reason `...: the request failed: client error (Connect)`.
- The one place the README and the code differ is L2 (a kept exact request counts as a resolution).
- The caller named in the README ("a caller that lands the lock") exists:
  `package/monorepo-task/core-exec/src/daily-update-update-report.ts` reads the status 3 and the `held` lines.

## Check 5: the release note

The note,
from the release commit's subject:
"A prune pass removes tool versions no lock names;
an install leaves a
marker and service-install writes a path unit that starts the pass (issue 6381)."
It is 150 characters (`wc -m`),
inside the README's limit of 200 (README:5188;
`package/crate-release/cli/README.md`,
"Release options").
The release page (`gh release view`,
`body`) holds none of it:
"monochromatic-mpm-shadow v0.2.7-alpha.35.
Not published
to crates.io ... Linux only ... Verify an archive with sha256sum --check ...",
so a person on the release page reads no
change at all (the README itself says this of alpha.26).

Against "What a release note must hold" (README:5186 to 5214):

- The rule:
  a release carrying more than one round names the newest round and the file that holds the others,
  and `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` "holds a section for every round the release
  carries" with a "first shipped" line.
  This release carries several rounds (merged `a6e0d75341` to `0dec684d35`).
  The note names neither the newest round nor that file,
  and the file has no section for them:
  `grep -n -E '6381|6917|alpha\.3[3-5]'` over it finds nothing,
  its last `## ` heading is "The alpha.29 read"
  (line 4730 of 5,150),
  and the reads of alpha.30,
  alpha.31 and alpha.32 are separate files in `doc/`.
  So either the README rule is out of date or the file is behind;
  I could not tell which from the repository
  (L7).
  Cheapest change:
  one sentence in the README naming where rounds after alpha.29 are recorded.

Against the diff,
what the note says and what the code does:

- "removes tool versions no lock names":
  the rule keeps the two newest finished versions even when no lock names them,
  keeps every version a running process holds,
  and for a tool this repository publishes keeps the newest finished one
  and removes older ones even when a lock names them (check 3).
  It also removes the marker,
  the flat downloads an earlier release left,
  and hidden installs,
  none of which is a
  "tool version".
- "service-install writes a path unit that starts the pass":
  it writes two files (a path unit and a service) and,
  unless `--no-enable`,
  enables and starts the path unit with `systemctl --user`;
  nothing starts a pass until a person runs
  it.

What it leaves out that a person installing needs:

- Nothing runs until `mpm-shadow service-install` is run,
  and where no user manager runs nothing ever cleans up
  (README:1054-1058);
  the note reads as if installing the release did it.
- The first `service-install` starts a pass at once when a marker already exists,
  and here one does,
  so it removes the
  four entries above,
  including `b1398` (1452 MiB) and an Android archive (172 MB) a person may want
  (decision record,
  "NOT YET SHOWN",
  and `the_units_that_start_the_pass.rs:15-16`).
- Which store it cleans:
  the pair is one per account,
  a second run replaces the first,
  and a checkout's pair is bound to
  that checkout (README:1018-1023;
  L5).
- What a pass keeps:
  two newest finished versions,
  every pinned one,
  every version a running process holds,
  and what a
  login's unreadable processes may hold (check 3).
- `install` now ends 1 when it cannot write the marker (`the_install_verb.rs:217-219`),
  and `--lockfile-only` leaves none.
- A pass that refuses leaves no marker and so no retry until the next install (L1);
  a pass that cannot start loops to the
  start limit and leaves the path unit `failed` (README:3290-3297).
- A flat download another install has finished and not yet opened can be removed by a pass,
  and that install then ends
  with `uv`'s own error and is run again (README:3296 to 3304;
  the container run of 2026-12-05).
- A path with a character the manager refuses gives a unit that never runs,
  with a success message (M1).
- `prune --toolchain` still runs by hand,
  and `--dry-run` lists the marker and leaves it.

## Not verified

- Nothing was built and no test suite was run;
  I opened no test log,
  and I read no test file,
  so which controls pass in
  the release build is not known to me.
  No control named here was run except the ones I wrote as scratch harnesses (`scripts/` in the scratch folder).
- The account's own manager was never asked anything (the bound),
  so:
  that a manager starts the pair,
  that the path unit
  fails on its first trigger after a service the loader refused,
  what the manager does with a second run's replaced
  files,
  and the pass's duration and the interval between installs on this machine are not measured.
  `systemd-analyze verify` is the loader's answer,
  not a manager's start;
  the manual does not say whether `verify`
  contacts the running manager,
  so I ran it in a sandbox where no manager socket exists.
  In that sandbox `systemd-analyze` failed with `Failed to create directory '/run/fake-runtime/systemd/': Permission
  denied` until I made the folder `systemd` inside its runtime folder first;
  I did not diagnose why.
- A path with bytes that are not text could not be run:
  this file system refused to make such a folder name
  (`mkdir: Invalid or incomplete multibyte or wide character`),
  so the refusal at `the_unit_grammar_a_path_goes_into.rs:140-148`
  was read only.
- The manager's source was read at tag `v262` for `config_parse_exec`,
  `string_is_safe`,
  `unit_start`,
  `path_test_startable` and `unit_test_trigger_loaded` only;
  how `systemctl start` words the refusal at its end is not
  run,
  so "the command ends 1" for the six characters is reasoned.
- The README was read at the passages named under "How I read" and not end to end.
  Source not read:
  `the_walk_over_the_process_table.rs` past line 80 except the account test,
  `what_the_known_locks_name.rs` and `what_the_known_locks_name/the_read_of_every_known_lock.rs`,
  `a_row_of_a_lock_this_build_cannot_read.rs`,
  `the_tool_folders_no_known_lock_names.rs`,
  `the_copies_kept_for_want_of_a_marker.rs`,
  `the_lock_a_control_rewrites_while_the_prune_runs.rs`,
  the bodies of the 2026-12-05 container record,
  and every test file of the 61.
- Processes in other mount namespaces (a container holding a bind mount of the store) show different paths in
  `/proc/<pid>/maps` and `cwd`;
  whether a pass sees them as holders I did not check.
- The pass's decisions on the real stores were read by the dry run's output,
  not traced;
  why `b1392` stays (M2) and why the
  four older entries stay (check 3) are inferred from fixtures,
  births and process start times.
- The other three crates' tags and the aarch64 archive were not compared.

Finished after 2026-12-06T05:50:21-05:00 (the last `date --iso-8601=seconds` before the closing edit) by one same-vendor reader;
second pass of `213af73ce335ddc2e6a42730ec0249bfe6a0d04c` through `c7cd7099878a714b49e603aa4fd36a3ec18b39e0` to
`7a7acfc32d85e21a0bc5f796560dc2dfb6c3a635`.
