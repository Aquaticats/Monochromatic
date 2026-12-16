# A profile attached to the helper itself, whose read of a process's control group is
# denied and nothing else. The helper is the shipped text, unmodified: what changes is
# only what the kernel lets its read of /proc/<pid>/cgroup do, which is the fourth way the
# page's rule can be left without a verdict.
#include <tunables/global>

profile za-an-agent-run-asked-polkit /usr/local/libexec/an-agent-run-asked-polkit flags=(attach_disconnected) {
  #include <abstractions/base>

  /usr/local/libexec/an-agent-run-asked-polkit r,
  /{,usr/}bin/dash rix,
  /{,usr/}bin/sh rix,

  deny /proc/*/cgroup r,
}
