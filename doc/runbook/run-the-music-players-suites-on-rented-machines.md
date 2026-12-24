# Run the music player's suites on rented machines

The suites of `package/music-player` run on a rented machine from any worktree whose commit is pushed,
beside each other and without slowing down this computer.
`mvm run-commit` ([its README](../../package/mvm/cli/README.md)) makes the machine,
checks the commit out,
runs one command and removes the machine;
the prepared state stays for the next run under the name given with `--name`.

## Android, on Beam

```sh
# the worktree's root
./node_modules/.bin/launcher exec -- mvm --backend beam run-commit --name mp-android --vcpus 16 --memory 32 -- \
  "cd package/music-player/android-app && ./gradlew --console=plain :app:testDebugUnitTest"
```

The command line names Gradle,
so the machine gets the Android SDK and the JDK by itself.

## Desktop, on Google Cloud

```sh
# the worktree's root
./node_modules/.bin/launcher exec -- mvm --backend gcloud run-commit --name mp-desktop --vcpus 16 --memory 32 -- \
  "sudo DEBIAN_FRONTEND=noninteractive apt-get update -qq \
   && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
      build-essential cmake ninja-build clang libclang-dev pkg-config libpipewire-0.3-dev libasound2-dev \
      libwayland-dev libxkbcommon-dev libfontconfig1-dev libfreetype-dev libegl1-mesa-dev libgl1-mesa-dev \
      fonts-noto-cjk dbus xdg-user-dirs strace \
   && mkdir --parents --mode=700 /run/mp && cd package/music-player/desktop-app \
   && SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types cargo clippy --release --all-targets -- -D warnings \
   && SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types SLINT_EMIT_DEBUG_INFO=1 \
      XDG_RUNTIME_DIR=/run/mp \
      setpriv --bounding-set=-dac_override,-dac_read_search --inh-caps=-dac_override,-dac_read_search \
      cargo nextest run --locked --no-fail-fast"
```

Some of this line is needed because the command runs as root and without a login:

- `XDG_RUNTIME_DIR`:
  the tests of the notifications put their private bus there.
  Keep the folder's name short,
  because the path of a socket holds 107 bytes.
- `cargo clippy` instead of the package's `lint.clippy` target:
  through Pants the build of `libspa-sys` did not find `libclang` on this machine.
  Why was not looked into.
- `setpriv` without `dac_override` and `dac_read_search`:
  root is refused by no folder,
  so the tests with folders that may not be read would fail.

On Beam the same line works with three changes:
`--backend beam`,
`--vcpus 14` (two such machines fit into the account's 30 processors),
and no `sudo` and no `setpriv`,
which a Beam container refuses.
The tests with folders that may not be read or written then see root,
end at once and say so.

The end-to-end scenarios need the nested compositor and a graphics card and stay on this computer.

## When a machine does not come

Beam and Google Cloud refuse more processors than the account may use at once
(30 on Beam and 32 on Google Cloud on 2026-12-24,
for all sessions together),
and `mvm` waits for room and says so in its output,
where nobody looks while a run is taken for a slow one.
`mvm --backend gcloud list` shows who holds them.
Take the other backend instead of waiting.

## Measured

On 2026-12-23,
from the start of the command until the machine was gone,
on machines with 16 processors:

- Android on Beam:
  9 minutes the first time,
  4.5 minutes the second time with the style check added.
- Desktop on Google Cloud:
  9 minutes the first time,
  under 4 minutes the second time,
  4.5 minutes with Clippy and the suite of `truepeak-core` added.
- Desktop on Beam on 2026-12-24,
  the first time,
  with Clippy and the suite of `truepeak-core`:
  under 6 minutes on 14 processors.
- The price `mvm` named was 0.144 USD per hour on Beam and 0.077 USD per hour on Google Cloud.

## The Mac and the Windows laptop

The desktop suite also runs on `ssh m1`,
below `/Volumes/MacData/agent`,
with five build jobs.
How the player does on both machines is in `doc/audit/` once the runs of 2026-12-24 have written it.
