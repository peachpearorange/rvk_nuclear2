"""Turns raw map downloads (OSM json, ArcticDEM tiles, aerial mosaic) into data/city.bin, data/ground.bin and data/far.bin.
usage: python3 tools/bake.py RAW_DIR      (see tools/README.md for how RAW_DIR is fetched)"""
import json, math, struct, sys, gzip, os, glob
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd
Image.MAX_IMAGE_PIXELS = None
RAW = sys.argv[1]; OUT = os.path.join(os.path.dirname(__file__), '..', 'data')
LA0, LO0 = 64.1400, -21.9270
_p = math.radians(LA0)
MZ = 111132.92 - 559.82*math.cos(2*_p) + 1.175*math.cos(4*_p)
MX = 111412.84*math.cos(_p) - 93.5*math.cos(3*_p)
def xz(la, lo): return (lo-LO0)*MX, -(la-LA0)*MZ
X0, Z0, WX, WZ = -5228.0, -3230.0, 12288, 9216      # keep in step with src/map.rs
def load(n):          # one download may be split over several files that overlap
    o = {}
    for f in sorted(glob.glob(f'{RAW}/osm/{n}.json')+glob.glob(f'{RAW}/osm/{n}_*.json')):
        for e in json.load(open(f))['elements']: o.setdefault((e['type'], e['id']), e)
    return list(o.values())
class Mosaic:
    def __init__(s, n):
        s.a = np.array(Image.open(f'{RAW}/{n}.png')); s.z, s.x0, s.y0, _, _ = map(int, open(f'{RAW}/{n}.txt').read().split())
    def px(s, x, z):
        lo = LO0 + np.asarray(x)/MX; la = np.radians(LA0 - np.asarray(z)/MZ); n = 2**s.z*256
        return (lo+180)/360*n - s.x0*256, (1-np.arcsinh(np.tan(la))/math.pi)/2*n - s.y0*256
    def height(s): a = s.a.astype(np.float32); return a[..., 0]*256 + a[..., 1] + a[..., 2]/256 - 32768
def sample(img, px, py, order=1): return nd.map_coordinates(img, [py-0.5, px-0.5], order=order, mode='nearest')
STR = ['']; SI = {'': 0}
def sid(s):
    s = (s or '')[:80]
    if s not in SI: SI[s] = len(STR); STR.append(s)
    return SI[s]
q = lambda v: int(round(v*10))
def geom(e): return [xz(p['lat'], p['lon']) for p in e.get('geometry', []) if p]
def rings(e, role='outer'):
    if e['type'] == 'way': return [geom(e)] if role == 'outer' else []
    segs = [[xz(p['lat'], p['lon']) for p in m['geometry']] for m in e.get('members', []) if m.get('role') == role and m.get('geometry')]
    out = []
    while segs:
        c = segs.pop(0); go = True
        while go and math.dist(c[0], c[-1]) > .05:
            go = False
            for i, s in enumerate(segs):
                if math.dist(c[-1], s[0]) < .05: c += s[1:]; segs.pop(i); go = True; break
                if math.dist(c[-1], s[-1]) < .05: c += s[::-1][1:]; segs.pop(i); go = True; break
        out.append(c)
    return out
def area(p): return sum(p[i-1][0]*p[i][1]-p[i][0]*p[i-1][1] for i in range(len(p)))/2
def simp(p, eps):
    if len(p) < 3: return p
    a, b = np.array(p[0]), np.array(p[-1]); d = b-a; L = np.hypot(*d)
    P = np.array(p[1:-1]); D = np.abs(d[0]*(P[:, 1]-a[1])-d[1]*(P[:, 0]-a[0]))/L if L > 1e-6 else np.hypot(*(P-a).T)
    i = int(D.argmax())
    return simp(p[:i+2], eps)[:-1]+simp(p[i+1:], eps) if D[i] > eps else [p[0], p[-1]]
def clean(p, eps=.35, orient=True):
    if math.dist(p[0], p[-1]) < .05: p = p[:-1]
    if len(p) < 3: return None
    k = max(range(len(p)), key=lambda i: math.dist(p[0], p[i])); s = simp(p[:k+1], eps)[:-1]+simp(p[k:]+p[:1], eps)[:-1]
    if len(s) < 3: return None
    if orient and area(s) < 0: s = s[::-1]
    return s
