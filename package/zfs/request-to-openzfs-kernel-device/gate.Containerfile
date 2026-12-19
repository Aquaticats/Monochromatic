# What: the image ZFS plan step 1 runs its merge checks in: the wrapper's gate
#        base image, the two lock-row tools, and the two crates' locked
#        dependencies.
# Why:  the plan's "How it merges" runs every check in one container with no
#        network and no home folder, so nothing may be downloaded at check time:
#        the pinned browserslist data an offline `file-enforcer check` reads
#        arrives with the base image, and the layers below fetch the two crates'
#        locked dependencies, once, at image-build time.
# Build: GATE_BASE_IMAGE is the gate base image the wrapper's resolver prints
#        (`pants --no-pantsd export-codegen //package/git-policy/cli:test.git-image` names the tag).
#        It is never typed here: a CachyOS update or a change to the wrapper's
#        gate Containerfile moves it (rule BXD,
#        doc/decision/container-base-distro.md).
# Context: the two lock-row binaries at file-enforcer and monochromatic-lint,
#        and the subject and its sidecar under deps/.
ARG GATE_BASE_IMAGE
FROM ${GATE_BASE_IMAGE}
COPY file-enforcer /usr/local/bin/file-enforcer
COPY monochromatic-lint /usr/local/bin/monochromatic-lint
COPY deps/subject /deps/subject
COPY deps/sidecar /deps/sidecar
# Registry cache for the two crates, fetched once at image-build time; every
# test run is offline.
RUN ["cargo", "fetch", "--locked", "--manifest-path", "/deps/subject/Cargo.toml"]
RUN ["sh", "-c", "mkdir --parents /deps/tree/package/zfs && cp --recursive /deps/subject /deps/tree/package/zfs/request-to-openzfs-kernel-device && cp --recursive /deps/sidecar /deps/tree/package/zfs/request-to-openzfs-kernel-device.fuzz && cargo fetch --locked --manifest-path /deps/tree/package/zfs/request-to-openzfs-kernel-device.fuzz/Cargo.toml"]
# file-enforcer's browserslist rule resolves a `.browserslistrc` against a cache
# of the pinned npm tarballs and fetches a missing one on first use
# (package/file-enforcer/cli/src/kind_browserslist.rs); offline, that fetch is
# the check's own failure. This image downloads none of them: the wrapper's base
# image fetches every tarball browserslist-data.lock.json pins, checks it against
# the lock's sha512, and leaves it where the rule reads it
# (package/git-policy/cli/native-test-base.Containerfile, whose download program
# is native-test-base/browserslist-data-download.py). Root's
# $HOME/.cache/browserslist is a symlink to the unprivileged home's copy, so
# `file-enforcer check` finds the data as root here. The layer that downloaded
# the same two tarballs into this image was removed once the base carried them
# (30431ecc14, 2026-11-19).
RUN ["file-enforcer", "--version"]
RUN ["monochromatic-lint", "--version"]
