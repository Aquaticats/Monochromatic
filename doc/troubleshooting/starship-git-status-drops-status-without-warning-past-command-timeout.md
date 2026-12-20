# Starship 1.28.0 to 1.28.1: in-process `git_status` drops status without a warning past `command_timeout`, so a changed tree looks clean

Diagnosed 2026-12-20T09:10:11-05:00 by a Pi session working for the owner.
Unapproved and non-final.
No second reviewer checked this record.
The owner said on 2026-12-20 that Starship is "soon to be deprecated by us".
Nothing is filed upstream;
the owner did not ask for a filing.

## Symptom

In this checkout (41,834 tracked files),
on 2026-12-20T08:14:08-05:00,
Starship 1.28.0 took 524 ms in `git_status`
and the owner's prompt showed `[$]` instead of the `[$✘!]` it showed a minute before.
Ninety seconds later the tree held 75 deleted,
7 modified and 1 untracked file.
A second run with trace logging took 476 ms;
its status was not captured.
Runs after that took 66 to 69 ms and printed `[$✘!?]`.
Why that scan passed 500 ms is not established:
it overlapped a search of the whole checkout,
and three later runs with the same search running took 91 to 118 ms and printed the right status.

When the in-process scan runs past `command_timeout`,
Starship prints no status symbols at all
and writes no warning.
With `[git_status] use_git_executable = true` the status is also absent at timeout,
but Starship writes these two lines (ANSI color stripped,
`<path to git>` standing for the resolved binary):

```text
[WARN] - (starship::utils): Executing command "<path to git>" timed out.
[WARN] - (starship::utils): You can set command_timeout in your config to a higher value to allow longer-running commands to keep executing.
```

The default `command_timeout` is 500 ms.
`starship print-config command_timeout` printed:

```text
# Warning: This config does not include keys that have an unset value

command_timeout = 500
```

The trigger is the default in-process gitoxide status path
(`use_git_executable = false`) on a working tree whose status scan outlasts `command_timeout`.
A fixture of 40,000 tracked files with one modified and one deleted file shows the cutoff:
the module prints `[✘!]` at 5000 and 500 ms,
and prints nothing at 20 ms or less.
The cutoff depends on how long the scan takes on that host at that moment.

## Root cause

1.  The default configuration keeps the in-process gitoxide path.
    `GitStatusConfig::default` sets `use_git_executable: false`
    at [`src/configs/git_status.rs:67`][git-status-config-default],
    and `get_repo_status` tests it before the gitoxide branch
    at [`src/modules/git_status.rs:338`][git-status-v1-28-0-branch].

    ```rust
    // starship/src/configs/git_status.rs:67
                use_git_executable: false,
    ```

    ```rust
    // starship/src/modules/git_status.rs:338
        if repo.use_git_executable(config.use_git_executable)? {
    ```

2.  On that path Starship starts a timer thread that sets an atomic flag
    after `command_timeout` milliseconds,
    at [`src/modules/git_status.rs:375-388`][git-status-v1-28-0-timer].
    The default value is 500 ms at [`src/configs/starship_root.rs:164`][starship-root-v1-28-0-timeout].

    ```rust
    // starship/src/modules/git_status.rs:375-388
            let is_interrupted = Arc::new(AtomicBool::new(false));
            std::thread::Builder::new()
                .name("starship timer".into())
                .stack_size(256 * 1024)
                .spawn({
                    let is_interrupted = is_interrupted.clone();
                    let abort_after =
                        std::time::Duration::from_millis(context.root_config.command_timeout);
                    move || {
                        std::thread::sleep(abort_after);
                        is_interrupted.store(true, std::sync::atomic::Ordering::SeqCst);
                    }
                })
                .expect("should be able to spawn timer thread");
    ```

    ```rust
    // starship/src/configs/starship_root.rs:164
                command_timeout: 500,
    ```

3.  The flag is handed to gix's status walk at [`src/modules/git_status.rs:433`][git-status-v1-28-0-interrupt]:

    ```rust
    // starship/src/modules/git_status.rs:433
                .should_interrupt_owned(is_interrupted.clone());
    ```

