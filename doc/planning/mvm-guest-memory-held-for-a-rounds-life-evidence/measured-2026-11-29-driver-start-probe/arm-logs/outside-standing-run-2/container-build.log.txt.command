systemd-run --user --scope --slice=agent-work.slice --expand-environment=no --quiet --property=MemoryMax=10G --property=CPUQuota=450% --property=TasksMax=4096 --property=IOWeight=1 --property=RuntimeMaxSec=3600 podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 --volume <round folder>/keep/logs/outside-standing-run-2:/src:ro --volume <round folder>/keep/logs/outside-standing-run-2/container-out:/out:rw localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 /bin/sh -c set -eu
export PATH=/root/.cargo/bin:$PATH
echo "cargo=$(cargo --version)"
mkdir --parents /opt/git-policy-cli-start-probe
tar --extract --gzip --file /src/subject.tar.gz --directory /opt/git-policy-cli-start-probe
cd /opt/git-policy-cli-start-probe/package/git-policy/cli
echo "build-started-0 $(date --iso-8601=seconds)"
cargo zigbuild --release --locked --features test-only-switches --bins --jobs 4 --target x86_64-unknown-linux-gnu.2.39
echo "build-ended-0 $(date --iso-8601=seconds)"
echo "build-started-1 $(date --iso-8601=seconds)"
cargo zigbuild --release --locked --bin monochromatic-git-policy-cli --features test-only-switches,start-probe-raised-deadline --target-dir target/raised-deadline --jobs 4 --target x86_64-unknown-linux-gnu.2.39
echo "build-ended-1 $(date --iso-8601=seconds)"
mkdir --parents /out
cp target/x86_64-unknown-linux-gnu/release/monochromatic-git-policy-cli /out/monochromatic-git-policy-cli-release
cp target/raised-deadline/x86_64-unknown-linux-gnu/release/monochromatic-git-policy-cli /out/monochromatic-git-policy-cli-raised
echo "== the artifacts"
sha256sum /out/monochromatic-git-policy-cli-release /out/monochromatic-git-policy-cli-raised
stat --format="%s %n" /out/monochromatic-git-policy-cli-release /out/monochromatic-git-policy-cli-raised
echo "== the glibc floor each needs"
readelf --version-info /out/monochromatic-git-policy-cli-release | grep --only-matching --extended-regexp "GLIBC_[0-9.]+" | sort --version-sort | tail --lines=1
readelf --version-info /out/monochromatic-git-policy-cli-raised | grep --only-matching --extended-regexp "GLIBC_[0-9.]+" | sort --version-sort | tail --lines=1
echo "== the paths the release binary bakes"
echo "crate-path-hits $(grep --text --only-matching --fixed-strings /opt/git-policy-cli-start-probe /out/monochromatic-git-policy-cli-release | wc --lines)"
echo "host-path-hits $(grep --text --only-matching --fixed-strings <checkout> /out/monochromatic-git-policy-cli-release | wc --lines)"
echo "container-build-finished $(date --iso-8601=seconds)"
echo "== the container's own memory peak"
sed "s/^/memory-peak-bytes /" /sys/fs/cgroup/memory.peak
