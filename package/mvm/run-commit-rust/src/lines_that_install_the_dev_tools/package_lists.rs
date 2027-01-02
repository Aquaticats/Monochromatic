//! What:
//!     The system package lists the dev-tools image recipe installs.
//! Why:
//!     The recipe script,
//!     the image digest and the manifest all name these
//!     lists,
//!     so they stand here once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-packages.ts
//! ```

/// What:
///     `DEV_TOOLS_PACKAGES` is a borrowed slice of string literals,
///     `&[&str]`,
///     whose items never change while the program runs.
///     The siblings a reader might expect are `Vec<String>`,
///     which would copy every name that is already a literal,
///     and `&[String]`,
///     which would need owned copies to borrow from.
/// Why:
///     The names are fixed at compile time and only ever read,
///     so a borrowed slice costs no allocation and cannot be changed.
///     Ubuntu packages the recipe installs:
///     the rented machine's packages,
///     the ZFS guest's packages,
///     the C compiler packages `run-commit` needs,
///     `ca-certificates`,
///     `curl` and `uidmap` for downloads,
///     TLS and
///     rootless Podman,
///     `zip` for the Android invented-library test tool's APK assembly,
///     and `bubblewrap`,
///     `catatonit`,
///     `dbus` and `sqlite3`,
///     which several crates' Rust tests start,
///     `dbus-user-session` and `libpam-systemd`,
///     which give a normal account a systemd user manager that `run-commit --as-normal-user` starts,
///     and `zstd` for the CachyOS image write script's decompression.
///     The apt `git-lfs` package stays out because the recipe installs its
///     pinned release and that package's post-install `git config --system`
///     fails inside a rootless Podman build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_PACKAGES: readonly string[] = ['acl', /* ... */];
/// ```
pub const DEV_TOOLS_PACKAGES: &[&str] = &[
    "acl",
    "apparmor-utils",
    "autoconf",
    "automake",
    "bash",
    "bc",
    "bison",
    "btrfs-progs",
    "bubblewrap",
    "build-essential",
    "ca-certificates",
    "catatonit",
    "cmake",
    "curl",
    "dash",
    "dbus",
    "dbus-user-session",
    "desktop-file-utils",
    "dwarves",
    "fish",
    "flex",
    "fontconfig",
    "fonts-dejavu-core",
    "g++",
    "gawk",
    "gcc",
    "git",
    "git-man",
    "kmod",
    "ksh",
    "libaio-dev",
    "libattr1-dev",
    "libblkid-dev",
    "libc6-dev",
    "libcurl4-openssl-dev",
    "libdrm-dev",
    "libegl-dev",
    "libegl-mesa0",
    "libegl1",
    "libelf-dev",
    "libexpat1-dev",
    "libfontconfig-dev",
    "libfontconfig1",
    "libfreetype6",
    "libgbm-dev",
    "libgbm1",
    "libgl1-mesa-dri",
    "libgles2",
    "libglib2.0-bin",
    "libglib2.0-dev",
    "libicu-dev",
    "libinput10",
    "libpam-systemd",
    "libseat-dev",
    "libsqlite3-dev",
    "libssl-dev",
    "libtirpc-dev",
    "libtool",
    "libudev-dev",
    "libvulkan1",
    "libwayland-dev",
    "libxkbcommon-dev",
    "libxkbcommon0",
    "libzstd-dev",
    "lsof",
    "make",
    "man-db",
    "nodejs",
    "openssh-client",
    "openssh-server",
    "pkg-config",
    "python3",
    "python3-packaging",
    "sqlite3",
    "strace",
    "uidmap",
    "unzip",
    "uuid-dev",
    "xz-utils",
    "zlib1g-dev",
    "zip",
    "zsh",
    "zstd",
];

