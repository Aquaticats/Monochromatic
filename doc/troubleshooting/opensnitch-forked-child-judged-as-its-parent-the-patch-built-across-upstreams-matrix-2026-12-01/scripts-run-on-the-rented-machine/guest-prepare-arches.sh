#!/bin/bash
# Prepares one kernel 6.0 source tree per processor type, for the deviation cells.
#
# Upstream's own file (utils/packaging/build_modules.sh, lines 36 to 42) runs
# `yes "" | make oldconfig`, `make prepare`, `make headers_install` with no ARCH,
# so it prepares the host's processor type only.  A machine of another processor
# type would prepare its own; here each type gets a tree of its own, configured
# and prepared for that type with the distribution's cross compiler, which is the
# host-side part of what such a machine does.  No kernel program is built here.
set -o pipefail
XP=/home/ubuntu/xp
LOG=$XP/logs
mkdir -p "$LOG"

for spec in "i386 x86 i686-linux-gnu" "armv7l arm arm-linux-gnueabihf" "aarch64 arm64 aarch64-linux-gnu" "loongarch64 loongarch loongarch64-linux-gnu" "riscv64 riscv riscv64-linux-gnu" "s390x s390 s390x-linux-gnu"; do
  set -- $spec
  label=$1
  arch=$2
  cross=$3
  tree=$XP/kern/a-$label/linux-6.0
  echo "=== $label (ARCH=$arch, CROSS_COMPILE=$cross-)"
  mkdir -p "$XP/kern/a-$label"
  tar -xf "$XP/kern/v6.0.tar.gz" -C "$XP/kern/a-$label"
  cd "$tree" || exit 1
  if [ "$arch" = arm ]; then
    # utils/packaging/build_modules.sh, lines 34 to 37, applies this patch when ARCH is arm or arm64.
    patch arch/arm/include/asm/unified.h < /home/ubuntu/arm-clang-asm-fix.patch > "$LOG/tree-$label-arm-patch.log" 2>&1
    echo "arm-clang-asm-fix status=$?" >> "$LOG/tree-$label-arm-patch.log"
  fi
  make ARCH="$arch" CROSS_COMPILE="$cross-" defconfig > "$LOG/tree-$label-defconfig.log" 2>&1
  echo "defconfig status=$?" >> "$LOG/tree-$label-defconfig.log"
  # The image's gcc 15 cannot build kernel 6.0's own tools/bpf/resolve_btfids
  # (`-Werror=discarded-qualifiers` in the bundled libbpf), a host tool no eBPF
  # program needs; the record says so.
  ./scripts/config --disable DEBUG_INFO_BTF
  make ARCH="$arch" CROSS_COMPILE="$cross-" prepare > "$LOG/tree-$label-prepare.log" 2>&1
  echo "prepare status=$?" >> "$LOG/tree-$label-prepare.log"
  grep --max-count=2 "^CONFIG_64BIT\|^CONFIG_ARM=\|^CONFIG_X86_32\|^CONFIG_RISCV=\|^CONFIG_S390=\|^CONFIG_LOONGARCH=" .config >> "$LOG/tree-$label-prepare.log" 2>&1
  tail --lines=2 "$LOG/tree-$label-prepare.log"
done
echo "arch preparation done"
