# Chromapm cache folder names between the two steps

## Purpose

Move the workstation's hand-maintained references from `.cache/toolchain-bin`,
`.cache/toolchain-launchers` and `.cache/toolchain-daily-update-*` to `.cache/chromapm-bin`,
`.cache/chromapm-launchers` and `.cache/chromapm-daily-update-*` between step one and step two of
[the chromapm adoption decision](../decision/chromapm-adoption.md#the-folders-in-cache-carry-its-name).

Step one lands a chromapm release that writes the new folders and keeps the old names as links,
and renames every live caller in the repository.
Step two lands a release that removes the links and the compatibility code.
This runbook is for the coordinating session's manual work between those releases.
Do not put any of these edits into tracked unit or profile templates.

The repository's own check keeps the old names out of new lines outside dated records,
except the compatibility modules that step two removes,
`package-paused/` records and this runbook.
This runbook itself goes away in step two.

## Before changing the units and profiles

1. Confirm that the new chromapm release is installed and that the main checkout has run it:
   `chromapm --version` names that release,
   and `ls -ld .cache/chromapm-bin .cache/chromapm-launchers` shows the new folders.
2. In every checkout and worktree that runs tools,
   run `pants --no-pantsd run //:chromapm.install -- --frozen-lockfile`,
   or `chromapm install --frozen-lockfile` from that checkout.
   The install writes the new folders first and turns the old names into relative links,
   and it rewrites the new checkout's postinstall links and `task-run` launcher.
3. Check that a tool still starts through either name:
   `.cache/chromapm-bin/monochromatic-lint --version` and
   `.cache/toolchain-bin/monochromatic-lint --version` both answer the locked version.

## The three user units

The units live in `~/.config/systemd/user` on the workstation.
Do not edit the tracked sources in this repository for this step.

- `cargo-shadow-lean.service`:
  its `ExecStart` names `~/Monochromatic/.cache/toolchain-bin/cargo-shadow`.
  Update it by running `cargo-shadow lean service-install --no-enable` from the new `.cache/chromapm-bin/cargo-shadow`,
  which writes the unit with the new path and leaves the timer state alone,
  or edit the `ExecStart` line by hand and run `systemctl --user daemon-reload`.
  Keep the unit stopped if it was stopped before.
- `chromapm-prune-repo.service`:
  its `ExecStart` names `"~/Monochromatic/.cache/toolchain-bin/chromapm" store prune`.
  Replace that path with `~/Monochromatic/.cache/chromapm-bin/chromapm` by hand and run
  `systemctl --user daemon-reload`.
- `pi-plugins-refresh.service`:
  its `ExecStart` names `~/Monochromatic/.cache/toolchain-bin/node`.
  Re-render the unit with `pants --no-pantsd run //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --install`
  after the new chromapm is installed,
  or edit the line by hand and run `systemctl --user daemon-reload`.

The daily update service has its own unit name and runs `pants --no-pantsd run //:chromapm.update.daily`;
it has no old cache path in its unit text.
It reads its old state files while the new ones are absent and writes its new ones when the new source runs once:
read `.cache/chromapm-daily-update-holds.json` and `.cache/chromapm-daily-update-pending-issues.json`,
and keep the old files as ordinary old state until a release removes them.

## The two AppArmor profiles

The local rules that let confined programs start the Git policy launcher are in
`/etc/apparmor.d/local/git` and `/etc/apparmor.d/local/gh`.
The lines name `.cache/toolchain-launchers/monochromatic-git-policy-cli` and
`.cache/toolchain-launchers/monochromatic-git-policy-cli.launch`.

Add the corresponding lines for `.cache/chromapm-launchers/monochromatic-git-policy-cli` and
`.cache/chromapm-launchers/monochromatic-git-policy-cli.launch` beside the old ones,
then reload both profiles with:

```sh
sudo apparmor_parser -r /etc/apparmor.d/git /etc/apparmor.d/gh
```

Keep the old lines until the check below shows nothing uses the old names,
so an older shell or service already running with the old path does not get denied.
After the new paths work,
remove the old lines and reload both profiles again.

## The Mac

The Mac reached as `ssh m1` was read on 2026-12-17.
`/Volumes/MacData/Monochromatic-bench/.cache` does not exist,
its `~/.cache` and `~/.local` hold no chromapm folders,
and its shell files and `~/.config/mise` name no old folder.
Nothing on the Mac needs a manual path edit between the steps.
If a checkout on the Mac starts using chromapm later,
run `chromapm install --frozen-lockfile` there with the new release,
or keep the old link until it is installed.

To check the Mac again:

```sh
ssh m1 'ls -ld /Volumes/MacData/Monochromatic-bench/.cache ~/.cache ~/.local/share/monochromatic-dev 2>/dev/null; \
  grep -R "toolchain-bin\|toolchain-launchers" ~/.zshrc ~/.zprofile ~/.config/mise 2>/dev/null'
```

An empty answer means nothing there names an old folder.

## Where the move stands

On 2026-12-19 the four checks of section "How to see nothing uses the old names" passed,
the repository's check reading 41744 tracked files with no line naming an old folder,
and the old lines were removed from `/etc/apparmor.d/local/git` and `/etc/apparmor.d/local/gh` at 22:01:03,
both profiles reloaded with `git` and `gh` working and no denial.
Copies of the two files from before are `/etc/apparmor.d/local/git.before-old-chromapm-names-removal-20261219`
and `/etc/apparmor.d/local/gh.before-old-chromapm-names-removal-20261219`.
Step two's code change runs under issue 7025.

## How to see nothing uses the old names

Run these checks before removing the links in step two:

1. No running process names an old path:

   ```sh
   ps -eo pid,args | rg '\.cache/toolchain-(bin|launchers|daily-update)'
   ```

   Only this command's own `rg` line may appear.

2. The three units,
   the two AppArmor profiles and the user's configuration name no old path:

   ```sh
   systemctl --user cat cargo-shadow-lean.service chromapm-prune-repo.service pi-plugins-refresh.service \
     | rg '\.cache/toolchain-(bin|launchers)'
   sudo rg -n '\.cache/toolchain-(bin|launchers)' /etc/apparmor.d/local/git /etc/apparmor.d/local/gh
   ```

   Both commands print nothing.

3. The old names are links and new callers resolve through them:

   ```sh
   readlink .cache/toolchain-bin .cache/toolchain-launchers
   .cache/chromapm-bin/chromapm --version
   ```

   `readlink` prints `chromapm-bin` and `chromapm-launchers`.

4. The repository's own check is green:

   ```sh
   mise run lint:chromapm-cache-folder-names
   ```

   Its summary says zero lines name an old folder outside dated records and the compatibility modules.

5. The two old daily-update state files are no longer read by the new code:

   ```sh
   ls -l .cache/chromapm-daily-update-* .cache/toolchain-daily-update-* 2>/dev/null
   ```

   The new files exist after the first daily update under the new source.
   The old files,
   if any,
   are kept until step two and are not read when the new file is present.
