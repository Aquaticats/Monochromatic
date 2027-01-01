# What:  the image the forced act's two guest arms are built in (`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`):
#        CachyOS with `zig`, `cargo-zigbuild` and the stable Rust release `run-fixture.ts` pins, so a library test binary
#        is built here against the guest's glibc floor and started in an Ubuntu 24.04 guest that never compiles it.
# Why:   `cargo nextest run` inside the guest compiles whatever a round pushed before it runs it, so an arm started that
#        way can never be the binary the round built outside the guest (issue 6733). The round of 2026-11-29 measured the
#        outside route at 924 s of billed window against a control's 2,353 s and named this image as what the route keeps
#        (doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-forced-act/README.md,
#        "What each route stores for good and gives up"). This file is that image's own build history written out, read
#        from `podman history --no-trunc` of the tag standing on this host; the round that added this file did not rebuild
#        the image, because a tagged image is built once and then reused.
# Why the target triple's floor: `cargo zigbuild --target x86_64-unknown-linux-gnu.2.39` is how the caller asks zig for a
#        binary whose glibc floor is the guest image's, which the page above measured as `floor=GLIBC_2.39` for every
#        artifact of its build.
# Pins:  Rust is `run-fixture.ts`'s own pin, the same 1.29.3 `rustup-init` archive and the same sha256
#        (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`, `RUSTUP_VERSION`, `RUSTUP_INIT_URL`,
#        `RUSTUP_INIT_SHA256`, `RUST_TOOLCHAIN`), so the container and the guest compile with one release. `zig` and
#        `cargo-zigbuild` are pacman's current packages, as "Pacman for everything it has" asks for every tool in a test
#        image (`AGENTS.md`, rule CM7's exception beside the native test base image).
# Build context: any directory; nothing is copied from it.
# Build it once, as the tag the driver names, from this file's own directory:
#   podman build --tag localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 --file forced-act-guest-libtest-image.Containerfile .
# A run of the driver never builds it: it refuses and names this file when the tag is absent, because a build between a
# round's commits would spend half an hour on a base whose tools moved (the round of 2026-11-29 measured 1,674 s).
# Gotcha: a rebuild under a rootless podman may meet pacman's hook sandbox asking for a network namespace it cannot have,
# which `--disable-sandbox` answers (doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md). The build this
# file writes out ran without that word, so the file keeps the history as it stands; a rebuild that meets the refusal
# adds the word here and says why.
# Build arguments: CACHYOS_IMAGE (the base, resolved by package/test-harness/core-matrix).
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest
FROM ${CACHYOS_IMAGE}

# What:  the zig linker and cargo's wrapper around it, plus the build tools `cargo` needs, from the distribution's own
#        package manager, with the package cache cleared so the layer holds nothing a build downloaded.
# Why:   `cargo zigbuild` is what gives this host's compiler a binary at the guest's glibc floor; pacman's `rust` comes
#        with `cargo-zigbuild`'s dependency on it, and the Rust release below is the one the guest's own prepare installs.
RUN pacman --sync --refresh --sysupgrade --noconfirm --needed \
      base-devel binutils file jq zig cargo-zigbuild \
    && pacman --clean --clean --noconfirm

# What:  the stable Rust release the crate is built with, from the archive the guest recipe pins by digest.
# Why:   a build in this container and a build in the guest are the same compiler only if both name one release; the
#        installer is checked against `run-fixture.ts`'s sha256, so a moved archive fails this build instead of quietly
#        compiling with another release.
# Gotcha: the installer's own output is the image's last line only because this step also proves what it installed, as
#        the round's own image did: a step that installed nothing would still read as finished.
RUN curl --fail --location --retry 2 --max-time 300 \
      --output /root/rustup-init \
      https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init \
    && printf '%s  %s\n' \
      b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55 \
      /root/rustup-init \
    | sha256sum --check --strict - \
    && chmod +x /root/rustup-init \
    && /root/rustup-init --yes --profile minimal --default-toolchain 1.100.0 \
    && rm --force /root/rustup-init \
    && /root/.cargo/bin/cargo --version \
    && ls -l /root/.cargo/bin \
    && zig version \
    && cargo zigbuild --help | head --lines=2