4.  After the status loop,
    the code checks the flag and replaces the whole status with a default one,
    keeping only ahead and behind,
    at [`src/modules/git_status.rs:538-544`][git-status-v1-28-0-reset].
    The block logs nothing.

    ```rust
    // starship/src/modules/git_status.rs:538-544
            if is_interrupted.load(std::sync::atomic::Ordering::Relaxed) {
                repo_status = RepoStatus {
                    ahead: repo_status.ahead,
                    behind: repo_status.behind,
                    ..Default::default()
                };
            }
    ```

    Every staged,
    modified,
    deleted,
    renamed,
    typechanged and untracked count is reset.
    The change list is reset too.
    Ahead and behind survive through the two copied fields.
    The stash count is fetched separately by `get_stashed`
    at [`src/modules/git_status.rs:231-237`][git-status-v1-28-0-stash],
    so a stash symbol can remain while the status counts vanish.

    ```rust
    // starship/src/modules/git_status.rs:231-237
        pub fn get_stashed(&self) -> &Option<usize> {
            self.stashed_count.get_or_init(|| {
                get_stashed_count(self.repo).or_else(|| {
                    log::debug!("get_stashed_count: git stash execution failed");
                    None
                })
            })
        }
    ```

5.  The external-git path instead calls `repo.exec_git`
    at [`src/modules/git_status.rs:356`][git-status-v1-28-0-exec-git],
    which goes through `exec_timeout`.
    That helper logs two warnings on timeout at [`src/utils/mod.rs:799-805`][utils-v1-28-0-timeout-warning]:

    ```rust
    // starship/src/modules/git_status.rs:356
            let status_output = repo.exec_git(context, &args)?;
    ```

    ```rust
    // starship/src/utils/mod.rs:799-805
            Ok(None) => {
                log::warn!("Executing command {:?} timed out.", cmd.get_program());
                log::warn!(
                    "You can set command_timeout in your config to a higher value to allow longer-running commands to keep executing."
                );
                None
            }
    ```

    The in-process path never calls `exec_timeout`,
    so it has no equivalent warning.

6.  The reset block is unchanged at tag `v1.28.1`
    (commit `0403b337f33fd8c73a4528ff58fb1f2b2ebaa02b`,
    lines 538 to 544 at [`src/modules/git_status.rs:538-544`][git-status-v1-28-1-reset])
    and at the default branch head `0b9c6b0643738603475aed2a887e0be8e620d217` of 2026-12-19
    ([`src/modules/git_status.rs:538-544`][git-status-main-reset]).

### A prior reading about trace logging was wrong

The investigation notes said the harness wrote nothing on stderr at `STARSHIP_LOG=trace`.
Trace logging does write trace lines to stderr;
what is absent is a timeout warning.
The harness in section `Harness` records trace lines and zero `[WARN]` lines.

## Verification

### Versions under test

`/usr/bin/starship --version` on this machine printed:

```text
starship 1.28.0
tag:v1.28.0
commit_hash:ba231256a
build_time:2026-12-06 22:41:31 +00:00
build_env:rustc 1.100.1 (20ddd017e 2026-11-25) (Arch Linux rust 1:1.100.1-1),
```

The source links in section `Root cause` pin release tag `v1.28.0`
at commit `ba231256ab937d08262f9081103eae88081d343f`.
The GitHub releases list read on 2026-12-20 names `v1.28.1` as the latest release,
published 2026-12-19T17:42:17Z,
and `v1.28.0` as the release before it,
published 2026-12-06T14:16:52Z.
Tag `v1.28.1` is commit `0403b337f33fd8c73a4528ff58fb1f2b2ebaa02b`.
Releases older than 1.28.0 were not run.

### Harness

The harness creates a throwaway repository of 40,000 small tracked files in 200 folders,
modifies one file and removes one file from the worktree,
and runs `starship module git_status` with a config holding only `command_timeout`.
It runs under a disposable `HOME` and `XDG_RUNTIME_DIR` under `~/temp/agent`,
with `DBUS_SESSION_BUS_ADDRESS` unset,
and uses plain `git` with explicit paths.

