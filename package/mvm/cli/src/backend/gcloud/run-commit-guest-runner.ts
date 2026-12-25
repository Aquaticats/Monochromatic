/**
 The guest-side detached runner of a streamed Google Cloud command.

 One shell script runs over SSH. It first sends one `MVM1 READY` line so the
 caller knows the guest runner answered even while the command prints nothing,
then starts the caller's command line in a session of its own, detached from
 the SSH connection, with standard input at its end and its standard output,
 standard error and exit status kept in files of a run folder inside the guest.
 The script reads those files from two byte offsets, framing every chunk as one
 line `MVM1 OUT <base64>` or `MVM1 ERR <base64>` on its standard output, and
 ends with `MVM1 END <exit status>` once the status file exists and both files
 were read to their ends.

 A connection that drops leaves the command running in the guest. The caller
 sends the same script again with the offsets it has committed, and nothing is
 sent twice or missed: a line the dropped connection cut in half is discarded
 with the connection, and its bytes are read again from the last committed
 offset.

 The run folder is made by the first invocation that takes its `flock` lock; the
 lock stays held by the detached command while it runs, so a reconnection never
 starts the command a second time. If the shell around the command dies, or a
 machine restart leaves a process number or read bytes but no running lock, the
 reader ends with status 137 instead of starting the command again.

 @module
 */

//region Constants

/**
 First word of every framed record the reader writes on its standard output.
 */
export const DETACHED_RECORD_PREFIX = 'MVM1';

/**
 Marker inside the script that tells a stand-in guest the command is this
 runner.
 */
export const DETACHED_RUNNER_MARKER = 'mvm-detached-runner';

/**
 Bytes one framed chunk carries before base64 encoding.
 */
export const DETACHED_CHUNK_BYTES = 262_144;

/**
 Exit status saying the command's shell around it was killed, or that a
 restarted machine lost it: the shell convention 128 plus `SIGKILL` (9).
 */
export const DETACHED_COMMAND_KILLED_EXIT_STATUS = 137;

/**
 Returned by {@link detachedRecordOfLine} for a line that carries no framed
 record.
 */
export const NOT_A_DETACHED_RECORD: unique symbol = Symbol('the line carries no detached stream record',);

//endregion Constants

//region Script

/**
 The POSIX shell script one SSH attempt runs: ensure the command started in the
 guest, then read its output files from the given offsets.

 @returns the script, whose `$1` is the run id, `$2` the command line, `$3` the
 standard output offset and `$4` the standard error offset

 @example
 ```ts
 const script = detachedRunnerScript();
 ```
 */
