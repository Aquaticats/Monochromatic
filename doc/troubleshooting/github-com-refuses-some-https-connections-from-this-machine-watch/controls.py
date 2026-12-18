"""Positive controls for the watcher's root header capture: a reset it must see (a closed port on the loopback address, read as if it were GitHub),
and GitHub's own SYN-ACKs over the direct path and over the VPN's path."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
src = open(os.path.join(HERE, 'watch.py')).read()
SNIFF = src.split("SNIFF = r'''", 1)[1].split("'''", 1)[0]
ns = {'__file__': os.path.join(HERE, 'watch.py')}
exec(compile(src.split('def main():', 1)[0].replace('os.makedirs(KEEP, exist_ok=True)', ''), 'watch.py', 'exec'), ns)


def capture(ranges, seconds, action):
    rf = os.path.join(ns['KEEP'], '.control-ranges.json')
    os.makedirs(os.path.dirname(rf), exist_ok=True)
    json.dump(ranges, open(rf, 'w'))
    p = subprocess.Popen(['sudo', '--non-interactive', 'python3', '-I', '-c', SNIFF, rf, str(seconds)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    time.sleep(2)
    action()
    out, err = p.communicate(timeout=seconds + 60)
    os.remove(rf)
    return p.returncode, [json.loads(l) for l in out.splitlines() if l.startswith('{')], err.strip()[-200:]


curl = lambda *a: subprocess.run(['curl', '--silent', '--output', '/dev/null', '--max-time', '5', *a], capture_output=True)
code, pk, err = capture(['127.0.0.0/8'], 6, lambda: [curl('https://127.0.0.1/') for _ in range(3)])
rst = [p for p in pk if p['in'] and p['flags'] & 0x04]
print('control 1, loopback closed port: capture exit', code, '| resets seen', len(rst), '| TTLs', sorted({p['ttl'] for p in rst}), err)

ranges = ns['github_ranges']()
url = 'https://github.com/Aquaticats/Monochromatic.git/info/refs?service=git-upload-pack'
code, pk, err = capture(ranges, 14, lambda: [curl(url), subprocess.run(['ivpn', 'splittun', '-appadd', 'curl', '--silent', '--output', '/dev/null', '--max-time', '5', url], capture_output=True), curl(url)])
sa = {}
for p in pk:
    if p['in'] and (p['flags'] & 0x12) == 0x12:
        sa.setdefault(p['iface'], set()).add(p['ttl'])
print('control 2, GitHub SYN-ACKs by interface: capture exit', code, '|', {k: sorted(v) for k, v in sa.items()}, '| packets', len(pk), err)
print(ns['summarize'](pk, [], time.time()))
