# `apparmor.d` v0.4917.0 denies media profiles reading `/mnt/encrypted/low` and `ffmpegthumbnailer` writing Dolphin thumbnails

## Status

Recorded 2026-12-09T13:23:16-05:00 after applying the owner-approved rules on 2026-12-09T13:20:52-05:00.
Unapproved and non-final:
local rules were applied and verified by an agent session,
and a cold boot with the updated early-policy cache has not been watched yet.

Installed versions:
AppArmor `4.1.8-2.1`,
`apparmor.d-git` `v0.4917.0.r0.g7897177-1`,
`mpv` `1:0.42.0-3.1`,
`vlc` `3.0.24-5.1`,
`ffmpeg` `2:9.1-2.1`,
`ffmpegthumbnailer` `2.3.1-1.1`,
and `dolphin` `26.08.3-1.1`.

## Symptom

No confined media player or media probe could open video files stored under `/mnt/encrypted/low`,
such as `/mnt/encrypted/low/Rick/rickroll_av1_under1M.webm`.
Running `ffprobe` on that file failed immediately:

```text
/mnt/encrypted/low/Rick/rickroll_av1_under1M.webm: Permission denied
```

`/var/log/audit/audit.log` recorded enforcing `open` denials for `vlc` (72 entries across two `.mkv` files),
`mpv` (6 entries across five `.mkv` and `.webm` files),
and the reproduction `ffprobe` call:

```text
type=AVC msg=audit(1796840011.814:10389): apparmor="DENIED" operation="open" class="file" profile="mpv" name=2F6D6E742F656E637279707465642F6C6F772F54686520526169642F5468655F526169642D312E6D6B76 pid=1046491 comm="opener" requested_mask="r" denied_mask="r" fsuid=1000 ouid=1000 FSUID="user" OUID="user"
type=AVC msg=audit(1796840199.178:10474): apparmor="DENIED" operation="open" class="file" profile="ffprobe" name="/mnt/encrypted/low/Rick/rickroll_av1_under1M.webm" pid=1056893 comm="ffprobe" requested_mask="r" denied_mask="r" fsuid=1000 ouid=1000 FSUID="user" OUID="user"
```

In the same window,
browsing `/mnt/encrypted/low/Rick/` in Dolphin triggered a separate failure in `ffmpegthumbnailer` (enforce):
6 `open` denials writing PNG previews under `/tmp/dolphin-<6>/` and 1 `signal` denial when Dolphin cancelled a worker:

```text
type=AVC msg=audit(1796840061.419:10404): apparmor="DENIED" operation="open" class="file" profile="ffmpegthumbnailer" name="/tmp/dolphin-LxpEeq/pmCpYv.png" pid=1048961 comm="ffmpegthumbnail" requested_mask="wc" denied_mask="wc" fsuid=1000 ouid=1000 FSUID="user" OUID="user"
type=AVC msg=audit(1796840061.835:10406): apparmor="DENIED" operation="signal" class="signal" profile="ffmpegthumbnailer" pid=1040935 comm="dolphin" requested_mask="receive" denied_mask="receive" signal=kill peer="dolphin"
```

Running `ffmpegthumbnailer` directly with an output path outside Dolphin's temp folder produced:

```text
Error: Failed to open output file: /home/user/temp/agent/apparmor-mnt-encrypted-check-2026-12-09/thumb.png
```

## Root cause

### Media profiles allow only named XDG subdirectories under `@{MOUNTS}`

1.  `/etc/apparmor.d/tunables/multiarch.d/system:13-16` already includes `/mnt/*/` in `@{MOUNTS}`,
    which matches `/mnt/encrypted/`:

    ```text
    # /etc/apparmor.d/tunables/multiarch.d/system:13-16
    @{MOUNTDIRS}=/media/ @{run}/media/@{user}/ /mnt/

    # @{MOUNTS} is a space-separated list of all user mounted directories.
    @{MOUNTS}=@{MOUNTDIRS}/*/ @{run}/user/@{uid}/gvfs/
    ```

2.  However,
    the media profiles do not grant recursive reads over `@{MOUNTS}/**`.
    They grant access only through the `@{user_*_dirs}` tunables defined in `/etc/apparmor.d/tunables/xdg-user-dirs:20`
    and `/etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d:26-28`:

    ```text
    # /etc/apparmor.d/tunables/xdg-user-dirs:20
    @{XDG_VIDEOS_DIR}="Videos"
    ```

    ```text
    # /etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d:26-28
    @{user_videos_dirs}=@{HOME}/@{XDG_VIDEOS_DIR} @{MOUNTS}/@{XDG_VIDEOS_DIR}

    include if exists <tunables/xdg-user-dirs.d/apparmor.d.d>
    ```

