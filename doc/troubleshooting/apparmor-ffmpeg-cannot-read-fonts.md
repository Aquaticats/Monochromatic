# `ffmpeg` 9.1 under AppArmor cannot read Fontconfig or system fonts for `drawtext`

## Symptom

Observed 2026-12-23 on CachyOS with `ffmpeg` `2:9.1-4.1`,
`apparmor` `5.0.2-2`,
and `apparmor.d` `0.4918.0-2`.
Running `ffmpeg` with the `drawtext` video filter failed with exit code 254:

```text
# terminal
Fontconfig error: Cannot load default config file: Unable to open /etc/fonts/fonts.conf
[Parsed_drawtext_1 @ 0x555f690d4d80] Cannot find a valid font for the family Sans
[AVFilterGraph @ 0x555f6911c780] Error initializing filters
Error opening output files: No such file or directory
```

The failure occurred both with a default font family and when `fontfile=/usr/share/fonts/TTF/DejaVuSans-Bold.ttf`
was passed explicitly.
Both `/etc/fonts/fonts.conf` (`0644`,
`root:root`) and the TTF file were world-readable on disk.

## Root cause

The installed profile `/etc/apparmor.d/ffmpeg` omits Fontconfig and system font abstractions:

```text
# /etc/apparmor.d/ffmpeg
profile ffmpeg /{,usr/}bin/ffmpeg {
  include <abstractions/base-strict>
  include <abstractions/audio-client>
  include <abstractions/consoles>
  include <abstractions/graphics>
  include <abstractions/nameservice-strict>
  include <abstractions/ssl_certs>
  include <abstractions/user-download-strict>
```

The upstream profile `apparmor.d/profiles-a-f/ffmpeg` in `roddhjav/apparmor.d`
(checked via `gh api` at commit `83f422bada` on 2026-12-23) has the same include list without any font abstraction.

`/var/log/audit/audit.log` recorded `apparmor="DENIED"` `operation="open"` entries for `profile="ffmpeg"` on:

- `/etc/fonts/fonts.conf` (`r`) and `/etc/fonts/conf.d/` (`r`).
- `/home/user/.config/fontconfig/fonts.conf` (`r`).
- `/usr/share/fonts/` (`r`).
- `/var/cache/fontconfig/*.cache-12` (`r`) and `/home/user/.cache/fontconfig/*.cache-12` (`r` and `wr`).

## Verification

Run before and after adding the local rules,
and inspect `/var/log/audit/audit.log` for `profile="ffmpeg"`:

```sh
# run from an allowed folder such as ~/temp/agent/<run>
ffmpeg -nostdin -y -loglevel error \
  -f lavfi -i color=c=black:s=160x60:d=0.1 \
  -vf "drawtext=text='OK':fontsize=24:fontcolor=white:x=10:y=10" \
  -frames:v 1 drawtext_test.png
```

- Fails before the change:
  `drawtext` with default family or explicit `fontfile=`,
  exiting 254 with `Unable to open /etc/fonts/fonts.conf` and AVC denials in `/var/log/audit/audit.log`.
- Works after the change:
  `drawtext` with default family,
  timestamp overlays (`%{pts\:hms}`),
  and explicit `fontfile=` all exit 0 and produce rendered PNG/video frames with zero new `ffmpeg` AVC denials.
- Not tested:
  `subtitles` and `ass` libass filters with embedded fonts,
  and Fontconfig cache creation when caches are missing.

## Verified workarounds

Under the owner's authorization on 2026-12-23 ("Widen my apparmor as you go."),
two abstractions were appended to `/etc/apparmor.d/local/ffmpeg`:

```text
# /etc/apparmor.d/local/ffmpeg
# 2026-12-23: drawtext/subtitles/showspectrumpic need fontconfig and system fonts.
include <abstractions/fonts-strict>
include <abstractions/fontconfig-cache-read>
```

The file was installed with `sudo install --owner=root --group=root --mode=0644`,
checked with `sudo apparmor_parser --skip-kernel-load --skip-cache --skip-read-cache --stdout /etc/apparmor.d/ffmpeg`,
and loaded with `sudo apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/ffmpeg`.
It is also logged in [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md).

Tradeoff:
`ffmpeg` can now read system and user font files and Fontconfig config/cache files,
while `fontconfig-cache-read` explicitly blocks cache writes so `ffmpeg` cannot modify font caches.
To undo,
remove those two `include` lines from `/etc/apparmor.d/local/ffmpeg` and reload `/etc/apparmor.d/ffmpeg`.

## What does not work

- Passing `fontfile=/usr/share/fonts/TTF/DejaVuSans-Bold.ttf` to `drawtext`:
  `ffmpeg` still initializes Fontconfig and cannot read `/usr/share/fonts/` either,
  failing with the same exit 254 error.

## Upstream filing decision

Not filed,
and no draft.
`.out-of-scope/` has no AppArmor entry.
On 2026-12-23,
`gh search issues --repo roddhjav/apparmor.d "ffmpeg font"` and `gh search prs --repo roddhjav/apparmor.d "ffmpeg"`
returned no matching issues or pull requests.

1.  Upstream's fault:
    yes.
    `ffmpeg` ships `drawtext`,
    `subtitles`,
    and `showspectrumpic` filters that require Fontconfig and system fonts.
2.  Upstream can fix it:
    yes,
    by including `abstractions/fonts-strict` and `abstractions/fontconfig-cache-read` in `profiles-a-f/ffmpeg`.
3.  Supported use case:
    yes.
    `apparmor.d` maintains an enforcing `ffmpeg` profile.
4.  Contribution welcome:
    not checked.
5.  Likely to fix:
    not checked.
6.  Prototyped fix:
    verified via `/etc/apparmor.d/local/ffmpeg` on the installed `0.4918.0-2` profile,
    not prototyped in a fresh upstream checkout.

The readiness check was not run,
so this page makes no recommendation to file.