```sh
# Run with bash. Creates its own fixture under ~/temp/agent and prints results.
set -euo pipefail
mkdir --parents "${HOME}/temp/agent"
probe=$(mktemp --directory "${HOME}/temp/agent/starship-git-status-timeout.XXXXXXXX")
mkdir --parents "$probe/home" "$probe/runtime" "$probe/removed"
chmod 700 "$probe/home" "$probe/runtime"
export HOME="$probe/home"
export XDG_RUNTIME_DIR="$probe/runtime"
unset DBUS_SESSION_BUS_ADDRESS
repo="$probe/repo"
mkdir --parents "$repo"
git -C "$repo" init --quiet --initial-branch=main
git -C "$repo" config user.name fixture
git -C "$repo" config user.email fixture@example.invalid
for d in $(seq --format='d%03g' 1 200); do
  mkdir "$repo/$d"
  for f in $(seq --format='f%03g' 1 200); do
    printf '%s\n' "$d$f" > "$repo/$d/$f"
  done
done
(cd -- "$repo" && git add -- d*/f*)
(cd -- "$repo" && git commit --quiet --message fixture -- d*)
printf 'changed\n' >> "$repo/d200/f199"
(cd -- "$repo" && mv -- d200/f200 "$probe/removed/f200")
printf 'porcelain: %s\n' "$(git -C "$repo" status --porcelain | tr '\n' ';')"
clean() {
  sed --regexp-extended 's/\x1b\[[0-9;]*m//g; s/[[:space:]]+$//'
}
cd -- "$repo"
for timeout in 5000 500 20 5 1; do
  printf 'command_timeout = %s\n' "$timeout" > "$probe/timeout-$timeout.toml"
  for run in 1 2 3; do
    status=$(STARSHIP_CONFIG="$probe/timeout-$timeout.toml" /usr/bin/starship module git_status 2>"$probe/stderr-$timeout-$run.txt" | clean)
    printf 'command_timeout=%s run=%s status=%s stderr-lines=%s\n' "$timeout" "$run" "$status" "$(wc --lines < "$probe/stderr-$timeout-$run.txt")"
  done
done
printf 'command_timeout = 1\n' > "$probe/timeout-trace.toml"
STARSHIP_LOG=trace STARSHIP_CONFIG="$probe/timeout-trace.toml" /usr/bin/starship module git_status >"$probe/trace-stdout.txt" 2>"$probe/trace-stderr.txt"
warn_lines=$(clean < "$probe/trace-stderr.txt" | grep --count '^\[WARN\]' || true)
printf 'trace status=%s trace-lines=%s warn-lines=%s\n' "$(clean < "$probe/trace-stdout.txt")" "$(wc --lines < "$probe/trace-stderr.txt")" "$warn_lines"
printf 'command_timeout = 1\n[git_status]\nuse_git_executable = true\n' > "$probe/timeout-exec.toml"
status=$(STARSHIP_CONFIG="$probe/timeout-exec.toml" /usr/bin/starship module git_status 2>"$probe/exec-stderr.txt" | clean)
printf 'use_git_executable=true command_timeout=1 status=%s stderr-lines=%s\n' "$status" "$(wc --lines < "$probe/exec-stderr.txt")"
clean < "$probe/exec-stderr.txt" | sed --regexp-extended 's|Executing command "[^"]*"|Executing command "<path to git>"|'
```

Output at 2026-12-20T09:10:11-05:00:

```text
porcelain:  M d200/f199; D d200/f200;
command_timeout=5000 run=1 status=[✘!] stderr-lines=0
command_timeout=5000 run=2 status=[✘!] stderr-lines=0
command_timeout=5000 run=3 status=[✘!] stderr-lines=0
command_timeout=500 run=1 status=[✘!] stderr-lines=0
command_timeout=500 run=2 status=[✘!] stderr-lines=0
command_timeout=500 run=3 status=[✘!] stderr-lines=0
command_timeout=20 run=1 status= stderr-lines=0
command_timeout=20 run=2 status= stderr-lines=0
command_timeout=20 run=3 status= stderr-lines=0
command_timeout=5 run=1 status= stderr-lines=0
command_timeout=5 run=2 status= stderr-lines=0
command_timeout=5 run=3 status= stderr-lines=0
command_timeout=1 run=1 status= stderr-lines=0
command_timeout=1 run=2 status= stderr-lines=0
command_timeout=1 run=3 status= stderr-lines=0
trace status= trace-lines=31 warn-lines=0
use_git_executable=true command_timeout=1 status= stderr-lines=2
[WARN] - (starship::utils): Executing command "<path to git>" timed out.
[WARN] - (starship::utils): You can set command_timeout in your config to a higher value to allow longer-running commands to keep executing.
```

The harness's own stderr held one wait notice from `monochromatic-git-policy-cli`:
`still waiting for /usr/bin/git add ... after 5 seconds`.
It is not Starship output.

### Clean catalog

- `command_timeout = 5000` and `500`:
  the module prints `[✘!]` on every run,
  with zero stderr lines.

### Failing catalog: in-process scan with no warning

- `command_timeout` of 20 ms or less:
  the module prints nothing,
  with zero stderr lines on every run.
- `command_timeout = 1` with `STARSHIP_LOG=trace`:
  the module prints nothing,
  stderr holds trace lines and zero `[WARN]` lines.
  There is no warning that the status was discarded.

### Failing catalog: external git warns but still omits status

- `use_git_executable = true` with `command_timeout = 1`:
  the module prints nothing,
  and stderr holds the two `[WARN]` lines quoted in section `Symptom`.
  It still omits the status;
  only the warning tells the user a timeout happened.

### Prototype at v1.28.1

The prototype build in section `Constraint 6` shows the same split on v1.28.1:
unpatched at `command_timeout = 1` prints nothing with zero stderr lines,
and patched at `command_timeout = 1` prints nothing with the two warning lines.

