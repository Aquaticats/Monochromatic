# What this folder holds, and the commands that made each piece

Unapproved and non-final:
 the owner declares completion.
The evidence for
 `doc/planning/cli-git-the-four-controls-the-gates-container-refuses-a-procfs-to-and-the-ways-to-run-them.md`.

Every machine named by these files was destroyed before the page was committed,
 and no file here holds a machine that stands.
Each file was written through one mask:
 an internet address of the form four dotted parts became `<an address>`,
 any identifier of the 8-4-4-4-12 hexadecimal shape became `<an identifier>`,
 and a container digest became `sha256:<a digest>`.
Nothing else was changed,
 and nothing of the home folder was ever listed.

## The scripts, which are the commands

- `probe.sh`:
  run as `sudo --non-interactive -- sh /home/<the account>/probe.sh` on a machine.
  It prints the machine's release,
  its user-namespace sysctls and the engine it installs,
  installs the gate's static `podman` release exactly as `package/git-policy/cli/bin/native-rented-gate-prepare.ts` does,
  then runs `arms.sh` on the machine's own kernel,
  in a container of the gate's bounds with `--security-opt apparmor=unconfined`,
  and in the same container with the engine's own profile on.
- `arms.sh`:
  the arms a container answers.
  It mounts the restricted procfs,
  a full procfs at `/proc` and at a folder of its own,
  a tmpfs,
  runs `unshare --mount-proc`,
  writes the namespace counter,
  and lists the mounts over `/proc`.
- `arms2.sh`:
  the same arms with the diagnosis a refusal needs.
  It prints the AppArmor label the process carries,
  its `CapEff`,
  the three sysctls,
  and `unshare --user` with and without `--map-root-user`.
- `probe2.sh` to `probe8.sh`:
  one pair of start options per arrangement,
  each run against `arms2.sh` in a container of the gate's bounds.
- `probe-fedora.sh`:
  the arms on a Fedora machine,
  where the account is `fedora` and SELinux needs `--security-opt label=disable`
  for a bind mount to be readable inside the container.
- `upgrade-the-kernel.sh`:
  `apt-get install --yes linux-image-generic` and one restart.
- `run-four-controls-on-the-machine.sh`:
  four `mise run //package/git-policy/cli:native:rented:test` calls,
  each with one filter word,
  and the executable's target for the fourth.
- `run-check-and-clippy.sh`:
  `native:rented:check` then `native:rented:clippy`,
  in the order the package's guide types them.

## What each output answers

- `catalogue-image-shorthands-<a timestamp>.log`:

  ```sh
  # this folder: which shorthands have an active image in one region
  mise exec -- mvm --backend ovh sizes --image <shorthand> --location GRA11
  ```

  run for fifteen shorthands.
- `catalogue-image-versions-<a timestamp>.log`:
  the same command with a versioned name,
  for which `Ubuntu`,
  `Debian` and `Fedora` releases the region offers.
- `gate-runs-in-a-workflow.out`:
  `rg --count native:gate .github/workflows/`,
  which finds nothing in the twenty-three workflow files this branch carries.
- `decision-searches-<a timestamp>.log`:
  the `rg --count-matches` searches over `doc/decision` and `doc/planning`,
  with their match and file counts.
- `machine-ubuntu-26-04-arms-and-mounts.out`:
  `probe.sh` on a machine of `Ubuntu 26.04`,
  which is the kernel it boots,
  the arms outside a container and the arms inside two.
- `machine-ubuntu-26-04-which-layer-refuses.out` and `machine-ubuntu-26-04-which-layer-refuses-second-read.out`:
  `probe2.sh` and `probe3.sh`,
  which layer refuses the user namespace and which refuses the mount.
- `machine-ubuntu-26-04-arms-of-the-container-options.out`:
  `probe4.sh`,
  arms K1 to K4,
  the gate's arrangement,
  the capability,
  `unmask=ALL`,
  and the engine's seccomp profile as a file.
- `machine-ubuntu-26-04-arms-unmask-alone.out`:
  `probe5.sh`,
  arms K0,
  K5 and K6,
  which are `unmask=ALL` with nothing else,
  and two paths unmasked rather than all.
