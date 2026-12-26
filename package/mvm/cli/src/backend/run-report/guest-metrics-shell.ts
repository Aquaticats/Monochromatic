/**
 The shell functions a guest measurement wrapper uses, shared by `run` and
 `run-commit` without installing another program in the guest.

 @module
 */

import { memoryKillCountShellLines, } from './guest-metrics-memory-kill-count-shell.ts';

/**
 Seconds between two light peak samples in the guest.
 */
export const GUEST_METRICS_SAMPLE_SECONDS = 5;

//region Quoting

/**
 Quotes one word so a POSIX shell reads it back as that word alone.

 @param word - shell word

 @returns single-quoted word

 @example
 ```ts
 posixQuotedWord(`it's`); // `'it'\\''s'`
 ```
 */
export function posixQuotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

//endregion Quoting

//region Shell

/**
 The shell functions and first reads both wrappers share.

 @param metricsPath - shell expression for the guest metrics file path

 @param markPath - shell expression for the command-start mark path

 @returns shell lines

 @example
 ```ts
 const lines = metricsShellPreamble({ markPath: RUN_COMMIT_MARK_PATH, metricsPath: RUN_COMMIT_METRICS_PATH });
 ```
 */
export function metricsShellPreamble({
  checkoutMarkPath,
  markPath,
  metricsPath,
}: {
  readonly checkoutMarkPath: string;
  readonly markPath: string;
  readonly metricsPath: string;
},): readonly string[] {
  return [
    `mvm_metrics_file=${metricsPath}`,
    `mvm_metrics_mark_file=${markPath}`,
    `mvm_metrics_command_end_file="\${mvm_metrics_mark_file}.command-end"`,
    `mvm_metrics_sync_end_file="\${mvm_metrics_command_end_file}.sync-end"`,
    `mvm_metrics_checkout_file=${checkoutMarkPath}`,
    `mvm_metrics_peak_file="\${mvm_metrics_mark_file}.peak"`,
    `mvm_metrics_state_file="\${mvm_metrics_mark_file}.state"`,
    `mvm_metrics_publish_file="\${mvm_metrics_mark_file}.publish"`,
    `mvm_metrics_proc="\${MVM_RUN_METRICS_PROC:-/proc}"`,
    `mvm_metrics_cgroup_root="\${MVM_RUN_METRICS_CGROUP:-/sys/fs/cgroup}"`,
    'mvm_metrics_cgroup_dir=""',
    'if [ -r "$mvm_metrics_proc/self/cgroup" ]; then',
    '  while IFS=: read -r mvm_cg_h mvm_cg_c mvm_cg_p; do',
    '    if [ "$mvm_cg_h" = "0" ] && [ -z "$mvm_cg_c" ] && [ -n "$mvm_cg_p" ] && [ -d "$mvm_metrics_cgroup_root$mvm_cg_p" ]; then',
    '      mvm_metrics_cgroup_dir="$mvm_metrics_cgroup_root$mvm_cg_p"',
    '    fi',
    '  done < "$mvm_metrics_proc/self/cgroup"',
    'fi',
    'mvm_metrics_uptime() {',
    '  mvm_up=0.00',
    '  read -r mvm_up mvm_up_rest 2>/dev/null < "$mvm_metrics_proc/uptime" || true',
    String.raw`  printf '%s\n' "$mvm_up"`,
    '}',
    'mvm_metrics_uptime_centi() {',
    '  mvm_up=0.00',
    '  read -r mvm_up mvm_up_rest 2>/dev/null < "$mvm_metrics_proc/uptime" || true',
    '  case "$mvm_up" in',
    `    *.*) mvm_up_s=\${mvm_up%%.*}; mvm_up_f=\${mvm_up#*.};;`,
    '    *) mvm_up_s=$mvm_up; mvm_up_f=00;;',
    '  esac',
    `  mvm_up_f=\${mvm_up_f#0}`,
    '  [ -n "$mvm_up_f" ] || mvm_up_f=0',
    '  case "$mvm_up_s" in \'\'|*[!0-9]*) mvm_up_s=0;; esac',
    '  case "$mvm_up_f" in *[!0-9]*) mvm_up_f=0;; esac',
    String.raw`  printf '%s\n' "$(( mvm_up_s * 100 + mvm_up_f ))"`,
    '}',
    'mvm_metrics_read_cpu() {',
    '  mvm_cpu_busy=0',
    '  mvm_cpu_total=0',
    '  mvm_cpu_count=0',
    '  if [ -r "$mvm_metrics_proc/stat" ]; then',
    '    while read -r mvm_cpu_key mvm_cpu_rest; do',
    '      case "$mvm_cpu_key" in',
    '        cpu)',
    '          set -- $mvm_cpu_rest',
    `          mvm_cpu_busy=$(( \${1:-0} + \${2:-0} + \${3:-0} + \${6:-0} + \${7:-0} + \${8:-0} ))`,
    `          mvm_cpu_total=$(( mvm_cpu_busy + \${4:-0} + \${5:-0} ))`,
    '          ;;',
    '        cpu[0-9]*) mvm_cpu_count=$(( mvm_cpu_count + 1 ));;',
    '      esac',
    '    done < "$mvm_metrics_proc/stat"',
    '  fi',
    '}',
    'mvm_metrics_cpu_usec() {',
    '  for mvm_cg in "$mvm_metrics_cgroup_dir" "$mvm_metrics_cgroup_root" "$mvm_metrics_cgroup_root/cpu,cpuacct"; do',
    '    [ -n "$mvm_cg" ] || continue',
    '    if [ -r "$mvm_cg/cpu.stat" ]; then',
    '      while read -r mvm_cg_k mvm_cg_v; do',
    String.raw`        if [ "$mvm_cg_k" = "usage_usec" ]; then printf '%s\n' "$mvm_cg_v"; return 0; fi`,
    '      done < "$mvm_cg/cpu.stat"',
    '    fi',
    '    if [ -r "$mvm_cg/cpuacct.usage" ]; then',
    '      mvm_cg_ns=0',
    '      read -r mvm_cg_ns 2>/dev/null < "$mvm_cg/cpuacct.usage" || true',
    '      case "$mvm_cg_ns" in \'\'|*[!0-9]*) mvm_cg_ns=0;; esac',
    String.raw`      printf '%s\n' "$(( mvm_cg_ns / 1000 ))"`,
    '      return 0',
    '    fi',
    '  done',
    '  return 1',
    '}',
    'mvm_metrics_mem_current() {',
    '  for mvm_cg in "$mvm_metrics_cgroup_dir" "$mvm_metrics_cgroup_root" "$mvm_metrics_cgroup_root/memory"; do',
    '    [ -n "$mvm_cg" ] || continue',
    '    for mvm_cg_file in "$mvm_cg/memory.current" "$mvm_cg/memory.usage_in_bytes"; do',
    '      if [ -r "$mvm_cg_file" ]; then',
    '        mvm_mem=0',
    '        read -r mvm_mem 2>/dev/null < "$mvm_cg_file" || true',
    '        case "$mvm_mem" in \'\'|*[!0-9]*) mvm_mem=0;; esac',
    String.raw`        printf '%s\n' "$mvm_mem"`,
    '        return 0',
    '      fi',
    '    done',
    '  done',
    String.raw`  printf '0\n'`,
    '}',
    'mvm_metrics_mem_peak() {',
    '  for mvm_cg in "$mvm_metrics_cgroup_dir" "$mvm_metrics_cgroup_root" "$mvm_metrics_cgroup_root/memory"; do',
    '    [ -n "$mvm_cg" ] || continue',
    '    for mvm_cg_file in "$mvm_cg/memory.peak" "$mvm_cg/memory.max_usage_in_bytes"; do',
    '      if [ -r "$mvm_cg_file" ]; then',
    '        mvm_mem=0',
    '        read -r mvm_mem 2>/dev/null < "$mvm_cg_file" || true',
    '        case "$mvm_mem" in \'\'|*[!0-9]*) mvm_mem=0;; esac',
    String.raw`        printf '%s\n' "$mvm_mem"`,
    '        return 0',
    '      fi',
    '    done',
    '  done',
    String.raw`  printf '0\n'`,
    '}',
    ...memoryKillCountShellLines(),
    'mvm_metrics_write_peak() {',
    '  mvm_peak_old_cpu=0',
    '  mvm_peak_old_mem=0',
    '  if [ -r "$mvm_metrics_peak_file" ]; then',
    '    read -r mvm_peak_old_cpu mvm_peak_old_mem 2>/dev/null < "$mvm_metrics_peak_file" || true',
    '  fi',
    '  case "$mvm_peak_old_cpu" in \'\'|*[!0-9]*) mvm_peak_old_cpu=0;; esac',
    '  case "$mvm_peak_old_mem" in \'\'|*[!0-9]*) mvm_peak_old_mem=0;; esac',
    '  if [ "$1" -gt "$mvm_peak_old_cpu" ]; then mvm_peak_old_cpu="$1"; fi',
    '  if [ "$2" -gt "$mvm_peak_old_mem" ]; then mvm_peak_old_mem="$2"; fi',
    String.raw`  printf '%s %s\n' "$mvm_peak_old_cpu" "$mvm_peak_old_mem" 2>/dev/null > "$mvm_metrics_peak_file" || true`,
    '}',
    'mvm_metrics_read_peak_file() {',
    '  mvm_peak_cpu_file=0',
    '  mvm_peak_mem_file=0',
    '  if [ -r "$mvm_metrics_peak_file" ]; then',
    '    read -r mvm_peak_cpu_file mvm_peak_mem_file 2>/dev/null < "$mvm_metrics_peak_file" || true',
    '  fi',
    '  case "$mvm_peak_cpu_file" in \'\'|*[!0-9]*) mvm_peak_cpu_file=0;; esac',
    '  case "$mvm_peak_mem_file" in \'\'|*[!0-9]*) mvm_peak_mem_file=0;; esac',
    '}',
    'mvm_metrics_start_uptime=$(mvm_metrics_uptime)',
    'mvm_metrics_read_cpu',
    'mvm_metrics_busy_start=$mvm_cpu_busy',
    'mvm_metrics_total_start=$mvm_cpu_total',
    'mvm_metrics_cpus=$mvm_cpu_count',
    '[ "$mvm_metrics_cpus" -gt 0 ] || mvm_metrics_cpus=1',
    'mvm_metrics_usec_start=$(mvm_metrics_cpu_usec || true)',
    'mvm_metrics_mem_at_start=$(mvm_metrics_mem_current)',
    'mvm_metrics_write_peak 0 "$mvm_metrics_mem_at_start"',
    'mvm_metrics_oom_at_start=$(mvm_metrics_memory_kills || true)',
    `mvm_metrics_sample_seconds="\${MVM_RUN_METRICS_SAMPLE_SECONDS:-${String(GUEST_METRICS_SAMPLE_SECONDS,)}}"`,
    'mvm_sampler_pid=""',
    '(',
    '  mvm_s_read_cpu() {',
    '    mvm_cpu_busy=0',
    '    mvm_cpu_total=0',
    '    mvm_cpu_count=0',
    '    if [ -r /proc/stat ]; then',
    '      while read -r mvm_cpu_key mvm_cpu_rest; do',
    '        case "$mvm_cpu_key" in',
    '          cpu)',
    '            set -- $mvm_cpu_rest',
    `            mvm_cpu_busy=$(( \${1:-0} + \${2:-0} + \${3:-0} + \${6:-0} + \${7:-0} + \${8:-0} ))`,
    `            mvm_cpu_total=$(( mvm_cpu_busy + \${4:-0} + \${5:-0} ))`,
    '            ;;',
    '        esac',
    '      done < "$mvm_metrics_proc/stat"',
    '    fi',
    '  }',
    '  mvm_s_peak_cpu=0',
    '  mvm_s_peak_mem=$(mvm_metrics_mem_current)',
    '  mvm_s_read_cpu',
    '  mvm_s_win_start=$(mvm_metrics_uptime_centi)',
    '  mvm_s_win_busy=$mvm_cpu_busy',
    '  mvm_s_win_total=$mvm_cpu_total',
    '  mvm_s_sleep_pid=""',
    '  mvm_s_note_peak() {',
    '    mvm_s_read_cpu',
    '    mvm_s_now=$(mvm_metrics_uptime_centi)',
    '    mvm_s_delta_total=$(( mvm_cpu_total - mvm_s_win_total ))',
    '    mvm_s_delta_busy=$(( mvm_cpu_busy - mvm_s_win_busy ))',
    '    if [ "$mvm_s_delta_total" -gt 0 ]; then',
    '      mvm_s_avg=$(( mvm_s_delta_busy * mvm_metrics_cpus * 100 / mvm_s_delta_total ))',
    '      if [ "$mvm_s_avg" -gt "$mvm_s_peak_cpu" ]; then mvm_s_peak_cpu=$mvm_s_avg; fi',
    '    fi',
    '    mvm_s_mem=$(mvm_metrics_mem_current)',
    '    if [ "$mvm_s_mem" -gt "$mvm_s_peak_mem" ]; then mvm_s_peak_mem=$mvm_s_mem; fi',
    '    mvm_metrics_write_peak "$mvm_s_peak_cpu" "$mvm_s_peak_mem"',
    '  }',
    '  mvm_s_finalize() {',
    '    if [ -n "$mvm_s_sleep_pid" ]; then kill "$mvm_s_sleep_pid" 2>/dev/null || true; fi',
    '    mvm_s_note_peak',
    '    exit 0',
    '  }',
    '  trap mvm_s_finalize TERM INT',
    '  while :; do',
    '    sleep "$mvm_metrics_sample_seconds" &',
    '    mvm_s_sleep_pid=$!',
    '    wait "$mvm_s_sleep_pid" 2>/dev/null || true',
    '    mvm_s_sleep_pid=""',
    // The command may replace the measured shell (`exec`) or its exit trap, and then nothing stops this sampler:
    // it ends itself once that shell's process is gone.
    '    kill -0 "$$" 2>/dev/null || exit 0',
    '    mvm_s_note_peak',
    '    mvm_s_elapsed=$(( mvm_s_now - mvm_s_win_start ))',
    '    if [ "$mvm_s_elapsed" -ge 6000 ]; then',
    '      mvm_s_win_start=$mvm_s_now',
    '      mvm_s_win_busy=$mvm_cpu_busy',
    '      mvm_s_win_total=$mvm_cpu_total',
    '    fi',
    '  done',
    // Its streams lead nowhere: a sampler that held the command's output open would keep the connection waiting.
    ') > /dev/null 2>&1 < /dev/null &',
    'mvm_sampler_pid=$!',
  ];
}

