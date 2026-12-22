# What:  the download step of the gate image's build: every pinned npm package of the repository's browserslist data
#        lock, fetched from the npm registry into the cache an offline `file-enforcer check` resolves a
#        `.browserslistrc` against, each verified against the lock's own sha512.
# Why:   `bin/native-test-base.ts` hands this program's text to `native-test-base.Containerfile` as the
#        BROWSERSLIST_DATA_DOWNLOAD build argument, and the image runs it from standard input on the Python it installs,
#        because the Containerfile copies nothing from its build context. It lives in a file of its own so a control can
#        run it against a registry of the control's own (`browserslist-data-download-control.py`).
# Bounds: the reader's own, from package/browserslist/core-rust/src/source.rs and src/fetch.rs: a body of at most
#        MAX_TARBALL_BYTES, no redirect, a status of exactly 200, and one REQUEST_TIMEOUT_SECONDS on the whole request.
#        The build's own sentence at that bound is `<name> <version>: no complete answer within <bound> seconds`.
import base64
import binascii
import errno
import hashlib
import http.client
import itertools
import json
import os
import pathlib
import selectors
import socket
import string
import threading
import time
import urllib.error
import urllib.request

# The lock's keys that hold no pinned package: the format version and the Firefox ESR value, which the reader validates
# itself (package/browserslist/core-rust/src/lock.rs, DataLock::from_json). Every other key pins one npm tarball, so a
# lock that gains or renames a package is followed here without an edit.
NOT_PACKAGES = ("lockVersion", "firefoxEsr")
REGISTRY = "https://registry.npmjs.org"
# The bounds the reader puts on the same download: a body of at most MAX_TARBALL_BYTES
# (package/browserslist/core-rust/src/source.rs), and no redirect, a status of exactly 200 and one
# REQUEST_TIMEOUT_SECONDS bound on the whole request (package/browserslist/core-rust/src/fetch.rs, get_bytes).
REQUEST_TIMEOUT_SECONDS = 60
MAX_TARBALL_BYTES = 64 * 1024 * 1024
# The bytes a version may hold so it stays safe in a URL path; the reader refuses others (lock.rs, valid_version).
VERSION_BYTES = frozenset(string.ascii_letters + string.digits + ".-_")
# How long one address may answer nothing before the next address is tried, which is RFC 8305's "Connection Attempt
# Delay": "One recommended value for a default delay is 250 milliseconds" (section 5). With it, a name whose first
# addresses never answer costs this much per address and then reaches the one that does, instead of spending the whole
# request bound on the first address.
CONNECTION_ATTEMPT_DELAY_SECONDS = 0.25
# Owner of the unprivileged home the wrapper's gate image runs from.
TESTER = 1000