- `machine-ubuntu-26-04-what-unmasking-two-paths-reaches.out`,
  `machine-ubuntu-26-04-what-unmasking-every-path-reaches.out` and
  `machine-ubuntu-26-04-unmask-all-with-the-capability.out`:
  `probe6.sh`,
  `probe7.sh` and `probe8.sh`,
  which is what a container's root reaches with two paths unmasked,
  with every path unmasked,
  and with the capability added.
- `machine-ubuntu-26-04-kernel-packages.out`:

  ```sh
  # the machine: which kernel builds the image's own archive offers
  apt-cache policy linux-image-generic-hwe-26.04 linux-image-generic-7.0 linux-image-generic
  ```

- `machine-ubuntu-26-04-kernel-upgrade-and-restart.out` and `machine-ubuntu-26-04-kernel-after-upgrade.out`:
  `upgrade-the-kernel.sh`,
  and `uname --kernel-release` after the restart.
- `machine-ubuntu-26-04-upgraded-kernel-arms.out` and
  `machine-ubuntu-26-04-upgraded-kernel-arms-with-the-knob-answered.out`:
  `probe4.sh` and `probe5.sh` on the kernel the upgrade booted,
  once with the AppArmor restriction on and once with the shared preparation's sysctl answered.
- `machine-ubuntu-26-04-knob-and-package-log.out`:
  the sysctl read after a `native:rented:test` call,
  the machine's uptime,
  and the end of its package log.
- `machine-ubuntu-26-04-knob-writers.out`:
  `grep --recursive apparmor_restrict_unprivileged_userns /etc /usr/lib/sysctl.d ...`,
  which is the file that sets the knob on that image.
- `machine-ubuntu-26-04-apparmor-userns-grep.out` and `machine-ubuntu-26-04-apparmor-userns-profiles.out`:
  the profiles on that machine that name `userns`,
  and the lines of the two that decide this question.
- `machine-ubuntu-26-04-four-controls-1-the-signal-goes-to-the-pinned-process.out` and its three siblings:
  the four controls run on the machine's own kernel,
  outside any container,
  one `native:rented:test` call each.
  Each is trimmed to the call's own lines,
  with the byte count of the whole beside them.
- `machine-ubuntu-26-04-rented-check.out` and `machine-ubuntu-26-04-rented-clippy.out`:
  the package's own `native:rented:check` and `native:rented:clippy` on that machine,
  both exit 0.
- `machine-ubuntu-26-04-rented-test-one-filter.out`:
  one `native:rented:test` call whose filter named `the_stage_ends_nothing_whose_number_another_task_took`,
  which is an `#[ignore]`d inner half,
  so the run started no test and ended nonzero:
  `Summary [   0.010s] 0 tests run: 0 passed, 12122 skipped`.
  It is kept as it ran.
  The four controls this page measured are the four outer names that `run-four-controls-on-the-machine.sh` runs,
  and each of those passed.
- `machine-fedora-43-arms-and-mounts.out`:
  `probe-fedora.sh` on a machine of `Fedora 43`,
  which boots `7.1.5-101.fc43.x86_64`,
  and the arms on the machine and in a container of the gate's bounds,
  with and without `unmask=ALL`.
- `machine-fedora-43-the-first-probe-and-its-failure.out`:
  `probe.sh` on that machine,
  whose container arm failed because that probe mounts `/home/ubuntu/arms.sh` and the Fedora account is `fedora`.
- `machine-fedora-44-the-machine-that-never-came-up.out`:
  the create of a `Fedora 44` machine,
  which stayed in the provider's `BUILD` state and was destroyed unmeasured.

## The second pass read of the page

- `review-of-2026-12-02-a-second-pass-read-that-was-not-ready.md`:
  the second pass read of 2026-12-02,
  by a Claude model and not an independent review,
  which returned "not ready" with nine findings and recommended the way the page's Option 1 names.
  It was written outside this repository and is kept here unchanged:
  the only difference is the line breaks the repository's linter asks for,
  and its words after whitespace normalisation are the ones its writer wrote.
  The page's note of 2026-12-02T01:52:28-05:00 says which way was taken and that the owner may veto it.
