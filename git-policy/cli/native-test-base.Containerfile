# What:  base image of the native wrapper gate (`pants --no-pantsd run //package/git-policy/cli:native.test.container`) and of the
#        mutation campaigns that start from the gate image: CachyOS with the Rust toolchain `chromapm.lock.json` names,
#        the build tools, and every tool the tests start (Git, Git LFS, Node, pnpm, strace, cargo-nextest), plus the
#        pinned npm data tarballs that `file-enforcer check` resolves a `.browserslistrc` against.
# Why:   the gate image itself builds without network, so every download happens here, once per CachyOS image: the
#        build script (bin/native-test-base.ts) pulls the `latest` tag, and this image is rebuilt only when that pull
#        brings a different image, when this file changes, when the browserslist data lock changes, or when the lock
#        moves the Rust toolchain's date (doc/decision/container-base-distro.md; the arguments the image tag covers).
# Pins:  none from the distribution. Owner decisions of 2026-11-04: "We don't need to pin git because my current system
#        is already using git latest.", "We don't need to pin Node too.", and, asked where the tools chromapm.lock.json
#        locks should come from in test images, "Pacman for everything it has" (an exception to AGENTS.md rule CM7 for
#        these images). So Git is whatever pacman's current `git` is, and Node, pnpm, strace, Git LFS and
#        cargo-nextest are pacman's current packages too; `pants --no-pantsd run //package/git-policy/cli:test.git-image` prints the
#        release of each the image got, and the compiler's own version line. The wrapper's MINIMUM_GIT_VERSION
#        (src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/git_version.rs) follows the Git release here.
#        Rust is the one tool the distribution has no dated name for (`pacman --sync --info rust` names
#        `1:1.100.0-1`), so the image takes pacman's `rustup` and gives it the name the lock records. Owner decision
#        of 2026-11-15: "Everything nightly. This doesn't break "pacman for everything it has" if you're implying
#        pacman doesn't have nightly. And the lock's nightly is always the latest nightly anyway." The name arrives as
#        the build argument RUST_TOOLCHAIN from bin/native-test-base.ts, which reads .tools.rust.version, so no date is
#        written here and the image tag covers it: a lock that moves the date builds a new base rather than reusing
#        the night before's. pacman's `rustup` conflicts with pacman's `rust`, `cargo` and `rustfmt`, so this image
#        takes the installer and none of those packages; nothing else here installed the distribution's Rust.
# Signatures: pacman checks package signatures (`SigLevel = Required DatabaseOptional` in the CachyOS image's
#        /etc/pacman.conf); nothing below turns that off. rustup checks each component against the manifest it
#        downloads, whose signature it verifies with the rust-lang key its own installation carries, and pacman's
#        `rustup` package leaves shims in `/usr/bin`, which this image points at the lock's toolchain too.
# Build context: any directory; nothing is copied from it.
# Build arguments: CACHYOS_IMAGE (the base, resolved by package/test-harness/core-matrix); RUST_TOOLCHAIN (the dated
#        nightly .tools.rust.version records, required and never defaulted here); BROWSERSLIST_DATA_LOCK (the text of
#        the repository's browserslist-data.lock.json, read and passed by bin/native-test-base.ts);
#        BROWSERSLIST_DATA_DOWNLOAD (the text of native-test-base/browserslist-data-download.py, read and passed the same
#        way).
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest
FROM ${CACHYOS_IMAGE}

# What:  the one build argument that decides which compiler this image carries: the Rust toolchain's name in
#        chromapm.lock.json's .tools.rust.version, for example nightly-2026-11-30.
# Why:   a required argument rather than a default, because an image built without it would compile with whatever rustup
#        would pick, and the lock would govern nothing.
ARG RUST_TOOLCHAIN

