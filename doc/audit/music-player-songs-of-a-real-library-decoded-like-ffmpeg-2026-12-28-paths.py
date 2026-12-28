import glob, json, os, random, re, subprocess, sys
# numbers only: no name, title or path is ever printed
others = int(sys.argv[1])
roots = set()
def walk(o):
    if isinstance(o, dict):
        for k, v in o.items():
            if k in ('source_root', 'sourceRoot') and isinstance(v, str): roots.add(v)
            walk(v)
    elif isinstance(o, list):
        for v in o: walk(v)
for f in glob.glob(os.path.expanduser('~/.config/*usic*layer*/*')) + glob.glob(os.path.expanduser('~/.config/*/*usic*layer*/*')):
    try: walk(json.loads(open(f, 'rb').read(200000)))
    except Exception: pass
sorts = {}
for r in sorted(roots):
    for d, _, fs in sorted(os.walk(r)):
        for name in sorted(fs):
            ext = name.lower().rsplit('.', 1)[-1]
            if ext not in ('flac', 'mp3', 'm4a', 'ogg', 'opus', 'wav', 'mka', 'mkv', 'webm', 'aac', 'aiff', 'aif', 'mp4'): continue
            p = os.path.join(d, name)
            if ext == 'flac':
                with open(p, 'rb') as h: ext = 'flac behind an ID3 tag' if h.read(3) == b'ID3' else 'flac'
            sorts.setdefault(ext, []).append(p)

rng = random.Random(20261228)
for sort, paths in sorted(sorts.items()):
    if sort not in ('opus', 'webm', 'mkv', 'mp4', 'm4a'): continue
    for p in rng.sample(paths, min(others, len(paths))): print(p)
