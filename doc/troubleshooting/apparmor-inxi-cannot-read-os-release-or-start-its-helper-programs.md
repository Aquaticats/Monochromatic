# `inxi` 3.3.41 under AppArmor cannot read `/etc/os-release` or start its helper programs

## Symptom

Observed 2026-12-23 on CachyOS with inxi `3.3.41.1-2`,
apparmor `5.0.2-2` and apparmor.d `0.4918.0-2`.
`inxi --full --filter --color 0` exited 0 and printed:

```text
# terminal, excerpt
Error 45: Error opening file: /etc/os-release
Error: Permission denied
Error 45: Error opening file: /proc/asound/card0/usbid
Error: Permission denied
Use of uninitialized value in split at /usr/bin/inxi line 4036.
```

The report was also wrong or incomplete without saying so:

- `Distro: arch` instead of `CachyOS`.
- `No EGL data available` and `No Vulkan data available`.
- `PipeWire v: N/A`.
- No Bluetooth report,
  and no `RAID` section for the ZFS pool.

The files are readable by every user,
so their modes do not explain the refusal.

## Root cause

The installed profile `/etc/apparmor.d/inxi` lists what `inxi` may read and start,
and leaves these out.
For sound it allows only:

```text
# /etc/apparmor.d/inxi
  @{PROC}/asound/ r,
  @{PROC}/asound/version r,
```

[Upstream's profile](https://github.com/roddhjav/apparmor.d/blob/5c86da22a0b40270c1cb5b3ae8174acc21ef8b18/apparmor.d/profiles-g-l/inxi#L98-L99)
has the same lines,
and no line for the programs listed in this section.

`/var/log/audit/audit.log` held these refusals for the profile:

- Reads of `/etc/os-release`,
  `/etc/lsb-release`,
  `/etc/arch-release`,
  `/proc/asound/card*/usbid`,
  `/sys/class/drm/` and `/sys/class/bluetooth/`.
- Reading and writing `/dev/tty`,
  and `ptrace` reads of unconfined processes.
- Creating `~/.local/share/inxi/`.
- Starting `Xwayland`,
  `btmgmt`,
  `eglinfo`,
  `jackd`,
  `lvm`,
  `pipewire`,
  `plasmashell`,
  `pw-cli`,
  `vulkaninfo`,
  `wayland-info` and `zpool`.

A search of the journal found nothing:
AppArmor's refusals on this machine go to the audit log,
which only root can read.

## Verification

The same command ran before and after the local rule.

- Before:
  the errors in the symptom section.
- After:
  no error line,
  `Distro: CachyOS`,
  versions for EGL,
  Vulkan and PipeWire,
  a Bluetooth report and the ZFS pool.
  The audit log gained no refusal during the run.

Not run:
`inxi` as root,
and options other than `--full --filter --color 0`.

## Workaround

`/etc/apparmor.d/local/inxi`,
installed with `sudo install --mode=0644`
and loaded with `sudo apparmor_parser --replace /etc/apparmor.d/inxi`:

```text
# /etc/apparmor.d/local/inxi
# The distribution's name.
/etc/{os,lsb,arch}-release r,

# Sound, graphics and Bluetooth devices.
@{PROC}/asound/card@{int}/usbid r,
@{sys}/class/drm/ r,
@{sys}/class/bluetooth/ r,

# The terminal's width, and other processes' names.
/dev/tty rw,
ptrace read,

# inxi's own data folder.
owner @{user_share_dirs}/inxi/{,**} rw,

# Programs inxi asks for a version or a report: under their own profile where one exists.
@{bin}/{Xwayland,btmgmt,eglinfo,jackd,lvm,pipewire,plasmashell,pw-cli,vulkaninfo,wayland-info,zpool} rPUx,
```

Tradeoff:
`rPUx` starts each named program under its own profile where one exists,
and unconfined where none does.
`ptrace read` lets `inxi` read details of any process of the same user.
To undo,
delete the file and reload the profile.

## What does not work

`fastfetch` reports most of the same facts without a refusal,
but using it leaves `inxi` wrong for the next caller.

## Upstream filing decision

Not filed,
and no draft.
On 2026-12-23 `gh search issues --repo roddhjav/apparmor.d inxi` returned the closed issues `#706` and `#134`,
and `gh search prs` returned nothing.

1.  Upstream's fault:
    yes.
    The profile omits files and programs that `inxi` uses in an ordinary run.
2.  Upstream can fix it:
    yes,
    by adding rules.
3.  Supported use case:
    yes.
    The project ships a profile for `inxi`.
4.  Contribution welcome:
    not checked.
5.  Likely to fix:
    not checked.
    The two closed issues were not read.
6.  Prototyped fix:
    the local rule works on the installed version.
    It was not tried on upstream's current profile.

The readiness check was not run,
so this page makes no recommendation to file.
