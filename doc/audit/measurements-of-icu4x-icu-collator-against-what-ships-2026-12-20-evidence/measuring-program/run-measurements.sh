#!/bin/bash
set -euo pipefail
export LC_ALL=C.UTF-8

echo "=== environment ==="
uname -a
rustc --version
cargo --version
java -version 2>&1

echo "=== ICU4J version and Android shortcut ==="
java -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness version
java -Xmx1800m -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness info

echo "=== artifacts ==="
sha256sum /opt/icu4j/icu4j-79.1.jar
stat -c '%n %s' /opt/artifacts/*.so
sha256sum /opt/artifacts/*.so

echo "=== root data ==="
find /opt/root-data -maxdepth 1 -type f -printf '%f %s\n' | sort
python3 -c "import pathlib; p=pathlib.Path('/opt/root-data'); files=[f for f in p.iterdir() if f.is_file()]; print('ROOT_DATA files=%d bytes=%d' % (len(files), sum(f.stat().st_size for f in files)))"
python3 -c "import pathlib,re; p=pathlib.Path('/opt/root-data'); names=sorted(set(m for f in p.iterdir() if f.is_file() for m in re.findall(r'macro_rules ! __(impl_[a-z0-9_]+)', f.read_text()))); print('ROOT_DATA_MACROS count=%d names=%s' % (len(names), ','.join(names)))"

echo "=== resolved Rust dependency versions ==="
cargo tree --locked --offline --manifest-path /var/lib/rust-src/Cargo.toml -p harness --depth 2

echo "=== names and hard cases ==="
/opt/bin/harness-full generate-titles /tmp/titles.txt 1000 1000
wc --lines /tmp/titles.txt
sha256sum /tmp/titles.txt
/opt/bin/harness-full select-sample /tmp/titles.txt /tmp/titles-500.txt 500
wc --lines /tmp/titles-500.txt
sha256sum /tmp/titles-500.txt
/opt/bin/harness-full write-first /tmp/titles.txt /tmp/titles-100k.txt 100000
wc --lines /tmp/titles-100k.txt
sha256sum /tmp/titles-100k.txt
/opt/bin/harness-full extract-hard-cases /data/hard-cases-101.tsv /tmp/hard101.txt
wc --lines /tmp/hard101.txt
sha256sum /tmp/hard101.txt
cp /data/hard-cases-331.txt /tmp/hard331.txt
wc --lines /tmp/hard331.txt
sha256sum /tmp/hard331.txt

echo "=== timing ==="
for round in 1 2 3 4 5; do
  case $(( (round - 1) % 3 )) in
    0) arms="icu desktop android" ;;
    1) arms="desktop android icu" ;;
    2) arms="android icu desktop" ;;
  esac
  for arm in $arms; do
    case "$arm" in
      icu)
        /opt/bin/harness-full measure icu /tmp/titles.txt /tmp/titles-500.txt /tmp/titles-100k.txt "$round" 500 2
        ;;
      desktop)
        /opt/bin/harness-full measure desktop /tmp/titles.txt /tmp/titles-500.txt /tmp/titles-100k.txt "$round" 500 2
        ;;
      android)
        java -Xmx1800m -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness measure /tmp/titles.txt /tmp/titles-500.txt /tmp/titles-100k.txt "$round" 500 2
        ;;
      *)
        echo "unknown arm $arm" >&2
        exit 1
        ;;
    esac
  done
done

echo "=== order ==="
mkdir --parents /tmp/orders
for list in titles titles-500 titles-100k hard101 hard331; do
  echo "ORDER_LIST list=$list"
  /opt/bin/harness-full order icu /tmp/$list.txt /tmp/orders/$list-icu.idx
  /opt/bin/harness-full order desktop /tmp/$list.txt /tmp/orders/$list-desktop.idx
  java -Xmx1800m -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness order /tmp/$list.txt /tmp/orders/$list-android.idx
done
for list in titles hard101 hard331; do
  echo "ORDER_LIST_ROOT list=$list"
  /opt/bin/harness-root order icu-root /tmp/$list.txt /tmp/orders/$list-icu-root.idx
done
for list in hard101 hard331; do
  echo "ORDER_LIST_ICU4J list=$list"
  java -Xmx1800m -cp /opt/java:/opt/icu4j/icu4j-79.1.jar IcuHarness order-icu4j /tmp/$list.txt /tmp/orders/$list-icu4j.idx
done

echo "=== narrowing invariance ==="
for list in titles hard101 hard331; do
  /opt/bin/harness-full keyhash full /tmp/$list.txt
  /opt/bin/harness-root keyhash root /tmp/$list.txt
  /opt/bin/harness-full compare-orders icu-full icu-root /tmp/orders/$list-icu.idx /tmp/orders/$list-icu-root.idx
done

echo "=== pair counts ==="
for list in titles titles-500 titles-100k hard101 hard331; do
  echo "PAIR_COUNTS list=$list"
  /opt/bin/harness-full inversions icu desktop /tmp/orders/$list-icu.idx /tmp/orders/$list-desktop.idx
  /opt/bin/harness-full inversions icu android /tmp/orders/$list-icu.idx /tmp/orders/$list-android.idx
  /opt/bin/harness-full inversions desktop android /tmp/orders/$list-desktop.idx /tmp/orders/$list-android.idx
done
for list in hard101 hard331; do
  echo "PAIR_COUNTS_ICU4J list=$list"
  /opt/bin/harness-full inversions icu icu4j /tmp/orders/$list-icu.idx /tmp/orders/$list-icu4j.idx
  /opt/bin/harness-full inversions android icu4j /tmp/orders/$list-android.idx /tmp/orders/$list-icu4j.idx
done

echo "=== kinds of moving names ==="
for list in titles-500; do
  python3 /opt/analyze_pairs.py \
    --names /tmp/$list.txt \
    --list "$list" \
    --order icu=/tmp/orders/$list-icu.idx \
    --order desktop=/tmp/orders/$list-desktop.idx \
    --order android=/tmp/orders/$list-android.idx
done
for list in hard101 hard331; do
  python3 /opt/analyze_pairs.py \
    --names /tmp/$list.txt \
    --list "$list" \
    --order icu=/tmp/orders/$list-icu.idx \
    --order desktop=/tmp/orders/$list-desktop.idx \
    --order android=/tmp/orders/$list-android.idx \
    --order icu4j=/tmp/orders/$list-icu4j.idx
done

echo "=== done ==="
