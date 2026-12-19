"""Owner's choice of 2026-12-18 "Watcher plus headers (Recommended)": waits for the commit service to log a refused or reset connection to
github.com, then for one episode captures, as root, the TCP headers (flags and TTL, no contents) of connections to and from GitHub's published
address ranges while probing github.com over the direct path and over the VPN's path, and writes a masked summary that says whether the resets
carry the TTL of GitHub's own replies (GitHub's edge) or another (something on the route), and whether they follow one path or both.

The capture and probe programs are held in this file and run with `python3 -I -c`, so the folder's expiry cannot remove them mid-run."""
import ipaddress, json, os, re, subprocess, sys, time, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
# Where the episode summaries go; a copy run from the repository sets this to a scratch folder, so it never writes into the checkout.
KEEP = os.environ.get('GITHUB_REFUSAL_WATCH_KEEP') or os.path.join(HERE, 'keep')
os.makedirs(KEEP, exist_ok=True)
CAPTURE_SECONDS = 240
PROBE_ROUNDS = 40
REST_SECONDS = 1800
TRIGGER = re.compile(r'Failed to connect to github\.com|github\.com.*Connection reset by peer|Connection reset by peer.*github|Unexpected TLS EOF')
say = lambda *a: print(time.strftime('%FT%T%z'), *a, flush=True)

SNIFF = r'''
import ipaddress, json, socket, struct, sys, time
ranges = [ipaddress.ip_network(r) for r in json.load(open(sys.argv[1]))]
until = time.time() + float(sys.argv[2])
s = socket.socket(socket.AF_PACKET, socket.SOCK_DGRAM, socket.htons(0x0800))
s.settimeout(1.0)
names = {i: n for i, n in socket.if_nameindex()}
def github(a):
    ip = ipaddress.ip_address(a)
    return any(ip in r for r in ranges)
while time.time() < until:
    try:
        data, addr = s.recvfrom(65535)
    except socket.timeout:
        continue
    if len(data) < 40 or data[9] != 6:
        continue
    ihl = (data[0] & 15) * 4
    ttl, ipid = data[8], struct.unpack('!H', data[4:6])[0]
    src, dst = socket.inet_ntoa(data[12:16]), socket.inet_ntoa(data[16:20])
    sport, dport = struct.unpack('!HH', data[ihl:ihl + 4])
    flags = data[ihl + 13]
    if not (flags & 0x06):
        continue
    inbound = github(src) and sport == 443
    outbound = github(dst) and dport == 443
    if not (inbound or outbound):
        continue
    print(json.dumps({'t': time.time(), 'iface': addr[0], 'in': inbound, 'ttl': ttl, 'id': ipid,
                      'flags': flags, 'local_port': dport if inbound else sport, 'remote': src if inbound else dst}), flush=True)
'''

PROBE = r'''
import json, subprocess, sys, time
URL = 'https://github.com/Aquaticats/Monochromatic.git/info/refs?service=git-upload-pack'
CURL = ['curl', '--silent', '--output', '/dev/null', '--max-time', '10', '--write-out', '%{http_code} %{time_connect} %{local_port}']
ARMS = {'direct github.com': [*CURL, URL], 'vpn github.com': ['ivpn', 'splittun', '-appadd', *CURL, URL],
        'direct api.github.com': [*CURL, 'https://api.github.com/']}
for n in range(int(sys.argv[1])):
    for arm, cmd in ARMS.items():
        r = subprocess.run(cmd, capture_output=True, text=True, errors='replace', timeout=30)
        out = (r.stdout.strip().splitlines() or [''])[-1].split(' ')
        print(json.dumps({'t': time.time(), 'arm': arm, 'code': out[0] if out else '', 'local_port': out[2] if len(out) > 2 else ''}), flush=True)
    time.sleep(1)
'''


def github_ranges():
    with urllib.request.urlopen('https://api.github.com/meta', timeout=20) as r:
        meta = json.load(r)
    return sorted({x for k in ('web', 'git', 'api') for x in meta.get(k, []) if ':' not in x})


def mask(text):
    return re.sub(r'\b(\d{1,3}\.){3}\d{1,3}\b', '<v4>', text)


