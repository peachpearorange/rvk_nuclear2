#!/usr/bin/env python3
"""Can every quest be finished? Walks all talk and reading matter until nothing new can happen,
then lists quest stages, answers and talk nodes that no player could ever reach."""
import re, collections, sys, os
R = os.path.join(os.path.dirname(__file__), '..', 'text/')
rd = lambda f: open(R + f, encoding='utf8').read().split('\n')
talk, who = collections.OrderedDict(), None
for l in rd('samtal.txt'):
    if l.startswith('#'): continue
    if l.startswith('@'): who = l[1:].strip(); talk.setdefault(who, [])
    elif l.startswith(':'):
        m = re.match(r':([^\[]*)(?:\[(.*)\])?\s*$', l); talk[who].append([m[1].strip(), m[2] or '', []])
    elif l.startswith('>'):
        a, _, to = l[1:].rpartition('->'); m = re.match(r'(.*?)(?:\[([^\]]*)\])?\s*(?:\{(.*)\})?\s*$', a.strip())
        talk[who][-1][2].append((m[1].strip(), m[2] or '', m[3] or '', to.strip()))
vals, items = collections.defaultdict(lambda: {0}), set()
vals['A1'].add(10); [vals[l.split(' |')[0]].add(1) for l in rd('kall.txt') if l.startswith('kallad_')]; given = set()
for l in rd('hlutir_verk.tsv'):
    a = l.split('\t')
    if len(a) > 5: (given if a[4] in ('gefið', '') or a[5] == 'persóna' else items).add(a[0])
for l in rd('db_hlutir.tsv'):
    i = l.split('\t')[0]
    if i not in given: items.add(i)
folk = [l.split('\t')[0] for l in rd('folk.tsv') if l and l[0] != '#']
for f in folk + list(talk):
    for k in ('kom_', 'drepinn_', 'sarnad_', 'fylgir_', 'opin_'): vals[k + f].add(1)
    vals['dauður:' + f].add(1)
for l in rd('places.tsv')[1:]: vals['kom_' + l.split('\t')[0]].add(1)
vals['mannat_etid'].add(1)
# the bank vault: set by src/bank.rs
for k in ('ragnheidur', 'herdis', 'ludvik', 'hallgrimur', 'hallmar', 'sigridur', 'bergthor', 'thorunn'): vals['hv_opid_' + k].add(1)
vals['hv_slokkt'].add(1); vals['H30'].add(30)
def eff(e):
    for x in (y.strip() for y in e.split(',')):
        if not x: continue
        if x.startswith('+hlutur:'): items.add(x[8:].split('*')[0])
        elif x.startswith('opna:'): vals['opin_' + x[5:]].add(1)
        elif x.startswith('kort:'): vals['kort_' + x[5:]].add(1)
        elif x.startswith('hverfa:'): vals['horfinn_' + x[7:]].add(1)
        elif x.startswith('faerist:'): vals['faerist_' + x[8:].split(':')[0]].add(1)
        elif x.startswith('fylgd:'): vals['fylgir_' + x[6:]].add(1)
        elif re.match(r'(kr|reynsla)[+-]', x) or ':' in x: pass
        elif x[0] == '+': vals[x[1:]].add(1)
        elif x[0] == '-': vals[x[1:]].add(0)
        elif '=' in x: k, v = x.split('='); vals[k.strip()].add(int(v))
def ok(c):
    for x in (y.strip() for y in c.split(',')):
        if not x or x[0] == '!': continue
        if x.startswith('hlutur:'):
            i = re.split('[<>=]', x[7:])[0]
            if i not in items and '<' not in x: return False
        elif re.match('(kl|perk|fylgd):|kr[<>=]', x): continue
        else:
            m = re.match(r'(.+?)(>=|<|=)(-?\d+)$', x); v = vals[m[1] if m else x]
            if m:
                n = int(m[3])
                if not any(q >= n if m[2] == '>=' else q < n if m[2] == '<' else q == n for q in v): return False
            elif not any(v): return False
    return True
read = [m for m in re.findall(r'^\{(.*)\}\s*$', '\n'.join(rd('lesefni.txt')), re.M)]
for e in read: eff(e)
for l in rd('hlutir_verk.tsv'):
    a = l.split('\t')
    if len(a) > 6 and a[6].strip() and a[0] in items: eff(a[6].strip().strip('{}'))
seen, used = set(), set()
while True:
    n = (sum(map(len, vals.values())), len(items), len(seen), len(used))
    for w, ns in talk.items():
        for i, (name, c, ans) in enumerate(ns):
            if (name == 'byrja' or (w, name) in used) and ok(c):
                seen.add((w, i))
                for a in ans:
                    if ok(a[1]): eff(a[2]); used.add((w, a[3])); used.add((w, i, a))
    if n == (sum(map(len, vals.values())), len(items), len(seen), len(used)): break
bad, q = 0, None
for l in rd('verkefni.txt'):
    if l.startswith('@'): q = l[1:].split()[0]
    elif re.match(r'\d+ \|', l) and int(l.split()[0]) not in vals[q]: print('stage', q, l[:110]); bad += 1
for w, ns in talk.items():
    for i, (name, c, ans) in enumerate(ns):
        if (w, i) not in seen: print('node', w, name, '[%s]' % c)
        else:
            for a in ans:
                if (w, i, a) not in used: print('answer', w, name, a[:3])
sys.exit(bad > 0)