# --disable-sandbox: pacman's hook sandbox needs a network namespace a rootless podman build cannot give it
# (doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md). The cache mount keeps downloaded packages between
# builds outside the image. `rustup` carries the toolchain installer, and the nightly it installs carries cargo, Clippy,
# rustdoc and the standard library. `base-devel` carries the compiler and linker that build the
# crates. `strace` injects the faults, delays and counts of the traced controls: losing it fails every one of them
# instead of passing them unchecked, because the test image acknowledges no absence of the tracer
# (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/strace_the_controls_run_under.rs`). `nodejs` and `pnpm`
# serve the controls that run a real pnpm. `man-db` renders the packaged githooks(5) page, which the hook-event guard
# test reads when no AsciiDoc source is installed (the Git package ships the page, not the source). The step that
# reinstalls Git when that page is absent repairs the base image's slimmed copy of the package. The remaining packages
# are the tools the tests start (`ps`, `ssh-keygen`, perl, python); the image already carries zlib-ng-compat, which
# provides zlib. `git-lfs` is the real program the upload controls prove against: without it each of them printed a line
# and checked nothing, so the gate counted the tracking-ref and command-scope uploads as passes without an upload ever
# running (doc/troubleshooting/git-policy-cli-gate-skips-the-real-git-lfs-controls.md). The image's `CMD` sets
# CLI_GIT_REQUIRE_REAL_GIT_LFS, so an image built without this package fails those controls instead of passing them.
# `btrfs-progs` answers `btrfs subvolume show` for the control that checks its test root is a real Btrfs filesystem.
RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \
    ["pacman", "--disable-sandbox", "--sync", "--refresh", "--sysupgrade", "--noconfirm", "--needed", \
     "base-devel", "rustup", "git", "git-lfs", "cargo-nextest", "nodejs", "pnpm", "strace", "man-db", "perl", "python", "openssh", \
     "procps-ng", "btrfs-progs", "fish", "zsh", "ksh", "icu"]

# What:  the Rust toolchain the lock names, installed into an absolute RUSTUP_HOME so every stage and every user of this
#        image finds the one copy: the test image runs as uid 1000 with its own HOME, and the end-to-end image compiles
#        as root.
# Why:   this is the compiler the gate compiles the wrapper with, so it is the name chromapm.lock.json records and
#        never a floating channel; the minimal profile carries cargo, rustc, rustdoc and the standard library, and the
#        clippy component is the one the image's own `cargo clippy` finds, as pacman's `rust` package provided it.
# Gotcha: the name comes from the argument, so a build without it fails here rather than compiling with whatever rustup
#        would pick.
ENV RUSTUP_HOME=/opt/rustup
RUN test -n "$RUST_TOOLCHAIN" || { echo 'error: --build-arg RUST_TOOLCHAIN is required; pass .tools.rust.version from chromapm.lock.json, which bin/native-test-base.ts does.' >&2; exit 1; }
RUN rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --component clippy --no-self-update

# What:  the directory rustup put that toolchain in, named here `toolchain`, so no other line of the image names a
#        toolchain again.
# Why:   rustup names the directory after the channel and the host triple, which this image would otherwise have to
#        spell; `rustc --print sysroot` is rustup's own answer for the toolchain it was given.
RUN ["sh", "-c", "rustup run \"$RUST_TOOLCHAIN\" rustc --print sysroot > /opt/rustup/sysroot"]
RUN ["sh", "-c", "ln --symbolic \"$(cat /opt/rustup/sysroot)\" /opt/rustup/toolchain"]

# What:  the toolchain's own programs first on PATH, so `cargo`, `rustc`, `rustdoc` and `cargo clippy` are this night's
#        compiler for every stage and every user of the image; and the toolchain's name in RUSTUP_TOOLCHAIN, so the
#        shims pacman's `rustup` leaves in `/usr/bin` resolve to the same toolchain rather than to a default this image
#        never sets.
# Why:   no step then names a toolchain or a path, and a program the image starts cannot reach a different compiler,
#        whether it is started by a bare name or by `/usr/bin/cargo`.
ENV PATH=/opt/rustup/toolchain/bin:$PATH
ENV RUSTUP_TOOLCHAIN=$RUST_TOOLCHAIN

