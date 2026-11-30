#!/bin/bash
# build-kernel-programs.sh: rebuilds the daemon's three kernel programs against
# the headers of the kernel that is running, and installs them.
#
# usage: build-kernel-programs.sh <source-tree>
#
# The upstream Makefile picks KERNEL_VER with
# `find /lib/modules/* | sort | tail -1`, which is the newest installed kernel
# and not the running one.  On an image that upgraded its kernel without a
# reboot that silently builds against another kernel's task_struct, so the three
# variables are given here from `uname -r`.
set -euo pipefail
tree=${1:?usage: build-kernel-programs.sh <source-tree>}
kv=$(uname -r)

cd "$tree/ebpf_prog"

# What: compiles the objects against the running kernel's headers.
# Why: a struct layout taken from another kernel's headers is the mistake the
# module record beside this probe is about.
make all "KERNEL_VER=$kv" "KERNEL_DIR=/lib/modules/$kv/build" \
  "KERNEL_HEADERS=/usr/src/linux-headers-$kv/" 2>&1 | tail -6

# What: puts the objects where the daemon loads them from, which is the install
# a package would do.
# Why: the daemon loads the object at its start, so an arm measures the object
# that is installed at that moment.
install -m644 opensnitch-procs.o /usr/lib/opensnitchd/ebpf/opensnitch-procs.o
install -m644 opensnitch.o /usr/lib/opensnitchd/ebpf/opensnitch.o
install -m644 opensnitch-dns.o /usr/lib/opensnitchd/ebpf/opensnitch-dns.o

# What: the identity of the object the next arm will measure.
# Why: two arms of different kernel programs are only comparable if each log
# says which object it ran.
sha256sum /usr/lib/opensnitchd/ebpf/opensnitch-procs.o