inside = lambda p, m=0: X0+m < p[0] < X0+WX-m and Z0+m < p[1] < Z0+WZ-m
def cen(p): return sum(a[0] for a in p)/len(p), sum(a[1] for a in p)/len(p)

print('raster'); GR = 2.0; NX, NZ = WX//2, WZ//2
gx, gz = np.meshgrid((X0+(np.arange(NX)+.5)*GR).astype(np.float32), (Z0+(np.arange(NZ)+.5)*GR).astype(np.float32))
dem = Mosaic('dem_city'); far = Mosaic('dem_far'); sat = Mosaic('sat')
dsm = sample(dem.height(), *dem.px(gx, gz)).astype(np.float32); del gx, gz
def poly_mask(polys, res=GR):
    im = Image.new('L', (NX, NZ)); d = ImageDraw.Draw(im)
    for p in polys:
        if len(p) > 2: d.polygon([((a-X0)/res, (b-Z0)/res) for a, b in p], fill=1)
    return np.array(im, bool)
blds = load('bld'); roads = load('road'); areas = load('area'); nodes = load('node')
bm = poly_mask([r for e in blds for r in rings(e)])
# --- sea: flood from open water, stopped by the coastline
im = Image.new('L', (NX, NZ)); d = ImageDraw.Draw(im)
for e in load('coast'): d.line([((a-X0)/GR, (b-Z0)/GR) for a, b in geom(e)], fill=1, width=1)
for e in roads:
    if e['tags'].get('man_made') in ('pier', 'breakwater'):
        g = [((a-X0)/GR, (b-Z0)/GR) for a, b in geom(e)]
        if len(g) > 3 and math.dist(g[0], g[-1]) < .1: d.polygon(g, fill=1)
        else: d.line(g, fill=1, width=2)
lab, _ = nd.label(np.array(im) == 0); sea = np.zeros((NZ, NX), bool)
for la, lo in [(64.1555, -21.915), (64.1300, -21.9640), (64.1205, -21.9500), (64.1530, -21.9645), (64.1516, -21.9380), (64.1495, -21.9080), (64.1620, -21.9900), (64.1450, -22.0100), (64.1640, -22.0310), (64.1080, -21.9350), (64.1000, -21.9600), (64.1600, -21.8000)]:
    x, z = xz(la, lo); i, j = int((x-X0)/GR), int((z-Z0)/GR)
    if 0 <= i < NX and 0 <= j < NZ and lab[j, i]: sea |= lab == lab[j, i]
print('sea share', sea.mean())
sdf = ((nd.distance_transform_edt(~sea)-nd.distance_transform_edt(sea))*GR).astype(np.float32); sdf -= np.sign(sdf)*GR/2      # + on land
sdf4 = nd.uniform_filter(sdf, 2)[1::2, 1::2]
# --- bare ground from the surface model
woods = poly_mask([r for e in areas if e['tags'].get('natural') in ('wood', 'scrub') or e['tags'].get('landuse') == 'forest' for r in rings(e)])
seag = sea
geoid = np.median(dsm[(sdf > 3) & (sdf < 9) & ~bm])-2.6
print('geoid offset', geoid, 'sea dsm', np.median(dsm[seag]))
dsm -= geoid
ok = ~nd.binary_dilation(bm, iterations=3) & ~woods & ~seag & (dsm > -1) & (dsm < 200)
low = nd.minimum_filter(np.where(ok, dsm, 1e3), 7); ok &= dsm < low+1.6+0*dsm      # drops cars, trees, walls
def fill(ok):          # mean of the good cells, holes filled from coarser and coarser grids
    v, w = np.where(ok, dsm, 0).astype(np.float32), ok.astype(np.float32); pyr = [(v, w)]
    while pyr[-1][0].shape[0] > 9:
        a, b = pyr[-1]; n, m = a.shape[0]//2, a.shape[1]//2
        a = a.reshape(n, 2, m, 2).sum((1, 3)); b = b.reshape(n, 2, m, 2).sum((1, 3)); s = np.where(b > 1, 1/np.maximum(b, 1e-6), 1); pyr.append((a*s, b*s))
    g = pyr[-1][0]/np.maximum(pyr[-1][1], 1e-6)
    for a, b in pyr[-2::-1]:
        g = nd.zoom(g, 2, order=1, grid_mode=True, mode='nearest'); g = a+g*(1-np.minimum(b, 1))
    return g
