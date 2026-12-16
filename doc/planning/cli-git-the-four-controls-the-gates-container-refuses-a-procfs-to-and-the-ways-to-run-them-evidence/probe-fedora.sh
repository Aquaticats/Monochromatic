#!/bin/sh
# What one Fedora machine answers about a procfs of a namespace of the process's own.
#
# Run as root on a Fedora guest with the gate's container engine installed and `arms2.sh` in the root's home.
set -u
exec 2>&1

echo "os: $(. /etc/os-release && echo "$PRETTY_NAME")"
echo "kernel: $(uname --kernel-release)"
for knob in /proc/sys/kernel/apparmor_restrict_unprivileged_userns /proc/sys/kernel/unprivileged_userns_clone /proc/sys/user/max_user_namespaces; do
  if test -r "$knob"; then echo "knob $knob=$(cat "$knob")"; else echo "knob $knob=absent"; fi
done
podman --version

echo
echo '################ the arms on the machine own kernel, outside any container'
/bin/sh /home/fedora/arms2.sh 'the machine own kernel, no container'

BOUNDS='--init --network=none --memory=4g --cpus=4 --pids-limit=1024 --blkio-weight=10 --cgroup-conf=io.weight=10'

echo
echo '################ N1: gate bounds, apparmor=unconfined, nothing unmasked'
# shellcheck disable=SC2086
podman run --rm $BOUNDS \
  --security-opt apparmor=unconfined \
  --security-opt label=disable \
  --volume /home/fedora/arms2.sh:/home/fedora/arms2.sh:ro \
  docker.io/library/debian:stable-slim /bin/sh /home/fedora/arms2.sh 'a container of the gate bounds, nothing unmasked'
echo "################ N1 container exit=$?"

echo
echo '################ N2: gate bounds, apparmor=unconfined, unmask=ALL'
# shellcheck disable=SC2086
podman run --rm $BOUNDS \
  --security-opt apparmor=unconfined \
  --security-opt label=disable \
  --security-opt unmask=ALL \
  --volume /home/fedora/arms2.sh:/home/fedora/arms2.sh:ro \
  docker.io/library/debian:stable-slim /bin/sh /home/fedora/arms2.sh 'a container of the gate bounds, unmask=ALL'
echo "################ N2 container exit=$?"

echo
echo '################ N3: no bounds at all, nothing unmasked'
podman run --rm \
  --security-opt apparmor=unconfined \
  --security-opt label=disable \
  --volume /home/fedora/arms2.sh:/home/fedora/arms2.sh:ro \
  docker.io/library/debian:stable-slim /bin/sh /home/fedora/arms2.sh 'a container with no bounds'
echo "################ N3 container exit=$?"
