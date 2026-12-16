#!/bin/bash
# Sets up the rented machine for the OpenSnitch kernel-program build matrix.
# Steps follow upstream's own files at a1353848ba1b660320e90cefea782c3fba272c00:
#   .github/workflows/build_ebpf_modules.yml  (the kernel version, the three tags, the runner)
#   utils/packaging/build_modules.sh          (the kernel sources, the prepare steps, the make line)
set -x
set -o pipefail

mkdir -p /root/xp/logs /root/xp/refs /root/xp/work /root/xp/out /root/xp/kern /root/xp/patches

# The three refs the workflow's matrix names: build_ebpf_modules.yml, `tag: ["v1.7.2", "v1.8.0", "master"]`.
cd /root/xp/refs || exit 1
for spec in v1.7.2:v1.7.2 v1.8.0:v1.8.0 a1353848ba1b660320e90cefea782c3fba272c00:master; do
  ref=${spec%%:*}
  dir=${spec##*:}
  git init -q "/root/xp/refs/$dir"
  git -C "/root/xp/refs/$dir" fetch -q --depth 1 https://github.com/evilsocket/opensnitch.git "$ref" 2>"/root/xp/logs/fetch-$dir.log"
  echo "fetch $ref status=$?" >> /root/xp/logs/fetch-$dir.log
  git -C "/root/xp/refs/$dir" checkout -q FETCH_HEAD 2>>"/root/xp/logs/fetch-$dir.log"
  git -C "/root/xp/refs/$dir" rev-parse HEAD > "/root/xp/logs/head-$dir.txt" 2>&1
done

cd /root/xp/kern || exit 1
# utils/packaging/build_modules.sh, line 23: kernel_sources="v${kernel_version}.tar.gz"
# line 30: wget -nv https://github.com/torvalds/linux/archive/${kernel_sources}
wget -q --show-progress https://github.com/torvalds/linux/archive/v6.0.tar.gz -O /root/xp/kern/v6.0.tar.gz > /root/xp/logs/kernel-wget.log 2>&1
echo "wget status=$?" >> /root/xp/logs/kernel-wget.log
sha256sum /root/xp/kern/v6.0.tar.gz > /root/xp/logs/kernel-tarball-sha256.txt

# The tree the workflow's own steps build (host ARCH), and a second tree for the
# per-processor-type deviation cells.
mkdir -p /root/xp/kern/host /root/xp/kern/other
tar -xf /root/xp/kern/v6.0.tar.gz -C /root/xp/kern/host
tar -xf /root/xp/kern/v6.0.tar.gz -C /root/xp/kern/other

# build_modules.sh, lines 36 to 42: prepare the kernel sources.
cd /root/xp/kern/host/linux-6.0 || exit 1
(yes "" | make oldconfig) > /root/xp/logs/kernel-oldconfig.log 2>&1
echo "oldconfig status=$?" >> /root/xp/logs/kernel-oldconfig.log
make prepare > /root/xp/logs/kernel-prepare.log 2>&1
echo "prepare status=$?" >> /root/xp/logs/kernel-prepare.log
make headers_install > /root/xp/logs/kernel-headers-install.log 2>&1
echo "headers_install status=$?" >> /root/xp/logs/kernel-headers-install.log

# What the build will report about itself.
{
  uname -a
  nproc
  clang --version
  llc --version
  make --version | head -1
  gcc --version | head -1
  flex --version
  bison --version | head -1
  git --version
  wget --version | head -1
} > /root/xp/logs/toolchain.txt 2>&1

echo "setup done"
