# Troubleshooting records still owed

Unapproved and non-final.
Counted on 2026-12-18T14:31:31-05:00 from `doc/handover/`,
`doc/decision/`,
and the closed and open issues created since 2026-11-29.
This audit writes no troubleshooting page and edits no other file.
Each item names the record that names it and says whether
`doc/troubleshooting/` has its own page,
covers it only in part,
or has nothing.

The scope is the records added to `doc/handover/` and `doc/decision/`
on or after 2026-11-29,
and every issue returned by
`gh issue list --state all --search 'created:>=2026-11-29'` that names an
external-tool defect,
quirk or workaround.
Internal defects of packages this repository owns,
routine dependency-update lint failures,
and issue bookkeeping or wording defects are left out.
So are older records whose findings were not restated by a record in this
window.

## Has its own page

- EAGAIN process starts and Git recommending reinstall after a refused start
  or lost wait.
  Source:
  `doc/decision/five-seconds-for-a-process-start-refused-by-the-system.md:36`.
  Page:
  `doc/troubleshooting/git-recommends-reinstalling-after-a-refused-start-or-lost-wait.md`.
- A start refused while the program is being written.
  Source:
  `doc/decision/five-seconds-for-a-process-start-refused-by-the-system.md:37`.
  Page:
  `doc/troubleshooting/chromapm-a-start-refused-because-the-program-is-being-written.md`.
- Cargo cleanup after a ZFS worktree removal.
  Source:
  `doc/decision/managed-zfs-removal-after-merge-and-cargo-mount-retirement.md:58`.
  Page:
  `doc/troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md`.
- Mise monorepo task loading quadratic with `config_roots`,
  and the deprecated
  automatic discovery warning.
  Source:
  `doc/decision/mise-searches-for-packages-until-its-own-fault-is-mended.md:10`,
  `doc/decision/mise-searches-for-packages-until-its-own-fault-is-mended.md:20`.
  Page:
  `doc/troubleshooting/mise-monorepo-task-load-processor-time.md`.
- OVHcloud Public Cloud answering 404 for a storage-only region,
  naming a GPU image as the newest Ubuntu,
  and counting a size's memory in thousands.
  Source:
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:161`,
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:201`,
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:523`.
  Page:
  `doc/troubleshooting/ovhcloud-public-cloud-lists-storage-only-regions-gpu-images-and-memory-labels-that-do-not-match-what-a-guest-holds.md`.
- A Kubernetes namespace that remains when the last worker leaves.
  Source:
  `doc/decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md:182`.
  Page:
  `doc/troubleshooting/kubernetes-namespace-remains-when-the-last-worker-leaves.md`.
- OpenZFS removal reporting snapshot loss before any delete.
  Source:
  `doc/decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md:345`.
  Page:
  `doc/troubleshooting/git-zfs-removal-reports-snapshot-loss-before-any-delete.md`.
- `systemd-run` expanding `${...}` in the command it is given.
  Source:
  `doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md:33`.
  Page:
  `doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md`.
- Agent runs thrashing zram swap and freezing the desktop.
  Source:
  `doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md:36`.
  Page:
  `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`.
- A system-manager request that needs authorization opening a password dialog.
  Source:
  `doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md:63`.
  Page:
  `doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`.
- The libvirt session daemon running inside the capped scope of whichever
  command starts it.
  Source:
  `doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md:74`.
  Page:
  `doc/troubleshooting/libvirt-session-daemon-runs-in-the-capped-scope-of-whichever-command-starts-it.md`.
- `mvm destroy` answering done while the machine stood and kept billing.
  Source:
  `doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md:75`.
  Page:
  `doc/troubleshooting/mvm-ovh-destroy-answered-done-while-the-machine-stood.md`.
- `pnpm` frozen-install validation drift with no importer entry.
  Source:
  `doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md:138`.
  Page:
  `doc/troubleshooting/pnpm-frozen-install-validation-drift.md`.
- `oxlint --rules` walking `uses/` symlinks before listing rules.
  Source:
  `doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md:167`.
  Page:
  `doc/troubleshooting/oxlint-rules-walks-uses-symlinks-before-listing-rules.md`.
- Age-based Cargo build-folder cleanup partly emptying a folder.
  Source:
  `doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md:193`.
  Page:
  `doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`.
- `cargo package` walking a `uses/` link that an include list cannot prune.
  Source:
  `doc/handover/the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md:773`.
  Page:
  `doc/troubleshooting/cargo-package-walks-a-uses-link-that-an-include-list-cannot-prune.md`.
- `nfsrahead` holding a udev event for ten seconds for a mount udev cannot see.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:292`.
  Page:
  `doc/troubleshooting/nfsrahead-holds-a-udev-event-ten-seconds-for-a-mount-udev-cannot-see.md`.
