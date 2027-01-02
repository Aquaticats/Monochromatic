/**
 The PowerShell relay program and the first line that names its port and host
 process.
 */


import { powerShellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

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
 Milliseconds one connection may carry no bytes either way before it is closed.
 The guest ssh client's keepalive interval is shorter, so a quiet live command
 keeps its connection.
 */
const RELAY_CONNECTION_IDLE_MILLISECONDS = 30_000;

/**
 Connections one relay serves at once: mvm opens one connection through a relay
 per guest ssh call, and one relay per command, push or pull.
 */
const RELAY_MAX_CONNECTIONS = 8;

/**
 The relay PowerShell program: a listener on an operating-system-chosen loopback
 port that serves every client on its own task, bounds each guest connect to
 {@link RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS}, and drops a connection when
 either side goes away.

 @param connectTimeoutMilliseconds - guest connect limit in milliseconds

 @param connectionIdleMilliseconds - connection idle limit in milliseconds

 @param guestAddress - guest address the relay reaches

 @param guestPort - guest SSH port

 @param idleExitMilliseconds - idle time before the relay exits

 @param maxConnections - connections served at once

 @returns PowerShell text

 @example
 ```ts
 const script = relayScript({ guestAddress: '172.24.16.42', guestPort: 22 });
 ```
 */
export function relayScript({
  connectionIdleMilliseconds = RELAY_CONNECTION_IDLE_MILLISECONDS,
  connectTimeoutMilliseconds = RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
  guestAddress,
  guestPort = 22,
  idleExitMilliseconds = RELAY_IDLE_EXIT_MILLISECONDS,
  maxConnections = RELAY_MAX_CONNECTIONS,
}: {
  readonly connectionIdleMilliseconds?: number;
  readonly connectTimeoutMilliseconds?: number;
  readonly guestAddress: string;
  readonly guestPort?: number;
  readonly idleExitMilliseconds?: number;
  readonly maxConnections?: number;
},): string {
  /**
   C# relay class compiled into the PowerShell host once per relay.
   */
  const csharp = `public static class MvmRelay
{
    private static int activeConnections = 0;
    private static long lastActivityTicks = System.DateTime.UtcNow.Ticks;
    private const int MaxConnections = ${String(maxConnections,)};
    private const int AcceptRetryMilliseconds = 100;
    private const int IdleCheckMilliseconds = 250;
    private static readonly int ConnectTimeoutMilliseconds = ${String(connectTimeoutMilliseconds,)};
    private static readonly long IdleExitTicks = System.TimeSpan.FromMilliseconds(${String(idleExitMilliseconds,)}).Ticks;
    private static readonly long ConnectionIdleTicks = System.TimeSpan.FromMilliseconds(${String(connectionIdleMilliseconds,)}).Ticks;

    public static int Run(string guestAddress, int guestPort)
    {
        System.Net.Sockets.TcpListener listener = new System.Net.Sockets.TcpListener(System.Net.IPAddress.Loopback, 0);
        listener.Start();
        int port = ((System.Net.IPEndPoint)listener.LocalEndpoint).Port;
        int pid = System.Diagnostics.Process.GetCurrentProcess().Id;
        System.Console.WriteLine("RELAY_LISTENING " + port + " " + pid);
        System.Console.Out.Flush();
        return Serve(listener, guestAddress, guestPort);
    }

    private static int Serve(System.Net.Sockets.TcpListener listener, string guestAddress, int guestPort)
    {
        System.Threading.Interlocked.Exchange(ref lastActivityTicks, System.DateTime.UtcNow.Ticks);
        while (true)
        {
            bool pending = false;
            try
            {
                pending = listener.Pending();
            }
            catch (System.Net.Sockets.SocketException error)
            {
                if (ListenerIsDead(error))
                {
                    ReportDeadListener(error);
                    return 1;
                }
                System.Threading.Thread.Sleep(AcceptRetryMilliseconds);
                continue;
            }
            catch (System.InvalidOperationException error)
            {
                ReportDeadListener(error);
                return 1;
            }
            if (pending)
            {
                System.Net.Sockets.TcpClient client;
                try
                {
                    client = listener.AcceptTcpClient();
                }
                catch (System.Net.Sockets.SocketException error)
                {
                    if (ListenerIsDead(error))
                    {
                        ReportDeadListener(error);
                        return 1;
                    }
                    System.Threading.Thread.Sleep(AcceptRetryMilliseconds);
                    continue;
                }
                catch (System.InvalidOperationException error)
                {
                    ReportDeadListener(error);
                    return 1;
                }
                if (System.Threading.Interlocked.Increment(ref activeConnections) > MaxConnections)
                {
                    System.Threading.Interlocked.Decrement(ref activeConnections);
                    try { client.Close(); } catch { }
                    continue;
                }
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

    private static void ReportDeadListener(System.Exception error)
    {
        System.Console.Error.WriteLine("mvm-relay: the listener stopped taking connections: " + error.Message);
    }

    private static bool ListenerIsDead(System.Net.Sockets.SocketException error)
    {
        System.Net.Sockets.SocketError code = error.SocketErrorCode;
        return code == System.Net.Sockets.SocketError.OperationAborted
            || code == System.Net.Sockets.SocketError.NotSocket
            || code == System.Net.Sockets.SocketError.InvalidArgument
            || code == System.Net.Sockets.SocketError.Shutdown;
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
            long[] lastConnectionActivity = new long[1];
            Touch(lastConnectionActivity);
            System.Threading.Tasks.Task toGuest = CopyAsync(clientStream, guestStream, lastConnectionActivity);
            System.Threading.Tasks.Task toClient = CopyAsync(guestStream, clientStream, lastConnectionActivity);
            System.Threading.Tasks.Task idle = WatchIdleAsync(lastConnectionActivity);
            await System.Threading.Tasks.Task.WhenAny(toGuest, toClient, idle).ConfigureAwait(false);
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

    private static void Touch(long[] lastConnectionActivity)
    {
        System.Threading.Interlocked.Exchange(ref lastConnectionActivity[0], System.DateTime.UtcNow.Ticks);
    }

    private static async System.Threading.Tasks.Task WatchIdleAsync(long[] lastConnectionActivity)
    {
        while (true)
        {
            await System.Threading.Tasks.Task.Delay(IdleCheckMilliseconds).ConfigureAwait(false);
            long idleTicks = System.DateTime.UtcNow.Ticks - System.Threading.Interlocked.Read(ref lastConnectionActivity[0]);
            if (idleTicks >= ConnectionIdleTicks)
            {
                return;
            }
        }
    }

    private static async System.Threading.Tasks.Task CopyAsync(System.Net.Sockets.NetworkStream from, System.Net.Sockets.NetworkStream to, long[] lastConnectionActivity)
    {
        byte[] buffer = new byte[16384];
        while (true)
        {
            int read;
            try { read = await from.ReadAsync(buffer, 0, buffer.Length).ConfigureAwait(false); }
            catch { return; }
            if (read <= 0) { return; }
            Touch(lastConnectionActivity);
            try { await to.WriteAsync(buffer, 0, read).ConfigureAwait(false); }
            catch { return; }
            Touch(lastConnectionActivity);
        }
    }
}
`;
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
