//! What:
//!     The shell lines that stop the sampler and write the metrics file after the command.
//! Why:
//!     The wrapper publishes one metrics file and removes its working files without installing a program in the guest.
//!
//! In TS you'''d write (pseudocode):
//! ```ts
//! // guest-metrics-shell.ts, metricsShellEpilogue
//! ```

/// What:
///     The shell lines that stop the sampler and write the metrics file,
///     once the caller's command returned.
/// Why:
///     The wrapper publishes one metrics file and removes its working files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metricsShellEpilogue(innerStatus: string): readonly string[] { ... }
/// ```
pub(crate) fn metrics_shell_epilogue(inner_status: &str) -> Vec<String> {
    return vec![
        String::from("if [ -n \"$mvm_sampler_pid\" ]; then"),
        String::from("  kill -TERM \"$mvm_sampler_pid\" 2>/dev/null || true"),
        String::from("  wait \"$mvm_sampler_pid\" 2>/dev/null || true"),
        String::from("  mvm_sampler_pid=\"\""),
        String::from("fi"),
        String::from("mvm_metrics_start_uptime=${mvm_metrics_start_uptime:-0.00}"),
        format!("mvm_metrics_status={inner_status}"),
        String::from("mvm_metrics_end_uptime=$(mvm_metrics_uptime)"),
        String::from("mvm_metrics_mark_uptime=\"\""),
        String::from(r#"if [ -r "$mvm_metrics_mark_file" ]; then"#),
        String::from(
            r#"  read -r mvm_metrics_mark_uptime 2>/dev/null < "$mvm_metrics_mark_file" || true"#,
        ),
        String::from("fi"),
        String::from("mvm_metrics_command_end_uptime=\"\""),
        String::from(r#"if [ -r "$mvm_metrics_command_end_file" ]; then"#),
        String::from(
            r#"  read -r mvm_metrics_command_end_uptime 2>/dev/null < "$mvm_metrics_command_end_file" || true"#,
        ),
        String::from("fi"),
        String::from("mvm_metrics_sync_end_uptime=\"\""),
        String::from(r#"if [ -r "$mvm_metrics_sync_end_file" ]; then"#),
        String::from(
            r#"  read -r mvm_metrics_sync_end_uptime 2>/dev/null < "$mvm_metrics_sync_end_file" || true"#,
        ),
        String::from("fi"),
        String::from("mvm_metrics_checkout_uptime=\"\""),
        String::from(r#"if [ -r "$mvm_metrics_checkout_file" ]; then"#),
        String::from(
            r#"  read -r mvm_metrics_checkout_uptime 2>/dev/null < "$mvm_metrics_checkout_file" || true"#,
        ),
        String::from("fi"),
        String::from("mvm_metrics_read_cpu"),
        String::from("mvm_metrics_busy_end=$mvm_cpu_busy"),
        String::from("mvm_metrics_total_end=$mvm_cpu_total"),
        String::from("mvm_metrics_usec_end=$(mvm_metrics_cpu_usec || true)"),
        String::from("mvm_metrics_read_peak_file"),
        String::from("mvm_metrics_peak_cpu=$mvm_peak_cpu_file"),
        String::from("mvm_metrics_peak_mem=$mvm_peak_mem_file"),
        String::from("mvm_metrics_mem_peak=$(mvm_metrics_mem_peak)"),
        String::from("mvm_metrics_mem_now=$(mvm_metrics_mem_current)"),
        String::from("mvm_metrics_oom_at_end=$(mvm_metrics_memory_kills || true)"),
        String::from(
            "if [ \"$mvm_metrics_mem_peak\" -gt \"$mvm_metrics_peak_mem\" ]; then mvm_metrics_peak_mem=$mvm_metrics_mem_peak; fi",
        ),
        String::from(
            "if [ \"$mvm_metrics_mem_now\" -gt \"$mvm_metrics_peak_mem\" ]; then mvm_metrics_peak_mem=$mvm_metrics_mem_now; fi",
        ),
        String::from(
            "mvm_metrics_delta_total=$(( mvm_metrics_total_end - mvm_metrics_total_start ))",
        ),
        String::from("mvm_metrics_delta_busy=$(( mvm_metrics_busy_end - mvm_metrics_busy_start ))"),
        String::from("if [ \"$mvm_metrics_delta_total\" -gt 0 ]; then"),
        String::from(
            "  mvm_metrics_overall=$(( mvm_metrics_delta_busy * mvm_metrics_cpus * 100 / mvm_metrics_delta_total ))",
        ),
        String::from(
            "  if [ \"$mvm_metrics_overall\" -gt \"$mvm_metrics_peak_cpu\" ]; then mvm_metrics_peak_cpu=$mvm_metrics_overall; fi",
        ),
        String::from("fi"),
        String::from("{"),
        String::from(r#"  printf 'version=1\n'"#),
        String::from(r#"  printf 'start_uptime=%s\n' "$mvm_metrics_start_uptime""#),
        String::from(r#"  printf 'mark_uptime=%s\n' "$mvm_metrics_mark_uptime""#),
        String::from(r#"  printf 'command_end_uptime=%s\n' "$mvm_metrics_command_end_uptime""#),
        String::from(r#"  printf 'sync_end_uptime=%s\n' "$mvm_metrics_sync_end_uptime""#),
        String::from(r#"  printf 'checkout_uptime=%s\n' "$mvm_metrics_checkout_uptime""#),
        String::from(r#"  printf 'end_uptime=%s\n' "$mvm_metrics_end_uptime""#),
        String::from(
            "  if [ -n \"$mvm_metrics_usec_start\" ] && [ -n \"$mvm_metrics_usec_end\" ]; then",
        ),
        String::from(r#"    printf 'cpu_usage_usec_start=%s\n' "$mvm_metrics_usec_start""#),
        String::from(r#"    printf 'cpu_usage_usec_end=%s\n' "$mvm_metrics_usec_end""#),
        String::from("  fi"),
        String::from(r#"  printf 'proc_busy_start=%s\n' "$mvm_metrics_busy_start""#),
        String::from(r#"  printf 'proc_busy_end=%s\n' "$mvm_metrics_busy_end""#),
        String::from(r#"  printf 'proc_total_start=%s\n' "$mvm_metrics_total_start""#),
        String::from(r#"  printf 'proc_total_end=%s\n' "$mvm_metrics_total_end""#),
        String::from(r#"  printf 'proc_cpus=%s\n' "$mvm_metrics_cpus""#),
        String::from(r#"  printf 'highest_processors_centi=%s\n' "$mvm_metrics_peak_cpu""#),
        String::from(r#"  printf 'peak_memory_bytes=%s\n' "$mvm_metrics_peak_mem""#),
        String::from(
            "  if [ -n \"$mvm_metrics_oom_at_start\" ] && [ -n \"$mvm_metrics_oom_at_end\" ]; then",
        ),
        String::from(r#"    printf 'memory_kill_count_start=%s\n' "$mvm_metrics_oom_at_start""#),
        String::from(r#"    printf 'memory_kill_count_end=%s\n' "$mvm_metrics_oom_at_end""#),
        String::from("  fi"),
        String::from("} 2>/dev/null > \"$mvm_metrics_publish_file\" || true"),
        String::from(
            "mv --force -- \"$mvm_metrics_publish_file\" \"$mvm_metrics_file\" 2>/dev/null || true",
        ),
        String::from(
            "rm --force \"$mvm_metrics_peak_file\" \"$mvm_metrics_mark_file\" \"$mvm_metrics_command_end_file\" \"$mvm_metrics_sync_end_file\" \"$mvm_metrics_checkout_file\" \"$mvm_metrics_state_file\" \"$mvm_metrics_publish_file\" 2>/dev/null || true",
        ),
    ];
}
