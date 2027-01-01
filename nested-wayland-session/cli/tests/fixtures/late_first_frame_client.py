#!/usr/bin/env python3
"""A Wayland client that draws its first frame only when the test says so.

What: the script speaks the Wayland wire protocol itself over the compositor's socket. It creates one
      toplevel window, commits it without a buffer (a buffer is the block of pixels a window shows),
      and waits for a file named `draw` before it attaches one. Every input event it receives goes to the
      file `events.log`, one line each, in the order the compositor sent them.
Why:  a toolkit goes from "no buffer" to "buffer" at a moment no test controls. Here the test decides it,
      and reads what reached the client on each side of it.
In TS you'd write (pseudocode):
```ts
// A test client over net.createConnection that paints only when a flag file appears.
```
"""

# What: brings in standard library modules: `array` (typed number arrays), `os` (files), `select` (wait for
#       a socket to be readable), `socket` (Unix sockets), `struct` (numbers to bytes), `sys` (arguments).
# Why:  the wire protocol is bytes over a Unix socket, plus one file descriptor for the pixel memory.
# In TS you'd write (pseudocode):
# import net from "node:net"; import fs from "node:fs";
import array
import os
import select
import socket
import struct
import sys

# What: the display is object 1; every other object takes the next number when it is made.
# Why:  the compositor refuses a new object whose number skips one, so no number can be fixed ahead.
# In TS you'd write (pseudocode):
# const DISPLAY = 1;
DISPLAY = 1