def summarize(packets, tries, started):
    """Groups the captured headers by connection. A reset that answers our SYN before any SYN-ACK is a refusal; a reset after the handshake is a
    reset of an open connection, which GitHub also sends when it closes one. Each refusal's TTL is compared with the TTLs of SYN-ACKs from the
    same address on the same interface, since GitHub's hosts answer from different distances."""
    conns = {}
    synack_ttls = {}
    for p in sorted(packets, key=lambda p: p['t']):
        c = conns.setdefault((p['iface'], p['local_port'], p['remote']), {'synack': None, 'refused': None, 'reset_open': None})
        if not p['in']:
            continue
        if p['flags'] & 0x04:
            if c['synack'] is None:
                c['refused'] = p['ttl']
            else:
                c['reset_open'] = p['ttl']
        elif (p['flags'] & 0x12) == 0x12:
            c['synack'] = p['ttl']
            synack_ttls.setdefault((p['iface'], p['remote']), set()).add(p['ttl'])
    by_iface = {}
    for (iface, _port, remote), c in conns.items():
        k = by_iface.setdefault(iface, {'synack': [], 'refused': [], 'reset_open': [], 'refused_same': 0, 'refused_other': 0, 'refused_unknown': 0})
        for key in ('synack', 'refused', 'reset_open'):
            if c[key] is not None:
                k[key].append(c[key])
        if c['refused'] is not None:
            known = synack_ttls.get((iface, remote))
            if not known:
                k['refused_unknown'] += 1
            elif c['refused'] in known:
                k['refused_same'] += 1
            else:
                k['refused_other'] += 1
    lines = [f'# GitHub refusal episode {time.strftime("%FT%T%z", time.localtime(started))}', '']
    arms = {}
    for t in tries:
        ok = t['code'] not in ('', '000')
        a = arms.setdefault(t['arm'], [0, 0])
        a[0 if ok else 1] += 1
    lines.append('## Probe')
    lines.append('')
    for arm, (ok, bad) in arms.items():
        lines.append(f'- {arm}: connected {ok}, refused or failed {bad}')
    lines.append('')
    lines.append('## Headers from GitHub, by interface (TTL as received)')
    lines.append('')
    for iface, k in sorted(by_iface.items()):
        lines.append(f'- {iface}: SYN-ACK TTLs {sorted(set(k["synack"])) or "none"} from {len(k["synack"])} connections; '
                     f'refusals (reset before any SYN-ACK) TTLs {sorted(set(k["refused"])) or "none"} from {len(k["refused"])}; '
                     f'resets of open connections TTLs {sorted(set(k["reset_open"])) or "none"} from {len(k["reset_open"])}')
    lines.append('')
    verdicts = []
    for iface, k in sorted(by_iface.items()):
        if not k['refused']:
            continue
        verdicts.append(f'{iface}: of {len(k["refused"])} refusals, {k["refused_same"]} carry a TTL the same GitHub address answers SYNs with '
                        f'(sent from as far away as GitHub\'s host), {k["refused_other"]} carry another TTL (sent from somewhere else on the route), '
                        f'and {k["refused_unknown"]} came from an address with no SYN-ACK to compare')
    lines.append('## Reading')
    lines.append('')
    lines += [f'- {v}' for v in verdicts] or ['- no refusal from a GitHub address was captured in this window']
    return mask('\n'.join(lines) + '\n')


def episode(ranges):
    started = time.time()
    stamp = time.strftime('%Y%m%dT%H%M%S')
    rf = os.path.join(KEEP, f'.ranges-{stamp}.json')
    json.dump(ranges, open(rf, 'w'))
    sniff = subprocess.Popen(['sudo', '--non-interactive', 'python3', '-I', '-c', SNIFF, rf, str(CAPTURE_SECONDS)],
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    time.sleep(2)
    probe = subprocess.run(['python3', '-I', '-c', PROBE, str(PROBE_ROUNDS)], capture_output=True, text=True, timeout=CAPTURE_SECONDS + 600)
    out, err = sniff.communicate(timeout=CAPTURE_SECONDS + 120)
    os.remove(rf)
    packets = [json.loads(l) for l in out.splitlines() if l.startswith('{')]
    tries = [json.loads(l) for l in probe.stdout.splitlines() if l.startswith('{')]
    summary = summarize(packets, tries, started)
    path = os.path.join(KEEP, f'episode-{stamp}.md')
    open(path, 'w').write(summary)
    say('episode written to', path, '| capture exit', sniff.returncode, mask(err.strip())[-200:])
    print(summary, flush=True)


def main():
    if len(sys.argv) > 1 and sys.argv[1] == '--episode-now':
        episode(github_ranges())
        return
    ranges = github_ranges()
    say('watching the user journal; GitHub v4 ranges', len(ranges))
    follow = subprocess.Popen(['journalctl', '--user', '--follow', '--output=cat', '--since=now', '--no-pager'], stdout=subprocess.PIPE, text=True, errors='replace')
    rest_until = 0.0
    for line in follow.stdout:
        if not TRIGGER.search(line) or time.time() < rest_until:
            continue
        say('trigger:', mask(line.strip())[:200])
        try:
            ranges = github_ranges()
        except Exception as e:
            say('kept the earlier ranges:', type(e).__name__)
        episode(ranges)
        rest_until = time.time() + REST_SECONDS


main()
