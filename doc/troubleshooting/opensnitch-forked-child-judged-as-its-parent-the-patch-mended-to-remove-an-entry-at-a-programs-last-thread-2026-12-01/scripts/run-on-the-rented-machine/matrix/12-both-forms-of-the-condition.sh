#!/bin/bash
# 12-both-forms-of-the-condition.sh: builds the one form of the mended
# condition the matrix's cells do not compile, and reads what every cell did
# compile.
#
# usage: 12-both-forms-of-the-condition.sh
#
# The matrix's cells build against a prepared kernel 6.0 tree, so the version
# test in the mended patch takes the pre-6.16 form there: the cells cover that
# form on every processor type and none of them compiles the tracepoint form.
# The tracepoint form is the one the measurement runs, because the machine runs a
# 7.0 kernel; upstream's own runner would compile it too, from its runner's own
# /lib/modules.  To get a per-processor-type build of that form, the cells are
# built a second time with a version header that says 6.16.0 and nothing else:
# the trace entry the form reads is declared in the patched file itself, so no
# other header changes.  The header is a stand-in for a 6.16 tree's, and every
# line it holds is the kernel's own generated form.
#
# Then, for every cell the matrix built, the translation unit the cell's own
# command produced is re-read with -E -P, so the answer to "which form did this
# cell compile" comes from the flags that cell ran and not from a copy of them.
set -o pipefail
BASE=/root/threadtable
LOG=$BASE/logs
KERN=$BASE/kern
WORK=$BASE/work/matrix
OUT=$BASE/out/both-forms
FAKE=$BASE/fake-version-header
RESULTS=$LOG/12-both-forms.tsv
mkdir -p "$LOG" "$OUT" "$FAKE/linux"
exec > >(tee "$LOG/12-both-forms-of-the-condition.txt") 2>&1
echo "=== 12-both-forms-of-the-condition, $(date --iso-8601=seconds)"

# What: a version header that says 6.16.0, in the form the kernel generates.
# Why: it is the only thing that decides which of the two forms of the mended
# condition a cell compiles.
cat > "$FAKE/linux/version.h" <<'HEADER'
/* SPDX-License-Identifier: GPL-2.0 */
#ifndef _LINUX_VERSION_H
#define _LINUX_VERSION_H

#define LINUX_VERSION_CODE 397312
#define KERNEL_VERSION(a,b,c) (((a) << 16) + ((b) << 8) + ((c) > 255 ? 255 : (c)))

#define LINUX_VERSION_SUBLEVEL 0

#endif /* _LINUX_VERSION_H */
HEADER
echo "--- the stand-in header, LINUX_VERSION_CODE 397312 is KERNEL_VERSION(6, 16, 0)"
cat "$FAKE/linux/version.h"
python3 -c 'print("6,16,0 ->", (6 << 16) + (16 << 8) + 0)'

printf 'ref\tcell\tARCH\tKERNEL_ARCH\tCC\texit\twarnings\terrors\tprocs_bytes\tprocs_sha256\n' > "$RESULTS"

build_form() {
    local ref=$1 cell=$2 kernel_dir=$3 arch=$4 kernel_arch=$5 cc=$6
    local tree=$WORK/$ref-mended
    local log=$LOG/12-cell-$ref-$cell.txt
    COMMAND=(make "KERNEL_DIR=$kernel_dir" "KERNEL_HEADERS=$kernel_dir")
    if [ -n "$arch" ]; then COMMAND+=("ARCH=$arch"); fi
    if [ -n "$kernel_arch" ]; then COMMAND+=("KERNEL_ARCH=$kernel_arch"); fi
    if [ -n "$cc" ]; then COMMAND+=("CC=$cc"); fi
    (
        cd "$tree/ebpf_prog" || exit 1
        make clean
        printf 'ref      %s\nvariant  mended\ncell     %s (the tracepoint form forced)\ncwd      %s\n' "$ref" "$cell" "$PWD"
        printf 'command  %s\n' "${COMMAND[*]}"
        echo "----"
        LC_ALL=C "${COMMAND[@]}"
    ) > "$log" 2>&1
    local status=$? warnings errors bytes sha
    echo "exit $status" >> "$log"
    warnings=$(grep --count ': warning:' "$log")
    errors=$(grep --count ': error:' "$log")
    mkdir -p "$OUT/$ref-$cell"
    if [ -f "$tree/ebpf_prog/opensnitch-procs.o" ]; then
        cp "$tree/ebpf_prog/opensnitch-procs.o" "$OUT/$ref-$cell/opensnitch-procs.o"
        bytes=$(stat --format=%s "$tree/ebpf_prog/opensnitch-procs.o")
        sha=$(sha256sum "$tree/ebpf_prog/opensnitch-procs.o" | cut -d' ' -f1)
    else
        bytes=0
        sha=none
    fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
        "$ref" "$cell" "$arch" "$kernel_arch" "$cc" "$status" "$warnings" "$errors" "$bytes" "$sha" \
        >> "$RESULTS"
    echo "[form $ref $cell] exit=$status warnings=$warnings errors=$errors procs_bytes=$bytes"
}

