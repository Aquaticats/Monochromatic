# What:  the control of the gate image's download step: it runs `browserslist-data-download.py` against a registry and a
#        name resolution of its own, inside a container with no network, and holds the step to two promises.
# Why:   one address of a name may answer nothing while a later one serves the file, which is ordinary on a machine whose
#        second address family goes nowhere, and the step must reach the address that answers inside the one bound it
#        already has. Whatever answers nothing must still end the build at that bound with the step's own sentence.
# How:   the container is the control's own network namespace. `/etc/hosts` gives each case's name the addresses the case
#        asks for, `/etc/nsswitch.conf` has the files backend answer for it, and every address but the last one the name
#        resolves to gets a listener that accepts nothing: its accept queue is filled and left filled, so the kernel drops
#        the SYN of any further connect and the address answers nothing at all. The last address runs a registry serving
#        what the case asks for. The program is then run with REGISTRY pointed at that name.
# Run:   `python browserslist-data-download-control.py` as root in `native-test-base/control.Containerfile`, no network,
#        one line per case, and exit status 0 only when every case did what it says.
import base64
import hashlib
import http.server
import importlib.util
import json
import os
import pathlib
import socket
import sys
import threading
import time

# The program under test, in this file's own folder.
PROGRAM_PATH = pathlib.Path(__file__).with_name("browserslist-data-download.py")

# The one npm package every case downloads, at the version of the lock entry the incident of 2026-11-29 named
# (browserslist-data.lock.json pins caniuse-lite 1.0.30001820), so the step's own sentence reads as it read in the gate.
# The integrities below are the control's own, taken from the bytes its registry serves, which are a stand-in for a real
# tarball and say nothing about the registry's.
PACKAGE = "caniuse-lite"
VERSION = "1.0.30001820"

# The bytes every case that is not about a body's bytes has its registry serve, and a second text whose digest is not the
# lock's. Both are stand-ins: no claim here rests on what a real npm tarball holds.
STAND_IN_TARBALL = b"a stand-in for a registry tarball, and no tarball of the registry"
OTHER_BYTES = b"a stand-in for the tampered answer the integrity check refuses"

# Ports the cases' listeners take: one per case, so a connect a failing case leaves waiting can never land on a listener a
# later case made. Nothing this image runs holds 18080 upward, and the container has no other network.
FIRST_CASE_PORT = 18080

# Largest count of connections one listener's accept queue is filled with before the control gives up: a Linux accept
# queue holds `listen`'s backlog plus one, and `listen(0)` asks for none, so a listener that answered this many connects
# is not the unanswering address the case says it is.
MAXIMUM_QUEUED_CONNECTIONS = 16

# How long the control waits for one connect it expects to be answered by nothing, which is far longer than a loopback
# handshake that is answered takes (a fraction of a millisecond) and short enough to keep the setup of a case small.
PROBE_BOUND_SECONDS = 1.0

# Bytes one registry writes at a time to a body longer than the reader's limit, so the control never holds that body.
CHUNK_BYTES = 1024 * 1024

# Where a case that answers a redirect says the file has moved to, which the build must refuse to follow.
REDIRECTED_TO = "http://elsewhere.test/caniuse-lite-1.0.30001820.tgz"


class ControlError(Exception):
    """A case that could not be set up as it says it is, which is a failure of the control and never of the step."""


def digest_of(body):
    """The lock's integrity text of some bytes, in the form the lock and the step's own refusal write it.

    @param body - bytes a registry serves or the lock pins
    @returns `sha512-<base64>` of those bytes
    """
    return "sha512-" + base64.b64encode(hashlib.sha512(body).digest()).decode()


class Reply:
    """One answer a case's registry gives: a status, headers, and the body's bytes or a length of NUL bytes to write."""

    def __init__(self, status, body=b"", length=None, headers=()):
        """Take the answer's parts.

        @param status - HTTP status the answer carries
        @param body - the bytes to send, when `length` is absent
        @param length - a count of NUL bytes to send instead of `body`
        @param headers - `(name, value)` pairs to send beside the status
        """
        self.status = status
        self.body = body
        self.length = length
        self.headers = tuple(headers)

    def content_length(self):
        """The count of bytes this answer's body holds.

        @returns the length it writes, or the size of the bytes it sends
        """
        return self.length if self.length is not None else len(self.body)


