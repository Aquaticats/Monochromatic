/**
 The system package lists the dev-tools image recipe installs, kept apart from
 the release pins so the command line's option definitions read them without
 loading the pinned releases.

 @module
 */

//region Packages

/**
 Ubuntu packages the recipe installs: the union of the rented machine's
 `RENTED_MACHINE_PACKAGES`, the ZFS guest's `UBUNTU_GUEST_PACKAGES`, the C
 compiler packages `run-commit` needs, `ca-certificates`, `curl` and
 `uidmap` for the downloads, TLS and rootless Podman, `zip` for the
 Android invented-library test tool's APK assembly, `bubblewrap`,
 `catatonit`, `dbus` and `sqlite3`, which several crates' Rust tests start,
 `cmake` for crates that build one in their build script,
 `libfontconfig-dev` for crates that ask `pkg-config` for fontconfig, the small
 graphics libraries and font every window test needs (`libdrm-dev`, Mesa's EGL
 and DRI libraries, `libgles2`, `libvulkan1`, `fonts-dejavu-core`), `libglib2.0-bin`
 for the desktop tools, `dbus-user-session` and `libpam-systemd`, which give
 a normal account a systemd user manager that `run-commit --as-normal-user`
 starts, and `zstd` for the CachyOS image write script's decompression. The apt `git-lfs` package
 stays out because the recipe installs its pinned release and that package's
 post-install `git config --system` fails inside a rootless Podman build.
 */
export const DEV_TOOLS_PACKAGES: readonly string[] = [
  'acl',
  'apparmor-utils',
  'autoconf',
  'automake',
  'bash',
  'bc',
  'bison',
  'btrfs-progs',
  'bubblewrap',
  'build-essential',
  'ca-certificates',
  'catatonit',
  'cmake',
  'curl',
  'dash',
  'dbus',
  'dbus-user-session',
  'desktop-file-utils',
  'dwarves',
  'fish',
  'flex',
  'fontconfig',
  'fonts-dejavu-core',
  'g++',
  'gawk',
  'gcc',
  'git',
  'git-man',
  'kmod',
  'ksh',
  'libaio-dev',
  'libattr1-dev',
  'libblkid-dev',
  'libc6-dev',
  'libcurl4-openssl-dev',
  'libdrm-dev',
  'libegl-dev',
  'libegl-mesa0',
  'libegl1',
  'libelf-dev',
  'libexpat1-dev',
  'libfontconfig-dev',
  'libfontconfig1',
  'libfreetype6',
  'libgbm-dev',
  'libgbm1',
  'libgl1-mesa-dri',
  'libgles2',
  'libglib2.0-bin',
  'libglib2.0-dev',
  'libicu-dev',
  'libinput10',
  'libpam-systemd',
  'libseat-dev',
  'libsqlite3-dev',
  'libssl-dev',
  'libtirpc-dev',
  'libtool',
  'libudev-dev',
  'libvulkan1',
  'libwayland-dev',
  'libxkbcommon-dev',
  'libxkbcommon0',
  'libzstd-dev',
  'lsof',
  'make',
  'man-db',
  'openssh-client',
  'openssh-server',
  'pkg-config',
  'python3',
  'python3-packaging',
  'sqlite3',
  'strace',
  'uidmap',
  'unzip',
  'uuid-dev',
  'xz-utils',
  'zlib1g-dev',
  'zip',
  'zsh',
  'zstd',
];

/**
 The packages the recipe installs on CachyOS, named as pacman names them.
 `apparmor-utils` stays out: only the Ubuntu guest of the ZFS suite loads AppArmor rules.
 `build-essential` is `base-devel`, `g++` is part of `gcc`, `libc6-dev` is
 part of `glibc`, `git-man` is part of `git`, `libcurl4-openssl-dev` is part
 of `curl`, `libelf-dev` is `libelf`, `libicu-dev` is `icu`, `openssh-server` is part of `openssh`,
 `libblkid-dev` and `uuid-dev` are `util-linux-libs`, `dwarves` is
 `pahole`, `pkg-config` is `pkgconf`, `python3` is `python`, `uidmap` is
 `shadow`, `xz-utils` is `xz`, and `zlib` stays out because CachyOS ships
 `zlib-ng-compat` in its place
 (doc/troubleshooting/cachyos-image-package-and-tool-differences.md).
 */
export const DEV_TOOLS_CACHYOS_PACKAGES: readonly string[] = [
  'acl',
  'autoconf',
  'automake',
  'attr',
  'base-devel',
  'bash',
  'bc',
  'bison',
  'bubblewrap',
  'btrfs-progs',
  'ca-certificates',
  'catatonit',
  'cmake',
  'curl',
  'dash',
  'dbus',
  'desktop-file-utils',
  'expat',
  'fish',
  'flex',
  'fontconfig',
  'freetype2',
  'gawk',
  'glib2',
  'gcc',
  'git',
  'glibc',
  'icu',
  'kmod',
  'ksh',
  'libaio',
  'libdrm',
  'libelf',
  'libglvnd',
  'libinput',
  'libseat',
  'libtool',
  'libtirpc',
  'libxkbcommon',
  'mesa',
  'lsof',
  'make',
  'man-db',
  'openssh',
  'openssl',
  'pahole',
  'pkgconf',
  'python',
  'python-packaging',
  'shadow',
  'sqlite',
  'strace',
  'systemd-libs',
  'ttf-dejavu',
  'unzip',
  'util-linux-libs',
  'vulkan-icd-loader',
  'wayland',
  'xz',
  'zlib-ng-compat',
  'zip',
  'zsh',
  'zstd',
];

