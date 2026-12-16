#!/bin/sh
echo 1796032518052 > <round folder>/keep/logs/outside-standing-run1/container-out/slot-held.txt
exec /usr/bin/podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 --volume <round folder>/keep/logs/outside-standing-run1/container-input:/srv/snapshot:ro --volume <round folder>/keep/logs/outside-standing-run1/container-out:/srv/out:rw localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 /bin/sh -s <<'CONTAINER_SCRIPT'
set -eu
echo "== the image and its glibc"
. /etc/os-release
echo "image=$PRETTY_NAME"
ldd --version | head --lines=1
echo "== the tools the image carries"
export PATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
echo "zig=$(zig version)"
echo "rustc=$(rustc --version)"
echo "cargo=$(cargo --version)"
echo "== the snapshot at the crate path"
rm --recursive --force /opt/step21-arms
mkdir --parents /opt/step21-arms
tar --extract --gzip --file /srv/snapshot/subject.tar.gz --directory /opt/step21-arms
cd /opt/step21-arms/package/git-policy/cli
echo "build-started $(date --iso-8601=seconds)"
status=0
cargo zigbuild --release --tests --locked --jobs 2 --target x86_64-unknown-linux-gnu.2.39 --message-format=json-render-diagnostics > /srv/out/build-messages.jsonl 2> /srv/out/build.log || status=$?
echo "build-ended $(date --iso-8601=seconds)"
tail --lines=40 /srv/out/build.log
echo "cargo-status=$status"
echo "== the executables cargo made"
jq --raw-output 'select(.reason=="compiler-artifact") | .executable // empty' /srv/out/build-messages.jsonl | sort --unique > /srv/out/executables.txt
cat /srv/out/executables.txt
echo "== what each artifact is"
while read -r artifact; do
  printf '%s size=%s sha256=%s floor=%s\n' "$artifact" "$(stat --format=%s "$artifact")" "$(sha256sum "$artifact" | cut --delimiter=' ' --fields=1)" "$(readelf --version-info "$artifact" | grep --only-matching --extended-regexp 'GLIBC_[0-9.]+' | sort --version-sort | tail --lines=1)"
done < /srv/out/executables.txt
echo "== the artifacts tarball, at their paths under the crate root"
cd /opt/step21-arms
sed 's|^/opt/step21-arms/||' /srv/out/executables.txt > /srv/out/relative.txt
tar --create --gzip --file /srv/out/artifacts.tar.gz --files-from /srv/out/relative.txt
echo "artifacts-bytes=$(stat --format=%s /srv/out/artifacts.tar.gz)"
echo "== the container own memory peak and events"
echo "container-peak-bytes=$(cat /sys/fs/cgroup/memory.peak)"
echo "container-memory-events"
cat /sys/fs/cgroup/memory.events
echo "container-build-finished $(date --iso-8601=seconds)"
test "$status" = 0
CONTAINER_SCRIPT