class Answering(http.server.BaseHTTPRequestHandler):
    """The one request handler every case's registry answers with."""

    # An HTTP/1.1 answer carrying its own length, so the step's reader sees the body the case asked for.
    protocol_version = "HTTP/1.1"

    def do_GET(self):
        """Answer the step's one GET with this case's reply."""
        reply = self.server.reply
        self.send_response(reply.status)
        for name, value in reply.headers:
            self.send_header(name, value)
        self.send_header("Content-Length", str(reply.content_length()))
        self.end_headers()
        if reply.length is None:
            self.wfile.write(reply.body)
            return
        chunk = b"\0" * CHUNK_BYTES
        left = reply.length
        while left > 0:
            written = min(left, len(chunk))
            self.wfile.write(chunk[:written])
            left -= written

    def log_message(self, format, *arguments):
        """Keep the registry's own request lines off the control's output, which says one line per case."""
        return


class Registry(http.server.HTTPServer):
    """A registry answering on one address of the control's own, with the answer one case asks for."""

    allow_reuse_address = True

    def __init__(self, entry, reply):
        """Bind a registry to one resolved address.

        @param entry - an `addrinfo` of the address this case's name resolves to last, whose family and socket the
          registry takes
        @param reply - the answer every request gets
        """
        self.address_family = entry[0]
        self.reply = reply
        super().__init__(entry[4], Answering)


class Case:
    """One promise about the step: a name with these addresses, one registry answer, and what the step must do."""

    def __init__(self, name, addresses, port, reply=None, refusal_form=None, waits_for_the_whole_bound=False):
        """Take the case's shape.

        @param name - the name the case resolves, in the reserved `.test` domain
        @param addresses - the addresses the name resolves to, in the order the hosts file lists them; the last one
          answers and every one before it answers nothing
        @param port - the port the name's addresses hold the registry on
        @param reply - the answer the answering address's registry gives, absent when no address answers
        @param refusal_form - the line the step must end with, holding `{url}` where this case's own tarball URL goes,
          absent when the file must arrive
        @param waits_for_the_whole_bound - whether the step must spend the whole bound before it refuses
        """
        self.name = name
        self.addresses = tuple(addresses)
        self.port = port
        self.reply = reply
        self.refusal_form = refusal_form
        self.waits_for_the_whole_bound = waits_for_the_whole_bound

    def url(self):
        """The URL this case's registry is asked for, built as the step builds it.

        @returns the tarball's URL on this case's own name and port
        """
        return f"http://{self.name}:{self.port}/{PACKAGE}/-/{PACKAGE}-{VERSION}.tgz"

    def refusal(self):
        """The line the step must end with, with this case's own URL in it.

        @returns the exact line, absent when the file must arrive
        """
        if self.refusal_form is None:
            return None
        return self.refusal_form.replace("{url}", self.url())


def load_program():
    """Read the step's program from its file without running it.

    @returns the program as a module, whose constants the control sizes its own waits from
    """
    spec = importlib.util.spec_from_file_location("browserslist_data_download", PROGRAM_PATH)
    program = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(program)
    return program


