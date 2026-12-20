#!/bin/bash
set -euo pipefail
export LC_ALL=C.UTF-8

echo "=== environment ==="
uname -a
rustc --version
cargo --version
java -version 2>&1

echo "=== resolved Rust dependency versions ==="
cargo tree --locked --offline --manifest-path /var/lib/rust-src/Cargo.toml -p harness --depth 2

echo "=== artifacts ==="
sha256sum /opt/icu4j/icu4j-79.1.jar /opt/provenance/icu_collator-2.4.0.crate /opt/provenance/icu_collator-2.4.1.crate
stat -c '%n %s' /opt/artifacts/search_tie_key_with-x86_64-unknown-linux-gnu.so /opt/artifacts/search_tie_key_without-x86_64-unknown-linux-gnu.so /opt/artifacts/search_tie_key_with-aarch64-linux-android.so /opt/artifacts/search_tie_key_without-aarch64-linux-android.so
sha256sum /opt/artifacts/search_tie_key_with-x86_64-unknown-linux-gnu.so /opt/artifacts/search_tie_key_without-x86_64-unknown-linux-gnu.so /opt/artifacts/search_tie_key_with-aarch64-linux-android.so /opt/artifacts/search_tie_key_without-aarch64-linux-android.so

echo "=== ICU4J version ==="
java -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness version

echo "=== provenance 2.4.1 ==="
echo "archive-2.4.0-vcs-info:"
cat /opt/provenance/crate-2.4.0/icu_collator-2.4.0/.cargo_vcs_info.json
printf '\n'
echo "archive-2.4.1-vcs-info:"
cat /opt/provenance/crate-2.4.1/icu_collator-2.4.1/.cargo_vcs_info.json
printf '\n'
echo "compare-main-to-241:"
jq '{status:.status,ahead_by:.ahead_by,behind_by:.behind_by,total_commits:.total_commits}' /opt/provenance/compare-main-to-241.json
echo "compare-release24-to-241:"
jq '{status:.status,ahead_by:.ahead_by,behind_by:.behind_by,total_commits:.total_commits}' /opt/provenance/compare-release24-to-241.json
echo "commits-from-tag-to-241:"
jq -r '.commits[] | "\(.sha) \(.commit.committer.date) \(.commit.message | split("\n")[0])"' /opt/provenance/compare-240-to-241.json
echo "files-changed-from-tag-to-241:"
jq -r '.files[] | "\(.status) \(.filename) +\(.additions) -\(.deletions)"' /opt/provenance/compare-240-to-241.json
echo "crate-src-differing-files-240-vs-241:"
diff -rq /opt/provenance/crate-2.4.0/icu_collator-2.4.0/src /opt/provenance/crate-2.4.1/icu_collator-2.4.1/src || true
echo "crate-src-diff-lines-240-vs-241:"
diff -ru /opt/provenance/crate-2.4.0/icu_collator-2.4.0/src /opt/provenance/crate-2.4.1/icu_collator-2.4.1/src > /tmp/crate-diff.patch || true
wc --lines /tmp/crate-diff.patch
registry_dir="$(find /cargo/registry/src -maxdepth 2 -type d -name 'icu_collator-2.4.1' | head --lines=1)"
echo "registry-crate-dir=$registry_dir"
if diff -r /opt/provenance/crate-2.4.1/icu_collator-2.4.1/src "$registry_dir/src"; then
  echo "registry-src-matches-archive=yes"
else
  echo "registry-src-matches-archive=no"
fi

echo "=== names and hard cases ==="
/opt/bin/harness generate-names /tmp/names.txt 1000 1000
wc --lines /tmp/names.txt
sha256sum /tmp/names.txt
/opt/bin/harness extract-hard-cases /data/hard-cases.tsv /tmp/hard.txt
wc --lines /tmp/hard.txt
sha256sum /tmp/hard.txt

echo "=== concurrency ==="
/opt/bin/harness concurrency /tmp/names.txt

echo "=== timing ==="
for round in 1 2 3 4 5; do
  case $(( (round - 1) % 3 )) in
    0) arms="icu desktop icu4j" ;;
    1) arms="desktop icu4j icu" ;;
    2) arms="icu4j icu desktop" ;;
  esac
  for arm in $arms; do
    if [ "$arm" = "icu4j" ]; then
      java -Xmx1500m -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness measure "$arm" /tmp/names.txt "$round" 500 2
    else
      /opt/bin/harness measure "$arm" /tmp/names.txt "$round" 500 2
    fi
  done
done

echo "=== order ==="
/opt/bin/harness order icu /tmp/names.txt /tmp/names.icu.idx
/opt/bin/harness order desktop /tmp/names.txt /tmp/names.desktop.idx
java -Xmx1500m -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness order /tmp/names.txt /tmp/names.icu4j.idx
/opt/bin/harness order icu /tmp/hard.txt /tmp/hard.icu.idx
/opt/bin/harness order desktop /tmp/hard.txt /tmp/hard.desktop.idx
java -Xmx1500m -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness order /tmp/hard.txt /tmp/hard.icu4j.idx
/opt/bin/harness compare /tmp/names.txt /data/hard-cases.tsv /tmp/names.icu.idx /tmp/names.desktop.idx /tmp/names.icu4j.idx /tmp/hard.icu.idx /tmp/hard.desktop.idx /tmp/hard.icu4j.idx

echo "=== done ==="
