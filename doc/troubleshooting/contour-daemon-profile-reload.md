# Contour 0.9.0 master starts the old shell after a profile edit

Fixed in Contour's `master` by [our pull request][pr],
merged at 2026-12-26T17:44:51Z.
A build from before that,
such as `contour-git` 0.9.0.r7966.76de8fd7a-1,
still needs the workaround.

## Symptom

A new window opens Fish even though `main copy` asks for `/bin/bash --login`.
Check the shell and the profile independently.
In Fish,
run `ps -p $fish_pid -o args=` and `printenv CONTOUR_PROFILE`.
The affected shell reported `/bin/fish` and `main copy`.
The account login shell was also Fish,
so `$SHELL` alone could not distinguish these cases.

## Verified workaround

On the tested 0.9.0 master build,
save the profile and update the modification time on the configuration the daemon loaded.
The same command left 0.8.0.9335 using the old shell in a release test.

```bash
# ~/.config/contour/contour.yml
touch --no-create --time=mtime "$HOME/.config/contour/contour.yml"
contour daemon logs --lines=5
```

Look for a **new** `contour.yml: configuration reloaded` entry,
then open a new window.
Run `ps -p $$ -o args=` in Bash to check for `/bin/bash --login`.
This reloads other saved configuration too.
It leaves existing shells running and has to be repeated after another profile edit on this build.

## Root cause

Settings owns separate profile files.
[`src/contour/config/GuiConfigStore.hpp:90`][store] describes the split.

```cpp
// src/contour/config/GuiConfigStore.hpp:92
/// and edits its own `profiles/<name>.yml`, `colorschemes/<name>.yml` and `hosts/<name>.yml`, plus the global
/// `settings.yml`, and never touches the hand-maintained `contour.yml`.
```

The daemon gives its reload check the main file path in [`src/contour/cli/ContourApp.cpp:1762`][app].

```cpp
// src/contour/cli/ContourApp.cpp:1762
auto reloads = std::make_shared<ConfigReloadPoller>(
    core::platform::NativeFileSystem::instance(),
    resolved.configFile,
```

[`src/contour/cli/ConfigReloadPoller.cpp:36`][poll] stops before calling the loader
when that file's timestamp stays the same.

```cpp
// src/contour/cli/ConfigReloadPoller.cpp:36
auto const seen = lastWriteTimeOf(_fileSystem, _configFile);
if (!seen || seen == _lastSeen)
    return { ReloadOutcome::Unchanged, nullptr };
_lastSeen = seen;
auto loaded = _load();
```

A reload reads the profile body into the named entry in [`src/contour/config/Config.cpp:1555`][merge].

```cpp
// src/contour/config/Config.cpp:1555
reader.readSideFile(path, root, [&]() { reader.loadProfileBody(root, profile, name); });
config.profiles.value()[name] = std::move(profile);
```

The [catalog lookup][catalog] in `src/contour/cli/ConfigProfileCatalog.cpp:23` uses the stored profile.
Its resolved session supplies the shell at line 35.

```cpp
// src/contour/cli/ConfigProfileCatalog.cpp:23
auto const* named = asked.empty() ? nullptr : _config.findProfile(asked);
```

```cpp
// src/contour/cli/ConfigProfileCatalog.cpp:35
.shell = std::move(session.shell),
```

## Verification on 2026-12-21T16:25:29-05:00

Codex investigated and checked `contour --version` build `0.9.0-master-76de8fd7a` on CachyOS.
`contour.yml:102` selected `main copy`.
`profiles/main copy.yml:4` and line 5 specified Bash and `[--login]`.
The daemon log showed a reload at `16:12:33`,
the profile file had changed at `16:18:28`,
and the Fish process started at `16:19:30` local time.
The original contents at the first reload are unknown.

The owner approved "Reload now (Recommended).
Only the file timestamp changes.
Contour picks up all saved profile edits."
The daemon confirmed the reload at `16:25:29`.
The configuration and profile hashes matched their pre-reload values.
The original Fish process stayed open.
The new-window checks used disposable homes and Qt's offscreen platform.

### What failed and what worked

- Changing the profile alone left a newly launched `contour` window using Fish.
  The live Fish child also reported `CONTOUR_PROFILE=main copy`.
- After the main file timestamp changed,
  both `contour` and `contour --profile="main copy"` opened `/bin/bash --login` on the same test daemon.
- A fresh daemon reading the saved files also started Bash.
  That rules out the space in the name and the account's Fish login shell as explanations.

