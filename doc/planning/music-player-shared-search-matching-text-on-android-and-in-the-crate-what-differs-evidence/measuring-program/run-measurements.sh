#!/bin/bash
set -euo pipefail
export LC_ALL=C.UTF-8

RUST_HARNESS=/opt/rust-harness/target/release/matching-text-harness
KOTLIN_CLASSES=/opt/kotlin-classes
KOTLIN_STDLIB=/opt/kotlinc/lib/kotlin-stdlib.jar
KOTLIN_MAIN=dev.monochromatic.musicplayer.core.KotlinHarnessKt

echo "=== environment ==="
uname -srm
rustc --version
cargo --version
java -version 2>&1
kotlinc -version 2>&1
python --version
cat /opt/rust-harness/Cargo.lock
echo "=== versions reported by the programs ==="
$RUST_HARNESS environment
java -cp "$KOTLIN_CLASSES:$KOTLIN_STDLIB" "$KOTLIN_MAIN" environment
echo "=== source and data hashes ==="
sha256sum \
  /opt/rust-harness/src/search_core_sources/non_spacing_mark.rs \
  /opt/rust-harness/src/search_core_sources/search_matcher.rs \
  /opt/rust-harness/src/search_core_sources/search_index_text.rs \
  /opt/rust-harness/src/scale_library_tests.rs \
  /opt/kotlin-harness/search_core_sources/SearchMatcher.kt \
  /opt/kotlin-harness/search_core_sources/SearchIndexText.kt \
  /opt/kotlin-harness/KotlinHarness.kt \
  /data/hard-cases.tsv \
  /data/hard-cases.txt \
  /data/probes.tsv

echo "=== names and hard cases ==="
mkdir --parents /tmp/work
$RUST_HARNESS generate-names /tmp/work/names.txt
python /opt/compare.py hash /tmp/work/names.txt
python /opt/compare.py extract-tsv /data/hard-cases.tsv /tmp/work/hard-tsv.txt
python /opt/compare.py hash /tmp/work/hard-tsv.txt
cp /data/hard-cases.txt /tmp/work/hard-txt.txt
python /opt/compare.py hash /tmp/work/hard-txt.txt

echo "=== normalization of the corpora ==="
$RUST_HARNESS normalize /tmp/work/names.txt /tmp/work/rust-names.txt
java -Xmx1500m -cp "$KOTLIN_CLASSES:$KOTLIN_STDLIB" "$KOTLIN_MAIN" normalize /tmp/work/names.txt /tmp/work/kotlin-names.txt
python /opt/compare.py corpus scale-generator /tmp/work/names.txt /tmp/work/kotlin-names.txt /tmp/work/rust-names.txt

$RUST_HARNESS normalize /tmp/work/hard-tsv.txt /tmp/work/rust-hard-tsv.txt
java -Xmx1500m -cp "$KOTLIN_CLASSES:$KOTLIN_STDLIB" "$KOTLIN_MAIN" normalize /tmp/work/hard-tsv.txt /tmp/work/kotlin-hard-tsv.txt
python /opt/compare.py corpus hard-cases-tsv /tmp/work/hard-tsv.txt /tmp/work/kotlin-hard-tsv.txt /tmp/work/rust-hard-tsv.txt

$RUST_HARNESS normalize /tmp/work/hard-txt.txt /tmp/work/rust-hard-txt.txt
java -Xmx1500m -cp "$KOTLIN_CLASSES:$KOTLIN_STDLIB" "$KOTLIN_MAIN" normalize /tmp/work/hard-txt.txt /tmp/work/kotlin-hard-txt.txt
python /opt/compare.py corpus hard-cases-txt /tmp/work/hard-txt.txt /tmp/work/kotlin-hard-txt.txt /tmp/work/rust-hard-txt.txt

echo "=== single-code-point sweep ==="
$RUST_HARNESS sweep /tmp/work/rust-sweep.txt
java -Xmx1500m -cp "$KOTLIN_CLASSES:$KOTLIN_STDLIB" "$KOTLIN_MAIN" sweep /tmp/work/kotlin-sweep.txt
python /opt/compare.py sweep /tmp/work/kotlin-sweep.txt /tmp/work/rust-sweep.txt

echo "=== probes ==="
if [ -f /data/probes.tsv ]; then
  while IFS=$'\t' read -r label name query; do
    [ -z "$label" ] && continue
    echo "PROBE label=$label name=$(printf '%s' "$name" | python -c 'import sys; sys.stdout.write(repr(sys.stdin.read()))') query=$(printf '%s' "$query" | python -c 'import sys; sys.stdout.write(repr(sys.stdin.read()))')"
    echo "PROBE_ANDROID_JVM label=$label"
    java -Xmx512m -cp "$KOTLIN_CLASSES:$KOTLIN_STDLIB" "$KOTLIN_MAIN" probe "$name" "$query"
    echo "PROBE_RUST label=$label"
    $RUST_HARNESS probe "$name" "$query"
  done < /data/probes.tsv
fi

echo "=== done ==="
