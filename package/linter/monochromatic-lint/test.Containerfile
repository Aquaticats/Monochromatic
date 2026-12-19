# What:  the subject test image of `pants --no-pantsd export-codegen //package/linter/monochromatic-lint:test.container`, its `test.rust-style`,
#        `test:markdown` and `test:inferred-constants` slices, the Clippy step, and the base `test:processors` snapshots
#        from: the newest CachyOS image the building host's CPU can run, with the Rust toolchain and its `rust-src`
#        component, the compiler and linker that build the crates, and the `cargo-nextest` runner.
# Why:   `doc/decision/container-base-distro.md` forbids a base named by an image ID, a version tag or a digest: such a
#        name outlives nothing, and this file's `FROM` was an ID that left this host's store, so the image could not be
#        built at all. The base arrives as the `CACHYOS_IMAGE` argument that `bin/base-image.ts` fills from the resolver in
#        `package/test-harness/core-matrix`, on the `latest` tag.
# Pins:  none. Asked where a test image should take the tools it needs from, the owner answered on 2026-11-04 with
#        "Pacman for everything it has" (`doc/planning/git-policy-cli-cachyos-test-containers.md`), the exception
#        `package/git-policy/cli/native-test-base.Containerfile` records for the Git wrapper's gate; this image takes its
#        compiler from the same place rather than from `chromapm.lock.json`'s archive. So the Rust compiler is pacman's
#        current `rust`, its standard-library source is pacman's `rust-src`, and the runner is the pinned musl
#        `cargo-nextest` the gate's own snapshot helper copies, because the semantic rule reads
#        `<sysroot>/lib/rustlib/src/rust/library/core/src/lib.rs` (`src/rust_toolchain.rs`).
# Signatures: pacman checks package signatures (`SigLevel = Required DatabaseOptional` in the CachyOS image's
#        /etc/pacman.conf, read in the image on 2026-11-29); nothing below turns that off.
# Build arguments: CACHYOS_IMAGE (the base, resolved by package/test-harness/core-matrix through `bin/base-image.ts`).
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest
FROM ${CACHYOS_IMAGE}

# --disable-sandbox: pacman's hook sandbox needs a network namespace a rootless podman build cannot give it
# (doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md). The cache mount keeps downloaded packages between
# builds outside the image, so only a `latest` image whose packages moved pays for the download again. `rust` carries
# `cargo`, `rustc` and Clippy; `rust-src` is the standard-library source the semantic rule requires and refuses to install
# itself; `base-devel` carries the C compiler, linker and `make` that the crates' build scripts and the tests' stand-in
# cargo fixtures use. The CachyOS image already carries `git`, `sh`, `sed`, `grep`, `awk`, `perl` and `python3`, so the
# tests that start one of those read the base's own copy.
RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \
    ["pacman", "--disable-sandbox", "--sync", "--refresh", "--sysupgrade", "--noconfirm", "--needed", \
     "base-devel", "rust", "rust-src"]

COPY vendor /work/vendor
COPY cargo-config /work/.cargo
COPY clippy.toml /work/clippy.toml
# The registry guard test reads the repository configuration beside the work root.
COPY monochromatic-lint.config.jsonc /work/monochromatic-lint.config.jsonc
COPY jsonc-edit /work/package/jsonc-edit/core-rust
COPY monochromatic-lint /work/package/linter/monochromatic-lint
WORKDIR /work/package/linter/monochromatic-lint
# Semantic-backend consumer controls used symbol-free development builds under the same memory cap. The directory is on
# `PATH` because `cargo` resolves a subcommand as `cargo-<name>` through it, and the mutation campaigns layer
# `cargo-mutants` beside it the same way.
ENV PATH="/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
COPY cargo-nextest /usr/local/cargo/bin/cargo-nextest
RUN ["cargo", "nextest", "--version"]
# The image says which compiler and standard-library source it holds, so a run's log answers what the suite ran on.
RUN ["sh", "-c", "rustc --version && ls -l \"$(rustc --print sysroot)/lib/rustlib/src/rust/library/core/src/lib.rs\""]
ENV CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true
CMD ["cargo", "nextest", "run", "--offline", "--locked", "--all-targets"]