/**
 The shell lines that stop the sampler and write the metrics file, once the
 caller's command returned.

 @param innerStatus - shell expression holding the command's exit status

 @returns shell lines

 @example
 ```ts
 const lines = metricsShellEpilogue('$status');
 ```
 */
export function metricsShellEpilogue(innerStatus: string,): readonly string[] {
  return [
    'if [ -n "$mvm_sampler_pid" ]; then',
    '  kill -TERM "$mvm_sampler_pid" 2>/dev/null || true',
    '  wait "$mvm_sampler_pid" 2>/dev/null || true',
    '  mvm_sampler_pid=""',
    'fi',
    `mvm_metrics_start_uptime=\${mvm_metrics_start_uptime:-0.00}`,
    `mvm_metrics_status=${innerStatus}`,
    'mvm_metrics_end_uptime=$(mvm_metrics_uptime)',
    'mvm_metrics_mark_uptime=""',
    'if [ -r "$mvm_metrics_mark_file" ]; then',
    '  read -r mvm_metrics_mark_uptime 2>/dev/null < "$mvm_metrics_mark_file" || true',
    'fi',
    'mvm_metrics_command_end_uptime=""',
    'if [ -r "$mvm_metrics_command_end_file" ]; then',
    '  read -r mvm_metrics_command_end_uptime 2>/dev/null < "$mvm_metrics_command_end_file" || true',
    'fi',
    'mvm_metrics_sync_end_uptime=""',
    'if [ -r "$mvm_metrics_sync_end_file" ]; then',
    '  read -r mvm_metrics_sync_end_uptime 2>/dev/null < "$mvm_metrics_sync_end_file" || true',
    'fi',
    'mvm_metrics_checkout_uptime=""',
    'if [ -r "$mvm_metrics_checkout_file" ]; then',
    '  read -r mvm_metrics_checkout_uptime 2>/dev/null < "$mvm_metrics_checkout_file" || true',
    'fi',
    'mvm_metrics_read_cpu',
    'mvm_metrics_busy_end=$mvm_cpu_busy',
    'mvm_metrics_total_end=$mvm_cpu_total',
    'mvm_metrics_usec_end=$(mvm_metrics_cpu_usec || true)',
    'mvm_metrics_read_peak_file',
    'mvm_metrics_peak_cpu=$mvm_peak_cpu_file',
    'mvm_metrics_peak_mem=$mvm_peak_mem_file',
    'mvm_metrics_mem_peak=$(mvm_metrics_mem_peak)',
    'mvm_metrics_mem_now=$(mvm_metrics_mem_current)',
    'mvm_metrics_oom_at_end=$(mvm_metrics_memory_kills || true)',
    'if [ "$mvm_metrics_mem_peak" -gt "$mvm_metrics_peak_mem" ]; then mvm_metrics_peak_mem=$mvm_metrics_mem_peak; fi',
    'if [ "$mvm_metrics_mem_now" -gt "$mvm_metrics_peak_mem" ]; then mvm_metrics_peak_mem=$mvm_metrics_mem_now; fi',
    'mvm_metrics_delta_total=$(( mvm_metrics_total_end - mvm_metrics_total_start ))',
    'mvm_metrics_delta_busy=$(( mvm_metrics_busy_end - mvm_metrics_busy_start ))',
    'if [ "$mvm_metrics_delta_total" -gt 0 ]; then',
    '  mvm_metrics_overall=$(( mvm_metrics_delta_busy * mvm_metrics_cpus * 100 / mvm_metrics_delta_total ))',
    '  if [ "$mvm_metrics_overall" -gt "$mvm_metrics_peak_cpu" ]; then mvm_metrics_peak_cpu=$mvm_metrics_overall; fi',
    'fi',
    '{',
    String.raw`  printf 'version=1\n'`,
    String.raw`  printf 'start_uptime=%s\n' "$mvm_metrics_start_uptime"`,
    String.raw`  printf 'mark_uptime=%s\n' "$mvm_metrics_mark_uptime"`,
    String.raw`  printf 'command_end_uptime=%s\n' "$mvm_metrics_command_end_uptime"`,
    String.raw`  printf 'sync_end_uptime=%s\n' "$mvm_metrics_sync_end_uptime"`,
    String.raw`  printf 'checkout_uptime=%s\n' "$mvm_metrics_checkout_uptime"`,
    String.raw`  printf 'end_uptime=%s\n' "$mvm_metrics_end_uptime"`,
    '  if [ -n "$mvm_metrics_usec_start" ] && [ -n "$mvm_metrics_usec_end" ]; then',
    String.raw`    printf 'cpu_usage_usec_start=%s\n' "$mvm_metrics_usec_start"`,
    String.raw`    printf 'cpu_usage_usec_end=%s\n' "$mvm_metrics_usec_end"`,
    '  fi',
    String.raw`  printf 'proc_busy_start=%s\n' "$mvm_metrics_busy_start"`,
    String.raw`  printf 'proc_busy_end=%s\n' "$mvm_metrics_busy_end"`,
    String.raw`  printf 'proc_total_start=%s\n' "$mvm_metrics_total_start"`,
    String.raw`  printf 'proc_total_end=%s\n' "$mvm_metrics_total_end"`,
    String.raw`  printf 'proc_cpus=%s\n' "$mvm_metrics_cpus"`,
    String.raw`  printf 'highest_processors_centi=%s\n' "$mvm_metrics_peak_cpu"`,
    String.raw`  printf 'peak_memory_bytes=%s\n' "$mvm_metrics_peak_mem"`,
    '  if [ -n "$mvm_metrics_oom_at_start" ] && [ -n "$mvm_metrics_oom_at_end" ]; then',
    String.raw`    printf 'memory_kill_count_start=%s\n' "$mvm_metrics_oom_at_start"`,
    String.raw`    printf 'memory_kill_count_end=%s\n' "$mvm_metrics_oom_at_end"`,
    '  fi',
    '} 2>/dev/null > "$mvm_metrics_publish_file" || true',
    'mv --force -- "$mvm_metrics_publish_file" "$mvm_metrics_file" 2>/dev/null || true',
    `rm --force "$mvm_metrics_peak_file" "$mvm_metrics_mark_file" "$mvm_metrics_command_end_file" "$mvm_metrics_sync_end_file" "$mvm_metrics_checkout_file" "$mvm_metrics_state_file" "$mvm_metrics_publish_file" 2>/dev/null || true`,
  ];
}

//endregion Shell
