#!/bin/bash
# 10-prepare-kernel-trees.sh: one prepared kernel 6.0 source tree per processor
# type the matrix's cells name.
#
# usage: 10-prepare-kernel-trees.sh
#
# Upstream's own script (utils/packaging/build_modules.sh at the commit under
# test) downloads https://github.com/torvalds/linux/archive/v6.0.tar.gz, unpacks
# it, and runs `yes "" | make oldconfig`, `make prepare`, `make headers_install`
# with no ARCH, so it prepares the build machine's own processor type only.  This
# script does the same steps for the host's type and, for each other type the
# Makefile maps, configures and prepares a tree of its own with that type's cross
# compiler, which is the build-machine half of what a machine of that type does.
#
# Two steps differ from upstream's and are recorded rather than hidden:
#   - the tree is configured with CONFIG_DEBUG_INFO_BTF off, because this image's
#     gcc 15 cannot build kernel 6.0's own tools/bpf/resolve_btfids (its
#     -Werror=discarded-qualifiers rejects the bundled libbpf), and no eBPF
#     program needs that host tool;
#   - ARCH=arm gets upstream's own arm-clang-asm-fix.patch, as its script does.
set -uo pipefail
BASE=/root/threadtable
LOG=$BASE/logs
KERN=$BASE/kern
mkdir -p "$LOG" "$KERN"
exec > >(tee -a "$LOG/10-prepare-kernel-trees.txt") 2>&1
echo "=== 10-prepare-kernel-trees, $(date --iso-8601=seconds)"

tarball=$KERN/v6.0.tar.gz
if [ ! -s "$tarball" ]; then
    wget -q https://github.com/torvalds/linux/archive/v6.0.tar.gz -O "$tarball" > "$LOG/kernel-wget.txt" 2>&1
    echo "wget v6.0 status=$?"
fi
sha256sum "$tarball" | tee "$LOG/kernel-tarball-sha256.txt"

unpack() {
    local into=$1
    if [ ! -d "$into/linux-6.0" ]; then
        mkdir -p "$into"
        tar -xf "$tarball" -C "$into"
    fi
}

echo "--- the host's own processor type, as upstream's script prepares it"
unpack "$KERN/host"
cd "$KERN/host/linux-6.0" || exit 1
( yes "" | make oldconfig ) > "$LOG/tree-host-oldconfig.txt" 2>&1
echo "oldconfig status=$?"
./scripts/config --disable DEBUG_INFO_BTF
make prepare > "$LOG/tree-host-prepare.txt" 2>&1
echo "host prepare status=$?"
make headers_install > "$LOG/tree-host-headers-install.txt" 2>&1
echo "host headers_install status=$?"
tail --lines=2 "$LOG/tree-host-prepare.txt"

for spec in "i386 x86 i686-linux-gnu" "armv7l arm arm-linux-gnueabihf" \
    "aarch64 arm64 aarch64-linux-gnu" "loongarch64 loongarch loongarch64-linux-gnu" \
    "riscv64 riscv riscv64-linux-gnu" "s390x s390 s390x-linux-gnu"; do
    set -- $spec
    label=$1
    arch=$2
    cross=$3
    echo "--- $label (ARCH=$arch, CROSS_COMPILE=$cross-)"
    unpack "$KERN/a-$label"
    cd "$KERN/a-$label/linux-6.0" || exit 1
    if [ "$arch" = arm ]; then
        patch arch/arm/include/asm/unified.h < "$BASE/refs/master/ebpf_prog/arm-clang-asm-fix.patch" \
            > "$LOG/tree-$label-arm-patch.txt" 2>&1
        echo "arm-clang-asm-fix status=$?"
    fi
    make ARCH="$arch" CROSS_COMPILE="$cross-" defconfig > "$LOG/tree-$label-defconfig.txt" 2>&1
    echo "defconfig status=$?"
    ./scripts/config --disable DEBUG_INFO_BTF
    make ARCH="$arch" CROSS_COMPILE="$cross-" prepare > "$LOG/tree-$label-prepare.txt" 2>&1
    echo "$label prepare status=$?"
    tail --lines=2 "$LOG/tree-$label-prepare.txt"
    ls "$KERN/a-$label/linux-6.0/include/generated/uapi/linux/version.h" >> "$LOG/trees-version-header.txt" 2>&1
done
{
    echo "--- the version header each tree generated"
    grep --extended-regexp "LINUX_VERSION_CODE" "$KERN"/host/linux-6.0/include/generated/uapi/linux/version.h \
        "$KERN"/a-*/linux-6.0/include/generated/uapi/linux/version.h
    echo "--- the disk each tree takes"
    du -sh "$KERN"/*/linux-6.0
    df --output=avail --block-size=G /
} 2>&1 | tee "$LOG/trees-summary.txt"
echo "=== kernel trees prepared"
