/**
 The PowerShell relay program and the first line that names its port and host
 process.
 */


import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

/**
 Milliseconds a relay bounds its own connection attempt to the guest: the guest
 may still be booting, and the client waiting on the relay must not hang.
 */
export const RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS = 1_500;

/**
 Milliseconds a relay with no connection stays alive before ending itself, so a
 relay left by a died caller does not stand forever.
 */
const RELAY_IDLE_EXIT_MILLISECONDS = 30_000;

/**
 The relay PowerShell program: a listener on an operating-system-chosen loopback
 port that serves every client on its own task, bounds each guest connect to
 {@link RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS}, and drops a connection when
 either side goes away.

 @param connectTimeoutMilliseconds - guest connect limit in milliseconds

 @param guestAddress - guest address the relay reaches

 @param guestPort - guest SSH port

 @param idleExitMilliseconds - idle time before the relay exits

 @returns PowerShell text

 @example
 ```ts
 const script = relayScript({ guestAddress: '172.24.16.42', guestPort: 22 });
 ```
 */
export function relayScript({
  connectTimeoutMilliseconds = RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
  guestAddress,
  guestPort = 22,
  idleExitMilliseconds = RELAY_IDLE_EXIT_MILLISECONDS,
}: {
  readonly connectTimeoutMilliseconds?: number;
  readonly guestAddress: string;
  readonly guestPort?: number;
  readonly idleExitMilliseconds?: number;
},): string {
  /**
   C# relay class compiled into the PowerShell host once per relay.
   */
  const csharp = `public static class MvmRelay
{
    private static int activeConnections = 0;
    private static long lastActivityTicks = System.DateTime.UtcNow.Ticks;
    private static readonly int ConnectTimeoutMilliseconds = ${String(connectTimeoutMilliseconds,)};
    private static readonly long IdleExitTicks = System.TimeSpan.FromMilliseconds(${String(idleExitMilliseconds,)}).Ticks;

    public static int Run(string guestAddress, int guestPort)
    {
        System.Net.Sockets.TcpListener listener = new System.Net.Sockets.TcpListener(System.Net.IPAddress.Loopback, 0);
        listener.Start();
        int port = ((System.Net.IPEndPoint)listener.LocalEndpoint).Port;
        int pid = System.Diagnostics.Process.GetCurrentProcess().Id;
        System.Console.WriteLine("RELAY_LISTENING " + port + " " + pid);
        System.Console.Out.Flush();
        System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
        while (true)
        {
            if (listener.Pending())
            {
                System.Net.Sockets.TcpClient client = listener.AcceptTcpClient();
                System.Threading.Interlocked.Increment(ref activeConnections);
                System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
                System.Threading.Tasks.Task.Run(() => HandleAsync(client, guestAddress, guestPort));
            }
            else
            {
                long idleTicks = System.DateTime.UtcNow.Ticks - System.Threading.Interlocked.Read(ref lastActivityTicks);
                if (System.Threading.Volatile.Read(ref activeConnections) <= 0 && idleTicks > IdleExitTicks)
                {
                    break;
                }
                System.Threading.Thread.Sleep(20);
            }
        }
        listener.Stop();
        return 0;
    }

    private static async System.Threading.Tasks.Task HandleAsync(System.Net.Sockets.TcpClient client, string guestAddress, int guestPort)
    {
        System.Net.Sockets.TcpClient guest = null;
        try
        {
            guest = new System.Net.Sockets.TcpClient();
            System.Threading.Tasks.Task connectTask = guest.ConnectAsync(guestAddress, guestPort);
            System.Diagnostics.Stopwatch waited = System.Diagnostics.Stopwatch.StartNew();
            while (!connectTask.IsCompleted)
            {
                if (waited.ElapsedMilliseconds >= ConnectTimeoutMilliseconds)
                {
                    try { guest.Close(); } catch { }
                    return;
                }
                try
                {
                    if (client.Client.Poll(0, System.Net.Sockets.SelectMode.SelectRead) && client.Client.Available == 0)
                    {
                        try { guest.Close(); } catch { }
                        return;
                    }
                }
                catch
                {
                    try { guest.Close(); } catch { }
                    return;
                }
                await System.Threading.Tasks.Task.Delay(25).ConfigureAwait(false);
            }
            if (connectTask.IsFaulted || connectTask.IsCanceled || !guest.Connected)
            {
                return;
            }
            System.Net.Sockets.NetworkStream clientStream = client.GetStream();
            System.Net.Sockets.NetworkStream guestStream = guest.GetStream();
            System.Threading.Tasks.Task toGuest = CopyAsync(clientStream, guestStream);
            System.Threading.Tasks.Task toClient = CopyAsync(guestStream, clientStream);
            await System.Threading.Tasks.Task.WhenAny(toGuest, toClient).ConfigureAwait(false);
        }
        catch { }
        finally
        {
            try { client.Close(); } catch { }
            if (guest != null) { try { guest.Close(); } catch { } }
            System.Threading.Interlocked.Decrement(ref activeConnections);
            System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
        }
    }

    private static async System.Threading.Tasks.Task CopyAsync(System.Net.Sockets.NetworkStream from, System.Net.Sockets.NetworkStream to)
    {
        byte[] buffer = new byte[16384];
        while (true)
        {
            int read;
            try { read = await from.ReadAsync(buffer, 0, buffer.Length).ConfigureAwait(false); }
            catch { return; }
            if (read <= 0) { return; }
            try { await to.WriteAsync(buffer, 0, read).ConfigureAwait(false); }
            catch { return; }
        }
    }
}`;
  /**
   C# source as base64, so the PowerShell program carries no here-string and
   stays short enough to pass through the remote command.
   */
  const sourceBase64 = Buffer.from(
    csharp,
    'utf8',
  )
    .toString('base64',);
  return [
    '# mvm-relay',
    "$ErrorActionPreference = 'Stop'",
    `$mvmSource = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('${sourceBase64}'))`,
    'Add-Type -TypeDefinition $mvmSource',
    `[void][MvmRelay]::Run(${powerShellQuote(guestAddress,)}, ${String(guestPort,)})`,
  ]
    .join('\n',);
}