class Client:
    """What: the connection and what it has learned from the compositor.
    Why: event handling and requests share the socket, the unread bytes and the window size.
    In TS you'd write (pseudocode):
    ```ts
    class Client { socket; log; pending: Buffer; size: [number, number]; }
    ```
    """

    def __init__(self, directory):
        """What: connects to the display named by the environment and opens the event log.
        Why: the compositor starts this script with `WAYLAND_DISPLAY` set to its own socket.
        In TS you'd write (pseudocode):
        ```ts
        constructor(directory: string) { this.socket = net.createConnection(path); }
        ```
        """
        # What: `os.environ[...]` reads one environment variable; `os.path.join` joins path parts.
        # Why:  the display socket lives in the runtime directory under the display's name.
        # In TS you'd write (pseudocode):
        # const path = join(process.env.XDG_RUNTIME_DIR, process.env.WAYLAND_DISPLAY);
        path = os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"])
        # What: a Unix stream socket, connected to that path.
        # Why:  this is the whole Wayland connection.
        # In TS you'd write (pseudocode):
        # this.socket = net.createConnection(path);
        self.socket = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.socket.connect(path)
        # What: `buffering=1` writes each line to the file as soon as it ends.
        # Why:  the test reads the log while this script runs.
        # In TS you'd write (pseudocode):
        # this.log = fs.openSync(join(directory, "events.log"), "a");
        self.log = open(os.path.join(directory, "events.log"), "a", buffering=1, encoding="utf-8")
        # What: `b""` is an empty byte string; the dict maps a global's interface name to its number.
        # Why:  a read may end in the middle of a message, and globals are bound by number.
        # In TS you'd write (pseudocode):
        # this.pending = Buffer.alloc(0); this.globals = new Map(); this.done = new Set();
        self.pending = b""
        self.globals = {}
        self.done = set()
        self.last_id = DISPLAY
        # What: `0` stands for an object not yet made; no real object has that number.
        # Why:  events are matched against these numbers.
        # In TS you'd write (pseudocode):
        # this.registry = 0; this.wmBase = 0;
        self.registry = self.seat = self.shm = self.wm_base = self.compositor = 0
        self.surface = self.xdg_surface = self.toplevel = self.pointer = self.keyboard = 0
        self.callbacks = set()
        self.size = (400, 300)
        self.closed = False

    def new_id(self):
        """What: hands out the next object number.
        Why: the compositor expects them in order.
        In TS you'd write (pseudocode):
        ```ts
        newId(): number { return ++this.lastId; }
        ```
        """
        # What: `+=` adds to the field.
        # Why:  no number is used twice.
        # In TS you'd write (pseudocode):
        # this.lastId += 1;
        self.last_id += 1
        return self.last_id

    def send(self, target, opcode, payload=b"", descriptor=None):
        """What: sends one request: object number, then size and opcode in one word, then arguments.
        Why: every request has this shape; `create_pool` also passes a file descriptor beside the bytes.
        In TS you'd write (pseudocode):
        ```ts
        send(target: number, opcode: number, payload = Buffer.alloc(0), descriptor?: number): void
        ```
        """
        # What: `struct.pack("=II", a, b)` makes 8 bytes from two unsigned 32-bit numbers in this machine's
        #       byte order; `<< 16` moves the size into the upper half of the second.
        # Why:  that is the Wayland message header.
        # In TS you'd write (pseudocode):
        # const message = Buffer.concat([header(target, ((8 + payload.length) << 16) | opcode), payload]);
        message = struct.pack("=II", target, ((8 + len(payload)) << 16) | opcode) + payload
        if descriptor is None:
            self.socket.sendall(message)
        else:
            # What: `send_fds` sends bytes with an open file beside them.
            # Why:  the compositor maps that file to read the pixels.
            # In TS you'd write (pseudocode):
            # this.socket.sendWithDescriptors(message, [descriptor]);
            socket.send_fds(self.socket, [message], [descriptor])

    def receive(self):
        """What: reads once from the socket and handles every whole message now buffered.
        Why: events must be answered (ping, configure) and recorded.
        In TS you'd write (pseudocode):
        ```ts
        receive(): void
        ```
        """
        # What: `recv_fds` reads bytes and any descriptors sent with them; the keyboard's keymap is one.
        # Why:  an unclaimed descriptor is closed here so none piles up.
        # In TS you'd write (pseudocode):
        # const [chunk, descriptors] = this.socket.readWithDescriptors();
        chunk, descriptors, _flags, _address = socket.recv_fds(self.socket, 4096, 8)
        for descriptor in descriptors:
            os.close(descriptor)
        if not chunk:
            self.closed = True
            return
        self.pending += chunk
        while len(self.pending) >= 8:
            # What: `unpack_from` reads two numbers from the start of the bytes; `>> 16` and `& 0xFFFF` split
            #       the second into size and opcode.
            # Why:  the size says where this message ends.
            # In TS you'd write (pseudocode):
            # const [target, word] = readHeader(this.pending);
            target, word = struct.unpack_from("=II", self.pending)
            size, opcode = word >> 16, word & 0xFFFF
            if len(self.pending) < size:
                return
            # What: `data[a:b]` copies the bytes from a up to b.
            # Why:  split the arguments off and keep the rest for the next round.
            # In TS you'd write (pseudocode):
            # const body = this.pending.subarray(8, size); this.pending = this.pending.subarray(size);
            body, self.pending = self.pending[8:size], self.pending[size:]
            self.handle(target, opcode, body)

    def handle(self, target, opcode, body):
        """What: acts on one event and records the input events.
        Why: the log is what the test judges delivery by.
        In TS you'd write (pseudocode):
        ```ts
        handle(target: number, opcode: number, body: Buffer): void
        ```
        """
        # What: `array.array("I", body[...])` views the whole 4-byte words of the arguments as numbers.
        # Why:  every argument read below is a 32-bit number, except the registry's interface name.
        # In TS you'd write (pseudocode):
        # const words = new Uint32Array(body);
        words = array.array("I", body[: len(body) // 4 * 4])
        if target == DISPLAY and opcode == 0:
            # What: `raise` throws; `repr` of the bytes shows the message.
            # Why:  a protocol error ends the connection, and the test needs to see why.
            # In TS you'd write (pseudocode):
            # throw new Error(`protocol error: ${body}`);
            raise RuntimeError(f"protocol error: {body!r}")
        elif target == self.registry and opcode == 0:
            # What: the name is stored with its length, which counts a closing zero byte.
            # Why:  globals are bound by their number, found by interface name.
            # In TS you'd write (pseudocode):
            # this.globals.set(body.toString("utf8", 8, 8 + words[1] - 1), words[0]);
            self.globals[body[8 : 8 + words[1] - 1].decode("ascii")] = words[0]
        elif target in self.callbacks:
            self.done.add(target)
        elif target == self.wm_base and opcode == 0:
            self.send(self.wm_base, 3, struct.pack("=I", words[0]))
        elif target == self.xdg_surface and opcode == 0:
            self.send(self.xdg_surface, 4, struct.pack("=I", words[0]))
        elif target == self.toplevel and opcode == 0 and words[0] > 0 and words[1] > 0:
            self.size = (words[0], words[1])
        elif target == self.toplevel and opcode == 1:
            self.closed = True
        elif target == self.pointer and opcode == 0:
            self.log.write("enter\n")
        elif target == self.pointer and opcode == 2:
            self.log.write("motion\n")
        elif target == self.pointer and opcode == 3:
            # What: `f"...{x}..."` is a template string.
            # Why:  words 2 and 3 are the button code and 1 for pressed, 0 for released.
            # In TS you'd write (pseudocode):
            # this.log.write(`button ${words[2]} ${words[3]}\n`);
            self.log.write(f"button {words[2]} {words[3]}\n")
        elif target == self.pointer and opcode == 4:
            self.log.write("axis\n")
        elif target == self.keyboard and opcode == 3:
            self.log.write(f"key {words[2]} {words[3]}\n")

    def roundtrip(self):
        """What: asks for a sync callback and reads until it arrives.
        Why: everything the compositor sent before it, and everything this client sent before it, is then done.
        In TS you'd write (pseudocode):
        ```ts
        roundtrip(): void
        ```
        """
        callback = self.new_id()
        self.callbacks.add(callback)
        self.send(DISPLAY, 0, struct.pack("=I", callback))
        while callback not in self.done and not self.closed:
            self.receive()

    def bind(self, interface, version):
        """What: creates the client's handle on one global of the compositor.
        Why: nothing can be asked of a global before it is bound.
        In TS you'd write (pseudocode):
        ```ts
        bind(interfaceName: string, version: number): number
        ```
        """
        # What: `.encode()` makes bytes of the text; the zeros pad it to a multiple of four bytes.
        # Why:  that is how the wire carries a string.
        # In TS you'd write (pseudocode):
        # const name = Buffer.from(interfaceName + "\0"); const padded = padToFour(name);
        name = interface.encode("ascii") + b"\0"
        padded = name + b"\0" * (-len(name) % 4)
        payload = struct.pack("=II", self.globals[interface], len(name)) + padded
        new_id = self.new_id()
        self.send(self.registry, 0, payload + struct.pack("=II", version, new_id))
        return new_id

    def draw(self):
        """What: makes shared pixel memory, wraps it in a buffer, attaches it and commits.
        Why: this is the first frame: from here the window has an extent.
        In TS you'd write (pseudocode):
        ```ts
        draw(): void
        ```
        """
        width, height = self.size
        stride = width * 4
        # What: `memfd_create` makes a file that lives in memory; `ftruncate` sets its length, all zeros.
        # Why:  zeros are a black window, which is enough.
        # In TS you'd write (pseudocode):
        # const descriptor = createMemoryFile(stride * height);
        descriptor = os.memfd_create("late-first-frame")
        os.ftruncate(descriptor, stride * height)
        pool, buffer = self.new_id(), self.new_id()
        self.send(self.shm, 0, struct.pack("=Ii", pool, stride * height), descriptor)
        # What: offset 0, the size, the bytes per row, and format 1 (xrgb8888).
        # Why:  describe the pixels inside the pool.
        # In TS you'd write (pseudocode):
        # pool.createBuffer(0, width, height, stride, Format.Xrgb8888);
        self.send(pool, 0, struct.pack("=IiiiiI", buffer, 0, width, height, stride, 1))
        self.send(self.surface, 1, struct.pack("=Iii", buffer, 0, 0))
        self.send(self.surface, 2, struct.pack("=iiii", 0, 0, width, height))
        self.send(self.surface, 6)
        os.close(descriptor)


def main():
    """What: sets the window up without a buffer, then draws once the test creates `draw`.
    Why: the two halves of the test are the two sides of that moment.
    In TS you'd write (pseudocode):
    ```ts
    function main(): void
    ```
    """
    # What: `sys.argv[1]` is the first command line argument.
    # Why:  the test names its private directory.
    # In TS you'd write (pseudocode):
    # const directory = process.argv[2];
    directory = sys.argv[1]
    client = Client(directory)
    client.registry = client.new_id()
    client.send(DISPLAY, 1, struct.pack("=I", client.registry))
    client.roundtrip()
    client.compositor = client.bind("wl_compositor", 4)
    client.shm = client.bind("wl_shm", 1)
    client.wm_base = client.bind("xdg_wm_base", 1)
    client.seat = client.bind("wl_seat", 5)
    client.pointer = client.new_id()
    client.send(client.seat, 0, struct.pack("=I", client.pointer))
    client.keyboard = client.new_id()
    client.send(client.seat, 1, struct.pack("=I", client.keyboard))
    client.surface = client.new_id()
    client.send(client.compositor, 0, struct.pack("=I", client.surface))
    client.xdg_surface = client.new_id()
    client.send(client.wm_base, 2, struct.pack("=II", client.xdg_surface, client.surface))
    client.toplevel = client.new_id()
    client.send(client.xdg_surface, 1, struct.pack("=I", client.toplevel))
    # What: opcode 6 on a surface is `commit`, sent here with no buffer attached.
    # Why:  the compositor configures the window and gives it keyboard focus, but it has no pixels.
    # In TS you'd write (pseudocode):
    # surface.commit();
    client.send(client.surface, 6)
    client.roundtrip()
    client.roundtrip()
    client.log.write("waiting\n")
    drawn = False
    while not client.closed:
        if not drawn and os.path.exists(os.path.join(directory, "draw")):
            # What: the roundtrip first records whatever was sent to the client until now.
            # Why:  every line above `drawing` in the log came before the first frame.
            # In TS you'd write (pseudocode):
            # client.roundtrip(); log("drawing"); client.draw();
            client.roundtrip()
            client.log.write("drawing\n")
            client.draw()
            client.roundtrip()
            client.log.write("drawn\n")
            drawn = True
        # What: `select` waits until the socket has bytes, or 20 ms pass.
        # Why:  the loop must also notice the `draw` file.
        # In TS you'd write (pseudocode):
        # await Promise.race([readable(client.socket), sleep(20)]);
        readable, _writable, _failed = select.select([client.socket], [], [], 0.02)
        if readable:
            client.receive()


main()
