#!/bin/bash
# Builds the OpenSnitch kernel program, stock and patched, in every cell of the matrix.
#
# The cells and where each comes from:
#   x86_64 (primary): .github/workflows/build_ebpf_modules.yml line 43 (runs-on ubuntu-22.04),
#     utils/packaging/build_modules.sh line 44 (ARCH=x86 when the environment names none),
#     ebpf_prog/Makefile line 20 (KERNEL_ARCH is uname -m).
#   the other processor types: the values ebpf_prog/Makefile lines 26 to 41 map and
#     utils/packaging/build_modules.sh lines 34 to 37 name.  Upstream's workflow never
#     sets ARCH, so these are deviation cells: same files, same flags, a target triple
#     and the target machine's own KERNEL_ARCH instead of a machine of that type.
#
# Every cell is one `make` in ebpf_prog, which builds all three programs
# (ebpf_prog/Makefile lines 81 to 85: SRC := $(wildcard *.c), all: $(BIN)).
set -o pipefail
XP=/home/ubuntu/xp
LOG=$XP/logs
OUT=$XP/out
RESULTS=$LOG/cells.tsv
mkdir -p "$OUT" "$XP/work"

printf 'tag\tvariant\tcell\tARCH\tKERNEL_ARCH\tCC\texit\twarnings\terrors\tprocs_bytes\tstripped_sha256_opensnitch\tstripped_sha256_procs\tstripped_sha256_dns\n' > "$RESULTS"

clean_objects() {
  rm -f opensnitch.o opensnitch-procs.o opensnitch-dns.o opensnitch.bc opensnitch-procs.bc opensnitch-dns.bc
}

run_cell() {
  tag=$1
  variant=$2
  cell=$3
  kernel_dir=$4
  arch=$5
  kernel_arch=$6
  cc=$7
  dir=$XP/work/$tag-$variant/ebpf_prog
  log=$LOG/cell-$tag-$variant-$cell.log
  cd "$dir" || exit 1
  clean_objects
  cmd=(make KERNEL_DIR="$kernel_dir" KERNEL_HEADERS="$kernel_dir")
  [ -n "$arch" ] && cmd+=("ARCH=$arch")
  [ -n "$kernel_arch" ] && cmd+=("KERNEL_ARCH=$kernel_arch")
  [ -n "$cc" ] && cmd+=("CC=$cc")
  {
    echo "tag      $tag"
    echo "variant  $variant"
    echo "cell     $cell"
    echo "cwd      $dir"
    printf 'command  %s\n' "${cmd[*]}"
    echo "----"
  } > "$log"
  LC_ALL=C "${cmd[@]}" >> "$log" 2>&1
  status=$?
  echo "exit $status" >> "$log"
  warnings=$(grep --count ': warning:' "$log")
  errors=$(grep --count ': error:' "$log")
  out=$OUT/$tag-$variant-$cell
  mkdir -p "$out/raw" "$out/stripped"
  for f in opensnitch.o opensnitch-procs.o opensnitch-dns.o; do
    [ -f "$f" ] && cp "$f" "$out/raw/$f"
  done
  for f in opensnitch.o opensnitch-procs.o opensnitch-dns.o; do
    [ -f "$out/raw/$f" ] && cp "$out/raw/$f" "$out/stripped/$f"
  done
  ( cd "$out/stripped" && for f in opensnitch.o opensnitch-procs.o opensnitch-dns.o; do [ -f "$f" ] && llvm-strip -g "$f"; done )
  cd "$dir" || exit 1
  if [ -f opensnitch-procs.o ]; then
    procs_bytes=$(stat --format=%s opensnitch-procs.o)
  else
    procs_bytes=0
  fi
  if [ -f "$out/stripped/opensnitch-procs.o" ]; then
    sha_procs=$(sha256sum "$out/stripped/opensnitch-procs.o" | cut -d' ' -f1)
  else
    sha_procs=none
  fi
  if [ -f "$out/stripped/opensnitch.o" ]; then
    sha_main=$(sha256sum "$out/stripped/opensnitch.o" | cut -d' ' -f1)
  else
    sha_main=none
  fi
  if [ -f "$out/stripped/opensnitch-dns.o" ]; then
    sha_dns=$(sha256sum "$out/stripped/opensnitch-dns.o" | cut -d' ' -f1)
  else
    sha_dns=none
  fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$tag" "$variant" "$cell" "${arch:--}" "${kernel_arch:--}" "${cc:--}" "$status" "$warnings" "$errors" \
    "$procs_bytes" "$sha_main" "$sha_procs" "$sha_dns" >> "$RESULTS"
  echo "[$tag $variant $cell] exit=$status warnings=$warnings errors=$errors procs_bytes=$procs_bytes"
}