# The x86-64 CachyOS image is a slimmed copy: most of its packages lost their manual pages, translations, info pages
# and docs while the image's pacman database still lists every file. `pacman --query --check git` there names 240
# missing of the package's 757 files, `/usr/share/man/man5/githooks.5.gz` among them, where `xz` keeps all 400 of its
# files. `--needed` reads such a package as up to date and never re-extracts the files, so `man` has no page to render
# and the hook-event guard test has nothing to read. The x86-64-v4 image keeps all of them, which is why a build on the
# resolver's image finds the page without this step. Reinstall the package from the synced database when its installed
# copy lacks the page; the `man --where githooks` check still fails without it.
RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \
    ["sh", "-c", "test -e /usr/share/man/man5/githooks.5.gz || pacman --disable-sandbox --sync --noconfirm git"]

# What:  the pinned browserslist data, cached where the gate's browserslist rule reads it.
# Why:   `file-enforcer check`'s `browserslist` rule resolves a `.browserslistrc` against two npm tarballs that it
#        fetches into a per-user cache on first use, and a missing tarball is its own offline failure
#        (package/file-enforcer/cli/src/kind_browserslist.rs, `browserslist-fetch-failed`).
#        The tarballs therefore arrive here, where the build may use the network, and never at check time.
#        Neither the packages, their versions nor their digests are typed below: BROWSERSLIST_DATA_LOCK carries the
#        text of the repository's browserslist-data.lock.json, which stays the one source of them, and that text is
#        part of the image tag, so a changed lock builds a new base instead of leaving a cache that no longer matches.
#        Each download carries the bounds the rule's own fetch applies (a body of at most 64 MiB, from
#        package/browserslist/core-rust/src/source.rs; no redirect, a status of exactly 200 and one 60-second bound on
#        the whole request, from package/browserslist/core-rust/src/fetch.rs), so this cache holds nothing the rule
#        would refuse.
#        The rule reads `$HOME/.cache/browserslist` and names each tarball after the hex of the digest the lock pins
#        (package/browserslist/core-rust/src/source.rs and src/integrity.rs).
#        Two users run images built on this base: the plan's own gate image as root (`HOME=/root`), and the wrapper's
#        gate image as user 1000 with `HOME=/opt/tester-home`. One verified copy under the unprivileged home serves both,
#        and the root cache is a symlink to it. Every download is refused unless its sha512 equals the lock's, so a
#        tampered lock fails the build here.
ARG BROWSERSLIST_DATA_LOCK
# The step's program is `native-test-base/browserslist-data-download.py`, which the control
# `native-test-base/browserslist-data-download-control.py` runs against a registry of its own. It arrives as an argument
# because the Containerfile copies nothing from its build context, and its text is part of the image tag (see the tag
# `bin/native-test-base.ts` computes), so editing it builds a new base exactly as editing this file does. Reading the
# program from standard input keeps it out of the image: `python -` runs the bytes it is given and writes no file.
ARG BROWSERSLIST_DATA_DOWNLOAD
RUN printf '%s' "$BROWSERSLIST_DATA_DOWNLOAD" | python -

# What:  what the image got, printed once as the build's own last line: the compiler's version line first, because the
#        rest of the image's layers were cached against it.
# Why:   the log of a base built on a new toolchain date then says which compiler it holds, which is what a gate run's
#        evidence lacked while the image carried pacman's Rust.
# Gotcha: every program here has to answer, so a package the image lost fails the build instead of leaving a step that
#        checks nothing.
RUN ["sh", "-c", "rustc --version --verbose && cargo --version && cargo clippy --version && rustup --version && git --version && git-lfs version && node --version && pnpm --version && strace -V | head --lines=1 && cargo nextest --version | head --lines=1 && man --where githooks"]
