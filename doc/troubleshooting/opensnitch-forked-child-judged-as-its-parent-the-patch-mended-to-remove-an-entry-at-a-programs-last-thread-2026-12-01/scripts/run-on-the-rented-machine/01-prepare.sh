#!/bin/bash
# 01-prepare.sh: makes one fresh Ubuntu machine able to run every arm of this
# folder, and builds each arm's kernel program once.
#
# usage: 01-prepare.sh
#
# It expects this folder at /root/threadtable/current, and works under
# /root/threadtable.  It installs the packages, fetches the three upstream refs,
# builds the daemon once from the master commit (every arm runs that one daemon,
# so the kernel program is the only thing that differs between arms), builds the
# kernel program for each ref and each of the three variants, builds the probes,
# writes the daemon's rules and configuration, and keeps the daemon's own
# requirement check whole.
#
# Every work tree it makes gets a name nothing else uses, and no step deletes
# one: a second run of this script writes a second set beside the first.
#
# Nothing here depends on a password: the rented machine's root is the caller's.
set -uo pipefail
BASE=/root/threadtable
CURRENT=$BASE/current
LOG=$BASE/logs
OBJ=$BASE/objects
PROBE=$BASE/probe
RUN=$BASE/run
mkdir -p "$LOG" "$OBJ" "$PROBE/bin" "$PROBE/rules" "$BASE/scripts" "$BASE/refs" "$BASE/work" "$RUN"
exec > >(tee -a "$LOG/01-prepare.txt") 2>&1
echo "=== 01-prepare, $(date --iso-8601=seconds)"

# What: the machine this run is on.  No address and no machine label is kept
# here: the kernel version, the processor type and the tool versions are what a
# reader needs to compare with another machine.
{
    echo "kernel $(uname -r)"
    echo "processor $(uname -m)"
    echo "processors online $(nproc)"
    echo "memory $(awk '/MemTotal/ {print $2 " " $3}' /proc/meminfo)"
    echo "disk $(df --output=size --block-size=M / | tail -1)"
} > "$LOG/machine.txt"
cat "$LOG/machine.txt"

export DEBIAN_FRONTEND=noninteractive
apt-get update -y > "$LOG/apt-update.txt" 2>&1
echo "apt-get update status=$?"

# What: one package, tried three times.
# Why: the image's mirrors answered 503 and dropped connections on this run's
# first attempt (logs/apt-install.txt), and a package that needs a second or a
# third try is a slow mirror and not a missing package.  A package that is still
# missing is named in logs/toolchain.txt rather than stopping the run.
install_packages() {
    local tries=0
    while [ "$tries" -lt 3 ]; do
        apt-get install -y --no-install-recommends "$@" >> "$LOG/apt-install.txt" 2>&1
        local status=$?
        tries=$((tries + 1))
        if [ "$status" -eq 0 ]; then
            echo "apt-get install $* status=0 after $tries attempt(s)"
            return 0
        fi
        echo "apt-get install $* status=$status on attempt $tries"
        sleep 10
    done
    return 1
}
install_packages bpftool build-essential ca-certificates clang curl gcc git golang-go jq \
    libelf-dev libnetfilter-queue-dev linux-headers-"$(uname -r)" llvm make nftables \
    pkg-config protobuf-compiler python3 rsync wget bison flex libssl-dev bc kmod cpio \
    xz-utils tar dpkg-dev
# What: a cross compiler for every processor type the matrix's cells name.
# Why: a kernel tree is prepared for a processor type by that type's own
# compiler, and upstream's matrix is built on one x86_64 machine here.
for package in crossbuild-essential-i386 crossbuild-essential-arm64 crossbuild-essential-armhf \
    gcc-riscv64-linux-gnu gcc-s390x-linux-gnu gcc-loongarch64-linux-gnu; do
    install_packages "$package"
done

{
    clang --version | head -1
    llc --version | head -1
    gcc --version | head -1
    make --version | head -1
    go version
    bpftool version | head -1
    python3 --version
    for cross in i686-linux-gnu aarch64-linux-gnu arm-linux-gnueabihf riscv64-linux-gnu \
        s390x-linux-gnu loongarch64-linux-gnu; do
        printf '%s ' "$cross"
        "${cross}-gcc" --version 2>/dev/null | head -1 || echo "no cross compiler"
    done
} > "$LOG/toolchain.txt" 2>&1
cat "$LOG/toolchain.txt"