### Reproduce with a disposable daemon

Run in Bash.
The stop command targets the test socket.
The private temporary home holds the test log.

```bash
# $HOME/temp/agent/contour-reload.*/config/contour/contour.yml
# Run in Bash with Contour, Bash and Fish installed.
(
  set -eu
  mkdir --parents "$HOME/temp/agent"
  chmod 700 "$HOME/temp/agent"
  export HOME="$(mktemp --directory "$HOME/temp/agent/contour-reload.XXXXXXXX")"
  cd -- "$HOME"
  export XDG_CONFIG_HOME="$HOME/config" XDG_RUNTIME_DIR="$HOME" XDG_STATE_HOME="$HOME/state"
  export XDG_CACHE_HOME="$HOME/cache" XDG_DATA_HOME="$HOME/data"
  unset CONTOUR_DAEMON CONTOUR_MUX CONTOUR_PANE CONTOUR_PROFILE
  dir="$XDG_CONFIG_HOME/contour"
  mkdir --parents "$dir/profiles"
  profile="$dir/profiles/main copy.yml"
  printf '%s\n' 'default_profile: main copy' 'profiles:' '  main:' '    shell: /bin/fish' > "$dir/contour.yml"
  printf '%s\n' 'shell: /bin/fish' > "$profile"
  sock="$HOME/test"
  contour daemon --config="$dir/contour.yml" --socket="$sock" --log-file="$HOME/log" &
  keeper=$!
  trap 'contour daemon stop --socket="$sock" --yes && wait "$keeper"' EXIT
  for check in {1..50}; do test -S "$sock" && break || sleep 0.1; done
  test -S "$sock"
  contour new --daemon="$sock" --new-workspace
  printf '%s\n' 'shell: /bin/bash' 'arguments: [--login]' > "$profile"
  sleep 5
  contour new --daemon="$sock" --new-workspace
  touch --no-create --time=mtime "$dir/contour.yml"
  for check in {1..50}; do grep --quiet 'configuration reloaded' "$HOME/log" && break || sleep 0.1; done
  grep 'configuration reloaded' "$HOME/log"
  contour new --daemon="$sock" --new-workspace
  ps --ppid "$keeper" --sort=start_time -o pid,comm,args
)
```

The shell rows in start order were `/bin/fish`,
`/bin/fish` and `/bin/bash --login`.
The middle row is the failure.

## Prototype

Codex tested the [poller and regression test patch](contour-daemon-profile-reload.patch)
in a disposable clone at `76de8fd7ad0e9252ccaa942c7b422b36630e7ccf`.
The prototype compares the set of regular `profiles/*.yml` paths and their modification times with the main file.
This adds a directory scan and file metadata reads to each poll.
Edits preserving a file's timestamp can still go unnoticed.
It leaves other settings files outside the check.

The focused Catch2 executable compiled `ConfigReloadPoller.cpp` and `ConfigReloadPoller_test.cpp`
with the upstream in-memory filesystem,
stand-ins for logging and catalog construction,
and GCC 16.2.1.
Only the poller changed between runs.

```bash
# src/contour/cli/ConfigReloadPoller_test.cpp
"$probe/poller-before" '[cli][reload]' --reporter console --success
"$probe/poller-after" '[cli][reload]' --reporter console --success
```

- Original code reported `assertions: 20 | 17 passed | 3 failed`.
  Editing a profile,
  adding one and removing one each returned `Unchanged`.
- The patch reported `All tests passed (20 assertions in 3 test cases)`.
  The unchanged file and failed load cases still passed.

The patch was neither installed nor built into a full Contour executable.

## Upstream filing decision on 2026-12-21T16:29:35-05:00

The request covered diagnosis and the live reload.
No upstream issue or pull request was sent.
Filing is the poster's decision and exposes their account to public feedback and moderation.
The draft stays local.
There is no filing recommendation or owner acceptance of the prototype.

- **Cause.**
  The installed version skipped a changed profile in a running daemon.
  [Issue 2092][first] concerned the first spawn,
  which worked here.
- **Feasibility.**
  The prototype used the existing reload hook.
  The focused test demonstrated a change within the poller.
- **Coverage.**
  The [profile store][store] and [loader][merge] both handle separate profiles.
- **Contribution policy.**
  The review of `docs/CONTRIBUTING.md`,
  `README.md` and `.github/` found a bug report form and no matching AI prohibition or trust list.
  No Contour exemption matched in `.out-of-scope/`.