## Verified workarounds

### Raise `command_timeout` past the scan's duration

```toml
# ~/.config/starship.toml
command_timeout = 5000
```

At 5000 and 500 ms the harness printed `[✘!]` in every run.
The value has to exceed the scan time on the machine and repository in use.

Tradeoff:
`command_timeout` applies to every Starship command,
not only the in-process `git_status` scan,
so a slow external command can now hold the prompt for the larger limit.
A scan that still exceeds the new value drops the status without a warning,
as before.

### Use the external `git` status path

```toml
# ~/.config/starship.toml
[git_status]
use_git_executable = true
```

With `command_timeout = 1` the harness printed no status and the two `starship::utils` timeout warnings.
At a timeout large enough for the command the status appears.

Tradeoff:
Starship runs external `git` instead of gitoxide.
This path still omits the status when it times out;
it only adds the warning.
The Git executable path also has different status reporting:
issue `#6840` documents untracked-directory counts and `diff.ignoreSubmodules`
under gitoxide as the reason its author switched to `use_git_executable`.

## What does not work

- **Relying on `STARSHIP_LOG=trace` to reveal the discarded status.**
  The trace run writes trace and debug lines but zero `[WARN]` lines;
  no line says the status was reset.
- **A surviving ahead or behind value or stash symbol is not proof the scan finished.**
  The reset copies ahead and behind back,
  and the stash count comes from `get_stashed` separately.
- **Attributing the 524 ms incident to the concurrent checkout search.**
  The overlap was observed,
  but three later runs with that search running finished in 91 to 118 ms with the right status;
  the cause of the 524 ms scan remains unestablished.
- **`use_git_executable = true` to keep the status when the timeout is exceeded.**
  The harness shows the status is still absent;
  only the warning appears.
- **Waiting for a later prompt to show status.**
  Later runs did show the status in the incident,
  but the run that printed `[$]` had already hidden it without any diagnostic.

## Upstream filing decision

`.out-of-scope/` was searched on 2026-12-20 with `rg --ignore-case starship .out-of-scope/`
and matched nothing,
so the duplicate search and the six constraints apply.

The owner said on 2026-12-20 that Starship is "soon to be deprecated by us",
and nobody asked for anything to be filed upstream.
Nothing was posted to GitHub or any other service.

### Duplicate and work-in-progress search

Run on 2026-12-20 with `gh` against `starship/starship`,
open and closed issues and pull requests:

