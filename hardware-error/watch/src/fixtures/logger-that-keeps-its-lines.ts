// The logger the controls pass in where the watcher takes one, so a control reads what was said.

import type { Logger, } from '@monochromatic-dev/logger-core/ts';

/**
 A logger that keeps every line logged through it, at whichever level.
 
 @param lines - the list the lines are appended to
 
 @returns the logger

 @example
 ```ts
 const said: string[] = [];
 const l = loggerInto(said,);
 ```
 */
export function loggerInto(lines: string[],): Logger {
  /**
   Keeps one line.
   
   @param message - the line
   
   @example
   ```ts
   keep('RECORD-FAILED ...',);
   ```
   */
  function keep(message: string,): void {
    lines.push(message,);
  }

  return {
    debug: keep,
    error: keep,
    fatal: keep,
    info: keep,
    trace: keep,
    warn: keep,
    flush: function flush(): Promise<void> {
      return Promise.resolve();
    },
  };
}