- An LFS credential in a URL.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:607`.
  Page:
  `doc/troubleshooting/lfs-credential-in-url.md`.
- IVPN 3.15 building its IPv6 split-tunnel rules before the IPv6 route exists.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:746`.
  Page:
  `doc/troubleshooting/ivpn-3-15-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source.md`.
- OpenSnitch dropping a packet it can name no process for,
  including the shipped loopback rule and the eBPF module rebuild.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:888`,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:981`.
  Page:
  `doc/troubleshooting/opensnitch-drops-a-packet-it-can-name-no-process-for-while-its-ui-is-connected.md`.
- Shelly 3.4.2 offering no rebuild of an AUR package built against kernel
  headers.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:977`,
  `doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md:571`.
  Page:
  `doc/troubleshooting/shelly-3-4-2-no-rebuild-of-a-aur-package-whose-recipe-compiles-against-kernel-headers.md`.
- NetworkManager under AppArmor refused with `EAFNOSUPPORT` because libndp
  leaves the destination address family unset.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:745`,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:1415`.
  Page:
  `doc/troubleshooting/networkmanager-router-solicitation-refused-by-apparmor-for-libndps-unset-address-family.md`.
- OpenSnitch naming the program that started SSH for an SSH connection,
  and its forked-child and full-table faults.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:3296`,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:3401`,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4037`.
  Page:
  `doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`.
- OpenZFS `linkat` of an unnamed temporary file waiting for a transaction group
  sync,
  so Qt and Spectacle saves stall.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:1547`.
  Page:
  `doc/troubleshooting/openzfs-linkat-of-an-unnamed-temporary-file-waits-for-a-transaction-group-sync-so-qt-programs-stall-when-they-save.md`.
- Spectacle screenshot drag through a Helium temporary file.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:1822`.
  Page:
  `doc/troubleshooting/spectacle-screenshot-drag-helium-tempfile.md`.
- `systemctl start` warning that a unit changed on disk and manager-wide
  `NeedDaemonReload`.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:847`.
  Page:
  `doc/troubleshooting/systemctl-start-warns-that-a-unit-changed-on-disk-after-an-enable-set-needdaemonreload-manager-wide.md`.
- Pi virtual writer ending a run on a member's context-limit-exceeded refusal.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:1861`.
  Page:
  `doc/troubleshooting/pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md`.
- Plasma session ended after service-manager timeouts.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:3841`.
  Page:
  `doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`.
- Claude Code cost-dismissal hook reading its whole log and filling host
  memory.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:7249`.
  Page:
  `doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`.
- Claude Code Code Mode asking for Poll while its one-second Bash clamp
  backgrounds every longer REPL command.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:7316`.
  Page:
  `doc/troubleshooting/claude-code-code-mode-asks-for-poll-while-the-one-second-bash-clamp-backgrounds-each-repl-command.md`.
- IVPN 3.15 waiting for a handshake when its V2Ray server answers nothing.
  Source:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6640`.
  Page:
  `doc/troubleshooting/ivpn-3-15-waits-for-a-handshake-when-its-v2ray-server-answers-nothing.md`.
- watchexec `v2.9.0` publishing its GitHub release before its binaries.
  Source:
  `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md:103`,
  issue #6935.
  Page:
  `doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md`.
- `nodejs.org` and `unofficial-builds.nodejs.org` listing different bytes in
  `SHASUMS256.txt`.
  Source:
  `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md:112`,
  issue #6919.
  Page:
  `doc/troubleshooting/node-checksum-files-list-different-bytes-per-host.md`.