host_tree=$KERN/host/linux-6.0
for ref in v1.8.0 master; do
    build_form "$ref" x86_64 "$host_tree" x86 "" "clang -I$FAKE"
    build_form "$ref" i386 "$KERN/a-i386/linux-6.0" x86 i686 "clang --target=i686-linux-gnu -I$FAKE"
    build_form "$ref" armv7l "$KERN/a-armv7l/linux-6.0" arm armv7l "clang --target=arm-linux-gnueabihf -I$FAKE"
    build_form "$ref" aarch64 "$KERN/a-aarch64/linux-6.0" arm64 aarch64 "clang --target=aarch64-linux-gnu -I$FAKE"
    build_form "$ref" loongarch64 "$KERN/a-loongarch64/linux-6.0" loongarch loongarch64 "clang --target=loongarch64-linux-gnu -I$FAKE"
    build_form "$ref" riscv64 "$KERN/a-riscv64/linux-6.0" riscv riscv64 "clang --target=riscv64-linux-gnu -I$FAKE"
    build_form "$ref" s390x "$KERN/a-s390x/linux-6.0" s390 s390x "clang --target=s390x-linux-gnu -I$FAKE"
done

# What: which form every cell of the matrix compiled.
# Why: the cell's own command line is in its log, so the reading is taken with
# that command and not with a copy of it.
clang_flags() {
    grep --max-count=1 -- ' -c opensnitch-procs\.c$' "$1" | awk '{for (i=1; i<NF-1; i++) printf "%s ", $i}'
}

printf 'ref\tvariant\tcell\tgroup_dead_read\tsignal_live_read\tends_thread_group\tinserts_compiled\texec_key_uses\n' \
    > "$LOG/12-preprocessed.tsv"
for cell_log in "$LOG"/11-cell-*.log; do
    base=$(basename "$cell_log" .log)
    rest=${base#11-cell-}
    ref=${rest%%-*}
    rest=${rest#*-}
    variant=${rest%%-*}
    cell=${rest#*-}
    tree=$WORK/$ref-$variant
    cd "$tree/ebpf_prog" || exit 1
    flags=$(clang_flags "$cell_log")
    if [ -z "$flags" ]; then
        printf '%s\t%s\t%s\tno-compile\t-\t-\t-\t-\n' "$ref" "$variant" "$cell" \
            >> "$LOG/12-preprocessed.tsv"
        continue
    fi
    $flags -E -P opensnitch-procs.c > "$LOG/12-pp-$ref-$variant-$cell.i" 2> "$LOG/12-pp-$ref-$variant-$cell.err"
    group_dead=$(grep --count 'group_dead' "$LOG/12-pp-$ref-$variant-$cell.i")
    live=$(grep --count -- '->live' "$LOG/12-pp-$ref-$variant-$cell.i")
    ends=$(grep --count 'ends_thread_group' "$LOG/12-pp-$ref-$variant-$cell.i")
    inserts=$(grep --count 'bpf_map_update_elem(&execMap' "$LOG/12-pp-$ref-$variant-$cell.i")
    keys=$(grep --count 'exec_key()' "$LOG/12-pp-$ref-$variant-$cell.i")
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$ref" "$variant" "$cell" \
        "$group_dead" "$live" "$ends" "$inserts" "$keys" >> "$LOG/12-preprocessed.tsv"
done

echo "=== both forms done"
cat "$RESULTS"
echo "--- what each cell compiled"
cat "$LOG/12-preprocessed.tsv"
