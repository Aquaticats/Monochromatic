/**
 The shell code a guest runs around one command to measure what the job used,
 without a program installed in the guest: it reads `/proc/stat`, `/proc/uptime`
 and the guest's cgroup files, starts one light sampler for the peak, and writes
 one metrics file the host reads after the command.

 The wrapper never writes to standard output or standard error, and returns the
 command's own status unchanged.

 @module
 */

//region Constants

/**
 Seconds between two light peak samples in the guest.
 */
export const GUEST_METRICS_SAMPLE_SECONDS = 5;

/**
 Guest path the `run-commit` wrapper writes its metrics to, under root's home
 where the guest script keeps its own checkout.
 */
export const RUN_COMMIT_METRICS_PATH = '/root/.mvm-run-metrics';

/**
 Guest path the `run-commit` wrapper writes the command-start mark to.
 */
export const RUN_COMMIT_MARK_PATH = '/root/.mvm-run-command-start';

/**
 Environment variable the inner `run-commit` script reads to know where to write
 the command-start mark.
 */
export const RUN_METRICS_MARK_ENV = 'MVM_RUN_METRICS_MARK';

/**
 Guest path the `run-commit` wrapper writes the checkout-complete mark to.
 */
export const RUN_COMMIT_CHECKOUT_MARK_PATH = '/root/.mvm-run-checkout';

/**
 Environment variable the inner `run-commit` script reads to know where to write
 the checkout-complete mark.
 */
export const RUN_METRICS_CHECKOUT_ENV = 'MVM_RUN_METRICS_CHECKOUT';

/**
 Processor root the guest measurement reads, overridable for tests of a guest
 without proc files.
 */
export const RUN_METRICS_PROC_ENV = 'MVM_RUN_METRICS_PROC';

/**
 Control group root the guest measurement reads, overridable for tests of a
 guest without cgroup files.
 */
export const RUN_METRICS_CGROUP_ENV = 'MVM_RUN_METRICS_CGROUP';

/**
 Milliseconds in one second for the guest's sample interval.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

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
function posixQuotedWord(word: string,): string {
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
function metricsShellPreamble({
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
    `mvm_metrics_checkout_file=${checkoutMarkPath}`,
    'mvm_metrics_peak_file="${mvm_metrics_file}.peak"',
    'mvm_metrics_proc="${MVM_RUN_METRICS_PROC:-/proc}"',
    'mvm_metrics_cgroup_root="${MVM_RUN_METRICS_CGROUP:-/sys/fs/cgroup}"',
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
    '  read -r mvm_up mvm_up_rest < "$mvm_metrics_proc/uptime" 2>/dev/null || true',
    '  printf \'%s\\n\' "$mvm_up"',
    '}',
    'mvm_metrics_uptime_centi() {',
    '  mvm_up=0.00',
    '  read -r mvm_up mvm_up_rest < "$mvm_metrics_proc/uptime" 2>/dev/null || true',
    '  case "$mvm_up" in',
    '    *.*) mvm_up_s=${mvm_up%%.*}; mvm_up_f=${mvm_up#*.};;',
    '    *) mvm_up_s=$mvm_up; mvm_up_f=00;;',
    '  esac',
    '  mvm_up_f=${mvm_up_f#0}',
    '  [ -n "$mvm_up_f" ] || mvm_up_f=0',
    '  case "$mvm_up_s" in \'\'|*[!0-9]*) mvm_up_s=0;; esac',
    '  case "$mvm_up_f" in *[!0-9]*) mvm_up_f=0;; esac',
    '  printf \'%s\\n\' "$(( mvm_up_s * 100 + mvm_up_f ))"',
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
    '          mvm_cpu_busy=$(( ${1:-0} + ${2:-0} + ${3:-0} + ${6:-0} + ${7:-0} + ${8:-0} ))',
    '          mvm_cpu_total=$(( mvm_cpu_busy + ${4:-0} + ${5:-0} ))',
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
    '        if [ "$mvm_cg_k" = "usage_usec" ]; then printf \'%s\\n\' "$mvm_cg_v"; return 0; fi',
    '      done < "$mvm_cg/cpu.stat"',
    '    fi',
    '    if [ -r "$mvm_cg/cpuacct.usage" ]; then',
    '      mvm_cg_ns=0',
    '      read -r mvm_cg_ns < "$mvm_cg/cpuacct.usage" 2>/dev/null || true',
    '      case "$mvm_cg_ns" in \'\'|*[!0-9]*) mvm_cg_ns=0;; esac',
    '      printf \'%s\\n\' "$(( mvm_cg_ns / 1000 ))"',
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
    '        read -r mvm_mem < "$mvm_cg_file" 2>/dev/null || true',
    '        case "$mvm_mem" in \'\'|*[!0-9]*) mvm_mem=0;; esac',
    '        printf \'%s\\n\' "$mvm_mem"',
    '        return 0',
    '      fi',
    '    done',
    '  done',
    '  printf \'0\\n\'',
    '}',
    'mvm_metrics_mem_peak() {',
    '  for mvm_cg in "$mvm_metrics_cgroup_dir" "$mvm_metrics_cgroup_root" "$mvm_metrics_cgroup_root/memory"; do',
    '    [ -n "$mvm_cg" ] || continue',
    '    for mvm_cg_file in "$mvm_cg/memory.peak" "$mvm_cg/memory.max_usage_in_bytes"; do',
    '      if [ -r "$mvm_cg_file" ]; then',
    '        mvm_mem=0',
    '        read -r mvm_mem < "$mvm_cg_file" 2>/dev/null || true',
    '        case "$mvm_mem" in \'\'|*[!0-9]*) mvm_mem=0;; esac',
    '        printf \'%s\\n\' "$mvm_mem"',
    '        return 0',
    '      fi',
    '    done',
    '  done',
    '  printf \'0\\n\'',
    '}',
    'mvm_metrics_write_peak() {',
    '  printf \'%s %s\\n\' "$1" "$2" > "$mvm_metrics_peak_file" 2>/dev/null || true',
    '}',
    'mvm_metrics_read_peak_file() {',
    '  mvm_peak_cpu_file=0',
    '  mvm_peak_mem_file=0',
    '  if [ -r "$mvm_metrics_peak_file" ]; then',
    '    read -r mvm_peak_cpu_file mvm_peak_mem_file < "$mvm_metrics_peak_file" 2>/dev/null || true',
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
    '            mvm_cpu_busy=$(( ${1:-0} + ${2:-0} + ${3:-0} + ${6:-0} + ${7:-0} + ${8:-0} ))',
    '            mvm_cpu_total=$(( mvm_cpu_busy + ${4:-0} + ${5:-0} ))',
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
    '    mvm_s_note_peak',
    '    mvm_s_elapsed=$(( mvm_s_now - mvm_s_win_start ))',
    '    if [ "$mvm_s_elapsed" -ge 6000 ]; then',
    '      mvm_s_win_start=$mvm_s_now',
    '      mvm_s_win_busy=$mvm_cpu_busy',
    '      mvm_s_win_total=$mvm_cpu_total',
    '    fi',
    '  done',
    ') &',
    'mvm_sampler_pid=$!',
  ];
}

/**
 The shell lines that stop the sampler and write the metrics file, once the
 caller's command returned.

 @param innerStatus - shell expression holding the command's exit status

 @returns shell lines
 */
