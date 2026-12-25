# Run the music player's suites on rented machines

The suites of `package/music-player` run on a rented machine from any worktree whose commit is pushed,
beside each other and without slowing down this computer.
`mvm run-commit` ([its README](../../package/mvm/cli/README.md)) makes the machine,
checks the commit out,
runs one command and removes the machine;
the prepared state stays for the next run under the name given with `--name`.

Never name one provider:
`--backend local-beam-gcloud` takes the cheapest one that has room,
and goes to the next when one is full.
A run that named Beam waited 16 minutes for room on 2026-12-24 while Google Cloud was free,
because `--backend beam` waits without an end.

Not before `mvm` counts how busy the disk is:
on 2026-12-25 it did not,
so `--backend local-beam-gcloud` could choose this computer while its disk was overloaded.
Until then name `--backend beam` with `--quota-wait-seconds 0`,
and `--backend gcloud` with the same when that refuses.

`--needs-vm own-kernel` belongs to `local-beam-gcloud`:
without it the job goes into a container,
which keeps no prepared state.

On Google Cloud that state is a disk of its own,
which costs money until it is gone:
use one name for all runs of one piece of work,
and after the last one remove it with `mvm --backend gcloud remove-template <name>`.
A run that is stopped while it saves its state leaves a disk without a label,
which that command refuses:
once its name is shown to be your own and no machine uses it,
delete it with `gcloud compute disks delete mvm-<name> --zone=<its zone>`.

## Android

```sh
# the worktree's root
./node_modules/.bin/launcher exec -- mvm --backend local-beam-gcloud run-commit --needs-vm own-kernel \
  --name mp-android-1 --vcpus 4 --memory 16 -- \
  "cd package/music-player/android-app && ./gradlew --console=plain :app:testDebugUnitTest"
```

Android's lint and detekt follow in the same command line,
joined by `&&`.
detekt is a Gradle project of its own:

```sh
# package/music-player/android-app, on the rented machine
./gradlew --console=plain :app:lintDebug
../../linter/kotlin/gradlew --project-dir ../../linter/kotlin detektCheck \
  -PdetektInput=../../music-player/android-app/app/src --no-daemon --console=plain
```

