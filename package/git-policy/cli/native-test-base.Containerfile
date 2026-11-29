# What:  base image of the native wrapper gate (`mise run //package/git-policy/cli:native:test:container`) and of the
#        mutation campaigns that start from the gate image: CachyOS with the Rust toolchain, the build tools, and every
#        tool the tests start (Git, Git LFS, Node, pnpm, strace, cargo-nextest), all installed from pacman, plus the
#        pinned npm data tarballs that `file-enforcer check` resolves a `.browserslistrc` against.
# Why:   the gate image itself builds without network, so every download happens here, once per CachyOS image: the
#        build script (bin/native-test-base.ts) pulls the `latest` tag, and this image is rebuilt only when that pull
#        brings a different image, when this file changes, or when the browserslist data lock changes
#        (doc/decision/container-base-distro.md).
# Pins:  none. Owner decisions of 2026-11-04: "We don't need to pin git because my current system is already using git
#        latest.", "We don't need to pin Node too.", and, asked where the tools toolchain.lock.json locks should come
#        from in test images, "Pacman for everything it has" (an exception to AGENTS.md rule CM7 for these images).
#        So Git is whatever pacman's current `git` is, and Node, pnpm, strace, Git LFS, cargo-nextest and Rust are
#        pacman's current packages too; `mise run //package/git-policy/cli:test:git-image` prints the release of each the
#        image got. The wrapper's MINIMUM_GIT_VERSION (src/native/invocation/git_version.rs) follows the Git release here.
# Signatures: pacman checks package signatures (`SigLevel = Required DatabaseOptional` in the CachyOS image's
#        /etc/pacman.conf); nothing below turns that off.
# Build context: any directory; nothing is copied from it.
# Build arguments: CACHYOS_IMAGE (the base, resolved by package/test-harness/core-matrix); BROWSERSLIST_DATA_LOCK (the
#        text of the repository's browserslist-data.lock.json, read and passed by bin/native-test-base.ts);
#        BROWSERSLIST_DATA_DOWNLOAD (the text of native-test-base/browserslist-data-download.py, read and passed the same
#        way).
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest
FROM ${CACHYOS_IMAGE}

# --disable-sandbox: pacman's hook sandbox needs a network namespace a rootless podman build cannot give it
# (doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md). The cache mount keeps downloaded packages between
# builds outside the image. `rust` carries cargo and Clippy. `base-devel` carries the compiler and linker that build the
# crates. `strace` injects the faults, delays and counts of the traced controls: losing it fails every one of them
# instead of passing them unchecked, because the test image acknowledges no absence of the tracer
# (`src/native/testing/strace_the_controls_run_under.rs`). `nodejs` and `pnpm`
# serve the controls that run a real pnpm. `man-db` renders the packaged githooks(5) page, which the hook-event guard
# test reads when no AsciiDoc source is installed (the Git package ships the page, not the source). The step that
# reinstalls Git when that page is absent repairs the base image's slimmed copy of the package. The remaining packages
# are the tools the tests start (`ps`, `ssh-keygen`, perl, python); the image already carries zlib-ng-compat, which
# provides zlib. `git-lfs` is the real program the upload controls prove against: without it each of them printed a line
# and checked nothing, so the gate counted the tracking-ref and command-scope uploads as passes without an upload ever
# running (doc/troubleshooting/git-policy-cli-gate-skips-the-real-git-lfs-controls.md). The image's `CMD` sets
# CLI_GIT_REQUIRE_REAL_GIT_LFS, so an image built without this package fails those controls instead of passing them.
RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \
    ["pacman", "--disable-sandbox", "--sync", "--refresh", "--sysupgrade", "--noconfirm", "--needed", \
     "base-devel", "rust", "git", "git-lfs", "cargo-nextest", "nodejs", "pnpm", "strace", "man-db", "perl", "python", "openssh", \
     "procps-ng"]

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
#        gate image as user 1000 with `HOME=/home/tester`. One verified copy under the unprivileged home serves both,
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

RUN ["sh", "-c", "git --version && git-lfs version && node --version && pnpm --version && strace -V | head --lines=1 && cargo nextest --version | head --lines=1 && man --where githooks"]
