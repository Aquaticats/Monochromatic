# Evidence for the desktop player page comparison of 2027-01-01

Unapproved and non-final.

This folder holds the files that photographed the 24 states of the desktop player
for [the comparison record](../music-player-desktop-pages-before-and-after-layouts-2027-01-01.md).

## One command

`capture.ts` drives one program through the 24 states in the headless nested compositor.
When its `--fixtures` folder has no invented library,
it runs `make-invented-libraries.ts` there first.
It copies `portal.py` and `dbus.conf` beside its work folder,
and starts a private session bus with them for each scheme and text scale.

```sh
node capture.ts \
  --program /path/to/music-player \
  --label program \
  --compositor /path/to/monochromatic-nested-wayland-session \
  --out /path/to/pictures \
  --work /path/to/work \
  --fixtures /path/to/fixtures \
  --scales 2,1 \
  --schemes light,dark \
  --widths 443,850,1100 \
  --kinds normal,empty,archive,first
```

Both programs use the same `--work`,
`--label` and `--fixtures` paths,
one after the other,
so the folder path in File details wraps at the same place in both.
The runtime sockets live under `$TMPDIR`,
because the work folder path is longer than a Unix socket path can be.
The host PipeWire sink is linked into that runtime,
so the deck does not say "No sound output" in every picture.
Each session starts with `"app_volume_percent": 0` beside `"auto_play_on_select": false`,
so a playing song sends only zeros to the sound output (D194),
while the place in the song goes on.
The Settings states ride in the same normal session,
so with volume 0 their Volume row reads 0% in both programs;
a Settings-only run that must read 100% plays nothing and starts at 100 instead.
The pictures in the record of 2027-01-01 were taken before that volume rule,
at the default 100%;
the volume is drawn only in the Settings Volume row,
which reads 100% in both programs there.

## Files

- `capture.ts`:
  the driver of the 24 states,
  the compositor keys and pointer clicks,
  and the PNG screenshots.
- `portal.py`:
  a stand-in `org.freedesktop.portal.Settings` service.
  It answers GNOME's `text-scaling-factor` with the asked 1 or 2,
  KDE's General font with its 10 pt default so the two factors make 1 or 2,
  and `org.freedesktop.appearance` `color-scheme` with light or dark.
- `dbus.conf`:
  the private session bus configuration `capture.ts` starts.
- `make-invented-libraries.ts`:
  makes the invented libraries `normal`,
  `Empty Shelves` and `archive/A Quiet Archive` with ffmpeg,
  including the zero-byte unreadable song and the read-only archive.

## Pictures and counts kept beside this file

- `pixel-differences-100pct.txt`:
  the pixel count of every pair at 100 percent.
- `pixel-differences-200pct.txt`:
  the pixel count of every pair at 200 percent.
- `system-text-scale-lines.txt`:
  the factor each program logged at its start.
- WebP pairs named by the record:
  the pairs where a picture says more than the line.

## Build profile used for both programs

Both release binaries were built on rented Beam machines
(`mvm --backend beam run-commit --prefix mp-desktop-photographs --vcpus 8 --memory 24`),
each from its pushed commit,
with the same packages and build command:

```sh
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends \
  build-essential cmake ninja-build clang libclang-dev pkg-config \
  libpipewire-0.3-dev libasound2-dev libwayland-dev libxkbcommon-dev \
  libfontconfig1-dev libfreetype-dev libegl1-mesa-dev libgl1-mesa-dev \
  fonts-noto-cjk dbus xdg-user-dirs strace unzip zstd ffmpeg imagemagick \
  libavif-bin pipewire pipewire-pulse wireplumber pulseaudio-utils
mkdir --parents --mode=700 /run/mp
cd package/music-player/desktop-app
export SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types
cargo build --release --locked
```
