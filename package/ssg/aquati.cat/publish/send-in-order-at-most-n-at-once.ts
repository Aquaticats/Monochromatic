/**
 Sending a list of commands with a bound on how many run at once, in the order given.

 Split from `aws-publish.ts`, whose upload and prune phases use it, so that file stays about the publish's sequence.
 Each command is one `aws` CLI process whose own start is most of its time, which is why running several at once
 pays (run 47640041787 sent 245 commands one at a time in 201 s; side by side, run 47643024240 took 81 s).

 @module
 */

/**
 Send commands with at most a given number running at once, starting them in the
 order given.

 Each runner takes the next command when its last one ends, so the commands start
 in order and the publish records them in that order. After the first failure no
 command starts; the ones still running are waited for, and then that failure is
 thrown, so nothing runs on once the publish has reported it.

 @internal

 @param commands - argument vectors, in the order to start them

 @param atOnce - how many may run at the same time

 @param send - sends one command and records it

 @throws AwsPublishError, the first failure `send` raised, once every running
   command has ended

 @example
 ```ts
 await sendAtMostAtOnce({ commands: uploads, atOnce: availableParallelism(), send });
 ```
 */
export async function sendAtMostAtOnce(
  {
    commands,
    atOnce,
    send,
  }: {
    readonly commands: readonly (readonly string[])[];
    readonly atOnce: number;
    readonly send: (argv: readonly string[],) => Promise<string>;
  },
): Promise<void> {
  /**
   One cursor every runner takes its next command from.
   */
  const queue = commands.values();
  /**
   Failures the runners met, the first of which is thrown.
   */
  const failures: unknown[] = [];
  /**
   Send commands from the shared cursor until it is empty or a command has failed.
   */
  async function runner(): Promise<void> {
    for (let next = queue.next(); next.done !== true; next = queue.next()) {
      if (failures.length > 0)
        return;
      try {
        // oxlint-disable-next-line no-await-in-loop -- each runner sends its commands one after another; how many runners there are is how many run at once
        await send(next.value,);
      }
      catch (failure) {
        failures.push(failure,);
        return;
      }
    }
  }
  await Promise.all(Array.from(
    { length: Math.min(
      atOnce,
      commands.length,
    ), },
    runner,
  ),);
  if (failures.length > 0)
    throw failures[0];
}