- **Maintainer activity.**
  Searches with `gh search issues` and `gh search prs` for `daemon profile shell`,
  `profile reload` and `ConfigReloadPoller` found no exact match.
  Searching `daemon` surfaced issue 2092 and related merged pull request 2093.
  `gh pr list` for the poller,
  upstream branch names and a sample of recent fork branches showed no matching work.
  The poller history showed `fa1a05dd7`.
  No maintainer position on this change was established.
- **Evidence limits.**
  The tested revision matched upstream `HEAD` on the check date.
  The latest release listed by `gh release list` was `v0.8.0.9335`.
  Its tree lacked this poller path.
  The release comparison and clean CI evidence are in the report checks.

## Report checks on 2026-12-21T16:41:38-05:00

The owner asked "Report?"
and then "What gives?
You're supposed to run everything."
Codex had asked about filing before running the clean checks.
The [standing permission for public reproductions][approval] covered that work.
Codex performed and checked the following runs.

### Installed build and latest release

- The live daemon kept its existing Fish session.
  A new child at `16:32:47` Toronto time reported `CONTOUR_PROFILE=main copy` and `/bin/bash --login`.
  Codex checked its command line and executable in `/proc`.
  Replaying the issue draft's isolated shell commands produced Fish,
  Fish and Bash in order and then `daemon stopped`.
- `gh release view` returned `v0.8.0.9335` as the latest release.
  Codex checked the published Ubuntu 26.04 package against its release SHA-256 before installing it in a disposable
  Ubuntu 26.04 container.
  `contour version` reported `0.8.0.9335`.
  Its help lacked `contour new`.
  Codex attached `tmux 3.6` to the test daemon with `tmux -S "$socket-tmux" -C attach-session`
  and sent `new-window` through the control connection at each step.
  Opening the control connection alone created no shell.
  `ps` showed Fish initially,
  Fish after the profile edit and Fish after touching `contour.yml`.
  A fresh daemon read the edited profile and started `/bin/bash --login`.
  **Use the timestamp workaround on the tested master build only.**
  The release tree at `v0.8.0.9335` lacks `ConfigReloadPoller.cpp`.
  The release's [startup code][stable] uses the resolved shell.

```cpp
// src/contour/cli/ContourApp.cpp:748 in v0.8.0.9335
config.shell = resolved->shell;
```

The [supported version statement][support] names master and the latest stable release.
These checks cover those builds on Linux.
They make no claim about other platforms or older releases.

### Clean reproduction

The [reproduction][repro] was private at `2026-12-21T21:35:40+00:00`.
Codex verified the remote file hashes against the reviewed files,
the single commit and its GitHub noreply author and committer.
The repository contains a driver,
a Makefile,
a workflow and a README.
It was public by `2026-12-21T21:39:21+00:00`.

The [push run][push] and [manual run][manual] both checked the archive's SHA-256,
compiled the pinned upstream poller and native filesystem,
and passed the control.
`gh run view --log` showed the same lines on each Ubuntu 24.04 runner.

```text
# .github/workflows/reproduce.yml
Profile on disk: shell: /bin/bash
After profile edit: shell: /bin/fish
After main file timestamp change: shell: /bin/bash
```

Only `Assert that editing the profile alone reloads Bash` failed.
The job uses a test loader and a stand-in catalog.
The installed application checks cover shell creation and YAML parsing.
Codex applied the saved patch to the verified source archive and compiled the same driver locally.
It printed `After profile edit: shell: /bin/bash` and the main file control also passed.

### Tracker and intake

- The upstream default branch still resolved to `76de8fd7a`.
  Searches for `ConfigReloadPoller`,
  `profile reload`,
  `daemon` and `shell` across issues and pull requests found no matching report.
  Issue 2092 was closed with no assignee or comments.
  The profile issue there happened at startup.
  The files in open pull requests 2445,
  2442 and 2433 showed no change to the poller.
  The reviewed upstream and recent fork branch names showed no matching fix.
- The [contribution guide][guide] welcomes bug reports and tests.
  The [bug form][form] asks for version,
  installation source,
  OS,
  architecture,
  reproduction steps,
  expected behavior and actual behavior.
  The local draft includes those fields and discloses AI assistance.
  The pull request template covers motivation,
  related issues,
  verification and a checklist.
  Blank issues were enabled.
