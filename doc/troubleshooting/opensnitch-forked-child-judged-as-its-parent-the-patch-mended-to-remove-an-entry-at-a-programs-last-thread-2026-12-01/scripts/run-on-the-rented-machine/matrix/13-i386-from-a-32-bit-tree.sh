#!/bin/bash
# 13-i386-from-a-32-bit-tree.sh: the i386 cells again, against a kernel 6.0 tree
# configured as a 32-bit machine.
#
# usage: 13-i386-from-a-32-bit-tree.sh
#
# `make ARCH=x86 defconfig` writes the 64-bit default configuration, so the tree
# the i386 cells were first built against in this run was a 64-bit tree named for
# i386, and every variant of every ref failed there on the same 19 errors inside
# the kernel's own 64-bit inline assembly (logs/11-failed-third-attempt/).  A
# machine of the type those cells stand for runs a 32-bit kernel, and its headers
# are the ones `i386_defconfig` writes.  This script prepares that tree and builds
# the same three cells against it, plus the two cells of the tracepoint form.
set -o pipefail
BASE=/root/threadtable
LOG=$BASE/logs
KERN=$BASE/kern
OUT=$BASE/out/matrix-32-bit
WORK=$BASE/work/matrix
RESULTS=$LOG/13-i386-32-bit.tsv
mkdir -p "$LOG" "$OUT"
exec > >(tee "$LOG/13-i386-from-a-32-bit-tree.txt") 2>&1
echo "=== 13-i386-from-a-32-bit-tree, $(date --iso-8601=seconds)"

tree=$KERN/a-i386-32/linux-6.0
if [ ! -d "$tree" ]; then
    mkdir -p "$KERN/a-i386-32"
    tar -xf "$KERN/v6.0.tar.gz" -C "$KERN/a-i386-32"
fi
cd "$tree" || exit 1
make ARCH=x86 CROSS_COMPILE=i686-linux-gnu- i386_defconfig > "$LOG/tree-i386-32-defconfig.txt" 2>&1
echo "i386_defconfig status=$?"
./scripts/config --disable DEBUG_INFO_BTF
make ARCH=x86 CROSS_COMPILE=i686-linux-gnu- prepare > "$LOG/tree-i386-32-prepare.txt" 2>&1
echo "i386-32 prepare status=$?"
grep -E "^CONFIG_64BIT|^CONFIG_X86_32|^# CONFIG_64BIT" .config | tee "$LOG/tree-i386-32.config-lines.txt"

printf 'ref\tvariant\tcell\texit\twarnings\terrors\tprocs_bytes\tprocs_sha256\n' > "$RESULTS"
COMMAND=()

run_i386() {
    local ref=$1 variant=$2 cell=$3
    local work=$WORK/$ref-$variant
    local log=$LOG/13-cell-$ref-$variant-$cell.txt
    local tree_used
    if [ "$cell" = "i386-forced-form" ]; then
        tree_used=$work
        COMMAND=(make "KERNEL_DIR=$KERN/a-i386-32/linux-6.0" "KERNEL_HEADERS=$KERN/a-i386-32/linux-6.0" ARCH=x86 KERNEL_ARCH=i686 "CC=clang --target=i686-linux-gnu -I$BASE/fake-version-header")
    else
        tree_used=$work
        COMMAND=(make "KERNEL_DIR=$KERN/a-i386-32/linux-6.0" "KERNEL_HEADERS=$KERN/a-i386-32/linux-6.0" ARCH=x86 KERNEL_ARCH=i686 "CC=clang --target=i686-linux-gnu")
    fi
    (
        cd "$tree_used/ebpf_prog" || exit 1
        make clean
        printf 'ref      %s\nvariant  %s\ncell     %s (32-bit tree)\ncwd      %s\n' "$ref" "$variant" "$cell" "$PWD"
        printf 'command  %s\n' "${COMMAND[*]}"
        echo "----"
        LC_ALL=C "${COMMAND[@]}"
    ) > "$log" 2>&1
    local status=$? warnings errors bytes sha
    echo "exit $status" >> "$log"
    warnings=$(grep --count ': warning:' "$log")
    errors=$(grep --count ': error:' "$log")
    mkdir -p "$OUT/$ref-$variant-$cell"
    if [ -f "$tree_used/ebpf_prog/opensnitch-procs.o" ]; then
        cp "$tree_used/ebpf_prog/opensnitch-procs.o" "$OUT/$ref-$variant-$cell/opensnitch-procs.o"
        bytes=$(stat --format=%s "$tree_used/ebpf_prog/opensnitch-procs.o")
        sha=$(sha256sum "$tree_used/ebpf_prog/opensnitch-procs.o" | cut -d' ' -f1)
    else
        bytes=0
        sha=none
    fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$ref" "$variant" "$cell" "$status" "$warnings" "$errors" \
        "$bytes" "$sha" >> "$RESULTS"
    echo "[$ref $variant $cell] exit=$status warnings=$warnings errors=$errors procs_bytes=$bytes"
}

for ref in v1.7.2 v1.8.0 master; do
    for variant in stock old-patch mended; do
        run_i386 "$ref" "$variant" i386
    done
done
for ref in v1.8.0 master; do
    run_i386 "$ref" mended i386-forced-form
done

echo "=== i386 cells from a 32-bit tree done"
cat "$RESULTS"