/**
 What one relay's first line names: its loopback port and its host process
 number.
 */
export type RelayListening = {
  readonly port: number;
  readonly pid: number;
};

/**
 Marker when the relay has printed no listening line yet.
 */
export const NO_RELAY_LISTENING: unique symbol = Symbol('relay has printed no listening line');

/**
 Whether text holds digits only.

 @param text - text to check

 @returns whether every character is a decimal digit
 */
function digitsOnly(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if (!'0123456789'.includes(character,))
      return false;
  }
  return true;
}

/**
 What one relay's first line names: its loopback port and its host process
 number.

 @param stdout - relay standard output so far

 @returns port and process number, or the absent marker when the line has not arrived

 @example
 ```ts
 parseRelayListening('RELAY_LISTENING 51234 4242\n'); // { port: 51234, pid: 4242 }
 ```
 */
export function parseRelayListening(stdout: string,): RelayListening | typeof NO_RELAY_LISTENING {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    /**
     Prefix before the two numbers.
     */
    const prefix = 'RELAY_LISTENING ';
    if (!trimmed.startsWith(prefix,))
      continue;
    /**
     Two number words after the prefix.
     */
    const parts = trimmed.slice(prefix.length,)
      .split(' ',);
    if (parts.length !== 2)
      continue;
    /**
     Port and process number words.
     */
    const [portText, pidText] = parts;
    if ((portText === undefined) || (pidText === undefined)
      || (!digitsOnly(portText,))
      || (!digitsOnly(pidText,)))
      continue;
    return {
      pid: Number(pidText,),
      port: Number(portText,),
    };
  }
  return NO_RELAY_LISTENING;
}