def cases_of(program):
    """Every case, with the refusals the step's own constants make exact.

    @param program - the step's program, whose `MAX_TARBALL_BYTES` and `REQUEST_TIMEOUT_SECONDS` the refusals quote
    @returns the cases in the order the container runs them
    """
    no_answer = (
        f"{PACKAGE} {VERSION}: no complete answer within {program.REQUEST_TIMEOUT_SECONDS} seconds"
    )
    return (
        Case(
            name="answers-after-three-addresses-that-answer-nothing.test",
            addresses=("127.0.0.2", "127.0.0.3", "127.0.0.4", "127.0.0.8"),
            port=FIRST_CASE_PORT,
            reply=Reply(200, body=STAND_IN_TARBALL),
        ),
        Case(
            name="answers-after-an-address-family-that-answers-nothing.test",
            addresses=("127.0.0.8", "::1"),
            port=FIRST_CASE_PORT + 1,
            reply=Reply(200, body=STAND_IN_TARBALL),
        ),
        Case(
            name="answers-nothing.test",
            addresses=("127.0.0.2", "127.0.0.3"),
            port=FIRST_CASE_PORT + 2,
            refusal_form=no_answer,
            waits_for_the_whole_bound=True,
        ),
        Case(
            name="answers-not-200.test",
            addresses=("127.0.0.8",),
            port=FIRST_CASE_PORT + 3,
            reply=Reply(503, body=b"no tarball today"),
            refusal_form=f"{PACKAGE} {VERSION}: {{url}}: HTTP Error 503: Service Unavailable",
        ),
        Case(
            name="answers-a-redirect.test",
            addresses=("127.0.0.8",),
            port=FIRST_CASE_PORT + 4,
            reply=Reply(302, headers=(("Location", REDIRECTED_TO),)),
            refusal_form=(
                f"{PACKAGE} {VERSION}: {{url}}: "
                f"HTTP Error 302: redirected to {REDIRECTED_TO}, and this build follows no redirect"
            ),
        ),
        Case(
            name="answers-more-than-the-reader-takes.test",
            addresses=("127.0.0.8",),
            port=FIRST_CASE_PORT + 5,
            reply=Reply(200, length=program.MAX_TARBALL_BYTES + 1),
            refusal_form=(
                f"{PACKAGE} {VERSION}: the download is longer than the reader's {program.MAX_TARBALL_BYTES} bytes"
            ),
        ),
        Case(
            name="answers-other-bytes.test",
            addresses=("127.0.0.8",),
            port=FIRST_CASE_PORT + 6,
            reply=Reply(200, body=OTHER_BYTES),
            refusal_form=(
                f"{PACKAGE} {VERSION}: the download is {digest_of(OTHER_BYTES)}, "
                f"the lock pins {digest_of(STAND_IN_TARBALL)}"
            ),
        ),
    )


def lock_text_of(case):
    """The lock text the step is handed for one case, pinning the bytes a case that arrives must match.

    @param case - the case the step is run for
    @returns the text of a lock holding one pinned package
    """
    return json.dumps({
        PACKAGE: {
            "version": VERSION,
            "integrity": digest_of(STAND_IN_TARBALL),
        },
    })


def write_name_resolution(case):
    """Give this case's name its addresses, and the files backend alone the answer for it.

    `hosts: files` alone is what makes the answer this file's: this image's `/etc/nsswitch.conf` asks the name service of
    a service manager first, and in a container that manager is not there, so that answer alone would decide.

    @param case - the case whose name and addresses are written
    """
    pathlib.Path("/etc/nsswitch.conf").write_text("hosts: files\n", encoding="utf-8")
    lines = ["127.0.0.1\tlocalhost\n", "::1\tlocalhost\n"]
    lines.extend(f"{address}\t{case.name}\n" for address in case.addresses)
    pathlib.Path("/etc/hosts").write_text("".join(lines), encoding="utf-8")


def connect_that_answers_nothing(entry):
    """Fill one address's accept queue and leave it filled, so a further connect to it is answered by nothing.

    A listener that never accepts holds its `backlog + 1` established connections in the accept queue; Linux drops the
    SYN of every connect after them, which is an address that answers nothing rather than one that refuses: the address
    and its port are the control's own, and nothing on this machine's network is touched.

    @param entry - an `addrinfo` of the address that must answer nothing
    @returns the listener and the connections holding its queue, which the case closes when it ends
    """
    family, socktype, proto = entry[0], entry[1], entry[2]
    listener = socket.socket(family, socktype, proto)
    listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    listener.bind(entry[4])
    listener.listen(0)
    holding = []
    for _attempt in range(MAXIMUM_QUEUED_CONNECTIONS):
        probe = socket.socket(family, socktype, proto)
        probe.settimeout(PROBE_BOUND_SECONDS)
        try:
            probe.connect(entry[4])
        except socket.timeout:
            probe.close()
            return listener, holding
        holding.append(probe)
    listener.close()
    for probe in holding:
        probe.close()
    raise ControlError(
        f"{entry[4][0]} {entry[4][1]}: every one of {MAXIMUM_QUEUED_CONNECTIONS} connects was answered, so this is not an address that answers nothing"
    )


