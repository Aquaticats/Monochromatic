#!/bin/bash
# Second pass: the ARCH-only arm done right, the flag that stops clang 21, the
# preprocessor reading taken the same way for every cell, and sizes that do not
# carry the build path.
set -o pipefail
XP=/home/ubuntu/xp
LOG=$XP/logs
OUT=$XP/out

# The clang command line a cell log holds, without its trailing "-c <file>".
clang_flags() {
  grep --max-count=1 -- ' -c opensnitch-procs\.c$' "$1" | awk '{for (i=1; i<NF-1; i++) printf "%s ", $i}'
}

# 1. The preprocessor reading, re-taken: -E -P with the same flags the cell used.
printf 'tag\tvariant\tcell\tinserts_compiled\texec_key_uses\tpid_tgid_uses\n' > "$LOG/preprocessor.tsv"
for cell_log in "$LOG"/cell-*.log; do
  base=$(basename "$cell_log" .log)
  rest=${base#cell-}
  tag=${rest%%-*}
  rest=${rest#*-}
  variant=${rest%%-*}
  cell=${rest#*-}
  workdir=$XP/work/$tag-$variant/ebpf_prog
  cd "$workdir" || exit 1
  flags=$(clang_flags "$cell_log")
  if [ -z "$flags" ]; then
    printf '%s\t%s\t%s\tno-compile\t-\t-\n' "$tag" "$variant" "$cell" >> "$LOG/preprocessor.tsv"
    continue
  fi
  $flags -E -P opensnitch-procs.c > "$LOG/pp-$tag-$variant-$cell.i" 2> "$LOG/pp-$tag-$variant-$cell.err"
  inserts=$(grep --count 'bpf_map_update_elem(&execMap' "$LOG/pp-$tag-$variant-$cell.i" || true)
  keys=$(grep --count 'exec_key()' "$LOG/pp-$tag-$variant-$cell.i" || true)
  tgids=$(grep --count 'bpf_get_current_pid_tgid()' "$LOG/pp-$tag-$variant-$cell.i" || true)
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$tag" "$variant" "$cell" "$inserts" "$keys" "$tgids" >> "$LOG/preprocessor.tsv"
done

# 2. The ARCH-only arm: the way upstream's own script names a processor type, run on
#    a machine whose clang targets the host.  KERNEL_VER is 6.0, what the workflow's
#    runner's own /lib/modules answers, so the Makefile adds no 6.19 flags.
run_arch_only() {
  tag=$1
  variant=$2
  label=$3
  arch=$4
  tree=$5
  dir=$XP/work/$tag-$variant/ebpf_prog
  log=$LOG/cell-$tag-$variant-archonly-$label.log
  cd "$dir" || exit 1
  rm -f opensnitch.o opensnitch-procs.o opensnitch-dns.o opensnitch.bc opensnitch-procs.bc opensnitch-dns.bc
  {
    echo "tag      $tag"
    echo "variant  $variant"
    echo "cell     archonly-$label"
    echo "cwd      $dir"
    printf 'command  make KERNEL_VER=6.0 KERNEL_DIR=%s KERNEL_HEADERS=%s ARCH=%s\n' "$tree" "$tree" "$arch"
    echo "----"
  } > "$log"
  LC_ALL=C make KERNEL_VER=6.0 KERNEL_DIR="$tree" KERNEL_HEADERS="$tree" ARCH="$arch" >> "$log" 2>&1
  status=$?
  echo "exit $status" >> "$log"
  warnings=$(grep --count ': warning:' "$log" || true)
  errors=$(grep --count ': error:' "$log" || true)
  out=$OUT/$tag-$variant-archonly-$label
  mkdir -p "$out/raw" "$out/stripped"
  for f in opensnitch.o opensnitch-procs.o opensnitch-dns.o; do
    [ -f "$f" ] && cp "$f" "$out/raw/$f"
    [ -f "$out/raw/$f" ] && cp "$out/raw/$f" "$out/stripped/$f"
  done
  ( cd "$out/stripped" && for f in opensnitch.o opensnitch-procs.o opensnitch-dns.o; do [ -f "$f" ] && llvm-strip -g "$f"; done )
  if [ -f opensnitch-procs.o ]; then raw=$(stat --format=%s opensnitch-procs.o); else raw=0; fi
  if [ -f "$out/stripped/opensnitch-procs.o" ]; then
    stripped=$(stat --format=%s "$out/stripped/opensnitch-procs.o")
    sha=$(sha256sum "$out/stripped/opensnitch-procs.o" | cut -d' ' -f1)
  else
    stripped=0
    sha=none
  fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$tag" "$variant" "archonly-$label" "$arch" "$status" "$warnings" "$errors" "$raw" "$stripped" "$sha" >> "$LOG/cells-archonly.tsv"
  echo "[archonly $tag $variant $label] exit=$status warnings=$warnings errors=$errors raw=$raw stripped=$stripped"
}

printf 'tag\tvariant\tcell\tARCH\texit\twarnings\terrors\traw_bytes\tstripped_bytes\tstripped_sha256_procs\n' > "$LOG/cells-archonly.tsv"
for tag in v1.7.2 v1.8.0 master; do
  for variant in stock patched; do
    run_arch_only "$tag" "$variant" arm "$XP/kern/a-armv7l/linux-6.0" arm
    run_arch_only "$tag" "$variant" arm64 "$XP/kern/a-aarch64/linux-6.0" arm64
    run_arch_only "$tag" "$variant" x86 "$XP/kern/a-i386/linux-6.0" x86
  done
done

# The preprocessor reading for the ARCH-only cells: does a target macro appear?
printf 'tag\tvariant\tcell\tinserts_compiled\texec_key_uses\tpid_tgid_uses\n' > "$LOG/preprocessor-archonly.tsv"
for cell_log in "$LOG"/cell-*-archonly-*.log; do
  base=$(basename "$cell_log" .log)
  rest=${base#cell-}
  tag=${rest%%-*}
  rest=${rest#*-}
  variant=${rest%%-*}
  cell=${rest#*-}
  workdir=$XP/work/$tag-$variant/ebpf_prog
  cd "$workdir" || exit 1
  flags=$(clang_flags "$cell_log")
  $flags -E -P opensnitch-procs.c > "$LOG/pp-$tag-$variant-$cell.i" 2> "$LOG/pp-$tag-$variant-$cell.err"
  inserts=$(grep --count 'bpf_map_update_elem(&execMap' "$LOG/pp-$tag-$variant-$cell.i" || true)
  keys=$(grep --count 'exec_key()' "$LOG/pp-$tag-$variant-$cell.i" || true)
  tgids=$(grep --count 'bpf_get_current_pid_tgid()' "$LOG/pp-$tag-$variant-$cell.i" || true)
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$tag" "$variant" "$cell" "$inserts" "$keys" "$tgids" >> "$LOG/preprocessor-archonly.tsv"
done

# 3. Which of the two flags clang 21 refuses on an ARM target triple, one at a time.
for flag in "-fcf-protection=full" "-Wno-microsoft-anon-tag" "-fms-extensions"; do
  name=$(echo "$flag" | tr -d '=-' | tr ' ' '_')
  log=$LOG/flag-probe-$name.log
  cd "$XP/work/master-stock/ebpf_prog" || exit 1
  flags=$(clang_flags "$LOG/cell-master-stock-armv7l.log")
  eval "$flags $flag -E -P opensnitch-procs.c" > /dev/null 2> "$log"
  echo "flag $flag status=$?" >> "$log"
  grep --max-count=2 'error' "$log" | head -2
done

# 4. The stripped sizes and hashes of every cell, re-read from what each cell kept.
printf 'tag\tvariant\tcell\traw_bytes\tstripped_bytes\tstripped_sha256_opensnitch\tstripped_sha256_procs\tstripped_sha256_dns\n' > "$LOG/sizes.tsv"
for dir in "$OUT"/*/; do
  base=$(basename "$dir")
  raw=0
  [ -f "$dir/raw/opensnitch-procs.o" ] && raw=$(stat --format=%s "$dir/raw/opensnitch-procs.o")
  s_main=0
  s_procs=0
  s_dns=0
  sha_main=none
  sha_procs=none
  sha_dns=none
  [ -f "$dir/stripped/opensnitch.o" ] && s_main=$(stat --format=%s "$dir/stripped/opensnitch.o") && sha_main=$(sha256sum "$dir/stripped/opensnitch.o" | cut -d' ' -f1)
  [ -f "$dir/stripped/opensnitch-procs.o" ] && s_procs=$(stat --format=%s "$dir/stripped/opensnitch-procs.o") && sha_procs=$(sha256sum "$dir/stripped/opensnitch-procs.o" | cut -d' ' -f1)
  [ -f "$dir/stripped/opensnitch-dns.o" ] && s_dns=$(stat --format=%s "$dir/stripped/opensnitch-dns.o") && sha_dns=$(sha256sum "$dir/stripped/opensnitch-dns.o" | cut -d' ' -f1)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$base" "$raw" "$s_procs" "$sha_main" "$sha_procs" "$sha_dns" "$s_dns" >> "$LOG/sizes.tsv"
done

echo "second pass done"