def cone(ok, slope, n=30):      # the highest surface under the good cells that is nowhere steeper than a street
    h = np.where(ok, dsm, 1e3).reshape(NZ//2, 2, NX//2, 2).min((1, 3)); h = np.maximum(h, nd.rank_filter(h, 2, size=3))      # one low cell alone does not count
    for _ in range(n): h = np.minimum(np.minimum(h, nd.minimum_filter(h, footprint=nd.generate_binary_structure(2, 1))+slope*4), nd.minimum_filter(h, 3)+slope*5.66)
    return h.repeat(2, 0).repeat(2, 1)
# the surface model smears blocks of houses over yards and streets; among houses nothing may stand above the cone
urban = (nd.distance_transform_edt(~bm)*GR < 45) & (nd.uniform_filter(bm.astype(np.float32), 61) > .06)
rough = nd.gaussian_filter(fill(ok), 2.2); g = fill(ok & ((dsm < cone(ok, .08)+.8) | ~urban)); u = nd.gaussian_filter(urban.astype(np.float32), 5)
ground2 = nd.gaussian_filter(g, 2.2)*(1-u)+nd.gaussian_filter(g, 5)*u
ground = nd.uniform_filter(ground2, 2)[::2, ::2]
land = np.clip(sdf4/14, 0, 1); ground = np.where(sdf4 > 0, np.maximum(ground, .4)*land+(1-land)*np.minimum(ground, 1.3), np.maximum(sdf4*.22, -7))
print('ground', ground.min(), ground.max())
for nme, la, lo in [('Hallgrimskirkja', 64.1418, -21.9268), ('Haskolinn', 64.1405, -21.9490), ('Tjornin', 64.1455, -21.9425), ('Perlan', 64.1292, -21.9190), ('Kringlan', 64.1305, -21.8950), ('Austurvollur', 64.1472, -21.9398), ('Landakot', 64.1476, -21.9490), ('Grotta', 64.1646, -22.0222), ('Valhusahaed', 64.1515, -21.9925), ('Mjodd', 64.1100, -21.8420), ('Upper Breidholt', 64.1010, -21.8130), ('Ellidaa', 64.1150, -21.8300), ('new crater', 64.12394, -21.83389)]:
    x, z = xz(la, lo); print(nme, round(float(ground[int((z-Z0)/4), int((x-X0)/4)]), 1))
canopy = np.clip(np.where(bm, 0, dsm-rough), 0, 20); canopy[seag] = 0
def gz(name, b): open(f'{OUT}/{name}', 'wb').write(gzip.compress(b, 9)); print(name, len(b), os.path.getsize(f'{OUT}/{name}'))
def planes(a):          # 16 bit values, delta coded per row, split in low and high bytes: packs well
    a = a.astype(np.int32); dl = np.diff(a, axis=1, prepend=0); dl[:, 0] = np.diff(a[:, 0], prepend=0); u = ((dl << 1) ^ (dl >> 31)).astype(np.uint32)
    return (u & 255).astype(np.uint8).tobytes()+(u >> 8).astype(np.uint8).tobytes()
can4 = nd.maximum_filter(canopy, 2)[::2, ::2]
gz('ground.bin', planes(np.round((ground+20)*50))+np.clip(np.round(sdf4*4)+128, 0, 255).astype(np.uint8).tobytes()+np.clip(can4*10, 0, 255).astype(np.uint8).tobytes())

def despike(h, m):
    # the satellite model has cloud-shaped spikes and pits: drop what stands alone on low ground, then fill small holes
    n = int(1100/m)|1; o = nd.grey_opening(h, (n, n)); bad = nd.binary_dilation((h-o > 90) & (o < 70), iterations=3); h = np.where(bad, np.minimum(h, o+4), h); k = int(200/m)|1
    c = nd.grey_closing(nd.median_filter(h, 3), (k, k)); return np.where(c-h > 60, c, h)
print('far terrain'); FN = 1024; FR = 40.0; FX, FZ = -20480.0, -24000.0
fx, fz = np.meshgrid(FX+(np.arange(FN)+.5)*FR, FZ+(np.arange(FN)+.5)*FR)
fh = sample(nd.gaussian_filter(far.height(), .8), *far.px(fx, fz))-geoid
im = Image.new('L', (FN, FN)); d = ImageDraw.Draw(im)
for e in load('coast'): d.line([((a-FX)/FR, (b-FZ)/FR) for a, b in geom(e)], fill=1, width=1)
fh = np.where(fh < .8, -4, np.maximum(fh, 0)); fh = despike(fh, FR); fh[925:] = nd.gaussian_filter(np.minimum(fh[915:925].mean(0), 120), 25); print('far max', fh.max())
ex, ez = np.meshgrid(-7000+(np.arange(1024)+.5)*20., -18500+(np.arange(512)+.5)*20.)
eh = sample(far.height(), *far.px(ex, ez))-geoid; eh = np.where(eh < .8, -4, np.maximum(eh, 0))
eh = despike(eh, 20)
gz('far.bin', planes(np.round((fh+20)*8))+planes(np.round((eh+20)*16)))

print('buildings'); satf = sat.a.astype(np.float32)
KIND = {k: i for i, k in enumerate('house apartments garage commercial retail service office school university roof hangar hotel church hospital public industrial shed construction kindergarten museum theatre sports'.split())}
ALIAS = dict(detached='house', semidetached_house='house', terrace='house', residential='apartments', garages='garage', dormitory='apartments', government='public', college='school', warehouse='industrial', civic='public', train_station='public', cathedral='church', chapel='church', supermarket='retail', kiosk='retail', stadium='sports', sports_hall='sports', carport='roof', cabin='shed', hut='shed', boathouse='shed', greenhouse='shed', transportation='public', parking='industrial')
AM = dict(kindergarten='kindergarten', school='school', university='university', theatre='theatre', cinema='theatre', library='public', hospital='hospital', place_of_worship='church', police='public', bank='office', restaurant='retail', cafe='retail', bar='retail', pub='retail', fuel='retail', townhall='public', courthouse='public', embassy='public', fire_station='public', nightclub='retail', fast_food='retail', pharmacy='retail', arts_centre='museum')
def num(s, dflt=0):
    try: return float(str(s).replace(',', '.').split(';')[0].replace('m', '').strip())
    except ValueError: return dflt
def building(e, ring):
    t = e['tags']; r = clean(ring)
    if not r or not inside(cen(r), 4) or abs(area(r)) < 5: return None
    if len(r) > 60: r = clean(ring, 1.2) or r
    xs = [p[0] for p in r]; zs = [p[1] for p in r]; i0, i1 = int((min(xs)-X0)/GR), int((max(xs)-X0)/GR)+2; j0, j1 = int((min(zs)-Z0)/GR), int((max(zs)-Z0)/GR)+2
    im = Image.new('L', (i1-i0, j1-j0)); ImageDraw.Draw(im).polygon([((a-X0)/GR-i0, (b-Z0)/GR-j0) for a, b in r], fill=1); mk = np.array(im, bool)
    ins = nd.binary_erosion(mk); ins = ins if ins.sum() >= 4 else mk
    sl = (slice(j0, j0+mk.shape[0]), slice(i0, i0+mk.shape[1])); D = dsm[sl]; G = ground2[sl]; mk = mk[:D.shape[0], :D.shape[1]]; ins = ins[:D.shape[0], :D.shape[1]]
    base = float(np.median(G[mk])); hs = float(np.percentile(D[ins], 80)-base) if ins.any() else 0
    kind = AM.get(t.get('amenity')) or ('hotel' if t.get('tourism') in ('hotel', 'hostel', 'guest_house') else 'museum' if t.get('tourism') in ('museum', 'gallery') else 'retail' if t.get('shop') else 'office' if t.get('office') else 'sports' if t.get('leisure') in ('sports_centre', 'swimming_pool') else None)
    b = t.get('building') or t.get('building:part') or 'yes'; b = ALIAS.get(b, b); kind = kind or (b if b in KIND else None)
    A = abs(area(r)); lev = num(t.get('building:levels')); rl = num(t.get('roof:levels')); ht = num(t.get('height'))
    if not kind: kind = 'garage' if A < 45 and hs < 4.5 else 'apartments' if A > 230 or hs > 11 else 'house'
    if kind == 'roof': hs = min(hs, 5)
    dflt = {'house': 6.5, 'garage': 2.8, 'shed': 2.6, 'apartments': 11, 'church': 9, 'hangar': 9, 'roof': 3.6, 'service': 3}.get(kind, 8)
    H = ht or (max(hs, lev*2.9) if hs > lev*2.2 and hs > 2.3 and (not lev or hs < lev*3+7) else lev*3+rl*2.2+.6 if lev else hs if hs > 2.3 else dflt)
    H = max(2.4, min(H, 80)); lev = lev or max(1, round((H-.8)/3.05))
    # roof colour from the aerial picture, brightest-saturation-robust median
    px, py = sat.px([p[0] for p in r], [p[1] for p in r]); a0, a1, b0, b1 = int(px.min()), int(px.max())+1, int(py.min()), int(py.max())+1
    im = Image.new('L', (max(1, a1-a0), max(1, b1-b0))); ImageDraw.Draw(im).polygon([(u-a0, w-b0) for u, w in zip(px, py)], fill=1); m2 = np.array(im, bool); cut = satf[b0:b0+m2.shape[0], a0:a0+m2.shape[1]]
    col = np.median(cut[m2[:cut.shape[0], :cut.shape[1]]], axis=0) if cut.size and m2.any() else np.array([120, 120, 120])
    shp = t.get('roof:shape', ''); pitched = {'flat': 0, 'gabled': 1, 'hipped': 2, 'pyramidal': 2, 'half-hipped': 1, 'gambrel': 1, 'mansard': 2, 'skillion': 3}.get(shp)
    if pitched is None:
        pitched = 0 if kind not in ('house', 'apartments', 'shed') or A > 420 or H > 15 else 1
        if pitched and ins.sum() > 8: pitched = 1 if float(np.std(D[ins])) > .55 or A < 200 else 0
    y = t.get('start_date', '')[:4]; y = int(y) if y.isdigit() else 0
    adr = t.get('addr:street', ''); hn = str(t.get('addr:housenumber', ''))[:7]
    return dict(r=r, kind=kind, H=H, lev=int(lev), mh=num(t.get('min_height')) or num(t.get('building:min_level'))*3, col=[int(c) for c in col], roof=pitched, year=y, name=t.get('name', ''), adr=(adr+' '+hn).strip(), id=e['id'], A=A, base=base, part='building' not in t)
whole, parts = [], []
for e in blds:
    if e.get('tags', {}).get('location') == 'underground' or e['tags'].get('building') == 'no': continue
    for r in rings(e):
        if len(r) > 3:
            b = building(e, r)
            if b: (parts if b['part'] else whole).append(b)
def pin(p, r):
    c = False
    for i in range(len(r)):
        (x1, y1), (x2, y2) = r[i-1], r[i]
        if (y1 > p[1]) != (y2 > p[1]) and p[0] < (x2-x1)*(p[1]-y1)/(y2-y1)+x1: c = not c
    return c
B = []
for b in whole:
    mine = [p for p in parts if abs(p['r'][0][0]-b['r'][0][0]) < 150 and pin(cen(p['r']), b['r'])]
    if sum(p['A'] for p in mine) > .6*b['A']:
        for p in mine: p['name'] = p['name'] or b['name']; p['adr'] = b['adr']; p['kind'] = b['kind']; p['year'] = b['year']
        B += [p for p in mine if p['mh'] < 1]
    else: B.append(b)
print(len(B), 'buildings', len(parts), 'parts'); Hs = np.array([b['H'] for b in B]); print('height pct', np.percentile(Hs, [5, 25, 50, 75, 95, 100]))
for nme in ('Hallgrímskirkja', 'Harpa', 'Perlan', 'Kringlan', 'Ráðhús Reykjavíkur', 'Alþingishúsið', 'Dómkirkjan í Reykjavík'):
    for b in B:
        if b['name'] == nme: print(nme, round(b['H'], 1), b['lev'], round(b['A']), b['id'])
o = bytearray()
def P(f, *a): o.extend(struct.pack('<'+f, *a))
def vi(v):
    v = v*2 if v >= 0 else -v*2-1
    while v > 127: o.append(v & 127 | 128); v >>= 7
    o.append(v)
def pts(r):          # the first corner whole, the others as steps
    P('B', len(r)); x = y = 0
    for a, b in r: a, b = q(a), q(b); vi(a-x); vi(b-y); x, y = a, b
body = []
P('I', len(B))
for b in B:
    P('BBHBBBBBHHH', KIND[b['kind']], min(b['lev'], 40), int(b['H']*10), int(min(b['mh']*4, 255)), *b['col'], b['roof'], b['year'], sid(b['name']), sid(b['adr'])); P('Q', b['id']); r = b['r']
    if len(r) > 250: r = r[:250]
    pts(r)
print('roads')
RK = dict(motorway=0, trunk=0, primary=0, secondary=1, tertiary=2, unclassified=3, residential=3, living_street=3, service=4, pedestrian=5, footway=6, cycleway=7, path=8, steps=9, track=8, construction=4, primary_link=1, trunk_link=1, secondary_link=2, tertiary_link=2, busway=2)
W = [8, 7.5, 7, 6.2, 3.8, 7, 2.2, 2.6, 1.6, 2.4, 45, 16]; L = []
for e in roads:
    t = e['tags']; h = t.get('highway'); k = RK.get(h); g = geom(e)
    if t.get('aeroway') in ('runway', 'taxiway', 'taxilane'): k = 10 if t['aeroway'] == 'runway' else 11
    if k is None or len(g) < 2 or t.get('tunnel') in ('yes', 'building_passage') or num(t.get('layer')) < 0 or h == 'proposed': continue
    if t.get('area') == 'yes': continue
    w = num(t.get('width')); ln = num(t.get('lanes')); w = w if .8 < w < 60 else ln*3.3+.4 if ln and k < 5 else W[k]
    fl = (1 if t.get('bridge') else 0) | (2 if t.get('oneway') == 'yes' else 0) | (4 if t.get('footway') == 'crossing' else 0) | (8 if t.get('surface') in ('gravel', 'fine_gravel', 'dirt', 'ground', 'unpaved', 'grass') else 0) | (16 if t.get('surface') in ('paving_stones', 'sett', 'concrete:plates') else 0)
    g = simp(g, .12)
    for i in range(0, len(g)-1, 200):
        c = g[i:i+201]
        if any(inside(p) for p in c): L.append((k, w, fl, sid(t.get('name')), int(ln), c))
P('I', len(L))
for k, w, fl, n, ln, g in L: P('BBBBH', k, min(255, int(w*5)), fl, ln, n); pts(g)
print('areas'); AK = dict(grass=1, park=1, village_green=1, recreation_ground=1, flowerbed=1, pitch=2, playground=3, parking=4, wood=5, forest=5, scrub=6, water=7, wetland=8, bare_rock=9, rock=9, cemetery=10, heath=11, grassland=11, beach=12, apron=13, construction=14, brownfield=14, plaza=15, allotments=1, meadow=11, sand=12, swimming_pool=16, cliff=0)
L = []
for e in areas+[r for r in roads if r['tags'].get('aeroway') == 'apron' or r['tags'].get('area') == 'yes' or r['tags'].get('man_made') in ('pier', 'breakwater')]:
    t = e['tags']; k = AK.get(t.get('natural')) or AK.get(t.get('leisure')) or AK.get(t.get('landuse')) or AK.get(t.get('amenity')) or AK.get(t.get('aeroway')) or (15 if t.get('highway') or t.get('man_made') else None)
    if not k or t.get('natural') == 'coastline': continue
    for role in ('outer', 'inner'):
        if role == 'inner' and k != 7: continue
        for r in rings(e, role):
            if len(r) < 4 or math.dist(r[0], r[-1]) > .1: continue
            c = clean(r, .4)
            if c and any(inside(p) for p in c):
                if len(c) > 250: c = clean(r, 1.5)
                if len(c) > 250: c = clean(r, 4)
                L.append((1e9 if False else abs(area(c)), 1 if role == 'inner' else k, sid(t.get('name')), c[:250]))
L.sort(key=lambda a: -a[0]); P('I', len(L))
for _, k, n, g in L: P('BH', k, n); pts(g)
print('barriers'); BK = dict(wall=0, retaining_wall=0, fence=1, hedge=2, guard_rail=3); L = []
for e in roads+areas:
    k = BK.get(e['tags'].get('barrier')); k = 4 if e['tags'].get('natural') == 'tree_row' else k
    if k is None: continue
    g = simp(geom(e), .15)
    if len(g) > 1 and any(inside(p) for p in g): L.append((k, num(e['tags'].get('height')) or [1.1, 1.3, 1.4, .8, 6][k], g[:250]))
P('I', len(L))
for k, h, g in L: P('BB', k, min(255, int(h*10))); pts(g)
print('points'); L = []
SH = dict(restaurant=10, fast_food=10, cafe=11, bar=12, pub=12, nightclub=12, pharmacy=13, bank=14, fuel=15, cinema=16, library=17, post_office=18, clinic=19, dentist=19, doctors=19, theatre=16)
SK = dict(supermarket=20, convenience=20, bakery=21, clothes=22, shoes=22, books=23, hairdresser=24, beauty=24, electronics=25, mobile_phone=25, computer=25, jewelry=26, watches=26, music=27, bicycle=28, alcohol=29, tattoo=30, toys=31, furniture=32, optician=33, florist=34, hardware=35, car_repair=35, sports=36, outdoor=36, gift=37, art=38)
for e in nodes:
    t = e['tags']; x, z = xz(e['lat'], e['lon']); k = None
    if not inside((x, z), 2): continue
    n = t.get('name', '')
    if t.get('highway') == 'street_lamp': k = 1
    elif t.get('highway') == 'crossing': k = 2 if t.get('crossing') in ('zebra', 'marked', 'uncontrolled') or 'zebra' in t.get('crossing:markings', '') or t.get('crossing_ref') == 'zebra' else 3 if t.get('crossing') == 'traffic_signals' else 0
    elif t.get('highway') == 'traffic_signals': k = 4
    elif t.get('highway') == 'bus_stop': k = 5
    elif t.get('natural') == 'tree': k = 7 if t.get('leaf_type') == 'needleleaved' else 6
    elif t.get('historic') in ('memorial', 'monument') or t.get('tourism') == 'artwork': k = 8
    elif t.get('man_made') == 'flagpole': k = 9
    elif t.get('amenity') in SH: k = SH[t['amenity']]
    elif t.get('tourism') in ('hotel', 'hostel', 'guest_house'): k = 40
    elif t.get('tourism') in ('museum', 'gallery'): k = 41
    elif t.get('shop'): k = SK.get(t['shop'], 39)
    elif t.get('office') and n: k = 42
    elif t.get('amenity') == 'bench': k = 50
    elif t.get('amenity') in ('waste_basket', 'recycling', 'waste_disposal'): k = 51 if t['amenity'] == 'waste_basket' else 52
    elif t.get('amenity') == 'bicycle_parking': k = 53
    elif t.get('amenity') == 'post_box': k = 54
    elif t.get('leisure') == 'picnic_table': k = 55
    elif t.get('barrier') in ('bollard', 'block'): k = 56
    elif t.get('amenity') == 'charging_station': k = 57
    elif t.get('man_made') == 'lighthouse': k = 59
    elif t.get('man_made') == 'mast' or t.get('man_made') == 'antenna': k = 58
    if k: L.append((k, x, z, sid(n)))
P('I', len(L))
for k, x, z, n in L: P('B', k); vi(q(x)); vi(q(z)); P('H', n)
print('distant houses'); L = []
for e in load('far'):
    g = geom(e)
    if len(g) < 4: continue
    c = cen(g[:-1])
    if inside(c, -5): continue
    r = np.array(g); A = abs(area(g)); i = max(range(1, len(g)), key=lambda i: math.dist(g[i], g[i-1])); a = math.atan2(g[i][1]-g[i-1][1], g[i][0]-g[i-1][0])
    if A < 60: continue
    u = r@np.array([math.cos(a), math.sin(a)]); v2 = r@np.array([-math.sin(a), math.cos(a)]); w, dd = np.ptp(u), np.ptp(v2)
    lv = num(e['tags'].get('building:levels')); h = num(e['tags'].get('height')) or lv*3+1 or (6.5 if A < 260 else 10)
    c = ((u.max()+u.min())/2*math.cos(a)-(v2.max()+v2.min())/2*math.sin(a), (u.max()+u.min())/2*math.sin(a)+(v2.max()+v2.min())/2*math.cos(a)); L.append((c[0], c[1], w, dd, a, h))
P('I', len(L))
for x, z, w, dd, a, h in L: P('hhBBBB', int(x/2), int(z/2), min(255, int(w)), min(255, int(dd)), int((a % math.pi)/math.pi*255), min(255, int(h*3)))
s = '\n'.join(x.replace('\n', ' ') for x in STR).encode(); hd = struct.pack('<I', len(s))+s
gz('city.bin', hd+bytes(o)); print(len(STR), 'strings', len(B), 'buildings'); assert len(B) < 65535 and len(STR) < 65535
Image.fromarray(np.clip(ground*4, 0, 255).astype(np.uint8)).save(f'{RAW}/ground_view.png')