- Codex checked the workflows,
  issue forms,
  contribution policy,
  README,
  code of conduct and tracker searches for AI restrictions and trust lists.
  The [label workflow][label] uses `pull_request_target`.
  The checked workflows showed no issue intake gate,
  automatic closure of new issues or trust list.
  A public report or patch still carries moderation and reputation risk for the poster.
  Filing is the poster's decision.
  Recheck upstream activity and policy on the posting date.

## Upstream submissions on 2026-12-21T16:48:35-05:00

The owner chose "Post the issue and open the patch pull request (recommended).
This also creates a public fork for the fix."
Codex filed [issue 2446][issue] and opened [pull request 2447][pr] from the [public fork][fork].
Codex compared the published text with the submissions and checked the rendered pages.
Both were open.
GitHub CLI reported that the account lacked permission to execute `UpdateIssueIssueType`.
The issue already existed with its complete text,
so it was left without the optional `Bug` type.

The pull request contains the tested patch,
the daemon documentation and a release note for 0.9.0.
The C++ sources matched the tested files byte for byte.
`clang-format --dry-run --Werror` and `git diff --check` passed.
AppArmor denied `appstreamcli` access to the validation script's temporary XML.
With the dated XML at the installed metainfo path in a disposable filesystem,
the project's metadata checks,
`appstreamcli` and `desktop-file-validate` reported zero errors.
No host policy changed.

At `9fa3fadfa` the [build][build],
[docs][docs],
[spelling][spelling] and [changelog][changelog] runs awaited a Contour maintainer's approval.
The [label workflow run][label-run] reported
"GitHub restricts `pull_request_target` on public repositories by default."
No upstream build result or merge was available.
The installed executable remains unchanged.

### Proposed guidance

Replace the readiness reminder in [the troubleshooting skill][skill] with this text.

> Run every authorized readiness check before asking about filing,
> including clean CI in a reproduction repository.
> Start missing checks this turn.
> Never ask whether to run them.

## Merged upstream at 2026-12-26T17:44:51Z

Yaraslaut approved [the pull request][pr] with "Thanks" and merged it into `master` as `7f66bd906`.
The merged files have the same Git hashes as ours,
and every check that ran on the pull request passed.
[The issue][issue] is still open,
because the pull request refers to it without closing it.
No release holds the fix yet:
the newest is `v0.8.0.9335`.

[skill]: ../../.agents/skills/troubleshooting-doc/SKILL.md#readiness-check-before-anyone-files
[issue]: https://github.com/contour-terminal/contour/issues/2446
[pr]: https://github.com/contour-terminal/contour/pull/2447
[fork]: https://github.com/Aquaticat/contour
[build]: https://github.com/contour-terminal/contour/actions/runs/50907139166
[docs]: https://github.com/contour-terminal/contour/actions/runs/50907139117
[spelling]: https://github.com/contour-terminal/contour/actions/runs/50907139185
[changelog]: https://github.com/contour-terminal/contour/actions/runs/50907139085
[label-run]: https://github.com/contour-terminal/contour/actions/runs/50907138677

[approval]: ../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md#public-reproduction-repositories
[stable]: https://github.com/contour-terminal/contour/blob/ae6922a9ea79fe1975a0e15bde8312630bc3f23c/src/contour/cli/ContourApp.cpp#L740-L748
[support]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/SECURITY.md?plain=1#L3-L8
[repro]: https://github.com/Aquaticat/contour-daemon-keeps-old-profile-shell-reproduction#observed-output
[push]: https://github.com/Aquaticat/contour-daemon-keeps-old-profile-shell-reproduction/actions/runs/50905235843
[manual]: https://github.com/Aquaticat/contour-daemon-keeps-old-profile-shell-reproduction/actions/runs/50905257188
[guide]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/docs/CONTRIBUTING.md?plain=1#L1-L6
[form]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/.github/ISSUE_TEMPLATE/01-bug-report.yml#L1-L10
[label]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/.github/workflows/labeler.yml#L1-L10

[store]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/src/contour/config/GuiConfigStore.hpp#L90-L94
[app]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/src/contour/cli/ContourApp.cpp#L1762-L1768
[poll]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/src/contour/cli/ConfigReloadPoller.cpp#L33-L40
[merge]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/src/contour/config/Config.cpp#L1547-L1557
[catalog]: https://github.com/contour-terminal/contour/blob/76de8fd7ad0e9252ccaa942c7b422b36630e7ccf/src/contour/cli/ConfigProfileCatalog.cpp#L22-L35
[first]: https://github.com/contour-terminal/contour/issues/2092#:~:text=on%20the%20very%20first%20daemon%20spawn