function metricsShellEpilogue(innerStatus: string,): readonly string[] {
  return [
    'if [ -n "$mvm_sampler_pid" ]; then',
    '  kill -TERM "$mvm_sampler_pid" 2>/dev/null || true',
    '  wait "$mvm_sampler_pid" 2>/dev/null || true',
    '  mvm_sampler_pid=""',
    'fi',
    'mvm_metrics_start_uptime=${mvm_metrics_start_uptime:-0.00}',
    `mvm_metrics_status=${innerStatus}`,
    'mvm_metrics_end_uptime=$(mvm_metrics_uptime)',
    'mvm_metrics_mark_uptime=""',
    'if [ -r "$mvm_metrics_mark_file" ]; then',
    '  read -r mvm_metrics_mark_uptime < "$mvm_metrics_mark_file" 2>/dev/null || true',
    'fi',
    'mvm_metrics_checkout_uptime=""',
    'if [ -r "$mvm_metrics_checkout_file" ]; then',
    '  read -r mvm_metrics_checkout_uptime < "$mvm_metrics_checkout_file" 2>/dev/null || true',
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
    'if [ "$mvm_metrics_mem_peak" -gt "$mvm_metrics_peak_mem" ]; then mvm_metrics_peak_mem=$mvm_metrics_mem_peak; fi',
    'if [ "$mvm_metrics_mem_now" -gt "$mvm_metrics_peak_mem" ]; then mvm_metrics_peak_mem=$mvm_metrics_mem_now; fi',
    'mvm_metrics_delta_total=$(( mvm_metrics_total_end - mvm_metrics_total_start ))',
    'mvm_metrics_delta_busy=$(( mvm_metrics_busy_end - mvm_metrics_busy_start ))',
    'if [ "$mvm_metrics_delta_total" -gt 0 ]; then',
    '  mvm_metrics_overall=$(( mvm_metrics_delta_busy * mvm_metrics_cpus * 100 / mvm_metrics_delta_total ))',
    '  if [ "$mvm_metrics_overall" -gt "$mvm_metrics_peak_cpu" ]; then mvm_metrics_peak_cpu=$mvm_metrics_overall; fi',
    'fi',
    '{',
    '  printf \'version=1\\n\'',
    '  printf \'start_uptime=%s\\n\' "$mvm_metrics_start_uptime"',
    '  printf \'mark_uptime=%s\\n\' "$mvm_metrics_mark_uptime"',
    '  printf \'checkout_uptime=%s\\n\' "$mvm_metrics_checkout_uptime"',
    '  printf \'end_uptime=%s\\n\' "$mvm_metrics_end_uptime"',
    '  if [ -n "$mvm_metrics_usec_start" ] && [ -n "$mvm_metrics_usec_end" ]; then',
    '    printf \'cpu_usage_usec_start=%s\\n\' "$mvm_metrics_usec_start"',
    '    printf \'cpu_usage_usec_end=%s\\n\' "$mvm_metrics_usec_end"',
    '  fi',
    '  printf \'proc_busy_start=%s\\n\' "$mvm_metrics_busy_start"',
    '  printf \'proc_busy_end=%s\\n\' "$mvm_metrics_busy_end"',
    '  printf \'proc_total_start=%s\\n\' "$mvm_metrics_total_start"',
    '  printf \'proc_total_end=%s\\n\' "$mvm_metrics_total_end"',
    '  printf \'proc_cpus=%s\\n\' "$mvm_metrics_cpus"',
    '  printf \'highest_processors_centi=%s\\n\' "$mvm_metrics_peak_cpu"',
    '  printf \'peak_memory_bytes=%s\\n\' "$mvm_metrics_peak_mem"',
    '} > "$mvm_metrics_file" 2>/dev/null || true',
    'rm --force "$mvm_metrics_peak_file" "$mvm_metrics_mark_file" "$mvm_metrics_checkout_file" 2>/dev/null || true',
  ];
}

