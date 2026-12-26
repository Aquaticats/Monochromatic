/**
 The guest shell function that reads the kernel's or control group's count of
 processes killed for memory, shared by the `run` and `run-commit` wrappers.

 @module
 */

//region Shell

/**
 The shell function `mvm_metrics_memory_kills`, which reads `oom_kill` from the
 guest's control group `memory.events` where that file exists and offers the
 count, and otherwise reads `oom_kill` from `/proc/vmstat`.

 @returns shell lines defining the function

 @example
 ```ts
 const lines = memoryKillCountShellLines();
 ```
 */
export function memoryKillCountShellLines(): readonly string[] {
  return [
    'mvm_metrics_memory_kills() {',
    '  for mvm_cg in "$mvm_metrics_cgroup_dir" "$mvm_metrics_cgroup_root" "$mvm_metrics_cgroup_root/memory"; do',
    '    [ -n "$mvm_cg" ] || continue',
    '    if [ -r "$mvm_cg/memory.events" ]; then',
    '      while read -r mvm_cg_k mvm_cg_v; do',
    '        if [ "$mvm_cg_k" = "oom_kill" ]; then',
    String.raw`          case "$mvm_cg_v" in ''|*[!0-9]*) ;; *) printf '%s\n' "$mvm_cg_v"; return 0;; esac`,
    '        fi',
    '      done < "$mvm_cg/memory.events"',
    '    fi',
    '  done',
    '  if [ -r "$mvm_metrics_proc/vmstat" ]; then',
    '    while read -r mvm_cg_k mvm_cg_v; do',
    '      if [ "$mvm_cg_k" = "oom_kill" ]; then',
    String.raw`        case "$mvm_cg_v" in ''|*[!0-9]*) ;; *) printf '%s\n' "$mvm_cg_v"; return 0;; esac`,
    '      fi',
    '    done < "$mvm_metrics_proc/vmstat"',
    '  fi',
    '  return 1',
    '}',
  ];
}

//endregion Shell
