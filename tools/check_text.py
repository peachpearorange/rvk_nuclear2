"""Checks that every jump, item, character and place named in the texts exists."""
import re,collections,sys
T='text/'
def tsv(f): return [l.rstrip('\n').split('\t') for l in open(T+f,encoding='utf-8') if l.strip()]
items={r[0] for r in tsv('hlutir.tsv')}|{r[0] for r in tsv('db_hlutir.tsv')}; q={r[0] for r in tsv('hlutir_verk.tsv')}
places={r[0] for r in tsv('places.tsv')}; bad=0
def err(*a):
    global bad; bad+=1; print(*a)
who=None; nodes=collections.defaultdict(set); jumps=[]; flags=set(); used=collections.Counter(); eff=collections.Counter(); locks=set()
for n,l in enumerate(open(T+'samtal.txt',encoding='utf-8'),1):
    l=l.rstrip('\n')
    if l.startswith('@'): who=l[1:].strip()
    elif l.startswith(':'): 
        m=re.match(r':(\S+)(?:\s+\[(.*)\])?$',l); nodes[who].add(m[1]) if m else err(n,l)
        if m and m[2]: used.update(m[2].split(','))
    elif l.startswith('>'):
        m=re.match(r'> (.+?)(?:\s+\[(.*?)\])?(?:\s+\{(.*?)\})?\s*->\s*(\S+)$',l)
        if not m: err(n,'answer',l); continue
        jumps.append((n,who,m[4])); used.update((m[2] or '').split(',') if m[2] else []); eff.update(m[3].split(',') if m[3] else [])
for n,w,j in jumps:
    if j!='.' and j not in nodes[w]: err(n,w,'->',j)
for l in open(T+'lesefni.txt',encoding='utf-8'):
    for m in re.findall(r'\{(.*?)\}',l): eff.update(m.split(','))
for r in tsv('hlutir_verk.tsv'):
    if len(r)>6 and r[6]: eff.update(r[6].strip('{}').split(','))
def item(k,c):
    if k not in q and k not in items: err('item',k,c)
kinds=collections.Counter()
names={r[0] for r in tsv('hlutir.tsv')}|q; ui={r[0] for r in tsv('vidmot.tsv')}
for r in tsv('db_hlutir.tsv'):
    if r[0] not in names and not r[0].startswith('#'): err('no name',r[0])
import glob
for f in glob.glob(T+'../src/*.rs'):
    s=open(f,encoding='utf-8').read()
    for n in re.findall(r'self\.voice\((\d+)\)',s):
        if 'radd'+n not in ui: err('no remark',n)
    for k in re.findall(r'\btx\("([^"]+)"\)',s):
        if k not in ui: err('no text',k)
for e in list(eff):
    m=re.match(r'([+-]hlutur|kort|opna|fylgd|kveðja|hverfa|drepa|faerist):(.*)',e)
    if m and 'hlutur' in m[1]: item(m[2].split('*')[0],e)
    if m and m[1]=='kort' and m[2] not in places: err('place',e)
    kinds[m[1] if m else re.sub(r'[+\-\d=].*','',e) or 'flag']+=1
for c in used:
    m=re.match(r'!?hlutur:([^><=]+)',c)
    if m: item(m[1],c)
print('who',len(nodes),sorted(nodes)); print(kinds); print('locks',sorted({e[5:] for e in eff if e.startswith('opna:')})); print('move',sorted(e for e in eff if re.match('faerist|drepa|fylgd|hverfa',e)))
sf={e[1:] for e in eff if re.match(r'\+[a-zæðþö]',e) and 'hlutur' not in e}; cf={re.sub('^!','',c) for c in used if re.match(r'!?[a-záéíóúýæðþö_0-9]+$',c)}
print('flags never set',sorted(c for c in cf-sf if not c.startswith(('kom_','hitt_')))); print('bad',bad); sys.exit(bad>0)
