public static class MvmRelay
{
    private static int activeConnections = 0;
    private static long lastActivityTicks = System.DateTime.UtcNow.Ticks;
    private static readonly int ConnectTimeoutMilliseconds = __CONNECT_TIMEOUT__;
    private static readonly long IdleExitTicks = System.TimeSpan.FromMilliseconds(__IDLE_EXIT__).Ticks;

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
}