3.  Each enforcing media profile grants only those named user directories:
    `/etc/apparmor.d/mpv:46-50` and `/etc/apparmor.d/vlc:49-55` allow `@{user_music_dirs}`,
    `@{user_pictures_dirs}`,
    `@{user_torrents_dirs}`,
    `@{user_videos_dirs}`,
    and `<abstractions/user-download-strict>`;
    `/etc/apparmor.d/ffmpeg:35-36`,
    `/etc/apparmor.d/ffplay:27`,
    and `/etc/apparmor.d/ffprobe:20-21` allow `@{user_music_dirs}`,
    `@{user_videos_dirs}`,
    and `<abstractions/user-download-strict>`;
    and `/etc/apparmor.d/abstractions/user-read-strict:21-34` (included by `firefox.apparmor.d`,
    `abstractions/app/chromium` for `helium`,
    and `ffmpegthumbnailer`) likewise allows only the named `@{user_*_dirs}` trees.

    ```text
    # /etc/apparmor.d/mpv:46-50
      owner @{HOME}/ r,
      owner @{user_music_dirs}/{,**} rw,
      owner @{user_pictures_dirs}/{,**} rw,
      owner @{user_torrents_dirs}/{,**} rw,
      owner @{user_videos_dirs}/{,**} rw,
    ```

4.  Because the videos live under `/mnt/encrypted/low` rather than `/mnt/encrypted/Videos`,
    `apparmor_parser --dump=expanded-variables /etc/apparmor.d/mpv` resolved `@{user_videos_dirs}` to
    `/home//*//Videos`,
    `/mnt//*//Videos`,
    and sibling mount roots,
    with no entry matching `/mnt/encrypted/low`.
    AppArmor therefore denied `open` (`r`) for every confined player and probe.
    (Unconfined video apps such as `mplayer` and `ghb` have no AppArmor profile on this host.)

### `ffmpegthumbnailer` lacks Dolphin's temporary thumbnail path and signal peer

1.  `/etc/apparmor.d/ffmpegthumbnailer:11-19` contains only three includes and no `/tmp` or `signal` rules:

    ```text
    # /etc/apparmor.d/ffmpegthumbnailer:11-19
    profile ffmpegthumbnailer /{,usr/}bin/ffmpegthumbnailer {
      include <abstractions/base-strict>
      include <abstractions/user-read-strict>
      include <abstractions/user-write-strict>

      @{exec_path} mr,

      include if exists <local/ffmpegthumbnailer>
    }
    ```

2.  Dolphin's own profile at `/etc/apparmor.d/dolphin:202` already names the temporary preview layout Dolphin passes to
    thumbnailers:

    ```text
    # /etc/apparmor.d/dolphin:202
      owner @{tmp}/dolphin-@{rand6}/@{rand6}.@{image_ext} l -> @{tmp}/dolphin-@{rand6}/#@{int},
    ```

3.  Because `ffmpegthumbnailer` opens its output PNG before reading the input video,
    every Dolphin thumbnail attempt failed first on `operation="open"` (`wc`) for `/tmp/dolphin-<6>/<6>.png`.
    Even with that path allowed,
    reading inputs under `/mnt/encrypted/low` also required `/mnt/encrypted/low` in `@{user_videos_dirs}` (which
    `abstractions/user-read-strict:32` includes).

## Verification

### Harness

```sh
# Positive controls on the reported example file
ffprobe -v error -show_entries format=duration,size -of default=noprint_wrappers=1 \
  /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm
mpv --no-config --vo=null --ao=null --frames=1 --msg-level=all=error \
  /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm
vlc --intf dummy --vout dummy --aout dummy --run-time=1 --play-and-exit \
  /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm
ffmpeg -v error -i /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm -t 0.1 -f null -
mkdir --parents /tmp/dolphin-AbCdEf && chmod 700 /tmp/dolphin-AbCdEf
ffmpegthumbnailer -i /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm -o /tmp/dolphin-AbCdEf/GhIjKl.png
file /tmp/dolphin-AbCdEf/GhIjKl.png
rm /tmp/dolphin-AbCdEf/GhIjKl.png && rmdir /tmp/dolphin-AbCdEf

# Negative controls proving boundaries remain enforced
ffprobe -v error /mnt/encrypted/Archive.sqfs
ffmpegthumbnailer -i /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm \
  -o /home/user/temp/agent/thumb-neg-control-2026-12-09.png
```

### Failing catalog

