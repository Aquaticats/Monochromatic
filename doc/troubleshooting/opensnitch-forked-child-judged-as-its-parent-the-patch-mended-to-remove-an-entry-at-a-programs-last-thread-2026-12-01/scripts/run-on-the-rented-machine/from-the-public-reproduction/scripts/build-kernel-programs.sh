#!/bin/bash
# build-kernel-programs.sh: rebuilds the daemon's three kernel programs against
# the headers of the kernel that is running, and installs them.
#
# usage: build-kernel-programs.sh <source-tree>
#
# The release's own Makefile picks KERNEL_VER with
# `ls -d /lib/modules/*/source | sort | tail -1`, which is the newest installed
# kernel and not the running one.  On an image that upgraded its kernel without
# a reboot that silently builds against another kernel's task_struct, so the
# three variables are given here from `uname -r`.
set -euo pipefail
tree=${1:?usage: build-kernel-programs.sh <source-tree>}
kv=$(uname -r)

# What: the clang flags a 6.19 or later kernel's headers need.
# Why: those headers use the anonymous-tag extension, and the release's Makefile
# predates them; without these two flags clang stops on the headers instead of
# building the program.  The release's own sources need no change.
kv_major=${kv%%.*}
kv_rest=${kv#*.}
kv_minor=${kv_rest%%.*}
extra_flags=""
if [ "$kv_major" -gt 6 ] || { [ "$kv_major" -eq 6 ] && [ "$kv_minor" -ge 19 ]; }; then
    extra_flags="-Wno-microsoft-anon-tag -fms-extensions"
fi
echo "--- building against kernel $kv, with EXTRA_FLAGS=\"$extra_flags\""

cd "$tree/ebpf_prog"
# What: compiles the objects against the running kernel's headers.
# Why: a struct layout taken from another kernel's headers is a measurement of
# another kernel.
make all "KERNEL_VER=$kv" "KERNEL_DIR=/lib/modules/$kv/build" \
  "KERNEL_HEADERS=/usr/src/linux-headers-$kv/" "EXTRA_FLAGS=$extra_flags"

# What: puts the objects where the daemon loads them from, which is the install
# a package would do.
# Why: the daemon loads the object at its start, and the folder is not one this
# machine had before this arm.
install -d /usr/lib/opensnitchd/ebpf
install -m644 opensnitch-procs.o /usr/lib/opensnitchd/ebpf/opensnitch-procs.o
install -m644 opensnitch.o /usr/lib/opensnitchd/ebpf/opensnitch.o
install -m644 opensnitch-dns.o /usr/lib/opensnitchd/ebpf/opensnitch-dns.o

# What: the identity of the object the next step will measure.
# Why: two arms of different kernel programs are only comparable if each log
# says which object it ran.
sha256sum /usr/lib/opensnitchd/ebpf/opensnitch-procs.o
