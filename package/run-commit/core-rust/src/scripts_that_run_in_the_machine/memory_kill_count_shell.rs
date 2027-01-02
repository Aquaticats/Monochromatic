//! What:
//!     The guest shell function that reads the kernel's or control group's count of processes killed for memory.
//! Why:
//!     The `run` and `run-commit` wrappers share this reading of `oom_kill`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // guest-metrics-memory-kill-count-shell.ts
//! ```

/// What:
///     The shell function `mvm_metrics_memory_kills`.
/// Why:
///     It reads `oom_kill` from the control group's `memory.events` where that file exists,
///     and otherwise reads `oom_kill` from `/proc/vmstat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryKillCountShellLines(): readonly string[] {
///   return ['mvm_metrics_memory_kills() {', '  ...', '}'];
/// }
/// ```
pub(crate) fn memory_kill_count_shell_lines() -> Vec<String> {
    return vec![
        String::from("mvm_metrics_memory_kills() {"),
        String::from(
            "  for mvm_cg in \"$mvm_metrics_cgroup_dir\" \"$mvm_metrics_cgroup_root\" \"$mvm_metrics_cgroup_root/memory\"; do",
        ),
        String::from("    [ -n \"$mvm_cg\" ] || continue"),
        String::from("    if [ -r \"$mvm_cg/memory.events\" ]; then"),
        String::from("      while read -r mvm_cg_k mvm_cg_v; do"),
        String::from("        if [ \"$mvm_cg_k\" = \"oom_kill\" ]; then"),
        String::from(
            r#"          case "$mvm_cg_v" in ''|*[!0-9]*) ;; *) printf '%s\n' "$mvm_cg_v"; return 0;; esac"#,
        ),
        String::from("        fi"),
        String::from("      done < \"$mvm_cg/memory.events\""),
        String::from("    fi"),
        String::from("  done"),
        String::from("  if [ -r \"$mvm_metrics_proc/vmstat\" ]; then"),
        String::from("    while read -r mvm_cg_k mvm_cg_v; do"),
        String::from("      if [ \"$mvm_cg_k\" = \"oom_kill\" ]; then"),
        String::from(
            r#"        case "$mvm_cg_v" in ''|*[!0-9]*) ;; *) printf '%s\n' "$mvm_cg_v"; return 0;; esac"#,
        ),
        String::from("      fi"),
        String::from("    done < \"$mvm_metrics_proc/vmstat\""),
        String::from("  fi"),
        String::from("  return 1"),
        String::from("}"),
    ];
}