- `oxlint 1.97.0` walking `**/uses` symlinks upstream reproduction.
  Source:
  `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md:131`.
  Page:
  `doc/troubleshooting/oxlint-walks-uses-symlinks-that-config-ignore-patterns-cannot-prune.md`.
- Linux clocksource watchdog remote-CPU read timeout as a missed 50 microsecond
  handshake.
  Source:
  `doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md:186`.
  Page:
  `doc/troubleshooting/linux-clocksource-watchdog-remote-cpu-read-timed-out-is-a-50-microsecond-handshake-miss.md`.
- pCloud download host sending a corrupt copy of one Kopia index file.
  Source:
  `doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md:412`.
  Page:
  `doc/troubleshooting/pcloud-download-host-sends-a-corrupt-copy-of-one-kopia-index-file.md`.
- OpenZFS snapshot request succeeding while still listing the first run's
  `EAGAIN`.
  Source:
  `doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md:445`.
  Page:
  `doc/troubleshooting/openzfs-snapshot-request-succeeds-and-still-lists-the-eagain-of-its-first-run.md`.
- journald's 50 MiB cap in CachyOS settings dropping early boot lines.
  Source:
  `doc/decision/remove-plymouth-from-the-workstation-and-keep-it-off.md:202`.
  Page:
  `doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md`.
- pacman `IgnorePkg` ignoring upgrades only and being no blocklist.
  Source:
  `doc/decision/remove-plymouth-from-the-workstation-and-keep-it-off.md:203`.
  Page:
  `doc/troubleshooting/pacman-ignorepkg-ignores-upgrades-only-and-is-no-blocklist.md`.
- `chromapm` running out of threads while resolving a host.
  Source:
  `doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md:183`.
  Page:
  `doc/troubleshooting/chromapm-runs-out-of-threads-while-resolving-a-host.md`.
- `zig cc` target and undefined-behavior runtime in musl shadow builds.
  Source:
  `doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md:234`.
  Page:
  `doc/troubleshooting/zig-cc-target-and-undefined-behavior-runtime-in-musl-shadow-builds.md`.
- Codex stop hook in an already running thread.
  Source:
  `doc/handover/stop-judge-and-agent-rules.md:41`.
  Page:
  `doc/troubleshooting/codex-stop-hook-in-an-already-running-thread.md`.
- `monochromatic-lint` on a Windows checkout.
  Source:
  `doc/handover/stop-judge-and-agent-rules.md:114`.
  Page:
  `doc/troubleshooting/monochromatic-lint-windows-checkout.md`.
- GitHub Actions macOS linter runner capacity.
  Source:
  `doc/handover/stop-judge-and-agent-rules.md:115`.
  Page:
  `doc/troubleshooting/github-actions-macos-linter-runner-capacity.md`.
- Dylint's `declare_lint!` call missing the trailing comma,
  and the 6.6.0
  registration failure.
  Source:
  `doc/handover/stop-judge-and-agent-rules.md:146`.
  Page:
  `doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md`.
- The `dylint-link` build-script failure under a non-rustup `cargo`.
  Source:
  `doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md:450`,
  issue #6739.
  Page:
  `doc/troubleshooting/dylint-link-fails-linking-build-scripts-when-cargo-is-not-a-rustup-proxy.md`.
- Rootless Podman's `invalid internal status` when reading a paused process.
  Source:
  `doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md:456`,
  issue #6740.
  Page:
  `doc/troubleshooting/rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md`.
- `cargo-dylint` 6.6.0 removing `RUSTUP_TOOLCHAIN` before building its
  library,
  so `dylint-link` fails.
  Source:
  issue #6997.
  Page:
  `doc/troubleshooting/dylint-library-build-needs-a-rustup-proxy-cargo.md`.
- AppArmor's `gh` profile denying the session bus socket inside a private mount
  namespace.
  Source:
  issue #6998.
  Page:
  `doc/troubleshooting/gh-has-no-login-in-a-private-mount-namespace-under-apparmor.md`.