# What: the three upstream refs, each fetched on its own.
# Why: the two patches are written against two different copies of the file, and
# the matrix's cells build all three refs from their own trees.
fetch_ref() {
    local ref=$1 dir=$2 name log tries=0
    name=$(basename "$dir")
    log=$LOG/fetch-$name.txt
    if [ ! -d "$dir/.git" ]; then
        git init -q "$dir"
    fi
    while [ "$tries" -lt 3 ]; do
        git -C "$dir" fetch --depth 1 https://github.com/evilsocket/opensnitch.git "$ref" \
            >> "$log" 2>&1
        local status=$?
        tries=$((tries + 1))
        echo "fetch $ref status=$status on attempt $tries"
        if [ "$status" -eq 0 ]; then
            break
        fi
        sleep 10
    done
    git -C "$dir" checkout --force FETCH_HEAD >> "$log" 2>&1
    echo "checkout status=$?"
    git -C "$dir" rev-parse HEAD >> "$log" 2>&1
    cat "$log"
}
fetch_ref a1353848ba1b660320e90cefea782c3fba272c00 "$BASE/refs/master"
fetch_ref v1.8.0 "$BASE/refs/v1.8.0"
fetch_ref v1.7.2 "$BASE/refs/v1.7.2"
sha256sum "$BASE"/refs/*/ebpf_prog/opensnitch-procs.c | tee "$LOG/refs-source-sha256.txt"

# What: the daemon's own shipped configuration, where it reads it from, and the
# one setting this measurement changes.
# Why: the shipped setting ends every connection that is open when a daemon
# starts, and every arm starts one.
install -D -m644 "$BASE/refs/master/daemon/data/default-config.json" /etc/opensnitchd/default-config.json
install -D -m644 "$BASE/refs/master/daemon/data/network_aliases.json" /etc/opensnitchd/network_aliases.json
jq '.Internal.FlushConnsOnStart = false' /etc/opensnitchd/default-config.json > "$BASE/config.json"
jq '.Internal, .DefaultAction, .ProcMonitorMethod' "$BASE/config.json" | tee "$LOG/config-shown.txt"

# What: the daemon's protocol messages, then the daemon, once for every arm.
# Why: the arm that matters is the kernel program; one daemon binary for all of
# them is what makes the comparison a comparison of that program.
if [ ! -f "$BASE/refs/master/daemon/ui/protocol/ui.pb.go" ]; then
    ( cd "$BASE/refs/master/proto" && make ../daemon/ui/protocol/ui.pb.go ) > "$LOG/proto.txt" 2>&1
    echo "protocol messages status=$?"
fi
( cd "$BASE/refs/master/daemon" && go build -o opensnitchd . ) > "$LOG/daemon-build.txt" 2>&1
echo "daemon build status=$?"
install -m755 "$BASE/refs/master/daemon/opensnitchd" /usr/local/bin/opensnitchd
/usr/local/bin/opensnitchd -version | tee "$LOG/daemon-version.txt"
sha256sum /usr/local/bin/opensnitchd | tee "$LOG/daemon-sha256.txt"

# What: the daemon's own requirement check, kept whole.
/usr/local/bin/opensnitchd -check-requirements > "$LOG/check-requirements.txt" 2>&1
echo "check-requirements status=$?"

# What: one kernel-program object per ref and variant, built against the
# running kernel's headers exactly as the public reproduction's
# build-kernel-programs.sh builds them.
# Why: an arm installs the one object it measures, so the object's own SHA-256 is
# what tells a reader which program an arm ran.
build_object() {
    local tag=$1 variant=$2 patch=$3
    local dir=$BASE/work/$tag-$variant
    if [ -f "$OBJ/$tag-$variant/opensnitch-procs.o" ]; then
        echo "[object $tag $variant] already built, not built again"
        return 0
    fi
    cp -a "$BASE/refs/$tag" "$dir"
    ( cd "$dir" && git restore -- ebpf_prog/opensnitch-procs.c )
    if [ -n "$patch" ]; then
        ( cd "$dir" && git apply --verbose "$patch" ) > "$LOG/apply-$tag-$variant.txt" 2>&1
        echo "apply $patch to $tag status=$?"
    fi
    sha256sum "$dir/ebpf_prog/opensnitch-procs.c" >> "$LOG/arm-source-sha256.txt"
    local kv extra_flags="" kv_major kv_rest kv_minor
    kv=$(uname -r)
    kv_major=${kv%%.*}
    kv_rest=${kv#*.}
    kv_minor=${kv_rest%%.*}
    if [ "$kv_major" -gt 6 ] || { [ "$kv_major" -eq 6 ] && [ "$kv_minor" -ge 19 ]; }; then
        extra_flags="-Wno-microsoft-anon-tag -fms-extensions"
    fi
    (
        cd "$dir/ebpf_prog" || exit 1
        make clean
        LC_ALL=C make all "KERNEL_VER=$kv" "KERNEL_DIR=/lib/modules/$kv/build" \
            "KERNEL_HEADERS=/usr/src/linux-headers-$kv/" "EXTRA_FLAGS=$extra_flags"
    ) > "$LOG/build-$tag-$variant.txt" 2>&1
    local status=$? warnings errors
    warnings=$(grep --count ': warning:' "$LOG/build-$tag-$variant.txt")
    errors=$(grep --count ': error:' "$LOG/build-$tag-$variant.txt")
    mkdir -p "$OBJ/$tag-$variant"
    local sha=none
    if [ -f "$dir/ebpf_prog/opensnitch-procs.o" ]; then
        cp "$dir/ebpf_prog/opensnitch-procs.o" "$OBJ/$tag-$variant/opensnitch-procs.o"
        sha=$(sha256sum "$OBJ/$tag-$variant/opensnitch-procs.o" | cut -d' ' -f1)
    fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$tag" "$variant" "$status" "$warnings" "$errors" "$sha" \
        >> "$LOG/objects.tsv"
    echo "[object $tag $variant] exit=$status warnings=$warnings errors=$errors sha256=$sha"
}

printf 'ref\tvariant\texit\twarnings\terrors\tprocs_sha256\n' > "$LOG/objects.tsv"
PATCHES=$CURRENT/patches
for tag in master v1.8.0; do
    if [ "$tag" = master ]; then
        name=master-a1353848
    else
        name=$tag
    fi
    build_object "$tag" stock ""
    build_object "$tag" old-patch "$PATCHES/the-patch-as-it-stands/on-$name.patch"
    build_object "$tag" mended "$PATCHES/on-$name.patch"
done
cat "$LOG/objects.tsv"

# What: the probes of the four shapes, and the rules that make their
# connections' verdicts readable in the daemon's own log.
for source in a-thread-exits leader-exits execs-from-a-thread connects-once; do
    gcc -O1 -pthread -o "$PROBE/bin/$source" "$CURRENT/sources/$source.c" \
        >> "$LOG/probe-build.txt" 2>&1
    echo "gcc $source status=$?"
done
# What: one reject rule per probe program and one allow-all rule.
# Why: a rule whose operator is a list of four `process.path` tests matches only
# when all four hold, which no connection can, so each probe program gets a rule
# of its own.  The reject rules name the three programs a shape is judged as when
# the daemon stores its first image; the program a thread becomes when it calls
# execve has no reject rule, so a connection judged as that program is allowed by
# 20-allow-any and the probe's own errno says which of the two it met.
for rule in 10-a-thread-exits 11-leader-exits 12-execs-from-a-thread 20-allow-any; do
    install -m644 "$CURRENT/scripts/probe-rules/$rule.json" "$PROBE/rules/$rule.json"
done

{
    echo "=== every object this machine built"
    ls -l "$OBJ"/*/opensnitch-procs.o
    sha256sum "$OBJ"/*/opensnitch-procs.o
    echo "=== the patches each arm applied"
    sha256sum "$PATCHES"/*.patch "$PATCHES"/the-patch-as-it-stands/*.patch
    echo "=== the sources each probe was built from"
    sha256sum "$CURRENT"/sources/*.c
} > "$LOG/manifest.txt" 2>&1
cat "$LOG/manifest.txt"
echo "=== prepared"