# A registry download that refuses a redirect, because the reader refuses one too (fetch.rs, get_bytes)
class RefuseRedirects(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise urllib.error.HTTPError(
            req.full_url, code, f"redirected to {newurl}, and this build follows no redirect", headers, fp
        )


# Whether every byte of a version may appear in a URL path (lock.rs, valid_version)
def url_safe(version):
    for byte in version:
        if byte not in VERSION_BYTES:
            return False
    return True


# The version, the integrity text and the digest bytes of one lock entry, validated as the reader validates them
# (lock.rs, read_package, and integrity.rs, parse_sha512)
def pinned(name, entry):
    if not isinstance(entry, dict) or set(entry) != {"version", "integrity"}:
        raise SystemExit(f"{name}: a lock entry holds exactly version and integrity")
    version = entry["version"]
    integrity = entry["integrity"]
    if not isinstance(version, str) or not version or not url_safe(version):
        raise SystemExit(
            f"{name}: version {version!r} holds characters outside letters, digits, dot, dash and underscore"
        )
    if not isinstance(integrity, str) or not integrity.startswith("sha512-"):
        raise SystemExit(f"{name}: integrity {integrity!r} is not sha512-<base64>")
    try:
        expected = base64.b64decode(integrity.removeprefix("sha512-"), validate=True)
    except binascii.Error as error:
        raise SystemExit(f"{name}: integrity {integrity} is not base64: {error}") from error
    if len(expected) != hashlib.sha512().digest_size:
        raise SystemExit(f"{name}: integrity {integrity} decodes to {len(expected)} bytes, not a sha512 digest")
    return version, integrity, expected


# The addresses of one name, interleaved by family as RFC 8305 section 4 asks: "Whichever address family is first in the
# list should be followed by an address of the other address family", so a family that answers nothing never costs the
# whole run of its own addresses. This is the reordering `asyncio`'s happy eyeballs makes before it races the addresses
# (asyncio/base_events.py, _interleave_addrinfos, whose default First Address Family Count of one this keeps).
def interleaved_by_family(infos):
    by_family = {}
    for info in infos:
        by_family.setdefault(info[0], []).append(info)
    interleaved = []
    for candidates in itertools.zip_longest(*by_family.values()):
        interleaved.extend(info for info in candidates if info is not None)
    return interleaved


# The attempt that answered, with the timeout its caller asked for and the attempts still in flight closed, because
# nobody wants what they would have answered now.
#
# The absent-timeout sentinel is the one socket.create_connection and urllib.request.urlopen take (socket.py,
# create_connection, and urllib/request.py, urlopen), so an absent timeout stays absent here too: the whole request's
# bound, and not this socket, is what ends a request that trickles bytes.
def answered(attempt, timeout, waiting):
    if timeout is socket._GLOBAL_DEFAULT_TIMEOUT:
        attempt.settimeout(socket.getdefaulttimeout())
    else:
        attempt.settimeout(timeout)
    for other in waiting:
        other.close()
    waiting.clear()
    return attempt


# One connection, to the first address that answers, instead of socket.create_connection's address after address: that
# function tries each address in turn with the caller's whole timeout (socket.py, create_connection), so one address
# that answers nothing spends the whole bound this program has. This starts a further attempt every
# CONNECTION_ATTEMPT_DELAY_SECONDS while none has answered, keeps the earlier attempts standing, and answers with the
# first that connects, which is the scheduler RFC 8305 section 5 describes. It takes no attempt's own deadline, as
# neither the RFC nor asyncio's staggered_race gives one (asyncio/staggered.py): the whole request's bound ends a name
# no address of which answers.
def connect_to_the_first_answering_address(address, timeout=socket._GLOBAL_DEFAULT_TIMEOUT, source_address=None):
    host, port = address
    infos = socket.getaddrinfo(host, port, 0, socket.SOCK_STREAM)
    if not infos:
        raise OSError(f"getaddrinfo returned no address for {host}")
    candidates = interleaved_by_family(infos)
    selector = selectors.DefaultSelector()
    waiting = []
    failure = None
    next_candidate = 0
    start_the_next_at = time.monotonic()
    try:
        while True:
            now = time.monotonic()
            if next_candidate < len(candidates) and (not waiting or now >= start_the_next_at):
                family, socktype, proto, _canonical, sockaddr = candidates[next_candidate]
                next_candidate += 1
                attempt = socket.socket(family, socktype, proto)
                attempt.setblocking(False)
                if source_address:
                    attempt.bind(source_address)
                error = attempt.connect_ex(sockaddr)
                if error == 0:
                    return answered(attempt, timeout, waiting)
                if error not in (errno.EINPROGRESS, errno.EWOULDBLOCK, errno.EALREADY, errno.EINTR):
                    failure = OSError(error, os.strerror(error))
                    attempt.close()
                    start_the_next_at = time.monotonic()
                    continue
                selector.register(attempt, selectors.EVENT_WRITE)
                waiting.append(attempt)
                start_the_next_at = time.monotonic() + CONNECTION_ATTEMPT_DELAY_SECONDS
                continue
            if not waiting:
                raise failure if failure is not None else OSError(f"no address of {host} was attempted")
            until_the_next_start = None
            if next_candidate < len(candidates):
                until_the_next_start = max(0.0, start_the_next_at - time.monotonic())
            for key, _events in selector.select(until_the_next_start):
                attempt = key.fileobj
                selector.unregister(attempt)
                waiting.remove(attempt)
                error = attempt.getsockopt(socket.SOL_SOCKET, socket.SO_ERROR)
                if error == 0:
                    return answered(attempt, timeout, waiting)
                failure = OSError(error, os.strerror(error))
                attempt.close()
                start_the_next_at = time.monotonic()
    finally:
        for attempt in waiting:
            attempt.close()
        selector.close()


# The connections urllib builds take their socket from the scheduler above: http.client's HTTPConnection.connect makes
# its own with self._create_connection, which defaults to socket.create_connection (http/client.py, connect).
class ConnectToTheFirstAnsweringAddress:
    def __init__(self, *arguments, **keywords):
        super().__init__(*arguments, **keywords)
        self._create_connection = connect_to_the_first_answering_address


class PlainConnection(ConnectToTheFirstAnsweringAddress, http.client.HTTPConnection):
    pass


class SecureConnection(ConnectToTheFirstAnsweringAddress, http.client.HTTPSConnection):
    pass


# The handlers that hand urllib those connections, which its own two build http.client's (urllib/request.py, http_open
# and https_open).
class RequestsOverEveryAddress(urllib.request.HTTPHandler):
    def http_open(self, req):
        return self.do_open(PlainConnection, req)


class SecureRequestsOverEveryAddress(urllib.request.HTTPSHandler):
    def https_open(self, req):
        return self.do_open(SecureConnection, req, context=self._context)


# One download, refusing any non-200 answer, redirect, transport failure or oversized body with a named line
def fetch_tarball(name, version):
    url = f"{REGISTRY}/{name}/-/{name}-{version}.tgz"
    # The opener that refuses a redirect and takes each connection's socket from the scheduler above
    opener = urllib.request.build_opener(RefuseRedirects, RequestsOverEveryAddress, SecureRequestsOverEveryAddress)
    try:
        with opener.open(url) as answer:
            if answer.status != 200:
                raise SystemExit(f"{name} {version}: {url} answered HTTP {answer.status}, not 200")
            tarball = answer.read(MAX_TARBALL_BYTES + 1)
    except (urllib.error.HTTPError, urllib.error.URLError) as error:
        raise SystemExit(f"{name} {version}: {url}: {error}") from error
    if len(tarball) > MAX_TARBALL_BYTES:
        raise SystemExit(f"{name} {version}: the download is longer than the reader's {MAX_TARBALL_BYTES} bytes")
    return tarball


# The tarball bytes of one pinned package, the whole request bounded as the reader bounds it: a registry that trickles
# bytes cannot hold this build past REQUEST_TIMEOUT_SECONDS, and one that stalls speaks the reader's own sentence.
def download(name, version):
    outcome = {}

    def attempt():
        try:
            outcome["tarball"] = fetch_tarball(name, version)
        except BaseException as error:
            outcome["error"] = error

    worker = threading.Thread(target=attempt, name=f"download {name} {version}", daemon=True)
    worker.start()
    worker.join(REQUEST_TIMEOUT_SECONDS)
    if worker.is_alive():
        raise SystemExit(f"{name} {version}: no complete answer within {REQUEST_TIMEOUT_SECONDS} seconds")
    if "error" in outcome:
        raise outcome["error"]
    return outcome["tarball"]


def main():
    lock_text = os.environ.get("BROWSERSLIST_DATA_LOCK", "")
    if not lock_text.strip():
        raise SystemExit(
            "BROWSERSLIST_DATA_LOCK is empty: build with the text of browserslist-data.lock.json as that argument"
        )
    lock = json.loads(lock_text)
    tester_home = pathlib.Path("/opt/tester-home")
    cache = tester_home / ".cache" / "browserslist"
    cache.mkdir(parents=True, exist_ok=True)
    for directory in (tester_home, cache.parent, cache):
        os.chown(directory, TESTER, TESTER)
    for name, entry in lock.items():
        if name in NOT_PACKAGES:
            continue
        version, integrity, expected = pinned(name, entry)
        tarball = download(name, version)
        actual = hashlib.sha512(tarball).digest()
        if actual != expected:
            raise SystemExit(
                f"{name} {version}: the download is sha512-{base64.b64encode(actual).decode()}, "
                f"the lock pins {integrity}"
            )
        cached = cache / f"{actual.hex()}.tgz"
        cached.write_bytes(tarball)
        os.chown(cached, TESTER, TESTER)
        print(f"{name} {version}: {cached} matches the lock")
    root_cache = pathlib.Path("/root/.cache/browserslist")
    root_cache.parent.mkdir(parents=True, exist_ok=True)
    if not root_cache.exists():
        root_cache.symlink_to(cache, target_is_directory=True)


if __name__ == "__main__":
    main()