The command line names Gradle,
so the machine gets the Android SDK and the JDK by itself.
It also gets a Gradle init script that loads Maven Central's libraries from Google's mirror,
because Maven Central refuses some downloads to Beam's machines
([what that costs](../troubleshooting/gradle-compose-plugin-rate-limit.md#googles-mirror-on-a-rented-machine)).

## Desktop

```sh
# the worktree's root
./node_modules/.bin/launcher exec -- mvm --backend local-beam-gcloud run-commit --needs-vm own-kernel \
  --name mp-desktop-1 --vcpus 4 --memory 16 -- \
  "sudo DEBIAN_FRONTEND=noninteractive apt-get update -qq \
   && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
      build-essential cmake ninja-build clang libclang-dev pkg-config libpipewire-0.3-dev libasound2-dev \
      libwayland-dev libxkbcommon-dev libfontconfig1-dev libfreetype-dev libegl1-mesa-dev libgl1-mesa-dev \
      fonts-noto-cjk dbus xdg-user-dirs strace unzip zstd ffmpeg imagemagick libavif-bin \
      pipewire pipewire-pulse wireplumber pulseaudio-utils \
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
`--vcpus 7 --memory 16` (four such machines fit into the account's 30 processors),
and no `sudo` and no `setpriv`,
which a Beam container refuses.
The tests with folders that may not be read or written then see root,
end at once and say so.

### The bars that count only on a release build

Some tests allow far more time in a debug build than in a release build,
so the suite run of `Desktop, on Google Cloud` cannot fail them for being slow.
The task `//package/music-player/desktop-app:test.release` runs them on a release build.
On a rented machine,
which has no Pants set up for this package,
end the command line of `Desktop, on Google Cloud` with this instead of `cargo nextest run --locked --no-fail-fast`,
with the same settings before it:

```sh
# package/music-player/desktop-app
cargo nextest run --locked --no-fail-fast --release \
  -E 'test(/(^|::)(refresh_scale_tests|scale_tests|search_scale_tests)::/) | test(/typing_during_a_slow_scan_finds_known_and_new_tracks_within_the_bar$/)'
```

The end-to-end scenarios need the nested compositor and a graphics card and stay on this computer.

### The linter's closure rule

`rust/avoidable-closure` compiles the crate with Dylint,
and Dylint needs rustup's own `cargo`:
it takes `RUSTUP_TOOLCHAIN` away and counts on that `cargo` to put it back.
On a rented machine `cargo` on the search path is a link to one compiler's `cargo`,
so the rule ends with `environment variable not found: RUSTUP_TOOLCHAIN`
([the cause](../troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md)).
Rustup's own one comes first here:

```sh
# the repository's root on the rented machine
export RUSTUP_HOME=/opt/mvm-dev-tools/rustup
export PATH="/opt/mvm-dev-tools/rustup-cargo/bin:$PATH:$HOME/.cargo/bin"
unset RUSTUP_TOOLCHAIN CARGO CARGO_NET_OFFLINE
command -v cargo-binstall || cargo install --locked cargo-binstall
# the releases that chromapm.lock.json names for cargo-dylint and dylint-link
cargo binstall -y cargo-dylint@6.7.0 dylint-link@6.7.0
(cd package/linter/monochromatic-lint-closure && rustup component add rustc-dev llvm-tools-preview)
SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types cargo dylint \
  --path package/linter/monochromatic-lint-closure \
  --manifest-path package/music-player/desktop-app/Cargo.toml -- --locked
```

The same lines before `monochromatic-lint` let it run the rule by itself.
Without `--all-targets` it checks what the linter checks,
which leaves test files out.
Seen on 2026-12-25 on Beam with 4 processors:
the driver and a small crate took five minutes the first time,
the desktop app three more,
and a closure put in on purpose was reported.

## When a machine does not come

Beam and Google Cloud refuse more processors than the account may use at once
(30 on Beam and 32 on Google Cloud on 2026-12-24,
for all sessions together),
and with `--backend beam` or `--backend gcloud` `mvm` waits for room and says so in its output,
where nobody looks while a run is taken for a slow one.
`--backend local-beam-gcloud` does not wait:
it goes to the next provider,
and ends with a refusal that names every offer only when all are full.
`mvm --backend beam list` and `mvm --backend gcloud list` show who holds them.

One name (`--name`) carries one run at a time:
a second run with the same name ends at once and says so.

## Share the prepared state between pieces of work

A new name starts from an empty machine:
it installs about a hundred packages and builds every library anew,
which took 8 to 20 minutes on Beam on 2026-12-24,
against about 3 with a prepared state.
So several pieces of work share a few names:
`mp-desktop-1` to `mp-desktop-4`,
and `mp-android-1` to `mp-android-3`.
Take the first one that is free,
go on with it while it is free,
and do not remove it at the end.
The checkout is reset to the commit of each run;
only what Git ignores,
such as the built libraries,
stays from the run before.
A run that lands on Google Cloud keeps its state there as a disk,
which costs money:
whoever ends a day of such runs removes those disks.

## End a run before it is over

A run that is told to end removes its machine and its disk first,
which took more than a minute on Google Cloud on 2026-12-24.
This system gives a unit less than that when it is stopped
(`systemctl --user show --property=DefaultTimeoutStopUSec` says how much),
then kills `mvm` in the middle,
and the machine goes on running and costing money.
So start the unit of a run with `--property=TimeoutStopSec=300`,
which leaves room for several such removals,
and end it with `systemctl --user stop <unit>`.

Look afterwards whether anything of yours is left:
`mvm --backend gcloud list` for the machine,
which `mvm --backend gcloud destroy <machine>` removes,
and `gcloud compute disks list --filter='name=mvm-<name>'` for the disk.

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
- Desktop on Beam on 2026-12-24,
  with the prepared state,
  Clippy and the suite of `truepeak-core`,
  from the machine being ready until its state was saved:
  2:39 minutes on 14 processors and 2:41 on 7,
  one run each.
  Half the machine is enough.
  A run on 7 processors with a slow disk failed 34 tests that write to the music folder
  and wait ten seconds for the answer;
  the next one on the same size passed.
- Both suites on Beam on 2026-12-25,
  with 16 GB,
  on 4 and on 7 processors,
  one run each:
  Android 478 and 461 seconds,
  Desktop with Clippy 393 and 323 seconds the first time,
  224 and 231 with the prepared state.
  At 0.0468 and 0.0657 USD per hour,
  4 processors cost 13 to 31 % less for each run.
- The Android tests alone the same day,
  by how many test processes ran at once:
  304 seconds with 1,
  195 with 2 and 165 with 4 on 8 processors,
  185 with 2 and 191 with 4 on 4 processors.
- Of a run of six minutes,
  two and a half were waiting for room on Beam.
- The price `mvm` named was 0.144 USD per hour on Beam and 0.077 USD per hour on Google Cloud.

## The Mac and the Windows laptop

The desktop suite also runs on `ssh m1`,
below `/Volumes/MacData/agent`,
with five build jobs.
How the player does on both machines is in `doc/audit/` once the runs of 2026-12-24 have written it.
