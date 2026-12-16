#!/bin/bash
# Third pass: the ARCH-only arm with its arguments in the right order, and the flag
# probe done as a real compile (a preprocessing run does not reach the option check).
set -o pipefail
XP=/home/ubuntu/xp
LOG=$XP/logs
OUT=$XP/out

clang_flags() {
  grep --max-count=1 -- ' -c opensnitch-procs\.c$' "$1" | awk '{for (i=1; i<NF-1; i++) printf "%s ", $i}'
}

run_arch_only() {
  tag=$1
  variant=$2
  label=$3
  tree=$4
  arch=$5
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

# The flag probe, as a compile: the ARM-target cells' flags, then one flag added.
base_flags=$(clang_flags "$LOG/cell-master-stock-armv7l.log")
cd "$XP/work/master-stock/ebpf_prog" || exit 1
for flag in "none" "-fcf-protection=full" "-Wno-microsoft-anon-tag" "-fms-extensions" "-mbranch-protection=standard"; do
  name=$(echo "$flag" | tr -d '=-' | tr ' ' '_')
  log=$LOG/flag-compile-$name.log
  if [ "$flag" = none ]; then
    eval "$base_flags -c opensnitch-procs.c" -o /dev/null > /dev/null 2> "$log"
  else
    eval "$base_flags $flag -c opensnitch-procs.c" -o /dev/null > /dev/null 2> "$log"
  fi
  echo "flag $flag status=$?" >> "$log"
  grep --max-count=2 'error' "$log" | head -2
done

echo "third pass done"
