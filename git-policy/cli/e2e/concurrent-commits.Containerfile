# What:  base image for the cli-git concurrent-commit end-to-end workload replay suite
#        (`pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native`, which links the native executable into it).
# Why:   concurrent mutation of shared Git state is only verified against real repositories
#        (doc/decision/cli-git-concurrent-commits.md, "Container end-to-end verification").
# Tools: all from pacman, current, with no pins. Owner decisions of 2026-11-04: "We don't need to pin git because my
#        current system is already using git latest.", "We don't need to pin Node too.", "Pacman for everything it has"
#        (an exception to AGENTS.md rule CM7 for these images), and, for the former 2.55.0 source build, "Raise minimum,
#        drop the test, merely print a warning on older git and not refuse." So the suite runs the distribution's
#        `git` at /usr/bin/git and reads its release at run time.
# Signatures: pacman checks package signatures (`SigLevel = Required DatabaseOptional` in the CachyOS image's
#        /etc/pacman.conf); nothing below turns that off.
# Base:  CachyOS on its `latest` tag (doc/decision/container-base-distro.md); the Rust image command pulls the tag
#        and passes the resolved image as CACHYOS_IMAGE. Without the argument the plain image builds.
# Build context: any directory; nothing is copied from it.
# Build arguments: CACHYOS_IMAGE (the base).
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest
FROM ${CACHYOS_IMAGE}

# One full system upgrade with the tools in the same transaction. --disable-sandbox: pacman's hook sandbox needs a
# network namespace a rootless podman build cannot give it (doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md).
# The compiled catalog tests the distribution's Git. OpenSSH supplies ssh-keygen for signing checks.
# The cache mount keeps downloaded packages outside the image.
RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \
    ["pacman", "--disable-sandbox", "--sync", "--refresh", "--sysupgrade", "--noconfirm", "--needed", "git", "openssh"]

# The compiler stage supplies every program that Git invokes for the suite.
RUN ["/usr/bin/git", "--version"]
WORKDIR /work