- Before the change,
  `ffprobe -v error /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm` printed `Permission denied` and logged an `open`
  denial (`profile="ffprobe"`).
- Before the change,
  real desktop launches of `mpv` and `vlc` on videos under `/mnt/encrypted/low/` logged 6 `mpv` and 72 `vlc` `open`
  denials.
- Before the change,
  Dolphin browsing `/mnt/encrypted/low/Rick/` logged 6 `ffmpegthumbnailer` `open` (`wc`) denials on
  `/tmp/dolphin-<6>/<6>.png` and 1 `signal` (`receive`,
  `kill`,
  `peer="dolphin"`) denial.
- After the change (negative control A),
  `ffprobe -v error /mnt/encrypted/Archive.sqfs` still exited 1 with `Permission denied` and logged
  `operation="open" profile="ffprobe" name="/mnt/encrypted/Archive.sqfs" requested_mask="r"`.
- After the change (negative control B),
  `ffmpegthumbnailer` writing `/home/user/temp/agent/thumb-neg-control-2026-12-09.png` still exited 255 with
  `Error: Failed to open output file` and logged `operation="mknod" profile="ffmpegthumbnailer"`.

### Passing catalog

After reloading all 27 affected profiles on 2026-12-09T13:20:52-05:00 with
`sudo --non-interactive apparmor_parser --replace --skip-read-cache`,
every enforcing profile remained in `enforce` mode and every positive control succeeded with zero AppArmor denials:

- `ffprobe` exited 0 and printed `duration=213.000000` and `size=1041873`.
- `mpv` exited 0 after decoding a frame with `--vo=null --ao=null --frames=1`.
- `vlc` (under `vlc (enforce)`) opened fd `20 -> /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm` with zero denials.
- `ffmpeg` exited 0 decoding `0.1` s to `-f null -`.
- `ffmpegthumbnailer` exited 0 and wrote `/tmp/dolphin-AbCdEf/GhIjKl.png`
  (`PNG image data, 128 x 72, 8-bit/color RGB, non-interlaced`,
  `12103 bytes`).

## Verified workarounds

### Add `/mnt/encrypted/low` to `@{user_videos_dirs}`

Appended to `/etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d/local`:

```text
# /etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d/local
# 2026-12-09: videos stored under /mnt/encrypted/low were denied to mpv, vlc, ffprobe, and user-read-strict profiles.
@{user_videos_dirs}+=/mnt/encrypted/low
```

Reloaded all 27 profiles that reference `@{user_videos_dirs}` directly or through `abstractions/user-read-strict`,
`abstractions/user-write-strict`,
or `abstractions/app/chromium` (`mpv`,
`vlc`,
`ffmpeg`,
`ffplay`,
`ffprobe`,
`ffmpegthumbnailer`,
`yt-dlp`,
`helium`,
`firefox.apparmor.d`,
`gio-launch-desktop`,
`gpg`,
`img2txt`,
`kactivitymanagerd`,
`libreoffice`,
and the 13 poppler
`pdf*` profiles) using `sudo --non-interactive apparmor_parser --replace --skip-read-cache`,
which also rewrote their early-policy caches under `/etc/apparmor/earlypolicy/201bfc12.0/`.

Tradeoffs and limits:

- Media tools (`mpv`,
  `vlc`,
  `ffmpeg`,
  `ffplay`,
  `ffprobe`,
  `yt-dlp`) receive the same owner-matched `rw` (or `rwk`)
  access to `/mnt/encrypted/low` as they already have to `~/Videos`,
  which also covers in-place conversion scripts such as `/mnt/encrypted/low/convert_to_av1.ts`.
- Profiles including `abstractions/user-read-strict` (`firefox`,
  `helium`,
  `ffmpegthumbnailer`,
  poppler tools,
  `libreoffice`,
  `gpg`) receive `rk` on `/mnt/encrypted/low`.
- Other directories on `/mnt/encrypted` (`Backup`,
  `repository`,
  `pcloud`,
  `old-nvme-live-files-2026-11-28`,
  `temp`,
  and `Archive.sqfs`) remain denied to media profiles.
- Non-video collections inside `/mnt/encrypted/low` (such as `.cbz` and `.epub` files) are readable by
  `user-read-strict` apps,
  but `calibre` uses `@{user_books_dirs}` rather than `@{user_videos_dirs}` and was not widened here.
- Live browser playback in `firefox` or `helium`,
  and a full cold boot loading the rebuilt early-policy cache,
  have not been exercised yet.

### Allow Dolphin temporary thumbnails and cancel signals in `local/ffmpegthumbnailer`

Created `/etc/apparmor.d/local/ffmpegthumbnailer`:

