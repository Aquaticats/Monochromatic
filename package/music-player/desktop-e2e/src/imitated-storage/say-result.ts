/**
 Printing the guest's result.

 @packageDocumentation
 */

/**
 Writes a text to standard output, and waits until all of it has left this process: into a pipe, as the guest's caller
 reads it, only a part goes at once, and `process.exit` drops the rest.

 @param text - the whole of what is to be printed

 @example
 ```ts
 await sayResult('{"storage":"control"}\n',);
 process.exit(0,);
 ```
 */
export async function sayResult(text: string,): Promise<void> {
  // oxlint-disable-next-line promise/avoid-new -- the write reports its end through a callback only
  await new Promise<void>(function written(
    resolve,
    reject,
  ): void {
    process.stdout
      .write(
        text,
        function ended(error,): void {
          if (error)
            reject(error,);
          else
            resolve();
        },
      );
  },);
}