# The work trees, one per tag and variant, copied from the fetched refs.
for tag in v1.7.2 v1.8.0 master; do
  for variant in stock patched; do
    cp -a "$XP/refs/$tag/." "$XP/work/$tag-$variant/"
  done
  echo "=== source hash $tag, head $(cat "$LOG/head-$tag.txt")"
  sha256sum "$XP/work/$tag-stock/ebpf_prog/opensnitch-procs.c" >> "$LOG/source-hashes.txt"
  ( cd "$XP/work/$tag-stock" && git apply --check --verbose /home/ubuntu/record.patch > "$LOG/applycheck-record-on-$tag.log" 2>&1; echo "record patch --check status=$?" >> "$LOG/applycheck-record-on-$tag.log" )
  ( cd "$XP/work/$tag-stock" && git apply --check --verbose /home/ubuntu/on-v1.8.0.patch > "$LOG/applycheck-v180-on-$tag.log" 2>&1; echo "v1.8.0 patch --check status=$?" >> "$LOG/applycheck-v180-on-$tag.log" )
  case "$tag" in
    master) patchfile=/home/ubuntu/record.patch ;;
    *)      patchfile=/home/ubuntu/on-v1.8.0.patch ;;
  esac
  ( cd "$XP/work/$tag-patched" && git apply --verbose "$patchfile" > "$LOG/apply-$tag.log" 2>&1; echo "apply status=$?" >> "$LOG/apply-$tag.log" )
  echo "patched with $patchfile" >> "$LOG/source-hashes.txt"
  sha256sum "$XP/work/$tag-patched/ebpf_prog/opensnitch-procs.c" >> "$LOG/source-hashes.txt"
done

host_tree=$XP/kern/host/linux-6.0

# The primary cell: what the workflow's runner does, on this image.
for tag in v1.7.2 v1.8.0 master; do
  for variant in stock patched; do
    run_cell "$tag" "$variant" x86_64 "$host_tree" x86 "" ""
    # A second arm: KERNEL_VER as ubuntu-22.04's own /lib/modules would answer
    # (below 6.19, so the Makefile's -Wno-microsoft-anon-tag -fms-extensions are not added).
    run_cell "$tag" "$variant" x86_64-kver6.0 "$host_tree" x86 x86_64 ""
  done
done

# The deviation cells, one processor type at a time.
for spec in "i386 x86 i686" "armv7l arm armv7l" "aarch64 arm64 aarch64" "loongarch64 loongarch loongarch64" "riscv64 riscv riscv64" "s390x s390 s390x"; do
  set -- $spec
  label=$1
  arch=$2
  kernel_arch=$3
  tree=$XP/kern/a-$label/linux-6.0
  case "$label" in
    i386)        cc="clang --target=i686-linux-gnu" ;;
    armv7l)      cc="clang --target=arm-linux-gnueabihf" ;;
    aarch64)     cc="clang --target=aarch64-linux-gnu" ;;
    loongarch64) cc="clang --target=loongarch64-linux-gnu" ;;
    riscv64)     cc="clang --target=riscv64-linux-gnu" ;;
    s390x)       cc="clang --target=s390x-linux-gnu" ;;
  esac
  for tag in v1.7.2 v1.8.0 master; do
    for variant in stock patched; do
      run_cell "$tag" "$variant" "$label" "$tree" "$arch" "$kernel_arch" "$cc"
    done
  done
done

echo "matrix done"
cat "$RESULTS"