/// What:
///     The borrowed slice naming the packages the recipe installs on CachyOS,
///     named as pacman names them.
///     `apparmor-utils` stays out:
///     only the Ubuntu guest of the ZFS suite loads AppArmor rules.
///     `build-essential` is `base-devel`,
///     `g++` is part of `gcc`,
///     `libc6-dev` is part of `glibc`,
///     `git-man` is part of `git`,
///     `libcurl4-openssl-dev` is part of `curl`,
///     `libelf-dev` is `libelf`,
///     `libicu-dev` is `icu`,
///     `openssh-server` is part of `openssh`,
///     `libblkid-dev` and `uuid-dev` are `util-linux-libs`,
///     `dwarves` is `pahole`,
///     `pkg-config` is `pkgconf`,
///     `python3` is `python`,
///     `uidmap` is `shadow`,
///     `xz-utils` is `xz`,
///     and `zlib` stays out because CachyOS ships `zlib-ng-compat` instead
///     (doc/troubleshooting/cachyos-image-package-and-tool-differences.md).
/// Why:
///     One list per system keeps the recipe script free of per-system names.
///     The names are literals that never change,
///     so a borrowed slice is the cheapest honest type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CACHYOS_PACKAGES: readonly string[] = ['acl', /* ... */];
/// ```
pub const DEV_TOOLS_CACHYOS_PACKAGES: &[&str] = &[
    "acl",
    "autoconf",
    "automake",
    "attr",
    "base-devel",
    "bash",
    "bc",
    "bison",
    "bubblewrap",
    "btrfs-progs",
    "ca-certificates",
    "catatonit",
    "cmake",
    "curl",
    "dash",
    "dbus",
    "desktop-file-utils",
    "expat",
    "fish",
    "flex",
    "fontconfig",
    "freetype2",
    "gawk",
    "glib2",
    "gcc",
    "git",
    "glibc",
    "icu",
    "kmod",
    "ksh",
    "libaio",
    "libdrm",
    "libelf",
    "libglvnd",
    "libinput",
    "libtool",
    "libtirpc",
    "libxkbcommon",
    "mesa",
    "lsof",
    "make",
    "man-db",
    "openssh",
    "openssl",
    "pahole",
    "pkgconf",
    "python",
    "python-packaging",
    "seatd",
    "shadow",
    "sqlite",
    "strace",
    "systemd-libs",
    "ttf-dejavu",
    "unzip",
    "util-linux-libs",
    "vulkan-icd-loader",
    "wayland",
    "xz",
    "zlib-ng-compat",
    "zip",
    "zsh",
    "zstd",
];

/// What:
///     The borrowed slice of Ubuntu packages that let Rust link a program for
///     Windows:
///     the MinGW linker and its runtime,
///     which the
///     `x86_64-pc-windows-gnu` target asks for at link time.
/// Why:
///     Only a machine whose need names the Windows target installs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_WINDOWS_TARGET_PACKAGES: readonly string[] = ['gcc-mingw-w64-x86-64'];
/// ```
pub const DEV_TOOLS_WINDOWS_TARGET_PACKAGES: &[&str] = &["gcc-mingw-w64-x86-64"];

/// What:
///     The same Windows linker tools named as pacman names them.
/// Why:
///     CachyOS install lines use the same words on every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES: readonly string[] = ['mingw-w64-gcc'];
/// ```
pub const DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES: &[&str] = &["mingw-w64-gcc"];

/// What:
///     The Ubuntu package that provides the Qt 6 QML runtime
///     (`/usr/lib/qt6/bin/qml`),
///     kept out of every image because one check
///     package wants it.
/// Why:
///     Only a machine whose need names `qml` installs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_QML_PACKAGES: readonly string[] = ['qml-qt6'];
/// ```
pub const DEV_TOOLS_QML_PACKAGES: &[&str] = &[
    "qml-qt6",
    "qml6-module-qtqml",
    "qml6-module-qtqml-models",
    "qml6-module-qtqml-workerscript",
    "qml6-module-qtquick",
    "qml6-module-qtquick-window",
];

/// What:
///     The same Qt 6 QML runtime named as pacman names it.
/// Why:
///     CachyOS install lines use the same words on every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CACHYOS_QML_PACKAGES: readonly string[] = ['qt6-declarative'];
/// ```
pub const DEV_TOOLS_CACHYOS_QML_PACKAGES: &[&str] = &["qt6-declarative"];

