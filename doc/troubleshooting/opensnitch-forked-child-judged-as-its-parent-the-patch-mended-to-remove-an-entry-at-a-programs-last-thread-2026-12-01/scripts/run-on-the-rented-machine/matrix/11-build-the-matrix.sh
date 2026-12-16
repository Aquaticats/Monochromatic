#!/bin/bash
# 11-build-the-matrix.sh: the stock file, the patch as it stands, and the mended
# patch, in every cell of the matrix the earlier round built.
#
# usage: 11-build-the-matrix.sh
#
# The cells are the ones the earlier round names and keeps, unchanged: for each
# of upstream's three refs, the host's own processor type as upstream's workflow
# runs it, a second x86_64 arm with KERNEL_VER pinned to 6.0 (what the workflow's
# ubuntu-22.04 runner answers), and one cell per processor type the Makefile maps
# and the source branches on.  Three variants are built in each cell, with the
# same command: the ref's own file, the patch as it stands, and the mended patch.
#
# Each cell runs `make` in ebpf_prog, which builds all three of the daemon's
# kernel programs.  The result line is one row per cell in
# logs/11-cells.tsv; one log per cell is in logs/11-cell-<ref>-<variant>-<cell>.txt.
#
# The one thing this run does not repeat from the earlier round is its
# `KERNEL_VER` arm for the two release refs: the pinned arm here is the
# x86_64-kver6.0 cell, and it is the earlier round's device for saying what the
# workflow's own runner does, kept so that the two rounds' tables line up.
set -o pipefail
BASE=/root/threadtable
LOG=$BASE/logs
KERN=$BASE/kern
OUT=$BASE/out/matrix
WORK=$BASE/work/matrix
RESULTS=$LOG/11-cells.tsv
mkdir -p "$LOG" "$OUT" "$WORK"
exec > >(tee "$LOG/11-build-the-matrix.txt") 2>&1
echo "=== 11-build-the-matrix, $(date --iso-8601=seconds)"
printf 'ref\tvariant\tcell\tARCH\tKERNEL_ARCH\tCC\texit\twarnings\terrors\tprocs_bytes\tprocs_sha256\n' > "$RESULTS"

# What: the work tree of one ref and one variant, made once.
# Why: a cell builds all three kernel programs, so each ref and variant needs a
# tree of its own and the stock one is never written over.
work_tree() {
    local ref=$1 variant=$2
    local tree=$WORK/$ref-$variant
    if [ -d "$tree" ]; then
        echo "$tree"
        return 0
    fi
    cp -a "$BASE/refs/$ref" "$tree"
    ( cd "$tree" && git restore -- ebpf_prog/opensnitch-procs.c )
    local patch=""
    case "$ref:$variant" in
        master:old-patch) patch=$BASE/current/patches/the-patch-as-it-stands/on-master-a1353848.patch ;;
        *:old-patch)      patch=$BASE/current/patches/the-patch-as-it-stands/on-v1.8.0.patch ;;
        master:mended)    patch=$BASE/current/patches/on-master-a1353848.patch ;;
        *:mended)         patch=$BASE/current/patches/on-v1.8.0.patch ;;
    esac
    if [ -n "$patch" ]; then
        if ! ( cd "$tree" && git apply --verbose "$patch" ) > "$LOG/11-apply-$ref-$variant.txt" 2>&1; then
            echo "11-build-the-matrix: $patch does not apply to $ref" >&2
            return 1
        fi
    fi
    echo "$tree"
}

# What: one cell's make command, with only the variables that cell names.
# Why: an empty `ARCH=` or `CC=` overrides the Makefile's own default with
# nothing, which produced a command line no compiler could run on this round's
# first attempt (logs/11-cells.tsv, every cell exit 2); a variable a cell does not
# name is left out instead.
cell_command() {
    local kernel_dir=$1 arch=$2 kernel_arch=$3 cc=$4 extra=$5
    COMMAND=(make "KERNEL_DIR=$kernel_dir" "KERNEL_HEADERS=$kernel_dir")
    if [ -n "$arch" ]; then COMMAND+=("ARCH=$arch"); fi
    if [ -n "$kernel_arch" ]; then COMMAND+=("KERNEL_ARCH=$kernel_arch"); fi
    if [ -n "$cc" ]; then COMMAND+=("CC=$cc"); fi
    if [ -n "$extra" ]; then COMMAND+=("$extra"); fi
}

run_cell() {
    local ref=$1 variant=$2 cell=$3 kernel_dir=$4 arch=$5 kernel_arch=$6 cc=$7 extra=$8
    local tree log
    tree=$(work_tree "$ref" "$variant") || return 1
    log=$LOG/11-cell-$ref-$variant-$cell.txt
    mkdir -p "$OUT/$ref-$variant-$cell"
    cell_command "$kernel_dir" "$arch" "$kernel_arch" "$cc" "$extra"
    (
        cd "$tree/ebpf_prog" || exit 1
        make clean
        printf 'ref      %s\nvariant  %s\ncell     %s\ncwd      %s\n' "$ref" "$variant" "$cell" "$PWD"
        printf 'command  %s\n' "${COMMAND[*]}"
        echo "----"
        LC_ALL=C "${COMMAND[@]}"
    ) > "$log" 2>&1
    local status=$? warnings errors bytes sha
    echo "exit $status" >> "$log"
    warnings=$(grep --count ': warning:' "$log")
    errors=$(grep --count ': error:' "$log")
    if [ -f "$tree/ebpf_prog/opensnitch-procs.o" ]; then
        cp "$tree/ebpf_prog/opensnitch-procs.o" "$OUT/$ref-$variant-$cell/opensnitch-procs.o"
        bytes=$(stat --format=%s "$tree/ebpf_prog/opensnitch-procs.o")
        sha=$(sha256sum "$tree/ebpf_prog/opensnitch-procs.o" | cut -d' ' -f1)
    else
        bytes=0
        sha=none
    fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
        "$ref" "$variant" "$cell" "$arch" "$kernel_arch" "$cc" "$status" "$warnings" "$errors" \
        "$bytes" "$sha" >> "$RESULTS"
    echo "[$ref $variant $cell] exit=$status warnings=$warnings errors=$errors procs_bytes=$bytes"
}

host_tree=$KERN/host/linux-6.0
for ref in v1.7.2 v1.8.0 master; do
    for variant in stock old-patch mended; do
        run_cell "$ref" "$variant" x86_64 "$host_tree" x86 "" "" ""
        run_cell "$ref" "$variant" x86_64-kver6.0 "$host_tree" x86 x86_64 "" "KERNEL_VER=6.0"
    done
done

for spec in "i386 x86 i686 clang --target=i686-linux-gnu" \
    "armv7l arm armv7l clang --target=arm-linux-gnueabihf" \
    "aarch64 arm64 aarch64 clang --target=aarch64-linux-gnu" \
    "loongarch64 loongarch loongarch64 clang --target=loongarch64-linux-gnu" \
    "riscv64 riscv riscv64 clang --target=riscv64-linux-gnu" \
    "s390x s390 s390x clang --target=s390x-linux-gnu"; do
    label=${spec%% *}
    rest=${spec#* }
    arch=${rest%% *}
    rest=${rest#* }
    kernel_arch=${rest%% *}
    cc=${rest#* }
    for ref in v1.7.2 v1.8.0 master; do
        for variant in stock old-patch mended; do
            run_cell "$ref" "$variant" "$label" "$KERN/a-$label/linux-6.0" "$arch" "$kernel_arch" "$cc" ""
        done
    done
done

echo "=== matrix done"
cat "$RESULTS"