- `bfs` refusing GNU find relative dates inside Claude Code's Bash tool.
  Source:
  `doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md:497`.
  Page:
  `doc/troubleshooting/claude-code-bash-tool-runs-find-and-grep-as-the-bundled-bfs-and-ugrep.md`.
- OpenZFS `O_TMPFILE` `linkat` wait.
  Source:
  `doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md:502`.
  Page:
  `doc/troubleshooting/openzfs-linkat-of-an-unnamed-temporary-file-waits-for-a-transaction-group-sync-so-qt-programs-stall-when-they-save.md`.
- The `journalctl` AppArmor profile refusing a journal under the home folder.
  Source:
  `doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md:755`.
  Page:
  `doc/troubleshooting/journalctl-refuses-a-journal-file-given-by-file-on-this-machine.md`.
- Podman accepting a bare 64-hex image ID in `FROM` while the store holds it
  and refusing it after the image is gone.
  Source:
  issue #6694.
  Page:
  `doc/troubleshooting/podman-build-from-a-bare-image-id.md`.
- A rented machine's unpack keeping each file's time,
  so Cargo reports success
  having compiled nothing.
  Source:
  issue #6838.
  Page:
  `doc/troubleshooting/a-rented-machines-unpack-keeps-each-files-own-time-and-cargo-compiles-nothing.md`.
- Podman's AppArmor profile refusing a mount inside the gate container.
  Source:
  issue #6839,
  `doc/handover/questions-for-the-owner.md:335`.
  Page:
  `doc/troubleshooting/podman-apparmor-profile-refuses-a-mount-in-the-container.md`.
- OpenSnitch's public reproduction setup stopping on `v1.8.0` while waiting for
  a rule that queues.
  Source:
  issue #6841.
  Page:
  `doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`
  and the reproduction folder beside it.
- Claude Code Code Mode ending a turn while a REPL script holds an
  `AskUserQuestion` open,
  including the 2-hour script limit.
  Source:
  issue #6924,
  `package/claude-code-plugin/stop-reminder/README.md:244`.
  Page:
  `doc/troubleshooting/claude-code-code-mode-ends-the-turn-while-a-repl-script-holds-a-question-open.md`.
- journald storing no system journal entry after an unclean shutdown until the
  journal is rotated.
  Source:
  issue #6970,
  `doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md:177`.
  Page:
  `doc/troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md`.
- Rootless Podman's idle pause process holding a copy of a ZFS worktree mount.
  Source:
  issue #6976.
  Page:
  `doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`.
- Node.js 26.15.0 with `NODE_OPTIONS=--permission-audit` dropping CommonJS
  self-references.
  Source:
  issue #6990.
  Page:
  `doc/troubleshooting/node-permission-audit-drops-commonjs-self-reference.md`.
- `caniuse-lite` 1.0.30001827 packed `agents.js` breaking the Rust literal
  parser at byte 5501.
  Source:
  issue #7027.
  Page:
  `doc/troubleshooting/caniuse-lite-packed-agents-format.md`.
- Chrome's `SingletonSocket` path exceeding the Unix socket path limit inside a run's temporary folder.
  Source:
  issue #6696.
  Page:
  `doc/troubleshooting/chrome-singleton-socket-path-exceeds-the-unix-socket-path-limit-in-a-runs-temporary-folder.md`.

## Partly covered

- Chrome's `SingletonSocket` path exceeding the Unix socket path limit inside
  a run's temporary folder.
  Source:
  issue #6696.
  Parts present:
  `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md:3680`
  records the crash context and
  `doc/troubleshooting/browserslist-chrome-extended-stable.md:174`
  records the `Socket path too long` failure and the short `TMPDIR` workaround.
  Missing:
  its own page on the 107-byte Unix socket path limit,
  Chrome's singleton socket,
  and why the driver's short temporary path is the fix.
- Ubuntu 26.04's user manager refusing `RuntimeMaxSec=` and the dash red runs
  behind the scope-start mark.
  Source:
  issue #6875,
  `doc/handover/questions-for-the-owner.md:2781`.
  Parts present:
  `doc/troubleshooting/a-detached-container-ends-when-the-scope-that-started-it-hits-runtimemaxsec.md`
  covers a detached container ending when its scope's `RuntimeMaxSec` fires.
  Missing:
  Ubuntu 26.04's user manager refusal of `RuntimeMaxSec=`,
  what a person sees
  there,
  and the dash red-run capture.
