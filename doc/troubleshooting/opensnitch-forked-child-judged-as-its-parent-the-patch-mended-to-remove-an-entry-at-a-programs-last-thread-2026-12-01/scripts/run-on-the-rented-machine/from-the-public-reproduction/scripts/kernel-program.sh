#!/bin/bash
# kernel-program.sh: puts one version of the kernel programs in place, built
# against the running kernel's headers.
#
# usage: kernel-program.sh <source-tree> <stock|patched> [patch-file]
#
#   source-tree  the checkout of the release under test
#   stock        the file as the release ships it
#   patched      the file with the patch applied; the patch file must be given
#
# The file it changes is ebpf_prog/opensnitch-procs.c, the one that holds the
# table of programs.  Nothing else in the tree is touched, and the checkout's
# own copy is what puts the stock file back, so a patched file is never left
# behind for the next arm to measure by mistake.
set -euo pipefail
tree=${1:?usage: kernel-program.sh <source-tree> <stock|patched> [patch-file]}
kind=${2:?usage: kernel-program.sh <source-tree> <stock|patched> [patch-file]}
patch=${3:-}

if [ "$kind" = patched ]; then
    if [ -z "$patch" ]; then
        echo "kernel-program: patched needs a patch file" >&2
        exit 2
    fi
    if [ ! -r "$patch" ]; then
        echo "kernel-program: no patch file at $patch" >&2
        exit 2
    fi
    patch=$(cd -- "$(dirname -- "$patch")" && pwd)/$(basename -- "$patch")
fi

cd "$tree"
git restore -- ebpf_prog/opensnitch-procs.c
if [ "$kind" = patched ]; then
    git apply "$patch"
fi
echo "--- opensnitch-procs.c is now: $kind"
sha256sum ebpf_prog/opensnitch-procs.c

# What: the built and installed objects, which is what the next step measures.
# Why: the daemon loads the object at its own start, so the object has to be in
# place before the daemon starts.
bash "$(dirname -- "$0")/build-kernel-programs.sh" "$tree"
echo "=== kernel programs in place: $kind"