```text
# /etc/apparmor.d/local/ffmpegthumbnailer
# 2026-12-09: Dolphin runs ffmpegthumbnailer into /tmp/dolphin-<6>/<6>.{jpg,png} and sends SIGTERM/SIGKILL when cancelling.
owner @{tmp}/dolphin-@{rand6}/@{rand6}.{jpg,png} rw,
signal (receive) set=(term, kill) peer=dolphin,
```

Reloaded `/etc/apparmor.d/ffmpegthumbnailer` in the same `apparmor_parser --replace --skip-read-cache` pass.

Tradeoffs and limits:

- `ffmpegthumbnailer` can write only owner-matched six-character `.jpg` or `.png` files inside six-character
  `/tmp/dolphin-*` directories;
  other temporary paths remain denied (verified by negative control B).
- `signal (receive) set=(term, kill) peer=dolphin` accepts termination signals only from processes in the `dolphin`
  profile.
  That signal rule parsed and loaded cleanly,
  but a live Dolphin thumbnail cancellation was not triggered during CLI verification.

## What does not work

- Moving `/mnt/encrypted/low` to `/mnt/encrypted/Videos`:
  works around the stock `@{XDG_VIDEOS_DIR}` name only by relocating user data,
  which violates `AGENTS.md` rule `AAW` ("never by moving the work").
- Relying on `@{MOUNTS}` including `/mnt/*/`:
  insufficient because media and strict-read profiles restrict `@{MOUNTS}` to named XDG subdirectories.
- Adding `"low"` to `@{XDG_VIDEOS_DIR}` instead of `/mnt/encrypted/low` to `@{user_videos_dirs}`:
  widens `~/low`,
  `/media/*/low`,
  `/run/media/<user>/*/low`,
  and `xdg-user-dirs-update` across every mount instead of
  scoping the rule to `/mnt/encrypted/low`.
- Running `apparmor_parser --replace` without `--skip-read-cache` after editing an included tunable:
  risks reusing a cached binary profile compiled before the tunable edit.

## Upstream filing decision

`.out-of-scope/` was checked on 2026-12-09 and contains no exemption for AppArmor or `roddhjav/apparmor.d`.
Nothing is filed in this turn.

1.  **Is it really upstream's fault?**
    Split across the two incidents.
    For `/mnt/encrypted/low`,
    no:
    `/mnt/encrypted/low` is a local directory layout,
    and `roddhjav/apparmor.d` already provides `/etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d` for local user
    directories.
    For `ffmpegthumbnailer` under Dolphin,
    yes:
    the stock `ffmpegthumbnailer` profile omits Dolphin's `/tmp/dolphin-@{rand6}/@{rand6}.{jpg,png}` output path and
    `signal (receive) peer=dolphin` even though the stock `dolphin` profile already encodes that thumbnail path.
2.  **Can upstream fix it?**
    For `/mnt/encrypted/low`,
    not applicable.
    For `ffmpegthumbnailer`,
    yes:
    adding the two narrow rules to `apparmor.d/profiles-a-f/ffmpegthumbnailer` is straightforward.
3.  **Are they supporting this use case?**
    For `ffmpegthumbnailer`,
    yes:
    `roddhjav/apparmor.d` ships profiles for both `dolphin` and `ffmpegthumbnailer` (`#369`,
    `add preview tools`).
4.  **Would the repo welcome our contribution?**
    Not checked in this turn (`CONTRIBUTING.md`,
    issue templates,
    and trust or blocklist workflows on `roddhjav/apparmor.d` were not audited).
5.  **Will they likely fix it?**
    Duplicate check on 2026-12-09:
    `gh search issues --repo roddhjav/apparmor.d ffmpegthumbnailer` returned 0 issues;
    `gh search prs --repo roddhjav/apparmor.d ffmpegthumbnailer` returned 1 merged PR (`#369`,
    `add preview tools`);
    recent commits on `apparmor.d/profiles-a-f/ffmpegthumbnailer` (`8bba967187`,
    `5ed4df6916`,
    `ba186647cd`) show no
    Dolphin rule added yet.
6.  **Have we prototyped a minimal fix?**
    Not prototyped against an upstream `roddhjav/apparmor.d` clone in this turn;
    only the local `/etc/apparmor.d/local/ffmpegthumbnailer` rule was tested on this host.

No recommendation to file upstream is made here because constraints 4 and 6,
a trust-system check on `roddhjav/apparmor.d`,
and a clean upstream reproduction were not completed.
Any future upstream filing puts the poster's GitHub account in front of external maintainers and any trust or blocklist
systems they run,
and deciding whether to file remains the poster's decision.
