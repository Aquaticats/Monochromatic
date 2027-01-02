public static class MvmRelay
{
    private static int activeConnections = 0;
    private static long lastActivityTicks = System.DateTime.UtcNow.Ticks;
    private const int MaxConnections = __MAX_CONNECTIONS__;
    private const int AcceptRetryMilliseconds = 100;
    private const int IdleCheckMilliseconds = 250;
    private static readonly int ConnectTimeoutMilliseconds = __CONNECT_TIMEOUT__;
    private static readonly long IdleExitTicks = System.TimeSpan.FromMilliseconds(__IDLE_EXIT__).Ticks;
    private static readonly long ConnectionIdleTicks = System.TimeSpan.FromMilliseconds(__CONNECTION_IDLE__).Ticks;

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