- `gh search issues --repo starship/starship --include-prs "git_status command_timeout"`
  returned issue [#6262][issue-6262] only.
  It is open,
  has no comments,
  and reports a shell hang with a small `command_timeout` on Windows,
  a different symptom.
- `gh search issues --repo starship/starship --include-prs` for `git_status timeout incomplete`,
  `git status interrupted gitoxide`,
  `git_status wrong clean large repository`,
  `starship timer is_interrupted`,
  `is_interrupted` and `should_interrupt_owned` returned nothing.
- `gh pr list --repo starship/starship --state all --search "git_status.rs"` returned pull request [#7796][pr-7796],
  open,
  and older unrelated pull requests.
  Its description,
  comments,
  reviews and diff were read.
- `gh api repos/starship/starship/commits?path=src/modules/git_status.rs&per_page=10`
  listed the newest commit touching the file as `34258e45f7e7` on 2026-12-06,
  about terminal control characters,
  not timeouts.
- Branch names on `starship/starship` matching `timeout`,
  `status`,
  `gitoxide` or `interrupt` returned nothing.
  Pull request #7796 comes from a fork branch.

Existing issue [#6840][issue-6840],
"`gitoxide` status reporting differently",
was opened 2025-07-09 and is open.
Its body reports untracked-directory counts and `diff.ignoreSubmodules`,
and says `use_git_executable = true` works around the new behavior.
Two comments on 2026-10-12 describe the timeout symptom:

- [comment 6125237123][issue-6840-comment-untracked]:
  gitoxide can time out on a large number of untracked files,
  and Starship then shows the directory as clean.
- [comment 6125695804][issue-6840-comment-warning]:
  the clean status also happens with `use_git_executable`,
  but that path prints the two `starship::utils` timeout warnings whereas gitoxide prints none;
  the author asks for a symbol meaning "cannot determine the status".

Pull request [#6476][pr-6476],
merged 2025-04-26,
brought the in-process gitoxide status.
Its task list contains "assure timeout implementation doesn't yield partial results.",
which explains why the reset discards the partial counts.
It contains no warning for the timeout.

Pull request [#7796][pr-7796],
open since 2026-10-17 with head `afd9d732d747084f734593d4d34d5ae6264061f7` of 2026-12-03 and base `main`,
is titled `fix: Align gitoxide git status with Git` and says "Closes #6840".
Its diff replaces the silent reset with a collection step,
two `log::warn!` lines and `return None` at [`src/modules/git_status.rs:453-461`][pr-7796-timeout-block]:

```rust
// starship/src/modules/git_status.rs at PR #7796 head afd9d73, lines 453-461
        let changes = status.collect::<Result<Vec<_>, _>>();
        // An interrupted walk is partial, and publishing it could look like a clean repository.
        if is_interrupted.load(std::sync::atomic::Ordering::Relaxed) {
            log::warn!("Executing command \"gitoxide\" timed out.");
            log::warn!(
                "You can set command_timeout in your config to a higher value to allow longer-running commands to keep executing."
            );
            return None;
        }
```

It adds a test `gitoxide_timeout_does_not_report_clean_status` using `command_timeout = 0` that asserts `None`
(not the warning text).
Maintainer `davidkna` requested changes on 2026-10-26,
and the author updated the branch on 2026-10-31 and merged `main` on 2026-12-03.
The pull request was still open on 2026-12-20.

Because issue `#6840` is a duplicate and pull request `#7796` is an in-progress fix,
a new issue is not warranted.
An additive comment draft for the pull request is kept in section `Additive comment draft, do not file as-is`.

### The six constraints

1.  **Is it really upstream's fault?**
    Yes.
    The default in-process path clears every status count on timeout
    and logs nothing,
    while the external path warns through `exec_timeout`.
    The behavior is an unintended silent loss of status,
    not a documented limit.
2.  **Can upstream fix it?**
    Yes.
    The warning fits inside the existing reset block,
    as the prototype in section `Prototype at v1.28.1` and pull request #7796 show.
3.  **Are they supporting this use case?**
    Yes.
    `git_status` is on by default with `use_git_executable = false`,
    and `command_timeout` is a documented global setting.
    Large repositories and untracked-file trees are the reported cases.
4.  **Would the repo welcome our contribution?**
    Not from this run.
    `AI_POLICY.md` requires disclosure of AI-assisted pull requests
    ([line 13][ai-policy-disclosure]),
    requires contributors to understand every contribution
    ([line 21][ai-policy-understanding]),
    bans unverified or raw AI-generated replies to issues
    ([line 31][ai-policy-unverified]),
    and prohibits contributions via "any other unsupervised autonomous agent operating in an automated loop"
    ([line 41][ai-policy-autonomous]).
    A human who understands and verifies this work and discloses assistance could post it;
    this unsupervised run must not.
    `CONTRIBUTING.md` says the project will gladly accept issues or pull requests
    that reduce the prompt's workload
    ([lines 17-19][contributing-philosophy]).
    No trust list,
    blocklist or other filing ban was found.
5.  **Will they likely fix it?**
    Likely.
    Pull request #7796 is under maintainer review and has already received changes requested from a maintainer,
    and no maintainer declined a timeout warning.
    It was still open on 2026-12-20.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    Yes.
    A fresh disposable container cloned Starship at tag `v1.28.1`
    (commit `0403b337f33fd8c73a4528ff58fb1f2b2ebaa02b`,
    push URL disabled),
    built the unpatched binary,
    added four lines inside the existing reset block,
    rebuilt and ran both binaries against the 40,000-file fixture.
    The diff is one hunk in `src/modules/git_status.rs` based on tag `v1.28.1`:

    ```diff
    diff --git a/src/modules/git_status.rs b/src/modules/git_status.rs
    index c0c3dff..bec4818 100644
    --- a/src/modules/git_status.rs
    +++ b/src/modules/git_status.rs
    @@ -536,6 +536,10 @@ fn get_repo_status(
                 repo_status.changes.push(change);
             }
             if is_interrupted.load(std::sync::atomic::Ordering::Relaxed) {
    +            log::warn!("Reading the Git status timed out, so no status is shown.");
    +            log::warn!(
    +                "You can set command_timeout in your config to a higher value to allow longer-running commands to keep executing."
    +            );
                 repo_status = RepoStatus {
                     ahead: repo_status.ahead,
                     behind: repo_status.behind,
    ```

    Verification commands in the disposable container,
    run without this repository mounted:

    ```sh
    # In the throwaway container, from a fresh clone at v1.28.1:
    git clone --depth 1 --branch v1.28.1 https://github.com/starship/starship /work/build/starship
    cd /work/build/starship
    cargo build --locked
    cp target/debug/starship /work/out/starship-unpatched
    # apply the diff of section `Prototype at v1.28.1`, then:
    cargo build --locked
    cp target/debug/starship /work/out/starship-patched
    # run each binary against the fixture at command_timeout 5000 and 1
    ```

    Recorded output (the script wraps the module's `[✘!]` in its own brackets):

    ```text
    porcelain:  M d200/f199; D d200/f200;
    build=unpatched command_timeout=5000 status=[[✘!] ] stderr-lines=0
    build=unpatched command_timeout=1 status=[] stderr-lines=0
    build=patched command_timeout=5000 status=[[✘!] ] stderr-lines=0
    build=patched command_timeout=1 status=[] stderr-lines=2
        stderr: [WARN] - (starship::modules::git_status): Reading the Git status timed out, so no status is shown.
        stderr: [WARN] - (starship::modules::git_status): You can set command_timeout in your config to a higher value to allow longer-running commands to keep executing.
    ```

### Risk to the poster

Any filing puts a real account in front of a project whose policy warns that
overly verbose or unsupported LLM-style contributions may be closed without notice
and whose policy forbids unsupervised autonomous-agent contributions
([`AI_POLICY.md:40-41`][ai-policy-autonomous]).
A human who posts this draft takes that risk;
a maintainer could judge it low-effort,
and a trust or blocklist system,
if one is adopted later,
could carry that judgment to other projects.
The reproduction,
source trace and prototype lower the risk and do not remove it.
Pull request #7796 already contains a warning fix,
so a comment may also be redundant.
The searches found no VOUCHED or similar list in the repository tree at `0b9c6b0643738603475aed2a887e0be8e620d217`;
check the live repository again on the day of posting.
Filing is the poster's decision,
and this record makes no recommendation to file.

### Readiness check

Checked on 2026-12-20 against release tags `v1.28.0` and `v1.28.1`
and default branch head `0b9c6b0643738603475aed2a887e0be8e620d217`.

1.  **Reproduce on the latest release and every other maintained major line.**
    The release list read from GitHub on 2026-12-20
    names `v1.28.1` as the latest release and `v1.28.0` as the prior one.
    The harness reproduced the failure on 1.28.0;
    the unpatched container build reproduced it on 1.28.1.
    Releases older than 1.28.0 were not run.
2.  **Read prior art in the code the bug touches.**
    Read pull request #6476 and its task list,
    issue #6840 with both 2026-10-12 comments,
    issue #6262,
    pull request #7796 with comments,
    reviews and diff,
    and the recent commits on `src/modules/git_status.rs`.
3.  **Fit the target's intake.**
    Read `.github/ISSUE_TEMPLATE/Bug_report.md`
    ([template][bug-report-template]),
    `.github/ISSUE_TEMPLATE/config.yml`
    ([blank issues disabled][issue-template-config]),
    `.github/PULL_REQUEST_TEMPLATE.md`
    ([AI-Assistance section][pr-template-ai]),
    `CONTRIBUTING.md` and `AI_POLICY.md`.
    The artifact is a comment on pull request #7796,
    which no issue form covers;
    a new issue would need the bug form's environment fields
    (shell type and version,
    terminal emulator,
    operating system) that only the poster can answer,
    and blank issues are disabled.
4.  **Read what automation does to a new filing.**
    All workflow files under `.github/workflows/`
    ([directory][workflows-tree]) were read on 2026-12-20 at the head commit.
    They trigger on push,
    pull_request,
    schedule or workflow_dispatch;
    none listens for issues.
    No issue auto-closer,
    labeler or trust-list workflow was found.
    Pull request #7796 shows the automated reviewer `cubic-dev-ai[bot]` commenting on pull requests,
    and human review from `davidkna`.
5.  **Re-run the duplicate and work-in-progress searches and check trust lists.**
    The queries and results are in section `Duplicate and work-in-progress search` and section `Risk to the poster`.
    The cited source still has the reset block on the default branch at `0b9c6b0643738603475aed2a887e0be8e620d217`.
6.  **Run the draft's reproduction exactly as written.**
    The harness in section `Harness` was run as written,
    and its output is recorded there.
7.  **Make the reproduction runnable by others.**
    Run on 2026-12-20.
    The reproduction repository:
    [`starship-git-status-drops-status-without-warning-past-command-timeout-reproduction`][repro-repo]
    was created private in the poster's account on 2026-12-20T14:28:51Z,
    was made public once on 2026-12-20T09:35:22-05:00
    (API `updated_at` 2026-12-20T14:35:23Z),
    and remains public.
    It holds `README.md`,
    which names the report,
    and `.github/workflows/reproduce.yml`.
    The workflow pins Starship `v1.28.0`
    (`starship-x86_64-unknown-linux-gnu.tar.gz`),
    verifies the release archive's SHA-256:
    `354eb37cf2e7ccbaead900d07e7b2f20e3e981ad0b2e6ea1390572fc5cb1d136`,
    creates the 40,000-file fixture repository,
    checks the status at `command_timeout = 5000`,
    runs `starship module git_status` at `command_timeout = 1`,
    and fails on step `Assert timeout warning is printed`
    when stdout is empty but stderr carries no timeout warning.
    The cutoff at `command_timeout = 1` is certain on the runner:
    the fixture has 40,000 tracked files,
    the record's harness printed nothing at 20 ms or less,
    and every run that reached that step printed nothing at 1 ms.
    Two runs,
    [50638065083][repro-run-1] (`push`),
    and [50638138624][repro-run-2] (`workflow_dispatch`),
    both at commit `494894936c8befd82ee9a9aaa181bd165c5ebc1f`,
    failed on step `Assert timeout warning is printed`.
    In both runs,
    steps `Set up job`,
    `Install Starship v1.28.0 and verify checksum`,
    `Create 40,000-file fixture repository`,
    `Show status with a generous command_timeout`,
    `Run with command_timeout = 1`,
    and `Complete job` concluded `success`.
    Both runs logged these lines:
    `porcelain:  M d200/f199; D d200/f200;`,
    `command_timeout=5000 status=[✘!]`,
    `exit code: 0`,
    an empty stdout and stderr at `command_timeout = 1`,
    and this line on stderr:
    `Starship dropped the status at command_timeout = 1 and printed no timeout warning (stderr bytes: 0).`
    This run read both files as served by GitHub,
    every commit message,
    and every commit's author and committer name and email before the visibility change:
    the commits are `6b1045ff2e0d0ddcfbf7ab2a22614acbd8212170`,
    `dc7f9619c728fa0f9e3adf505cae2b55b5a98253`,
    `58147513d41f7486076d922ba26032450ccd0bcb`,
    and `494894936c8befd82ee9a9aaa181bd165c5ebc1f`,
    each authored and committed as:
    `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`,
    and they hold only the reproduction.
    Nothing was posted to `starship/starship`.
8.  **State the verdict with its evidence.**
    The verdict is not ready to file by this run.
    Item 7 is run:
    the public reproduction repository exists,
    its two runs fail on the asserting step,
    and its files,
    commits and author lines were read before the visibility change.
    Constraint 4 still fails for a filing by this run,
    pull request #7796 already contains a warning fix,
    and the owner did not ask for a filing.
    No filing is recommended;
    whether to post is the poster's decision.

### Additive comment draft, do not file as-is

Drafted for pull request #7796.
Do not file as-is:
constraint 4 bars this run from posting,
and the owner did not ask for a filing.

~~~md
### Reproduction data for the timeout warning

I reproduced the silent timeout on Starship 1.28.0
(`ba231256ab937d08262f9081103eae88081d343f`)
and 1.28.1
(`0403b337f33fd8c73a4528ff58fb1f2b2ebaa02b`)
on Linux with a repository of 40,000 tracked files in 200 folders,
one modified file and one deleted file,
and a config holding only `command_timeout = <n>`:

```sh
mkdir --parents "${HOME}/temp/agent"
probe=$(mktemp --directory "${HOME}/temp/agent/starship-git-status-timeout.XXXXXXXX")
export HOME="$probe/home"
export XDG_RUNTIME_DIR="$probe/runtime"
mkdir --parents "$HOME" "$XDG_RUNTIME_DIR" "$probe/removed"
unset DBUS_SESSION_BUS_ADDRESS
repo="$probe/repo"
mkdir --parents "$repo"
git -C "$repo" init --quiet --initial-branch=main
git -C "$repo" config user.name fixture
git -C "$repo" config user.email fixture@example.invalid
for d in $(seq --format='d%03g' 1 200); do
  mkdir "$repo/$d"
  for f in $(seq --format='f%03g' 1 200); do
    printf '%s\n' "$d$f" > "$repo/$d/$f"
  done
done
(cd -- "$repo" && git add -- d*/f*)
(cd -- "$repo" && git commit --quiet --message fixture -- d*)
printf 'changed\n' >> "$repo/d200/f199"
(cd -- "$repo" && mv -- d200/f200 "$probe/removed/f200")
cd -- "$repo"
for timeout in 5000 500 20 5 1; do
  printf 'command_timeout = %s\n' "$timeout" > "$probe/timeout-$timeout.toml"
  printf 'command_timeout=%s status=' "$timeout"
  STARSHIP_CONFIG="$probe/timeout-$timeout.toml" starship module git_status
  echo
done
```

Output on 1.28.0 and the unpatched 1.28.1 build:

- `command_timeout` 5000 and 500: `[✘!]`, no stderr.
- `command_timeout` 20, 5 and 1: empty output, no stderr.
- `STARSHIP_LOG=trace` at 1: trace lines on stderr, zero `[WARN]` lines.
- `use_git_executable = true` at 1: empty output and the two
  `starship::utils` timeout warnings.

Source trace at v1.28.0:
the timer thread sets `is_interrupted` after `command_timeout`
([`src/modules/git_status.rs:375-388`](https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L375-L388)),
line 433 hands the flag to the gix status walk
([`src/modules/git_status.rs:433`](https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L433)),
and lines 538 to 544 replace `RepoStatus` with `Default::default()`,
keeping only ahead and behind and logging nothing
([`src/modules/git_status.rs:538-544`](https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L538-L544)).

The warning added in this pull request in that block addresses the silent clean status.
The test at `command_timeout = 0` asserts `None` but does not assert the warning output;
a test with a timeout that expires after the walk starts could cover that.

Disclosure: AI-assisted investigation; every command and output in this comment was run and checked.
~~~

## What stays open

- Why the 2026-12-20 scan took 524 ms is not established.
  The overlapping checkout search did not reproduce it in three later runs.
- The harness reproduces the mechanism and cutoff,
  not the incident's exact timing;
  the cutoff depends on the host and repository.
- Readiness item 7 is run:
  the public reproduction repository and its two red runs exist,
  and nothing was posted to `starship/starship`.
  Whether the poster files the comment draft stays open;
  constraint 4 bars this run from posting.
- The prototype was built only at tag `v1.28.1`;
  no Starship source or installed binary was changed on this machine.
- Pull request #7796 was open on 2026-12-20;
  whether it is merged later is unknown.

[git-status-config-default]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/configs/git_status.rs#L67
[git-status-v1-28-0-branch]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L338
[git-status-v1-28-0-timer]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L375-L388
[starship-root-v1-28-0-timeout]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/configs/starship_root.rs#L164
[git-status-v1-28-0-interrupt]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L433
[git-status-v1-28-0-reset]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L538-L544
[git-status-v1-28-0-stash]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L231-L237
[git-status-v1-28-0-exec-git]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/modules/git_status.rs#L356
[utils-v1-28-0-timeout-warning]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/utils/mod.rs#L799-L805
[git-status-v1-28-1-reset]: https://github.com/starship/starship/blob/0403b337f33fd8c73a4528ff58fb1f2b2ebaa02b/src/modules/git_status.rs#L538-L544
[git-status-main-reset]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/src/modules/git_status.rs#L538-L544
[issue-6840]: https://github.com/starship/starship/issues/6840
[issue-6840-comment-untracked]: https://github.com/starship/starship/issues/6840#issuecomment-6125237123
[issue-6840-comment-warning]: https://github.com/starship/starship/issues/6840#issuecomment-6125695804
[issue-6262]: https://github.com/starship/starship/issues/6262
[pr-6476]: https://github.com/starship/starship/pull/6476
[pr-7796]: https://github.com/starship/starship/pull/7796
[pr-7796-timeout-block]: https://github.com/starship/starship/blob/afd9d732d747084f734593d4d34d5ae6264061f7/src/modules/git_status.rs#L453-L461
[ai-policy-disclosure]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/AI_POLICY.md?plain=1#L13
[ai-policy-understanding]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/AI_POLICY.md?plain=1#L21
[ai-policy-unverified]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/AI_POLICY.md?plain=1#L31
[ai-policy-autonomous]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/AI_POLICY.md?plain=1#L41
[contributing-philosophy]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/CONTRIBUTING.md?plain=1#L17-L19
[bug-report-template]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/.github/ISSUE_TEMPLATE/Bug_report.md?plain=1#L1-L65
[issue-template-config]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/.github/ISSUE_TEMPLATE/config.yml#L1-L5
[pr-template-ai]: https://github.com/starship/starship/blob/0b9c6b0643738603475aed2a887e0be8e620d217/.github/PULL_REQUEST_TEMPLATE.md?plain=1#L24-L35
[workflows-tree]: https://github.com/starship/starship/tree/0b9c6b0643738603475aed2a887e0be8e620d217/.github/workflows
[repro-repo]: https://github.com/Aquaticat/starship-git-status-drops-status-without-warning-past-command-timeout-reproduction
[repro-run-1]: https://github.com/Aquaticat/starship-git-status-drops-status-without-warning-past-command-timeout-reproduction/actions/runs/50638065083
[repro-run-2]: https://github.com/Aquaticat/starship-git-status-drops-status-without-warning-past-command-timeout-reproduction/actions/runs/50638138624
