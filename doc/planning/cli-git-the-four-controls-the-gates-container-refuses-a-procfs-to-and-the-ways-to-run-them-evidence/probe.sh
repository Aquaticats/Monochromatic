#!/bin/sh
# What one rented machine answers about a procfs of a namespace of its own, outside a container and inside a container
# started with the gate's own bounds.
#
# Run as root on a machine, as `sh /home/ubuntu/probe.sh`. It installs the container engine the gate's preparation installs
# (`package/git-policy/cli/bin/native-rented-gate-prepare.ts`, `containerEngineLines`), starts one container with the
# gate's own bounds (`package/git-policy/cli/bin/native-gate-container-limits.ts`: 4 CPUs, 4 GiB, 1024 processes, disk
# weight 10, and `--security-opt apparmor=unconfined` from `bin/native-rented-gate-images.ts`), and runs `arms.sh` in
# both contexts.
set -u

echo '== the machine'
echo "os: $(. /etc/os-release && echo "$PRETTY_NAME")"
echo "kernel: $(uname --kernel-release)"
echo "user id: $(id -u)"
echo "cpus: $(nproc)"

echo '== the user namespace knobs this machine sets'
for knob in /proc/sys/kernel/apparmor_restrict_unprivileged_userns /proc/sys/kernel/unprivileged_userns_clone /proc/sys/user/max_user_namespaces /proc/sys/kernel/apparmor_restrict_unprivileged_profiles; do
  if test -r "$knob"; then
    echo "$knob=$(cat "$knob")"
  else
    echo "$knob=absent"
  fi
done

echo '== the container engine the gate preparation installs'
if test ! -x /usr/local/bin/podman; then
  echo 'installation=needed'
  mkdir --parents /opt/podman-static
  curl --fail --location --retry 2 --max-time 600 --output /root/podman-static.tar.gz \
    'https://github.com/mgoltzsche/podman-static/releases/download/v6.2.1/podman-linux-amd64.tar.gz'
  echo "download exit=$?"
  printf '%s  %s\n' 'e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f' /root/podman-static.tar.gz | sha256sum --check --strict -
  echo "digest exit=$?"
  tar --extract --gzip --file /root/podman-static.tar.gz --directory /opt/podman-static
  echo "extract exit=$?"
  cp --recursive --force /opt/podman-static/podman-linux-amd64/usr/. /usr/
  rm --force /root/podman-static.tar.gz
  if test ! -f /usr/share/containers/seccomp.json; then
    mkdir --parents /usr/share/containers
    cp --force /opt/podman-static/podman-linux-amd64/etc/containers/seccomp.json /usr/share/containers/seccomp.json
  fi
  for file in policy.json registries.conf storage.conf containers.conf; do
    if test ! -f "/etc/containers/$file"; then
      mkdir --parents /etc/containers
      cp --force "/opt/podman-static/podman-linux-amd64/etc/containers/$file" "/etc/containers/$file"
    fi
  done
else
  echo 'installation=already there'
fi
podman --version
crun --version

echo '== the arms on the machine own kernel, outside any container'
/bin/sh /home/ubuntu/arms.sh 'the machine own kernel, no container'

echo '== the image the container arms run in'
podman pull docker.io/library/debian:stable-slim
echo "pull exit=$?"
podman run --rm docker.io/library/debian:stable-slim /bin/sh -c 'cat /etc/os-release | head -2'

echo '== the arms inside a container of the gate own bounds'
podman run --rm --init --network=none \
  --memory=4g --cpus=4 --pids-limit=1024 \
  --blkio-weight=10 --cgroup-conf=io.weight=10 \
  --security-opt apparmor=unconfined \
  --volume /home/ubuntu/arms.sh:/home/ubuntu/arms.sh:ro \
  docker.io/library/debian:stable-slim /bin/sh /home/ubuntu/arms.sh 'a container of the gate own bounds'
echo "container exit=$?"

echo '== the same container with the engine own AppArmor profile on'
podman run --rm --init --network=none \
  --memory=4g --cpus=4 --pids-limit=1024 \
  --volume /home/ubuntu/arms.sh:/home/ubuntu/arms.sh:ro \
  docker.io/library/debian:stable-slim /bin/sh /home/ubuntu/arms.sh 'a container with the engine profile on'
echo "confined container exit=$?"

echo '== the kernel packages this machine own archive offers'
if command -v apt-cache > /dev/null 2>&1; then
  apt-get update --quiet > /dev/null 2>&1
  apt-cache policy linux-image-generic 2>&1 | head -8
  apt-cache search --names-only '^linux-image-[0-9]' 2>&1 | head -20
  apt-cache search --names-only 'linux-image-generic' 2>&1 | head -10
elif command -v dnf > /dev/null 2>&1; then
  dnf --quiet list --available 'kernel*' 2>&1 | head -20
fi
