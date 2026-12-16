/**
 Default sinks the child manager uses when the caller injects none: the
 process-signal forwarder and the terminal-clear writer.

 Kept apart from the child manager so that module stays within the line cap;
 neither default reads the manager's state.

 @module
 */

//region Process signal

/**
 Default process-signal function: forwards to `process.kill`.
 
 Wrapped in a named function so the call site reads naturally and so the
 dependency-injection points stay symmetric.
 
 @param pid - target pid; negative values address the matching process group on POSIX
 
 @param signal - signal name (`'SIGTERM'`, `'SIGHUP'`, ...) or numeric signal id
 
 @example
 ```ts
 defaultProcessSignal({ pid: -1234, signal: 'SIGTERM', },);
 ```
 */
export function defaultProcessSignal(
  {
    pid,
    signal,
  }: {
    readonly pid: number;
    readonly signal: NodeJS.Signals | number;
  },
): void {
  process.kill(
    pid,
    signal,
  );
}

//endregion Process signal

//region Terminal clear

/**
 Code point of the ESC (escape) control character. Named so the
 `magic-numbers` lint does not fire on the inline literal and so the
 intent (the standard 0x1B C0 control) is grep-able in one spot.
 */
const ESC_CODE_POINT: number = 0x1B;

/**
 ESC character built from {@link ESC_CODE_POINT}. Hoisted as a named
 constant so the {@link defaultWriteClear} body stays free of raw escape-sequence
 literals.
 */
const ESC: string = String.fromCodePoint(ESC_CODE_POINT,);

/**
 Default terminal-clear function: writes the terminal-clear escape to stdout.
 
 `${ESC}[2J` clears the screen and `${ESC}[H` moves the cursor home;
 matches `watchexec --clear=clear` and `clear(1)`.
 
 @example
 ```ts
 defaultWriteClear();
 ```
 */
export function defaultWriteClear(): void {
  process.stdout
    .write(`${ESC}[2J${ESC}[H`,);
}

//endregion Terminal clear
