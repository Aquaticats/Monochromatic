#!/bin/bash
# The preprocessor reading, taken through make so that the flags arrive exactly as the
# build passes them (the earlier reading reassembled the command line and mangled the
# arm flag).  `make CC="clang -E -P ..." opensnitch-procs.bc` prints the translation
# unit the build compiles for that cell.
set -o pipefail
XP=/home/ubuntu/xp
LOG=$XP/logs
printf 'tag\tvariant\tcell\tlines\tinserts_compiled\texec_key_uses\tpid_tgid_uses\n' > "$LOG/preprocessor2.tsv"

read_cell() {
  tag=$1
  variant=$2
  label=$3
  tree=$4
  arch=$5
  kernel_arch=$6
  cc=$7
  dir=$XP/work/$tag-$variant/ebpf_prog
  cd "$dir" || exit 1
  rm -f opensnitch-procs.bc opensnitch-procs.o
  if [ -n "$cc" ]; then
    LC_ALL=C make KERNEL_VER=6.0 KERNEL_DIR="$tree" KERNEL_HEADERS="$tree" ARCH="$arch" KERNEL_ARCH="$kernel_arch" CC="${cc}" opensnitch-procs.bc > "$LOG/pp2-$tag-$variant-$label.i" 2> "$LOG/pp2-$tag-$variant-$label.err"
  else
    LC_ALL=C make KERNEL_VER=6.0 KERNEL_DIR="$tree" KERNEL_HEADERS="$tree" ARCH="$arch" KERNEL_ARCH="$kernel_arch" CC="clang -E -P" opensnitch-procs.bc > "$LOG/pp2-$tag-$variant-$label.i" 2> "$LOG/pp2-$tag-$variant-$label.err"
  fi
  lines=$(grep --count . "$LOG/pp2-$tag-$variant-$label.i" || true)
  inserts=$(grep --count 'bpf_map_update_elem(&execMap' "$LOG/pp2-$tag-$variant-$label.i" || true)
  keys=$(grep --count 'exec_key()' "$LOG/pp2-$tag-$variant-$label.i" || true)
  tgids=$(grep --count 'bpf_get_current_pid_tgid()' "$LOG/pp2-$tag-$variant-$label.i" || true)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$tag" "$variant" "$label" "$lines" "$inserts" "$keys" "$tgids" >> "$LOG/preprocessor2.tsv"
  echo "[pp2 $tag $variant $label] lines=$lines inserts=$inserts exec_key=$keys pid_tgid=$tgids"
}

for tag in v1.7.2 v1.8.0 master; do
  for variant in stock patched; do
    read_cell "$tag" "$variant" x86_64 "$XP/kern/host/linux-6.0" x86 x86_64 ""
    read_cell "$tag" "$variant" i386 "$XP/kern/a-i386/linux-6.0" x86 i686 "clang -E -P --target=i686-linux-gnu"
    read_cell "$tag" "$variant" armv7l "$XP/kern/a-armv7l/linux-6.0" arm armv7l "clang -E -P --target=arm-linux-gnueabihf"
    read_cell "$tag" "$variant" aarch64 "$XP/kern/a-aarch64/linux-6.0" arm64 aarch64 "clang -E -P --target=aarch64-linux-gnu"
    read_cell "$tag" "$variant" riscv64 "$XP/kern/a-riscv64/linux-6.0" riscv riscv64 "clang -E -P --target=riscv64-linux-gnu"
    read_cell "$tag" "$variant" s390x "$XP/kern/a-s390x/linux-6.0" s390 s390x "clang -E -P --target=s390x-linux-gnu"
  done
done
echo "reading done"