def show_that_it_answers_nothing(entry):
    """Ask one unanswering address for a connection and report that nothing answered it.

    @param entry - an `addrinfo` of the address that must answer nothing
    @returns the seconds the probe waited before it gave up
    """
    probe = socket.socket(entry[0], entry[1], entry[2])
    probe.settimeout(PROBE_BOUND_SECONDS)
    started = time.monotonic()
    try:
        probe.connect(entry[4])
    except socket.timeout:
        return time.monotonic() - started
    finally:
        probe.close()
    raise ControlError(f"{entry[4][0]} {entry[4][1]}: a connect was answered, so this address does not answer nothing")


def serve(entry, reply):
    """Start a registry on one address and serve it from a thread of its own.

    @param entry - an `addrinfo` of the address the registry binds
    @param reply - the answer every request gets
    @returns the registry, which the case shuts down when it ends
    """
    registry = Registry(entry, reply)
    threading.Thread(target=registry.serve_forever, name="registry", daemon=True).start()
    return registry


def run_case(program, case):
    """Run one case and report whether the step did what the case says.

    @param program - the step's program
    @param case - the case to run
    @returns the number of findings, which is 0 when the step did what the case says
    """
    print(f"--- {case.name}")
    write_name_resolution(case)
    entries = socket.getaddrinfo(case.name, case.port, 0, socket.SOCK_STREAM)
    print("    the name resolves to: " + ", ".join(str(entry[4][0]) for entry in entries))
    if len(entries) != len(case.addresses):
        print(f"    FINDING the name resolved to {len(entries)} addresses, and the case gives it {len(case.addresses)}")
        return 1
    listeners = []
    registry = None
    try:
        for entry in entries[:-1]:
            listeners.append(connect_that_answers_nothing(entry))
            waited = show_that_it_answers_nothing(entry)
            print(f"    {entry[4][0]} {entry[4][1]}: answered nothing within {waited:.3f} s")
        if case.reply is not None:
            registry = serve(entries[-1], case.reply)
            print(f"    {entries[-1][4][0]} {entries[-1][4][1]}: serving the case's answer")
        os.environ["BROWSERSLIST_DATA_LOCK"] = lock_text_of(case)
        program.REGISTRY = f"http://{case.name}:{case.port}"
        started = time.monotonic()
        refusal = None
        try:
            program.main()
        except SystemExit as ended:
            refusal = str(ended.code)
        elapsed = time.monotonic() - started
        return judge(program, case, refusal, elapsed)
    finally:
        if registry is not None:
            registry.shutdown()
            registry.server_close()
        for listener, holding in listeners:
            listener.close()
            for connection in holding:
                connection.close()


def judge(program, case, refusal, elapsed):
    """Say whether one case's run did what the case says.

    @param program - the step's program, whose own bound sizes how long a refusal may take
    @param case - the case that ran
    @param refusal - the line the step ended with, absent when it returned
    @param elapsed - the seconds the step took
    @returns the number of findings, which is 0 when the step did what the case says
    """
    bound = program.REQUEST_TIMEOUT_SECONDS
    slack = bound / 6
    expected = case.refusal()
    if expected is None:
        if refusal is not None:
            print(f"    FINDING the step refused a name whose last address serves the file: {refusal}")
            return 1
        if elapsed > slack:
            print(f"    FINDING the file arrived in {elapsed:.3f} s, and a case of this control takes {slack:.3f} s at most")
            return 1
        print(f"    the file arrived in {elapsed:.3f} s, inside the {bound} s the step holds a whole request to")
        return 0
    if refusal != expected:
        print(f"    FINDING the step ended with {refusal!r}, and the case says it ends with {expected!r}")
        return 1
    if case.waits_for_the_whole_bound and elapsed < bound:
        print(f"    FINDING the step refused in {elapsed:.3f} s, and a name no address of which answers takes {bound} s")
        return 1
    if elapsed > bound + slack:
        print(f"    FINDING the step refused in {elapsed:.3f} s, past the {bound} s bound and its {slack:.3f} s of room")
        return 1
    print(f"    the step ended with its own line in {elapsed:.3f} s: {refusal}")
    return 0


def main():
    """Run every case and exit 0 only when each did what it says.

    @returns nothing; the exit status is the verdict
    """
    program = load_program()
    findings = 0
    for case in cases_of(program):
        findings += run_case(program, case)
    if findings != 0:
        print(f"{findings} of the control's cases found the step doing something else than they say")
        sys.exit(1)
    print("every case of the control found the step doing what it says")


if __name__ == "__main__":
    main()