/**
 Ubuntu packages that let Rust link a program for Windows: the MinGW linker
 and its runtime, which the `x86_64-pc-windows-gnu` target asks for at link
 time.
 */
export const DEV_TOOLS_WINDOWS_TARGET_PACKAGES: readonly string[] = [
  'gcc-mingw-w64-x86-64',
];

/**
 Ubuntu packages the `pinned-tools` need adds: `zstd`, which `tar --zstd` needs
 to unpack the conda bubblewrap archive the lock names. CachyOS's base package
 list already holds `zstd`.
 */
export const DEV_TOOLS_PINNED_TOOLS_PACKAGES: readonly string[] = [
  'zstd',
];

/**
 The same Windows linker tools as {@link DEV_TOOLS_WINDOWS_TARGET_PACKAGES},
 named as pacman names them.
 */
export const DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES: readonly string[] = [
  'mingw-w64-gcc',
];

/**
 Ubuntu packages that provide the Qt 6 QML runtime (`/usr/lib/qt6/bin/qml`),
 kept out of every image because one check package wants it.
 */
export const DEV_TOOLS_QML_PACKAGES: readonly string[] = [
  'qml-qt6',
  'qml6-module-qtqml',
  'qml6-module-qtqml-models',
  'qml6-module-qtqml-workerscript',
  'qml6-module-qtquick',
  'qml6-module-qtquick-window',
];

/**
 The same Qt 6 QML runtime as {@link DEV_TOOLS_QML_PACKAGES}, named as pacman
 names it.
 */
export const DEV_TOOLS_CACHYOS_QML_PACKAGES: readonly string[] = [
  'qt6-declarative',
];

/**
 Ubuntu packages that let an image start virtual machines of its own: QEMU, UEFI
 firmware for its guests, and what mvm's own libvirt backend asks a computer for
 (`virsh`, `qemu-img`, a session daemon, `virtiofsd` for the shared folder and
 `bsdtar` for the ReactOS image). Only images whose machines can have `/dev/kvm`
 hold them (`dev-tools-virtualization.ts`).
 */
export const DEV_TOOLS_VIRTUALIZATION_PACKAGES: readonly string[] = [
  'libarchive-tools',
  'libvirt-clients',
  'libvirt-daemon',
  'libvirt-daemon-driver-qemu',
  'ovmf',
  'qemu-system-x86',
  'qemu-utils',
  'virtiofsd',
];

/**
 The same tools as {@link DEV_TOOLS_VIRTUALIZATION_PACKAGES}, named as pacman
 names them: `virsh` and the daemons are all part of `libvirt`, `bsdtar` is
 part of `libarchive`, and `qemu-base` brings `qemu-img`.
 */
export const DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES: readonly string[] = [
  'edk2-ovmf',
  'libarchive',
  'libvirt',
  'qemu-base',
  'virtiofsd',
];

/**
 Ubuntu packages that let a machine run the desktop, font, media and
 accessibility tests the repository's check runners need. Kept out of every
 image because only some jobs need them.
 */
export const DEV_TOOLS_DESKTOP_PACKAGES: readonly string[] = [
  'at-spi2-core',
  'fcitx5',
  'fcitx5-chinese-addons',
  'ffmpeg',
  'fonts-noto-cjk',
  'fonts-noto-core',
  'fonts-noto-extra',
  'gettext',
  'gir1.2-gtk-4.0',
  'gtk-update-icon-cache',
  'imagemagick',
  'itstool',
  'kwin-wayland',
  'libatk-bridge2.0-dev',
  'libatspi2.0-dev',
  'libkf6config-bin',
  'mesa-vulkan-drivers',
  'meson',
  'orca',
  'pandoc',
  'python-gi-dev',
  'python3-gi',
  'qml6-module-qtquick-controls',
  'qml6-module-qtquick-templates',
  'qt6-wayland',
  'speech-dispatcher',
  'wireguard-tools',
  'wl-clipboard',
  'xdg-user-dirs',
  'zenity',
];

/**
 The same desktop, font, media and accessibility tools as
 {@link DEV_TOOLS_DESKTOP_PACKAGES}, named as pacman names them.
 */
export const DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES: readonly string[] = [
  'at-spi2-core',
  'fcitx5',
  'fcitx5-chinese-addons',
  'ffmpeg',
  'gettext',
  'gtk-update-icon-cache',
  'gtk4',
  'imagemagick',
  'itstool',
  'kconfig',
  'kwin',
  'meson',
  'noto-fonts',
  'noto-fonts-cjk',
  'noto-fonts-extra',
  'orca',
  'pandoc-cli',
  'python-gobject',
  'qt6-declarative',
  'qt6-wayland',
  'speech-dispatcher',
  'vulkan-swrast',
  'wireguard-tools',
  'wl-clipboard',
  'xdg-user-dirs',
  'zenity',
];

//endregion Packages
