"""listener: accepts connections on the loopback address and closes each one.

usage: python3 listener.py <port>

The probe's child connects here. Without a listener the connect fails with
ECONNREFUSED, which would hide the difference the probe is looking for.
"""
import socket
import sys

port = int(sys.argv[1]) if len(sys.argv) > 1 else 18080
s = socket.socket()
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind(("127.0.0.1", port))
s.listen(512)
print("listening on 127.0.0.1:%d" % port, flush=True)
while True:
    conn, _ = s.accept()
    conn.close()
