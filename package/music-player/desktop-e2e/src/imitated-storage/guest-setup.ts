/**
 The commands that make a fresh Ubuntu guest ready, as one shell script.

 @packageDocumentation
 */

/**
 Packages the guest needs.
 */
const PACKAGES: readonly string[] = [
  'linux-modules-extra-$(uname -r)',
  'pipewire',
  'pipewire-bin',
  'pipewire-pulse',
  'pulseaudio-utils',
  'wireplumber',
  'strace',
  'exfatprogs',
  'nbd-client',
  'nfs-kernel-server',
  'nfs-common',
  'samba',
  'cifs-utils',
  'iproute2',
  'libgl1-mesa-dri',
  'libegl1',
  'libegl-mesa0',
  'libwayland-client0',
  'libwayland-server0',
  'libwayland-egl1',
  'libwayland-cursor0',
  'libxkbcommon0',
  'libfontconfig1',
  'libfreetype6',
  'fonts-dejavu-core',
  'dbus',
];

/**
 Writes a wrapper that starts a program built on the host with the host's C library, which is newer than the guest's.

 @param program - path the wrapper gets; the program lies beside it with `.bin` appended
 
 @param libraries - folders searched for shared libraries
 
 @returns the shell line

 @example
 ```ts
 hostLibraryWrapper({ program: '/opt/mp/app', libraries: '/opt/mp/lib', },);
 ```
 */
function hostLibraryWrapper(
  {
    program,
    libraries,
  }: {
    readonly program: string;
    readonly libraries: string
  },
): string {
  return `printf '#!/bin/sh\\nexec /opt/mp/lib/ld-linux-x86-64.so.2 --library-path ${libraries} `
    + `${program}.bin "$@"\\n' > ${program}; chmod +x ${program} ${program}.bin`;
}

/**
 The setup script. It expects the host's files in `/mnt/shared`.
 */
export const GUEST_SETUP: string = [
  'set -e',
  'export DEBIAN_FRONTEND=noninteractive',
  'apt-get update >/root/apt.log 2>&1',
  `apt-get install -y ${PACKAGES.join(' ',)} >>/root/apt.log 2>&1`,
  'modprobe nbd; modprobe exfat; modprobe sch_netem; modprobe nfsd',
  'mkdir -p /opt/mp/src /opt/mp/nodelib /run/mp; chmod 700 /run/mp',
  'cd /mnt/shared; tar -xf libraries.tar -C /opt/mp; tar -xf sources.tar -C /opt/mp/src',
  'chmod +x /opt/mp/lib/ld-linux-x86-64.so.2',
  'cp music-player /opt/mp/app.bin; cp rclone /opt/mp/rclone.bin; cp node /opt/mp/node.bin',
  'cp monochromatic-nested-wayland-session /opt/mp/compositor; chmod +x /opt/mp/compositor',
  hostLibraryWrapper({
    program: '/opt/mp/app',
    libraries: '/opt/mp/lib:/lib/x86_64-linux-gnu',
  },),
  hostLibraryWrapper({
    program: '/opt/mp/rclone',
    libraries: '/opt/mp/lib:/lib/x86_64-linux-gnu',
  },),
  hostLibraryWrapper({
    program: '/opt/mp/node',
    libraries: '/opt/mp/nodelib:/opt/mp/lib',
  },),
  'export XDG_RUNTIME_DIR=/run/mp DBUS_SESSION_BUS_ADDRESS=unix:path=/run/mp/bus',
  'dbus-daemon --session --address=$DBUS_SESSION_BUS_ADDRESS --fork',
  'for p in pipewire wireplumber pipewire-pulse; do setsid $p </dev/null >/run/mp/$p.log 2>&1 & sleep 1; done',
  'pactl load-module module-null-sink sink_name=mpsink >/dev/null',
  '',
].join('\n',);
