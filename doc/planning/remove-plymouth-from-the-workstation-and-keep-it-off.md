# Remove plymouth from the workstation and keep it off

Status at 2026-12-03T05:51:34-05:00:
agent-written proposal,
not reviewed or approved by the owner,
nothing on the machine changed.
The owner asked whether uninstalling and blocklisting `plymouth` would be a good idea;
this page holds the evidence,
the ranking and the risks behind the answer.
Open:
the owner's choice on both questions under "Options".

## What plymouth does on this machine now

Almost nothing,
measured on 2026-12-03 between 05:36 and 05:42 (-05:00):

- Four packages are installed,
  all by the installer on 2026-11-16 (`/var/log/pacman.log`):
  `plymouth` `26.134.222-5`,
  `cachyos-plymouth-bootanimation` `2-4`,
  `cachyos-plymouth-theme` `1-2`
  and `plymouth-kcm` `6.8.3-1.1`.
  Nothing else installed requires any of them,
  and `pacman --remove --print` of the four lists exactly those four.
- It is not in the initramfs.
  The `HOOKS` line of `/etc/mkinitcpio.conf` has no `plymouth`,
  and `sudo lsinitcpio` of both images under `/boot`
  (`linux-cachyos` and `linux-cachyos-lts`) listed no path containing `plymouth`,
  against paths containing `zfs` in each as the control.
- It shows no theme.
  Neither `/proc/cmdline` nor `KERNEL_CMDLINE` in `/etc/default/limine` has `splash`,
  and `man 8 plymouth` says that without `splash` (or `rhgb`) it shows detailed boot output instead.
- It takes no part in unlocking anything.
  The root dataset `zpcachyos/ROOT/cos/root` is encrypted with a passphrase
  (`zfs get encryption,keyformat`),
  and that prompt comes from the `zfs` initcpio hook,
  whose hook and install files contain no `plymouth` (`grep`).
  Both `/etc/crypttab` entries name a key file,
  so neither asks for a passphrase.
- It still runs in userspace.
  `systemd-analyze blame` of the current boot shows `plymouth-start.service` at 151 ms,
  `plymouth-read-write.service` at 39 ms,
  and `plymouth-quit-wait.service` and `plymouth-quit.service` at 28 ms each;
  `plymouth-quit-wait.service` sits in the critical chain of `getty@tty1.service`,
  and `plasmalogin.service` is ordered after `plymouth-quit.service`.
  These come from one boot and are context,
  not a measured saving.
- No failure of it is on record,
  and none could be:
  the journal holds one boot,
  and its early lines are gone
  ([journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md][journald-cap]).

## What removing it costs

- `plymouth` owns files under `usr/lib/initcpio/`,
  so removal fires `/etc/pacman.d/hooks/90-mkinitcpio-install.hook`,
  which rebuilds both kernels' initramfs images through `limine-mkinitcpio-install`.
  The images hold no `plymouth` today,
  so the rebuilt ones should match them;
  the risk is the same one every kernel update takes on a passphrase-encrypted ZFS root,
  and no snapshot hook was found in `/usr/share/libalpm/hooks`.
- `cachyos-hooks`'s `cachyos-plymouth-initramfs.hook` also fires on removal and runs
  `ln -s -f /usr/bin/update-initramfs /usr/lib/plymouth/plymouth-update-initrd 2>/dev/null || true`,
  which either fails quietly or leaves one stray link if `/usr/lib/plymouth` survives.
- KDE System Settings loses its boot-splash page (`plymouth-kcm`).

## How it could come back

- Installing the `plasma` group:
  `plymouth-kcm` and `breeze-plymouth` are members,
  and a print-only `pacman --sync --needed plasma` against a database copy without the four packages
  selected `plymouth` (run).
- Installing the `cachyos` group,
  of which both CachyOS theme packages are members (read from `Groups`,
  not run).
- An explicit install of any of the four,
  or of `breeze-plymouth`.
  The repositories list nothing else that requires `plymouth`
  (`pacman --sync --info --info plymouth`;
  `dracut` has it as optional).

## The guards and what each was shown to do

The mechanisms are recorded in [pacman-ignorepkg-ignores-upgrades-only-and-is-no-blocklist.md][ignorepkg].

- `IgnorePkg = plymouth` alone:
  rejected.
  With it,
  a dependency on `plymouth` goes to `plymouth-git` `24.004.60.r144.g34663432-1`,
  an older git build in the `cachyos` repository that provides `plymouth`;
  a print-only install of `plymouth-kcm` and of the `plasma` group both chose it.
- `IgnorePkg` naming `plymouth` and `plymouth-git`:
  on the fixture,
  a list naming every provider makes a dependent package fail to install,
  so a group or dependency pull-in stops before any download.
  An explicit install still asks a question whose default answer is yes.
  This is the shape the `nfs-utils` entry already has.
- A pre-transaction hook with `AbortOnFail` naming both:
  on the fixture it refused the install transaction,
  after the download,
  and it has never run on a live system.
  A package trigger matches names only (`lib/libalpm/hook.c:363-372`),
  so it must name `plymouth-git` too.
- `plymouth.enable=0` on the kernel command line:
  every `plymouth` unit that starts at boot or shutdown carries
  `ConditionKernelCommandLine=!plymouth.enable=0` (read from four unit files,
  not run).
  It keeps a returned `plymouth` from starting and stops no install;
  adding it means editing `/etc/default/limine` and regenerating the boot entries.

## Options

Removal and guarding are separate choices.

Removal:

1.  Remove the four packages.
    Gains:
    the four boot and shutdown services,
    the early root daemon with display access,
    and the display manager's ordering after it go away.
    Costs:
    one initramfs rebuild.
2.  Keep them and add `plymouth.enable=0`.
    Gains:
    the services stop starting without an initramfs rebuild.
    Costs:
    a boot-entry change instead,
    and the files stay.
3.  Leave it.
    Costs:
    about a quarter of a second of service time per boot on the one boot measured,
    and nothing else on record.

Ranking:
1 > 2 > 3.
1 beats 2 because both touch the boot path once and only 1 also drops the files and the early root daemon;
2 beats 3 because it removes the services' work for one line of configuration.

Guards (they can be combined):

1.  The hook naming `plymouth` and `plymouth-git`.
2.  `IgnorePkg` naming both.
3.  No guard.

Ranking:
1 > 2 > 3.
1 beats 2 because it refuses explicit installs and package files too,
where the list asks a default-yes question;
2 beats 3 because the realistic way back is a group or dependency pull-in,
which the list stops before any download.
Combining 1 and 2 gives the early stop for pull-ins and the hook for everything else.

[journald-cap]: ../troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md
[ignorepkg]: ../troubleshooting/pacman-ignorepkg-ignores-upgrades-only-and-is-no-blocklist.md