export function detachedRunnerScript(): string {
  return [
    `# ${DETACHED_RUNNER_MARKER}`,
    'run_id=$1',
    'guest_command=$2',
    'out_offset=$3',
    'err_offset=$4',
    `dir=\${TMPDIR:-/tmp}/mvm-run-$run_id`,
    'dir_existed=1',
    'if [ ! -d "$dir" ]; then dir_existed=0; fi',
    'if [ "$dir_existed" -eq 0 ]; then',
    '  if [ "$out_offset" -gt 0 ] || [ "$err_offset" -gt 0 ]; then',
    `    printf '%s END %s\\n' '${DETACHED_RECORD_PREFIX}' '${String(DETACHED_COMMAND_KILLED_EXIT_STATUS,)}'`,
    '    exit 0',
    '  fi',
    '  mkdir -p "$dir" || exit 1',
    'fi',
    'exec 9>"$dir/running.lock" || exit 1',
    'if flock -n 9 2>/dev/null; then',
    '  if [ -f "$dir/status" ]; then',
    '    :',
    '  elif [ -f "$dir/pid" ]; then',
    `    printf '%s\\n' '${String(DETACHED_COMMAND_KILLED_EXIT_STATUS,)}' > "$dir/status.tmp.$$" 2>/dev/null`,
    '    mv "$dir/status.tmp.$$" "$dir/status" 2>/dev/null',
    '  elif [ "$out_offset" -gt 0 ] || [ "$err_offset" -gt 0 ]; then',
    `    printf '%s\\n' '${String(DETACHED_COMMAND_KILLED_EXIT_STATUS,)}' > "$dir/status.tmp.$$" 2>/dev/null`,
    '    mv "$dir/status.tmp.$$" "$dir/status" 2>/dev/null',
    '  else',
    `    setsid sh -c 'trap "" HUP; echo $$ > "$5"; sh -c "$1" </dev/null >"$2" 2>"$3"; st=$?; printf "%s\\n" "$st" > "$4.tmp"; mv "$4.tmp" "$4"' mvm-detached-command "$guest_command" "$dir/stdout" "$dir/stderr" "$dir/status" "$dir/pid" </dev/null >/dev/null 2>&1 &`,
    '  fi',
    'fi',
    `printf '%s READY\\n' '${DETACHED_RECORD_PREFIX}'`,
    'oo=$out_offset',
    'eo=$err_offset',
    'pause=1',
    'while :; do',
    '  moved=0',
    '  if [ -f "$dir/stdout" ]; then',
    '    size=$(wc -c <"$dir/stdout" 2>/dev/null | tr -d " ")',
    '    if [ -n "$size" ] && [ "$size" -gt "$oo" ]; then',
    `      b64=$(tail -c "+$((oo+1))" "$dir/stdout" 2>/dev/null | head -c ${  String(DETACHED_CHUNK_BYTES,)  } | base64 -w 0 2>/dev/null)`,
    '      if [ -n "$b64" ]; then',
    `        printf '%s OUT %s\\n' '${DETACHED_RECORD_PREFIX}' "$b64"`,
    '        case $b64 in *==) pad=2 ;; *=) pad=1 ;; *) pad=0 ;; esac',
    `        oo=$((oo + (\${#b64} * 3 / 4) - pad))`,
    '        moved=1',
    '      fi',
    '    fi',
    '  fi',
    '  if [ -f "$dir/stderr" ]; then',
    '    size=$(wc -c <"$dir/stderr" 2>/dev/null | tr -d " ")',
    '    if [ -n "$size" ] && [ "$size" -gt "$eo" ]; then',
    `      b64=$(tail -c "+$((eo+1))" "$dir/stderr" 2>/dev/null | head -c ${  String(DETACHED_CHUNK_BYTES,)  } | base64 -w 0 2>/dev/null)`,
    '      if [ -n "$b64" ]; then',
    `        printf '%s ERR %s\\n' '${DETACHED_RECORD_PREFIX}' "$b64"`,
    '        case $b64 in *==) pad=2 ;; *=) pad=1 ;; *) pad=0 ;; esac',
    `        eo=$((eo + (\${#b64} * 3 / 4) - pad))`,
    '        moved=1',
    '      fi',
    '    fi',
    '  fi',
    '  if [ -f "$dir/status" ]; then',
    '    s1=$(wc -c <"$dir/stdout" 2>/dev/null | tr -d " ")',
    '    s2=$(wc -c <"$dir/stderr" 2>/dev/null | tr -d " ")',
    '    [ -n "$s1" ] || s1=0',
    '    [ -n "$s2" ] || s2=0',
    '    if [ "$s1" -le "$oo" ] && [ "$s2" -le "$eo" ]; then',
    String.raw`      st=$(cat "$dir/status" 2>/dev/null | tr -d "\r\n")`,
    '      [ -n "$st" ] || st=1',
    `      printf '%s END %s\\n' '${DETACHED_RECORD_PREFIX}' "$st"`,
    '      exit 0',
    '    fi',
    '    continue',
    '  fi',
    '  if [ "$moved" -eq 0 ]; then',
    '    if [ -f "$dir/pid" ]; then',
    String.raw`      p=$(cat "$dir/pid" 2>/dev/null | tr -d " \r\n")`,
    '      if [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null; then',
    '        if [ ! -f "$dir/status" ]; then',
    `          printf '%s\\n' '${String(DETACHED_COMMAND_KILLED_EXIT_STATUS,)}' > "$dir/status.tmp.$$" 2>/dev/null`,
    '          mv "$dir/status.tmp.$$" "$dir/status" 2>/dev/null',
    '        fi',
    '        continue',
    '      fi',
    '    fi',
    '    case $pause in 1) sleep 0.1 ;; 2) sleep 0.2 ;; 4) sleep 0.4 ;; 8) sleep 0.8 ;; *) sleep 1 ;; esac',
    '    if [ "$pause" -lt 10 ]; then pause=$((pause * 2)); fi',
    '    if [ "$pause" -gt 10 ]; then pause=10; fi',
    '  else',
    '    pause=1',
    '  fi',
    'done',
    '',
  ].join('\n',);
}

//endregion Script

//region Records

/**
 One framed record the reader emitted.
 */
export type DetachedRecord =
  | {
    readonly bytes: Buffer;
    readonly kind: 'error' | 'output'
  }
    | {
      readonly kind: 'end'
      readonly status: number
    }
    | { readonly kind: 'ready'; };

/**
 Reads one complete protocol line into its record, or answers `undefined` for
 a line that carries no record.

 @param line - one line of the reader's standard output, without its newline

 @returns the record, or {@link NOT_A_DETACHED_RECORD}

 @throws Error when a status record carries no integer

 @example
 ```ts
 detachedRecordOfLine('MVM1 END 0'); // { kind: 'end', status: 0 }
 ```
 */
export function detachedRecordOfLine(line: string,): DetachedRecord | typeof NOT_A_DETACHED_RECORD {
  /**
   Prefix with its trailing space.
   */
  const prefix = `${DETACHED_RECORD_PREFIX} `;
  if (!line.startsWith(prefix,))
    return NOT_A_DETACHED_RECORD;
  /**
   Record words after the prefix.
   */
  const rest = line.slice(prefix.length,);
  /**
   First space after the stream word.
   */
  const space = rest.indexOf(' ',);
  /**
   Stream word and payload.
   */
  const word = (space === (-1)) ? rest : rest.slice(
    0,
    space,
  );
  /**
   Payload after the stream word.
   */
  const payload = (space === (-1)) ? '' : rest.slice(space + 1,);
  if (word === 'READY')
    return { kind: 'ready', };
  if (word === 'END') {
    /**
     Status the command ended with.
     */
    const status = Math.trunc(Number(payload,),);
    if (!Number.isInteger(status,))
      throw new Error(`the detached runner sent an END record that holds no status: ${line}`,);
    return {
      kind: 'end',
      status,
    };
  }
  if ((word === 'OUT') || (word === 'ERR')) {
    return {
      bytes: Buffer.from(
        payload,
        'base64',
      ),
      kind: (word === 'OUT') ? 'output' : 'error',
    };
  }
  return NOT_A_DETACHED_RECORD;
}

//endregion Records
