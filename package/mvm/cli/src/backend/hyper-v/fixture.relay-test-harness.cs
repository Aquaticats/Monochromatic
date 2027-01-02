public static class MvmRelayTest
{
    private sealed class CaptureWriter : System.IO.TextWriter
    {
        private readonly object gate = new object();
        private readonly System.Text.StringBuilder text = new System.Text.StringBuilder();

        public override System.Text.Encoding Encoding
        {
            get { return System.Text.Encoding.UTF8; }
        }

        public override void Write(char value)
        {
            lock (this.gate)
            {
                this.text.Append(value);
            }
        }

        public override void Write(string value)
        {
            lock (this.gate)
            {
                this.text.Append(value);
            }
        }

        public string Text()
        {
            lock (this.gate)
            {
                return this.text.ToString();
            }
        }
    }

    private static int StartRelay(string guestAddress, int guestPort, out System.Threading.Thread thread, out CaptureWriter output)
    {
        System.IO.TextWriter original = System.Console.Out;
        output = new CaptureWriter();
        System.Console.SetOut(output);
        thread = new System.Threading.Thread(delegate() { MvmRelay.Run(guestAddress, guestPort); });
        thread.IsBackground = true;
        thread.Start();
        System.DateTime deadline = System.DateTime.UtcNow.AddSeconds(10);
        while (System.DateTime.UtcNow < deadline)
        {
            string captured = output.Text();
            int newline = captured.IndexOf('\n');
            if (newline >= 0)
            {
                string line = captured.Substring(0, newline).Trim();
                if (line.StartsWith("RELAY_LISTENING "))
                {
                    string[] parts = line.Split(' ');
                    System.Console.SetOut(original);
                    if (parts.Length != 3)
                    {
                        throw new System.Exception("bad relay listening line: " + line);
                    }
                    return System.Int32.Parse(parts[1], System.Globalization.CultureInfo.InvariantCulture);
                }
            }
            if (!thread.IsAlive)
            {
                break;
            }
            System.Threading.Thread.Sleep(20);
        }
        System.Console.SetOut(original);
        throw new System.Exception("relay printed no listening line; output: " + output.Text());
    }

    private static System.Net.Sockets.Socket OpenClient(int port, int timeoutMilliseconds)
    {
        System.Net.Sockets.Socket client = new System.Net.Sockets.Socket(System.Net.Sockets.AddressFamily.InterNetwork, System.Net.Sockets.SocketType.Stream, System.Net.Sockets.ProtocolType.Tcp);
        client.ReceiveTimeout = timeoutMilliseconds;
        client.Connect(new System.Net.IPEndPoint(System.Net.IPAddress.Loopback, port));
        return client;
    }

    public static string RunFailedAccept(string guestAddress, int guestPort, string fillerPath)
    {
        System.Threading.Thread relay;
        CaptureWriter output;
        int port = StartRelay(guestAddress, guestPort, out relay, out output);
        System.Net.Sockets.Socket client = new System.Net.Sockets.Socket(System.Net.Sockets.AddressFamily.InterNetwork, System.Net.Sockets.SocketType.Stream, System.Net.Sockets.ProtocolType.Tcp);
        System.Collections.Generic.List<System.IO.FileStream> fillers = new System.Collections.Generic.List<System.IO.FileStream>();
        bool exhausted = false;
        try
        {
            while (true)
            {
                fillers.Add(new System.IO.FileStream(fillerPath, System.IO.FileMode.OpenOrCreate, System.IO.FileAccess.ReadWrite, System.IO.FileShare.ReadWrite));
            }
        }
        catch (System.IO.IOException)
        {
            exhausted = true;
        }
        if (!exhausted)
        {
            throw new System.Exception("could not fill the descriptor table");
        }
        client.Connect(new System.Net.IPEndPoint(System.Net.IPAddress.Parse(guestAddress), port));
        System.Threading.Thread.Sleep(1000);
        if (!relay.IsAlive)
        {
            throw new System.Exception("relay ended after an accept failed with no descriptor free");
        }
        int released = 0;
        for (int index = fillers.Count - 1; index >= 0 && released < 8; index -= 1)
        {
            fillers[index].Dispose();
            released += 1;
        }
        byte[] buffer = new byte[64];
        client.ReceiveTimeout = 5000;
        int read = client.Receive(buffer);
        client.Dispose();
        foreach (System.IO.FileStream filler in fillers)
        {
            try { filler.Dispose(); } catch { }
        }
        if (read <= 0)
        {
            throw new System.Exception("client received nothing after the relay recovered from the failed accept");
        }
        return "FAILED_ACCEPT_OK";
    }

    public static string RunSilentConnection(string guestAddress, int guestPort)
    {
        System.Threading.Thread relay;
        CaptureWriter output;
        int port = StartRelay(guestAddress, guestPort, out relay, out output);
        System.Net.Sockets.Socket client = OpenClient(port, 5000);
        byte[] buffer = new byte[16];
        int read;
        try
        {
            read = client.Receive(buffer);
        }
        catch (System.Net.Sockets.SocketException error)
        {
            if (error.SocketErrorCode == System.Net.Sockets.SocketError.ConnectionReset)
            {
                read = 0;
            }
            else if (error.SocketErrorCode == System.Net.Sockets.SocketError.TimedOut)
            {
                throw new System.Exception("a connection whose two ends send nothing stayed open");
            }
            else
            {
                throw;
            }
        }
        client.Dispose();
        if (read != 0)
        {
            throw new System.Exception("a silent connection received bytes instead of being closed");
        }
        return "SILENT_CLOSED";
    }

    public static string RunMaxConnections(string guestAddress, int guestPort, int maxConnections)
    {
        System.Threading.Thread relay;
        CaptureWriter output;
        int port = StartRelay(guestAddress, guestPort, out relay, out output);
        System.Collections.Generic.List<System.Net.Sockets.Socket> clients = new System.Collections.Generic.List<System.Net.Sockets.Socket>();
        byte[] buffer = new byte[16];
        for (int index = 0; index < maxConnections; index += 1)
        {
            System.Net.Sockets.Socket client = OpenClient(port, 5000);
            int read = client.Receive(buffer);
            if (read <= 0)
            {
                throw new System.Exception("connection " + index + " below the bound was closed");
            }
            clients.Add(client);
        }
        System.Net.Sockets.Socket extra = new System.Net.Sockets.Socket(System.Net.Sockets.AddressFamily.InterNetwork, System.Net.Sockets.SocketType.Stream, System.Net.Sockets.ProtocolType.Tcp);
        extra.ReceiveTimeout = 2000;
        int extraRead;
        try
        {
            extra.Connect(new System.Net.IPEndPoint(System.Net.IPAddress.Parse(guestAddress), port));
            extraRead = extra.Receive(buffer);
        }
        catch (System.Net.Sockets.SocketException error)
        {
            if (error.SocketErrorCode == System.Net.Sockets.SocketError.ConnectionReset)
            {
                extraRead = 0;
            }
            else if (error.SocketErrorCode == System.Net.Sockets.SocketError.TimedOut)
            {
                throw new System.Exception("the connection above the bound stayed open");
            }
            else
            {
                throw;
            }
        }
        extra.Dispose();
        foreach (System.Net.Sockets.Socket client in clients)
        {
            client.Dispose();
        }
        if (extraRead != 0)
        {
            throw new System.Exception("the connection above the bound was served");
        }
        return "MAX_CONNECTIONS_OK";
    }
}
