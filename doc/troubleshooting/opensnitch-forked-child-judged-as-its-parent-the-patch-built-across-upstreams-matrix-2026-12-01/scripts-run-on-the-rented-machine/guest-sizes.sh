#!/bin/bash
# The objects each cell kept, read into one table with named columns.
set -o pipefail
XP=/home/ubuntu/xp
OUT=$XP/out
LOG=$XP/logs
printf 'dir\traw_procs_bytes\tstripped_procs_bytes\tstripped_opensnitch_bytes\tstripped_dns_bytes\tsha_opensnitch\tsha_procs\tsha_dns\n' > "$LOG/sizes-fixed.tsv"
for dir in "$OUT"/*/; do
  base=$(basename "$dir")
  raw=0
  [ -f "$dir/raw/opensnitch-procs.o" ] && raw=$(stat --format=%s "$dir/raw/opensnitch-procs.o")
  sp=0
  so=0
  sd=0
  ho=none
  hp=none
  hd=none
  [ -f "$dir/stripped/opensnitch-procs.o" ] && sp=$(stat --format=%s "$dir/stripped/opensnitch-procs.o") && hp=$(sha256sum "$dir/stripped/opensnitch-procs.o" | cut -d' ' -f1)
  [ -f "$dir/stripped/opensnitch.o" ] && so=$(stat --format=%s "$dir/stripped/opensnitch.o") && ho=$(sha256sum "$dir/stripped/opensnitch.o" | cut -d' ' -f1)
  [ -f "$dir/stripped/opensnitch-dns.o" ] && sd=$(stat --format=%s "$dir/stripped/opensnitch-dns.o") && hd=$(sha256sum "$dir/stripped/opensnitch-dns.o" | cut -d' ' -f1)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$base" "$raw" "$sp" "$so" "$sd" "$ho" "$hp" "$hd" >> "$LOG/sizes-fixed.tsv"
done
echo "sizes read"
