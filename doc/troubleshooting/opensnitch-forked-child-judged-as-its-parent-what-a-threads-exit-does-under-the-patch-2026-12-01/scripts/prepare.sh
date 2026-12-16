#!/usr/bin/env bash
# prepare.sh: makes a clean Ubuntu 26.04 machine able to run the thread-exit
# measurement, and builds the daemon once for both arms.
#
# usage: prepare.sh <folder holding this probe's files>
#
# It installs the packages, clones evilsocket/opensnitch at the commit under
# test, builds the daemon, writes the probe's rules and configuration, builds
# the probe, and runs the daemon's own requirement check into
# /root/threadexit/prepare/check-requirements.txt.
#
# Nothing here depends on a password: the machine's root is the caller's.
set -uo pipefail
src=${1:?usage: prepare.sh <folder holding the files of this probe>}
dir=/tmp/threadexit
tree=/root/os-stock
commit=a1353848ba1b660320e90cefea782c3fba272c00
mkdir -p "$dir/bin" "$dir/rules" "$dir/scripts" "$dir/prepare"
exec > >(tee "$dir/prepare/prepare.log") 2>&1

export DEBIAN_FRONTEND=noninteractive
apt-get update -y
apt-get install -y --no-install-recommends \
    bpftool build-essential ca-certificates clang curl gcc git golang-go jq \
    libelf-dev libnetfilter-queue-dev linux-headers-"$(uname -r)" llvm make \
    nftables pkg-config protobuf-compiler python3 rsync

# What: the two protoc plugins the daemon's protocol messages are generated with.
# Why: the release does not ship ui.pb.go generated, and the daemon does not
# build without it.
GOBIN=/usr/local/bin go install google.golang.org/protobuf/cmd/protoc-gen-go@v1.26.0
GOBIN=/usr/local/bin go install google.golang.org/grpc/cmd/protoc-gen-go-grpc@v1.1.0

# What: the source under test, at the commit the record's patch applies to.
if [ ! -d "$tree/.git" ]; then
    git clone --no-checkout https://github.com/evilsocket/opensnitch "$tree"
fi
git -C "$tree" fetch --depth 1 origin "$commit"
git -C "$tree" checkout --force "$commit"
git -C "$tree" rev-parse HEAD

# What: the daemon's own shipped configuration, where it reads it from.
install -D -m644 "$tree/daemon/data/default-config.json" /etc/opensnitchd/default-config.json
install -D -m644 "$tree/daemon/data/network_aliases.json" /etc/opensnitchd/network_aliases.json

# What: the daemon's protocol messages, then the daemon.
if [ ! -f "$tree/daemon/ui/protocol/ui.pb.go" ]; then
    ( cd "$tree/proto" && make ../daemon/ui/protocol/ui.pb.go ) || exit 2
fi
( cd "$tree/daemon" && go build -o opensnitchd . ) || exit 2
install -m755 "$tree/daemon/opensnitchd" /usr/local/bin/opensnitchd
/usr/local/bin/opensnitchd -version

# What: the daemon's own requirement check, kept whole.
/usr/local/bin/opensnitchd -check-requirements > "$dir/prepare/check-requirements.txt" 2>&1
echo "check-requirements exit $?"

# What: this folder's own files and the two scripts the arms need.
install -m755 "$src/measure.sh" "$dir/measure.sh"
install -m644 "$src/table-key.py" "$dir/table-key.py"
install -m644 "$src/a-thread-exits.c" "$dir/a-thread-exits.c"
install -m644 "$src/rules/10-reject-probe.json" "$dir/rules/10-reject-probe.json"
install -m644 "$src/rules/20-allow-any.json" "$dir/rules/20-allow-any.json"
install -m755 "$src/scripts/kernel-program.sh" "$dir/scripts/kernel-program.sh"
install -m755 "$src/scripts/build-kernel-programs.sh" "$dir/scripts/build-kernel-programs.sh"
install -m644 "$src/scripts/listener.py" "$dir/scripts/listener.py"

gcc -O1 -pthread -o "$dir/bin/a-thread-exits" "$dir/a-thread-exits.c"
"$dir/bin/a-thread-exits" 2>&1 | head -2 || true

# What: the shipped configuration with one setting changed.
# Why: an arm starts its own daemon, and the shipped setting ends connections
# that are open when one starts.
jq '.Internal.FlushConnsOnStart = false' /etc/opensnitchd/default-config.json > "$dir/config.json"
jq '.Internal, .DefaultAction, .ProcMonitorMethod' "$dir/config.json"

echo "=== prepared"
