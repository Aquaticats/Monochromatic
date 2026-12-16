# A profile for polkitd, written for this rehearsal. The guest ships none of its own,
# so this stands in for the CachyOS profile at /etc/apparmor.d/polkitd: it grants the
# daemon what it needs to answer requests, and nothing that runs another program,
# except what /etc/apparmor.d/local/polkitd adds. The last line is the include the
# page's two lines are placed through.
#include <tunables/global>

profile polkitd /usr/lib/polkit-1/polkitd flags=(attach_disconnected,mediate_deleted) {
  # The daemon's own binary and the libraries it loads.
  /usr/lib/polkit-1/polkitd mr,
  /usr/lib/** mr,
  /usr/lib64/** mr,
  /lib/** mr,
  /lib64/** mr,
  /usr/share/polkit-1/** r,
  /usr/share/glib-2.0/** r,
  /usr/share/locale/** r,
  /usr/share/zoneinfo/** r,
  /etc/ld.so.cache r,
  /etc/ld.so.preload r,
  /etc/localtime r,
  /etc/machine-id r,
  /etc/passwd r,
  /etc/group r,
  /etc/nsswitch.conf r,
  /etc/hosts r,
  /etc/resolv.conf r,
  /etc/gai.conf r,
  /etc/polkit-1/** r,
  /run/systemd/users/** r,
  /run/systemd/userdb/ r,
  /run/systemd/userdb/** r,
  /run/systemd/sessions/** r,
  /run/systemd/seats/** r,
  /run/dbus/system_bus_socket rw,
  /run/polkit-1/** rw,
  /run/utmp r,
  /dev/null rw,
  /dev/urandom r,
  /proc/ r,
  /proc/*/stat r,
  /proc/*/status r,
  /proc/*/cmdline r,
  /proc/*/cgroup r,
  /proc/*/attr/current r,
  /proc/filesystems r,
  /proc/*/fdinfo/* r,
  /proc/sys/kernel/random/boot_id r,
  /run/systemd/notify w,
  /run/systemd/journal/dev-log w,
  /sys/fs/cgroup/ r,
  /sys/fs/cgroup/** r,

  # The bus polkitd serves: what this profile decides is which programs the daemon may
  # run, not which bus traffic it may carry, so the bus is granted whole.
  dbus,

  # systemd stops the daemon with a signal, and the daemon signals nothing else.
  signal (receive, send) peer=unconfined,
  signal (receive, send) peer=polkitd,

  network netlink raw,
  network unix stream,
  network unix dgram,

  include if exists <local/polkitd>
}
