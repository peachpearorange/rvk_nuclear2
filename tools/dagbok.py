#!/usr/bin/env python3
"""Reads play logs (web/dagbok.js, kept by the receiver in tools/dagbok_server.sh).
  python3 tools/dagbok.py DIR            every session in short, then all comments
  python3 tools/dagbok.py DIR SESSION    one session line by line (the first letters of its name are enough)
  python3 tools/dagbok.py DIR SESSION map.svg    the way walked, with deaths (x), comments (numbers) and places"""
import csv, glob, html, json, math, os, sys, time
def read(path):
    seen, ev, com = {}, [], []
    for l in open(path, encoding='utf-8'):
        try: q = json.loads(l)
        except ValueError: continue  # cut off in the middle
        seen[q['n']] = q  # the same part may have come twice
    for q in sorted(seen.values(), key=lambda q: q['n']):
        if 'c' in q: com.append(q)
        else: ev += [(t, *(s.split(' ', 1) + [''])[:2]) for t, s in q['e']]
    return sorted(ev, key=lambda e: e[0]), com, min(q['at'] for q in seen.values()) / 1000 if seen else 0
def spot(s): # a "p" line as a dictionary
    a = s.split(); d = dict(x=float(a[0]), y=float(a[1]), z=float(a[2]), head=float(a[3]), pitch=float(a[4])); d.update(zip(a[5::2], a[6::2])); return d
def clock(t): return f'{int(t // 60)}:{int(t % 60):02d}'
def short(name, ev, com, at):
    P = [(t, spot(s)) for t, k, s in ev if k == 'p']; c = lambda k: sum(e[1] == k for e in ev)
    print(f'\n{name}  {time.strftime("%Y-%m-%d %H:%M", time.gmtime(at))} UTC, {clock(ev[-1][0]) if ev else "0:00"} long, {len(com)} comments')
    for t, k, s in ev:
        if k == 'hello': print('  ' + s)
    if not P: return
    way = sum(d for a, b in zip(P, P[1:]) if (d := math.dist((a[1]['x'], a[1]['z']), (b[1]['x'], b[1]['z']))) < 60); fps = [float(p['fps']) for _, p in P]
    print(f'  walked {way:.0f} m, died {c("die")}, killed {c("kill")}, used {c("use")}, read {c("read")}, talked {c("talk")}; level {P[0][1]["lvl"]} to {P[-1][1]["lvl"]}; {sorted(fps)[len(fps) // 2]:.0f} pictures a second, slowest two seconds {min(fps):.0f}, longest single frame {max(float(p["worst"]) for _, p in P):.0f} ms')
    still, was = [], P[0] # where nothing moved for a minute
    for p in P[1:] + [(P[-1][0] + 1e6, None)]:
        if p[1] is None or math.dist((p[1]['x'], p[1]['z']), (was[1]['x'], was[1]['z'])) > 3:
            e = P[-1][0] if p[1] is None else p[0]
            if e - was[0] > 60: still.append(f'{clock(was[0])} for {e - was[0]:.0f} s')
            was = p
    if still: print('  stood still: ' + ', '.join(still[:12]))
    for t, k, s in ev:
        if k in ('PANIC', 'ERROR', 'die', 'at'): print(f'  {clock(t)} {k} {s[:200]}')
def draw(ev, com, out):
    P = [(t, spot(s)) for t, k, s in ev if k == 'p']; xs, zs = [p['x'] for _, p in P], [p['z'] for _, p in P]; x0, x1, z0, z1 = min(xs) - 60, max(xs) + 60, min(zs) - 60, max(zs) + 60; k = 1400 / max(x1 - x0, z1 - z0); X, Z = lambda x: (x - x0) * k, lambda z: (z - z0) * k
    o = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{X(x1):.0f}" height="{Z(z1):.0f}" font-family="sans-serif" font-size="13"><rect width="100%" height="100%" fill="#10181b"/>']
    # the same projection as map::ll
    R = os.path.dirname(os.path.abspath(__file__)) + '/../'
    for r in csv.DictReader(open(R + 'text/places.tsv', encoding='utf-8'), delimiter='\t'):
        x, z = ll(float(r['latitude']), float(r['longitude']))
        if x0 < x < x1 and z0 < z < z1: o.append(f'<circle cx="{X(x):.1f}" cy="{Z(z):.1f}" r="{float(r["radius_m"]) * k:.1f}" fill="#2b4048"/><text x="{X(x):.1f}" y="{Z(z):.1f}" fill="#8fb0ba" text-anchor="middle">{html.escape(r["name_is"])}</text>')
    for a, b in zip(P, P[1:]):
        if math.dist((a[1]['x'], a[1]['z']), (b[1]['x'], b[1]['z'])) < 60: u = a[0] / max(P[-1][0], 1); o.append(f'<line x1="{X(a[1]["x"]):.1f}" y1="{Z(a[1]["z"]):.1f}" x2="{X(b[1]["x"]):.1f}" y2="{Z(b[1]["z"]):.1f}" stroke="hsl({200 - 170 * u:.0f} 90% 60%)" stroke-width="2.5"/>')
    near = lambda t: min(P, key=lambda p: abs(p[0] - t))[1]
    for t, kk, s in ev:
        if kk == 'die': p = near(t); o.append(f'<text x="{X(p["x"]):.1f}" y="{Z(p["z"]):.1f}" fill="#ff5040" font-size="26" text-anchor="middle">×</text>')
    for i, q in enumerate(com): p = near(q['t']); o.append(f'<circle cx="{X(p["x"]):.1f}" cy="{Z(p["z"]):.1f}" r="10" fill="#7dff9a"/><text x="{X(p["x"]):.1f}" y="{Z(p["z"]) + 5:.1f}" text-anchor="middle">{i + 1}</text>')
    open(out, 'w', encoding='utf-8').write('\n'.join(o) + '</svg>'); print('blue at the start, red at the end:', out)
def ll(la, lo): p = math.radians(64.14); return (lo + 21.927) * (111412.84 * math.cos(p) - 93.5 * math.cos(3 * p)), -(la - 64.14) * (111132.92 - 559.82 * math.cos(2 * p) + 1.175 * math.cos(4 * p))
if __name__ == '__main__':
    if len(sys.argv) < 2: sys.exit(__doc__)
    d = sys.argv[1]; L = sorted(glob.glob(d + '/*.jsonl'), key=os.path.getmtime)
    if len(sys.argv) > 2:
        for f in L:
            if os.path.basename(f).startswith(sys.argv[2]):
                ev, com, at = read(f)
                if len(sys.argv) > 3: draw(ev, com, sys.argv[3]); break
                for t, k, s in sorted(ev + [(q['t'], 'COMMENT', q['c'] + '  ' + q.get('pic', '')) for q in com], key=lambda e: e[0]): print(f'{clock(t):>7} {k} {s}')
    else:
        A = [(os.path.basename(f)[:-6], *read(f)) for f in L]
        for a in A: short(*a)
        for name, ev, com, at in A:
            for i, q in enumerate(com): print(f'\n== comment {i + 1} in {name} at {clock(q["t"])}: {q["c"]}\n   picture {q.get("pic", "-")}\n   ' + '\n   '.join(q['st'].split('\n')[:30]))
