/**
 What is kept when a storage cannot be tried.

 @packageDocumentation
 */

import { logger, } from '@monochromatic-dev/logger-core/ts';

/**
 Lines kept of each output of a failed command: enough for a stack and the log lines before it.
 */
const SAID_LINES_KEPT = 200;

/**
 Lines of the kernel log that name a file system or a mount, kept from the whole log.
 */
const MOUNT_LINES_KEPT = 40;

/**
 Lines kept of the end of the kernel log, for what names none of them: a killed or a hung program.
 */
const KERNEL_LINES_KEPT = 120;

/**
 Gives the end of one output.

 @param said - what a command wrote

 @returns its last lines
 */
function endOf(said: string,): string {
  return said.trimEnd()
    .split('\n',)
    .slice(-SAID_LINES_KEPT,)
    .join('\n',);
}

/**
 Gives what a failed command said: the command, then the end of each output. `mvm` hands on what the guest wrote, its
 errors included, as its own two outputs.

 @param error - what was caught

 @returns the text
 */
function whatWasSaid(error: unknown,): string {
  if (Error.isError(error,)
    && ('stdout' in error)
    && ('stderr' in error)
    && ('cmd' in error)) {
    return [
      `Command failed: ${String(error.cmd,)}`,
      '--- end of its standard output',
      endOf(String(error.stdout,),),
      '--- end of its standard error',
      endOf(String(error.stderr,),),
    ].join('\n',);
  }
  return String(error,);
}

/**
 Gives the line the guest's shell reads to try one storage. It says the exit status on standard error, so a program
 that is killed, or ends without a word, is told apart.

 @param program - words that start the guest's program

 @param name - storage to try, one of the known names

 @returns the shell line

 @example
 ```ts
 guestRunLine({ program: '/opt/mp/node /opt/mp/src/guest-main.ts', name: 'control', },);
 ```
 */
export function guestRunLine(
  {
    program,
    name,
  }: {
    readonly program: string;
    readonly name: string
  },
): string {
  return `timeout 900 ${program} ${name}; status=$?; `
    + 'if [ "$status" -ne 0 ]; then echo "the guest\'s program exited with status $status" >&2; fi; exit "$status"';
}

/**
 The line the guest's shell reads for the kernel's log: what it says about mounts and file systems, then its end.
 */
export const KERNEL_LINES: string = "dmesg | grep -i -E 'cifs|smb|netfs|nfs|fuse|nbd|exfat|mount' "
  + `| tail -n ${String(MOUNT_LINES_KEPT,)}; echo '--- end of the whole kernel log'; dmesg | tail -n ${
    String(KERNEL_LINES_KEPT,)
  }`;

/**
 Gives the text of a storage's failure file.

 @param error - what trying the storage threw

 @param readKernel - reads the guest's kernel log about the storage

 @returns the text

 @example
 ```ts
 await failureReport({ error, readKernel: async () => await mvm(['exec', guest, KERNEL_LINES,],), },);
 ```
 */
export async function failureReport(
  {
    error,
    readKernel,
  }: {
    readonly error: unknown;
    readonly readKernel: () => Promise<string>
  },
): Promise<string> {
  /**
   The kernel's messages, or why they could not be read: a guest that died answers nothing.
   */
  const kernel = await (async function messages(): Promise<string> {
    try {
      return await readKernel();
    }
    catch (caught: unknown) {
      logger.warn(`the guest's kernel log could not be read: ${String(caught,)}`,);
      return `could not be read: ${String(caught,)}`;
    }
  })();
  return [
    whatWasSaid(error,),
    '--- the guest kernel messages',
    kernel.trimEnd(),
    '',
  ].join('\n',);
}
