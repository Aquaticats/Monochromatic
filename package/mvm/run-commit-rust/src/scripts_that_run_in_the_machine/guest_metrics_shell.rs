//! What:
//!     The shell functions a guest measurement wrapper uses,
//!     shared by `run` and `run-commit`.
//! Why:
//!     The wrapper reads `/proc/stat`,
//!     `/proc/uptime` and cgroup files and writes one metrics file without installing a program in the guest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // guest-metrics-shell.ts
//! ```

/// What:
///     Import the memory-kill reader the preamble includes.
/// Why:
///     Both wrappers read the kernel's count of processes killed for memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { memoryKillCountShellLines } from './guest-metrics-memory-kill-count-shell.ts';
/// ```
use crate::scripts_that_run_in_the_machine::memory_kill_count_shell::memory_kill_count_shell_lines;

/// What:
///     Import the fixed sample interval and environment names.
/// Why:
///     The sampler sleeps the fixed interval and reads the two override variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUEST_METRICS_SAMPLE_SECONDS } from './guest-metrics-shell.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::GUEST_METRICS_SAMPLE_SECONDS;

/// What:
///     The shell functions and first reads both wrappers share.
/// Why:
///     A wrapper starts the sampler and writes the marks with these lines before the inner script runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metricsShellPreamble({ checkoutMarkPath, markPath, metricsPath }): readonly string[] { ... }
/// ```
pub(crate) fn metrics_shell_preamble(
    checkout_mark_path: &str,
    mark_path: &str,
    metrics_path: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!("mvm_metrics_file={metrics_path}"),
        format!("mvm_metrics_mark_file={mark_path}"),
        String::from(r#"mvm_metrics_command_end_file="${mvm_metrics_mark_file}.command-end""#),
        String::from(r#"mvm_metrics_sync_end_file="${mvm_metrics_command_end_file}.sync-end""#),
        format!("mvm_metrics_checkout_file={checkout_mark_path}"),
        String::from(r#"mvm_metrics_peak_file="${mvm_metrics_mark_file}.peak""#),
        String::from(r#"mvm_metrics_state_file="${mvm_metrics_mark_file}.state""#),
        String::from(r#"mvm_metrics_publish_file="${mvm_metrics_mark_file}.publish""#),
        String::from(r#"mvm_metrics_proc="${MVM_RUN_METRICS_PROC:-/proc}""#),
        String::from(r#"mvm_metrics_cgroup_root="${MVM_RUN_METRICS_CGROUP:-/sys/fs/cgroup}""#),
        String::from(r#"mvm_metrics_cgroup_dir="""#),
        String::from(r#"if [ -r "$mvm_metrics_proc/self/cgroup" ]; then"#),
        String::from(r#"  while IFS=: read -r mvm_cg_h mvm_cg_c mvm_cg_p; do"#),
        String::from(
            r#"    if [ "$mvm_cg_h" = "0" ] && [ -z "$mvm_cg_c" ] && [ -n "$mvm_cg_p" ] && [ -d "$mvm_metrics_cgroup_root$mvm_cg_p" ]; then"#,
        ),
        String::from(r#"      mvm_metrics_cgroup_dir="$mvm_metrics_cgroup_root$mvm_cg_p""#),
        String::from("    fi"),
        String::from(r#"  done < "$mvm_metrics_proc/self/cgroup""#),
        String::from("fi"),
        String::from("mvm_metrics_uptime() {"),
        String::from("  mvm_up=0.00"),
        String::from(
            r#"  read -r mvm_up mvm_up_rest 2>/dev/null < "$mvm_metrics_proc/uptime" || true"#,
        ),
        String::from(r#"  printf '%s\n' "$mvm_up""#),
        String::from("}"),
        String::from("mvm_metrics_uptime_centi() {"),
        String::from("  mvm_up=0.00"),
        String::from(
            r#"  read -r mvm_up mvm_up_rest 2>/dev/null < "$mvm_metrics_proc/uptime" || true"#,
        ),
        String::from(r#"  case "$mvm_up" in"#),
        String::from(r#"    *.*) mvm_up_s=${mvm_up%%.*}; mvm_up_f=${mvm_up#*.};;"#),
        String::from("    *) mvm_up_s=$mvm_up; mvm_up_f=00;;"),
        String::from("  esac"),
        String::from("  mvm_up_f=${mvm_up_f#0}"),
        String::from("  [ -n \"$mvm_up_f\" ] || mvm_up_f=0"),
        String::from("  case \"$mvm_up_s\" in ''|*[!0-9]*) mvm_up_s=0;; esac"),
        String::from("  case \"$mvm_up_f\" in *[!0-9]*) mvm_up_f=0;; esac"),
        String::from(r#"  printf '%s\n' "$(( mvm_up_s * 100 + mvm_up_f ))""#),
        String::from("}"),
        String::from("mvm_metrics_read_cpu() {"),
        String::from("  mvm_cpu_busy=0"),
        String::from("  mvm_cpu_total=0"),
        String::from("  mvm_cpu_count=0"),
        String::from(r#"  if [ -r "$mvm_metrics_proc/stat" ]; then"#),
        String::from("    while read -r mvm_cpu_key mvm_cpu_rest; do"),
        String::from(r#"      case "$mvm_cpu_key" in"#),
        String::from("        cpu)"),
        String::from("          set -- $mvm_cpu_rest"),
        String::from(
            "          mvm_cpu_busy=$(( ${1:-0} + ${2:-0} + ${3:-0} + ${6:-0} + ${7:-0} + ${8:-0} ))",
        ),
        String::from("          mvm_cpu_total=$(( mvm_cpu_busy + ${4:-0} + ${5:-0} ))"),
        String::from("          ;;"),
        String::from("        cpu[0-9]*) mvm_cpu_count=$(( mvm_cpu_count + 1 ));;"),
        String::from("      esac"),
        String::from("    done < \"$mvm_metrics_proc/stat\""),
        String::from("  fi"),
        String::from("}"),
        String::from("mvm_metrics_cpu_usec() {"),
        String::from(
            "  for mvm_cg in \"$mvm_metrics_cgroup_dir\" \"$mvm_metrics_cgroup_root\" \"$mvm_metrics_cgroup_root/cpu,cpuacct\"; do",
        ),
        String::from("    [ -n \"$mvm_cg\" ] || continue"),
        String::from("    if [ -r \"$mvm_cg/cpu.stat\" ]; then"),
        String::from("      while read -r mvm_cg_k mvm_cg_v; do"),
        String::from(
            r#"        if [ "$mvm_cg_k" = "usage_usec" ]; then printf '%s\n' "$mvm_cg_v"; return 0; fi"#,
        ),
        String::from("      done < \"$mvm_cg/cpu.stat\""),
        String::from("    fi"),
        String::from("    if [ -r \"$mvm_cg/cpuacct.usage\" ]; then"),
        String::from("      mvm_cg_ns=0"),
        String::from("      read -r mvm_cg_ns 2>/dev/null < \"$mvm_cg/cpuacct.usage\" || true"),
        String::from("      case \"$mvm_cg_ns\" in ''|*[!0-9]*) mvm_cg_ns=0;; esac"),
        String::from(r#"      printf '%s\n' "$(( mvm_cg_ns / 1000 ))""#),
        String::from("      return 0"),
        String::from("    fi"),
        String::from("  done"),
        String::from("  return 1"),
        String::from("}"),
        String::from("mvm_metrics_mem_current() {"),
        String::from(
            "  for mvm_cg in \"$mvm_metrics_cgroup_dir\" \"$mvm_metrics_cgroup_root\" \"$mvm_metrics_cgroup_root/memory\"; do",
        ),
        String::from("    [ -n \"$mvm_cg\" ] || continue"),
        String::from(
            "    for mvm_cg_file in \"$mvm_cg/memory.current\" \"$mvm_cg/memory.usage_in_bytes\"; do",
        ),
        String::from("      if [ -r \"$mvm_cg_file\" ]; then"),
        String::from("        mvm_mem=0"),
        String::from(r#"        read -r mvm_mem 2>/dev/null < "$mvm_cg_file" || true"#),
        String::from("        case \"$mvm_mem\" in ''|*[!0-9]*) mvm_mem=0;; esac"),
        String::from(r#"        printf '%s\n' "$mvm_mem""#),
        String::from("        return 0"),
        String::from("      fi"),
        String::from("    done"),
        String::from("  done"),
        String::from(r#"  printf '0\n'"#),
        String::from("}"),
        String::from("mvm_metrics_mem_peak() {"),
        String::from(
            "  for mvm_cg in \"$mvm_metrics_cgroup_dir\" \"$mvm_metrics_cgroup_root\" \"$mvm_metrics_cgroup_root/memory\"; do",
        ),
        String::from("    [ -n \"$mvm_cg\" ] || continue"),
        String::from(
            "    for mvm_cg_file in \"$mvm_cg/memory.peak\" \"$mvm_cg/memory.max_usage_in_bytes\"; do",
        ),
        String::from("      if [ -r \"$mvm_cg_file\" ]; then"),
        String::from("        mvm_mem=0"),
        String::from(r#"        read -r mvm_mem 2>/dev/null < "$mvm_cg_file" || true"#),
        String::from("        case \"$mvm_mem\" in ''|*[!0-9]*) mvm_mem=0;; esac"),
        String::from(r#"        printf '%s\n' "$mvm_mem""#),
        String::from("        return 0"),
        String::from("      fi"),
        String::from("    done"),
        String::from("  done"),
        String::from(r#"  printf '0\n'"#),
        String::from("}"),
    ];
    lines.extend(memory_kill_count_shell_lines());
    lines.extend([
        String::from("mvm_metrics_write_peak() {"),
        String::from("  mvm_peak_old_cpu=0"),
        String::from("  mvm_peak_old_mem=0"),
        String::from(r#"  if [ -r "$mvm_metrics_peak_file" ]; then"#),
        String::from(r#"    read -r mvm_peak_old_cpu mvm_peak_old_mem 2>/dev/null < "$mvm_metrics_peak_file" || true"#),
        String::from("  fi"),
        String::from("  case \"$mvm_peak_old_cpu\" in ''|*[!0-9]*) mvm_peak_old_cpu=0;; esac"),
        String::from("  case \"$mvm_peak_old_mem\" in ''|*[!0-9]*) mvm_peak_old_mem=0;; esac"),
        String::from("  if [ \"$1\" -gt \"$mvm_peak_old_cpu\" ]; then mvm_peak_old_cpu=\"$1\"; fi"),
        String::from("  if [ \"$2\" -gt \"$mvm_peak_old_mem\" ]; then mvm_peak_old_mem=\"$2\"; fi"),
        String::from(r#"  printf '%s %s\n' "$mvm_peak_old_cpu" "$mvm_peak_old_mem" 2>/dev/null > "$mvm_metrics_peak_file" || true"#),
        String::from("}"),
        String::from("mvm_metrics_read_peak_file() {"),
        String::from("  mvm_peak_cpu_file=0"),
        String::from("  mvm_peak_mem_file=0"),
        String::from(r#"  if [ -r "$mvm_metrics_peak_file" ]; then"#),
        String::from(r#"    read -r mvm_peak_cpu_file mvm_peak_mem_file 2>/dev/null < "$mvm_metrics_peak_file" || true"#),
        String::from("  fi"),
        String::from("  case \"$mvm_peak_cpu_file\" in ''|*[!0-9]*) mvm_peak_cpu_file=0;; esac"),
        String::from("  case \"$mvm_peak_mem_file\" in ''|*[!0-9]*) mvm_peak_mem_file=0;; esac"),
        String::from("}"),
        String::from("mvm_metrics_start_uptime=$(mvm_metrics_uptime)"),
        String::from("mvm_metrics_read_cpu"),
        String::from("mvm_metrics_busy_start=$mvm_cpu_busy"),
        String::from("mvm_metrics_total_start=$mvm_cpu_total"),
        String::from("mvm_metrics_cpus=$mvm_cpu_count"),
        String::from("[ \"$mvm_metrics_cpus\" -gt 0 ] || mvm_metrics_cpus=1"),
        String::from("mvm_metrics_usec_start=$(mvm_metrics_cpu_usec || true)"),
        String::from("mvm_metrics_mem_at_start=$(mvm_metrics_mem_current)"),
        String::from("mvm_metrics_write_peak 0 \"$mvm_metrics_mem_at_start\""),
        String::from("mvm_metrics_oom_at_start=$(mvm_metrics_memory_kills || true)"),
        format!(
            "mvm_metrics_sample_seconds=\"${{MVM_RUN_METRICS_SAMPLE_SECONDS:-{GUEST_METRICS_SAMPLE_SECONDS}}}\""
        ),
        String::from("mvm_sampler_pid=\"\""),
        String::from("("),
        String::from("  mvm_s_read_cpu() {"),
        String::from("    mvm_cpu_busy=0"),
        String::from("    mvm_cpu_total=0"),
        String::from("    mvm_cpu_count=0"),
        String::from("    if [ -r /proc/stat ]; then"),
        String::from("      while read -r mvm_cpu_key mvm_cpu_rest; do"),
        String::from("        case \"$mvm_cpu_key\" in"),
        String::from("          cpu)"),
        String::from("            set -- $mvm_cpu_rest"),
        String::from("            mvm_cpu_busy=$(( ${1:-0} + ${2:-0} + ${3:-0} + ${6:-0} + ${7:-0} + ${8:-0} ))"),
        String::from("            mvm_cpu_total=$(( mvm_cpu_busy + ${4:-0} + ${5:-0} ))"),
        String::from("            ;;"),
        String::from("        esac"),
        String::from("      done < \"$mvm_metrics_proc/stat\""),
        String::from("    fi"),
        String::from("  }"),
        String::from("  mvm_s_peak_cpu=0"),
        String::from("  mvm_s_peak_mem=$(mvm_metrics_mem_current)"),
        String::from("  mvm_s_read_cpu"),
        String::from("  mvm_s_win_start=$(mvm_metrics_uptime_centi)"),
        String::from("  mvm_s_win_busy=$mvm_cpu_busy"),
        String::from("  mvm_s_win_total=$mvm_cpu_total"),
        String::from("  mvm_s_sleep_pid=\"\""),
        String::from("  mvm_s_note_peak() {"),
        String::from("    mvm_s_read_cpu"),
        String::from("    mvm_s_now=$(mvm_metrics_uptime_centi)"),
        String::from("    mvm_s_delta_total=$(( mvm_cpu_total - mvm_s_win_total ))"),
        String::from("    mvm_s_delta_busy=$(( mvm_cpu_busy - mvm_s_win_busy ))"),
        String::from("    if [ \"$mvm_s_delta_total\" -gt 0 ]; then"),
        String::from("      mvm_s_avg=$(( mvm_s_delta_busy * mvm_metrics_cpus * 100 / mvm_s_delta_total ))"),
        String::from("      if [ \"$mvm_s_avg\" -gt \"$mvm_s_peak_cpu\" ]; then mvm_s_peak_cpu=$mvm_s_avg; fi"),
        String::from("    fi"),
        String::from("    mvm_s_mem=$(mvm_metrics_mem_current)"),
        String::from("    if [ \"$mvm_s_mem\" -gt \"$mvm_s_peak_mem\" ]; then mvm_s_peak_mem=$mvm_s_mem; fi"),
        String::from("    mvm_metrics_write_peak \"$mvm_s_peak_cpu\" \"$mvm_s_peak_mem\""),
        String::from("  }"),
        String::from("  mvm_s_finalize() {"),
        String::from("    if [ -n \"$mvm_s_sleep_pid\" ]; then kill \"$mvm_s_sleep_pid\" 2>/dev/null || true; fi"),
        String::from("    mvm_s_note_peak"),
        String::from("    exit 0"),
        String::from("  }"),
        String::from("  trap mvm_s_finalize TERM INT"),
        String::from("  while :; do"),
        String::from("    sleep \"$mvm_metrics_sample_seconds\" &"),
        String::from("    mvm_s_sleep_pid=$!"),
        String::from("    wait \"$mvm_s_sleep_pid\" 2>/dev/null || true"),
        String::from("    mvm_s_sleep_pid=\"\""),
        String::from("    kill -0 \"$$\" 2>/dev/null || exit 0"),
        String::from("    mvm_s_note_peak"),
        String::from("    mvm_s_elapsed=$(( mvm_s_now - mvm_s_win_start ))"),
        String::from("    if [ \"$mvm_s_elapsed\" -ge 6000 ]; then"),
        String::from("      mvm_s_win_start=$mvm_s_now"),
        String::from("      mvm_s_win_busy=$mvm_cpu_busy"),
        String::from("      mvm_s_win_total=$mvm_cpu_total"),
        String::from("    fi"),
        String::from("  done"),
        String::from(") > /dev/null 2>&1 < /dev/null &"),
        String::from("mvm_sampler_pid=$!"),
    ]);
    return lines;
}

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