- The rented gate running on a kernel that cannot answer six of its controls.
  Source:
  issue #6855.
  Parts present:
  `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md:377`
  covers the procfs rule and Ubuntu 26.04,
  `doc/troubleshooting/podman-default-seccomp-blocks-statmount-in-a-container.md`
  covers `statmount(2)` and `listmount(2)`,
  and
  `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md:739`
  mentions the `statmount` control.
  Missing:
  the gate image choice,
  `NS_GET_ID` returning `ENOTTY`,
  and the outcome of all
  six controls on the chosen image.
- Steam's pressure-vessel container keeping a private copy of every worktree
  mount,
  so removals stand while Steam runs.
  Source:
  issue #6992,
  `doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:21`.
  Parts present:
  `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md:6444`
  records the AppArmor widening and one successful removal while Steam held
  copies.
  Missing:
  the wrapper naming the Steam holder before unmounting,
  the automatic retry,
  and the propagation check.
- Ubuntu 26.04's user manager refusing `RuntimeMaxSec=` and the dash red runs
  behind the scope-start mark.
  Source:
  issue #6875,
  `doc/handover/questions-for-the-owner.md:2781`.
  Parts present:
  `doc/troubleshooting/a-detached-container-ends-when-the-scope-that-started-it-hits-runtimemaxsec.md`
  covers a detached container ending when its scope's `RuntimeMaxSec` fires.
  Missing:
  Ubuntu 26.04's user manager refusal of `RuntimeMaxSec=`,
  what a person sees
  there,
  and the dash red-run capture.
- The real-ZFS guest recipe failing to prepare on Beam's current image,
  which has no kernel headers or BTF for its kernel.
  Source:
  issue #7038.
  Parts present:
  `doc/troubleshooting/beam-kernel-without-btrfs-modules.md` covers Beam's
  stock kernel lacking btrfs support and module files.
  Missing:
  kernel 6.18.64 having no `linux-headers-6.18.64` package and no
  `/sys/kernel/btf/vmlinux`,
  and the recipe preparing such a guest itself.

## Nothing

- `mvm run-commit` leaving Beam machines standing in state error or paused when
  Beam refuses or the run ends.
  Source:
  issue #7045.
  No `doc/troubleshooting/` page names this Beam state or the cleanup of those
  machines;
  the existing OVHcloud destroy records cover another provider.

## One line for each issue

- #6694 closed:
  bare 64-hex `FROM` in Podman 6.2.1;
  covered by `podman-build-from-a-bare-image-id.md`.
- #6696 closed:
  Chrome socket path longer than the Unix socket limit;
  covered by `chrome-singleton-socket-path-exceeds-the-unix-socket-path-limit-in-a-runs-temporary-folder.md`.
- #6739 closed:
  `dylint-link` build failure;
  covered by `dylint-link-fails-linking-build-scripts-when-cargo-is-not-a-rustup-proxy.md`.
- #6740 closed:
  rootless Podman `invalid internal status`;
  covered by `rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md`.
- #6838 closed:
  Cargo skips a changed source after unpack;
  covered by `a-rented-machines-unpack-keeps-each-files-own-time-and-cargo-compiles-nothing.md`.