/// What:
///     The borrowed slice of Ubuntu packages that let an image start virtual
///     machines of its own:
///     QEMU,
///     UEFI firmware for its guests,
///     and what mvm's libvirt backend asks
///     a computer for (`virsh`,
///     `qemu-img`,
///     a session daemon,
///     `virtiofsd` for
///     the shared folder and `bsdtar` for the ReactOS image).
///     Only images whose machines can have `/dev/kvm` hold them.
/// Why:
///     The virtualization install lines read this list,
///     and no other code changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_VIRTUALIZATION_PACKAGES: readonly string[] = ['qemu-system-x86', /* ... */];
/// ```
pub const DEV_TOOLS_VIRTUALIZATION_PACKAGES: &[&str] = &[
    "libarchive-tools",
    "libvirt-clients",
    "libvirt-daemon",
    "libvirt-daemon-driver-qemu",
    "ovmf",
    "qemu-system-x86",
    "qemu-utils",
    "virtiofsd",
];

/// What:
///     The borrowed slice of the same virtualization tools named as pacman
///     names them:
///     `virsh` and the daemons are all part of `libvirt`,
///     `bsdtar` is part of `libarchive`,
///     and `qemu-base` brings `qemu-img`.
/// Why:
///     CachyOS install lines can then use the same words on every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES: readonly string[] = ['libvirt', /* ... */];
/// ```
pub const DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES: &[&str] = &[
    "edk2-ovmf",
    "libarchive",
    "libvirt",
    "qemu-base",
    "virtiofsd",
];

/// What:
///     Ubuntu packages that let a machine run the desktop,
///     font,
///     media and accessibility tests the check runners need,
///     as a borrowed slice of literals.
///     The siblings a reader might expect are an owned `Vec<String>`,
///     which would copy every literal,
///     and a single slice shared with CachyOS,
///     which would need different package names for that system.
/// Why:
///     Only a machine whose need names `desktop` installs them,
///     and the list is fixed at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_DESKTOP_PACKAGES: readonly string[] = ['at-spi2-core', /* ... */];
/// ```
pub const DEV_TOOLS_DESKTOP_PACKAGES: &[&str] = &[
    "at-spi2-core",
    "fcitx5",
    "fcitx5-chinese-addons",
    "ffmpeg",
    "fonts-noto-cjk",
    "fonts-noto-core",
    "fonts-noto-extra",
    "gettext",
    "gir1.2-gtk-4.0",
    "gtk-update-icon-cache",
    "imagemagick",
    "itstool",
    "kwin-wayland",
    "libatk-bridge2.0-dev",
    "libatspi2.0-dev",
    "libkf6config-bin",
    "mesa-vulkan-drivers",
    "meson",
    "orca",
    "pandoc",
    "python-gi-dev",
    "python3-gi",
    "qml-qt6",
    "qml6-module-qtquick-controls",
    "qml6-module-qtquick-templates",
    "qt6-wayland",
    "speech-dispatcher",
    "wireguard-tools",
    "wl-clipboard",
    "xdg-user-dirs",
    "zenity",
];

/// What:
///     The same desktop,
///     font,
///     media and accessibility tools as
///     {@link DEV_TOOLS_DESKTOP_PACKAGES},
///     named as pacman names them.
/// Why:
///     CachyOS bakes use the same `desktop` need with that system's package names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES: readonly string[] = ['at-spi2-core', /* ... */];
/// ```
pub const DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES: &[&str] = &[
    "at-spi2-core",
    "fcitx5",
    "fcitx5-chinese-addons",
    "ffmpeg",
    "gettext",
    "gtk-update-icon-cache",
    "gtk4",
    "imagemagick",
    "itstool",
    "kconfig",
    "kwin",
    "meson",
    "noto-fonts",
    "noto-fonts-cjk",
    "noto-fonts-extra",
    "orca",
    "pandoc-cli",
    "python-gobject",
    "qt6-declarative",
    "qt6-wayland",
    "speech-dispatcher",
    "vulkan-swrast",
    "wireguard-tools",
    "wl-clipboard",
    "xdg-user-dirs",
    "zenity",
];
