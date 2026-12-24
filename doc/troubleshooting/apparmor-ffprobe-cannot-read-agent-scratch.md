# `ffprobe` 9.1 under AppArmor cannot read media files in agent scratch folders

## Symptom

Observed 2026-12-23 on CachyOS with `ffmpeg` `2:9.1-4.1`,
`apparmor` `5.0.2-2`,
and `apparmor.d` `0.4918.0-2`.
Running `ffprobe` on a user-owned MKV file generated in `~/temp/agent/` failed with exit status 1:

```text
# terminal
/home/user/temp/agent/cat-guidelines-edit-2026-12-23/render_work/seg1_intro.mkv: Permission denied
```

## Root cause

`/etc/apparmor.d/ffprobe` only permits the stock music,
video,
and download folders.
While `/etc/apparmor.d/local/ffmpeg` already had `owner @{HOME}/temp/agent/{,**} rw,`,
`/etc/apparmor.d/local/ffprobe` omitted `~/temp/agent/`.
`/var/log/audit/audit.log` logged the refusal:

```text
# /var/log/audit/audit.log
type=AVC msg=audit(1798074324.587:6713740): apparmor="DENIED" operation="open" class="file" profile="ffprobe" name="/home/user/temp/agent/cat-guidelines-edit-2026-12-23/render_work/seg1_intro.mkv" pid=2334022 comm="ffprobe" requested_mask="r" denied_mask="r" fsuid=1000 ouid=1000
```

## Verification

Run before and after reloading `/etc/apparmor.d/ffprobe`:

```sh
# run from any directory
ffprobe -loglevel error -count_packets -select_streams v:0 \
  -show_entries stream=nb_read_packets,width,height,r_frame_rate \
  -print_format compact=p=0:nk=1 \
  /home/user/temp/agent/cat-guidelines-edit-2026-12-23/render_work/seg1_intro.mkv
```

- Fails before the change:
  exits 1 with `Permission denied` and logs an `open` AVC denial for `profile="ffprobe"`.
- Works after the change:
  exits 0 and prints `1920|1080|30/1|1590` with zero new denials in `/var/log/audit/audit.log`.

## Verified workarounds

Under the owner's authorization on 2026-12-23 ("Widen my apparmor as you go."),
read-only access to `~/temp/agent/` was appended to `/etc/apparmor.d/local/ffprobe`:

```text
# /etc/apparmor.d/local/ffprobe
# 2026-12-23: agents probe generated media fixtures in ~/temp/agent (matches local/ffmpeg).
owner @{HOME}/temp/agent/{,**} r,
```

Installed with `sudo install --owner=root --group=root --mode=0644`,
checked with `sudo apparmor_parser --skip-kernel-load --skip-cache --skip-read-cache --stdout /etc/apparmor.d/ffprobe`,
and loaded with `sudo apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/ffprobe`.
Also logged in [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md).

Tradeoff:
`ffprobe` can read any user-owned file under `~/temp/agent/`,
matching the scratch scope already granted to `ffmpeg`,
with no write permission.
To undo,
delete that line from `/etc/apparmor.d/local/ffprobe` and reload `/etc/apparmor.d/ffprobe`.

## What does not work

- Probing via a copy in `~/Downloads`:
  unnecessarily duplicates large intermediate video files for every agent scratch verification.

## Upstream filing decision

Nothing to file.
`~/temp/agent/` is a local scratch convention of this repository and machine,
not an upstream `apparmor.d` path.

1.  Upstream's fault:
    no.
2.  Upstream can fix it:
    no,
    not for a machine-specific scratch path.
3.  Supported use case:
    local overrides in `/etc/apparmor.d/local/ffprobe` are the supported mechanism.
4.  Contribution welcome:
    not checked.
5.  Likely to fix:
    not checked.
6.  Prototyped fix:
    no upstream patch applies.