- #6839 closed:
  Podman AppArmor denies mounts in the gate container;
  covered by `podman-apparmor-profile-refuses-a-mount-in-the-container.md`;
  `doc/handover/questions-for-the-owner.md:335` keeps the `unmask=ALL` and
  confinement choices under a veto open,
  and quotes "Since the round on issue
  6839 the gate's containers are started with `--security-opt
  apparmor=unconfined`",
  so the issue stays as it is.
- #6841 closed:
  OpenSnitch public reproduction setup on `v1.8.0`;
  covered by `opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`
  and its reproduction folder.
- #6855 closed:
  rented gate kernel lacks six controls;
  covered by `a-rented-gates-kernel-cannot-answer-six-of-its-controls.md`.
- #6875 closed:
  Ubuntu 26.04's user manager refusing `RuntimeMaxSec=` and the dash red runs
  behind the scope-start mark;
  covered by
  `ubuntu-26-04-runtimemaxsec-refusal-and-dash-scope-start-mark-red-runs.md`;
  `doc/handover/questions-for-the-owner.md:2781` says "The Ubuntu runs for
  issue 6875 exposed a misleading warning",
  and the issue stays as it is.
- #6919 closed:
  Node.js toolchain row held on a missing `SHASUMS256.txt` row;
  covered by `node-checksum-files-list-different-bytes-per-host.md`;
  the owner chose on 2026-12-11 "use `nodejs.org/dist` exclusively for `linux-x64-musl`,
  and `unofficial-builds.nodejs.org` for `linux-arm64-musl`"
  (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md:109`).
- #6924 closed:
  Claude Code Code Mode 2-hour script limit;
  covered by `claude-code-code-mode-ends-the-turn-while-a-repl-script-holds-a-question-open.md`;
  the owner chose on 2026-12-05 "No rule.
  Change the stop hook with Luna for
  Luna to avoid blocking stop with the instruction to use ask user question
  tool when the ask user question tool just timed out"
  (`package/claude-code-plugin/stop-reminder/README.md:241`) and on
  2026-12-03 "Write this down as a known limitation and do nothing concrete"
  (quoted at
  `doc/troubleshooting/claude-code-code-mode-ends-the-turn-while-a-repl-script-holds-a-question-open.md:151`).
- #6935 closed:
  watchexec `v2.9.0` release carries no assets;
  covered by `watchexec-2.9.0-release-carries-no-assets.md`;
  the owner chose on
  2026-12-11 to fall back to "the newest older non-prerelease GitHub release
  that carries assets for the requested platforms,
  printing a warning naming
  the skipped asset-less release"
  (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md:99`).
- #6970 closed:
  kernel line journald never stores reaches the watcher only at
  its next start;
  the journald quirk is covered by
  `journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md`,
  while the watcher's own read was fixed in code.
- #6976 closed:
  Podman's idle pause process holds a worktree mount;
  covered by `podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`.
- #6990 closed:
  Node 26.15.0 with `--permission-audit` drops CommonJS
  self-references;
  covered by `node-permission-audit-drops-commonjs-self-reference.md`.
- #6992 closed:
  Steam's container keeps private copies of worktree mounts;
  covered by `steam-pressure-vessel-keeps-copies-of-zfs-worktree-mounts.md`;
  the owner's answer of
  2026-12-16 stands:
  "Protection:
  prefer allow when something useful has to be
  blocked too",
  and the launcher closes nothing to a run until both side
  effects named beside issue 6992 are gone
  (`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:13`);
  both side effects are gone on `main` and the driver encloses runs again
  (`package/pi-shared/subagent-driver/README.md:2260-2280`);
  for a mount-only holder the owner chose "Remove now,
  free space later (Recommended)" (`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:61-81`).
- #6997 closed:
  `dylint-link` found no `RUSTUP_TOOLCHAIN`;
  covered by `dylint-library-build-needs-a-rustup-proxy-cargo.md`.
- #6998 closed:
  `gh` had no login inside the run enclosure;
  covered by `gh-has-no-login-in-a-private-mount-namespace-under-apparmor.md`,
  and the same owner's answer "Protection:
  prefer allow when something useful has to be
  blocked too" stands beside it.
- #7006 closed:
  holder scan may not read confined processes and refusals fill
  the audit log;
  covered by `doc/troubleshooting/git-zfs-holder-scan-cannot-read-confined-processes.md`.
- #7027 closed:
  `caniuse-lite` `agents.js` broke the Rust literal parser;
  covered by `caniuse-lite-packed-agents-format.md`.
- #7038 open:
  real-ZFS guest recipe cannot prepare on Beam's image;
  partly covered by `beam-kernel-without-btrfs-modules.md`.
- #7045 open:
  `mvm run-commit` leaves Beam machines standing in error or
  paused;
  no troubleshooting page yet.