//endregion Shell

//region Wrappers

/**
 Wraps the `run-commit` guest script with the measurement preamble and epilogue.

 @param script - base guest script without measurement

 @returns the wrapper script

 @example
 ```ts
 const wrapped = runCommitGuestScript(baseScript);
 ```
 */
export function runCommitGuestScript(script: string, {
  checkoutMarkPath = RUN_COMMIT_CHECKOUT_MARK_PATH,
  markPath = RUN_COMMIT_MARK_PATH,
  metricsPath = RUN_COMMIT_METRICS_PATH,
}: {
  readonly checkoutMarkPath?: string;
  readonly markPath?: string;
  readonly metricsPath?: string;
} = {},): string {
  return [
    ...metricsShellPreamble({
      checkoutMarkPath: posixQuotedWord(checkoutMarkPath,),
      markPath: posixQuotedWord(markPath,),
      metricsPath: posixQuotedWord(metricsPath,),
    },),
    `export ${RUN_METRICS_CHECKOUT_ENV}=${posixQuotedWord(checkoutMarkPath,)}`,
    `export ${RUN_METRICS_MARK_ENV}=${posixQuotedWord(markPath,)}`,
    `sh -c ${posixQuotedWord(script,)}`,
    'mvm_metrics_status=$?',
    ...metricsShellEpilogue('$mvm_metrics_status',),
    'exit "$mvm_metrics_status"',
    '',
  ].join('\n',);
}

/**
 Builds one word for `run` that measures an inline shell command without
 changing its shell, output or status.

 @param commandLine - the shell line the guest's shell reads

 @returns the wrapper as one shell word

 @example
 ```ts
 const word = runOneShotGuestScript('uname -a');
 ```
 */
export function runOneShotGuestScript(commandLine: string,): string {
  return [
    ...metricsShellPreamble({
      checkoutMarkPath: '"${HOME:-/tmp}/.mvm-run-checkout"',
      markPath: '"${HOME:-/tmp}/.mvm-run-command-start"',
      metricsPath: '"${HOME:-/tmp}/.mvm-run-metrics"',
    },),
    'mvm_metrics_finish() {',
    '  mvm_metrics_status=$1',
    '  trap - EXIT 2>/dev/null || true',
    ...metricsShellEpilogue('$mvm_metrics_status',),
    '  exit "$mvm_metrics_status"',
    '}',
    'trap \'mvm_metrics_finish $?\' EXIT',
    'mvm_metrics_uptime > "$mvm_metrics_mark_file" 2>/dev/null || true',
    commandLine,
    '',
  ].join('\n',);
}

/**
 Converts the guest sample interval to milliseconds, exposed for tests that time
 the light sampler without waiting a full production interval.

 @returns milliseconds between samples

 @example
 ```ts
 guestMetricsSampleIntervalMs(); // 5000
 ```
 */
export function guestMetricsSampleIntervalMs(): number {
  return GUEST_METRICS_SAMPLE_SECONDS * MILLISECONDS_PER_SECOND;
}

//endregion Wrappers
