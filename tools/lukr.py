"""lukr.py RAW: fetches what bake.py wants from the city's public map service into RAW/lukr"""
import json, urllib.request, urllib.parse, sys, os, time
B = 'https://borgarvefsja.reykjavik.is/arcgis/rest/services/Borgarvefsja/Borgarvefsja_over/MapServer'; D = sys.argv[1]+'/lukr/'; os.makedirs(D, exist_ok=True)
def get(u):
    for i in range(4):
        try: return json.load(urllib.request.urlopen(urllib.request.Request(u, headers={'User-Agent': 'Mozilla/5.0'}), timeout=60))
        except Exception as e: err = e; time.sleep(2)
    raise err
for i, n, f, tol in [(37, 'hus', 'LANDNR,MHLNR,BRFLM,BRRUM,BYGGAR', 2e-6), (40, 'lodir', 'OBJECTID', 3e-6), (108, 'staurar', 'STOLPA_HAED,STOLPA_TEG,STOLPA_SKM,AUDKENNI', 0), (481, 'hanar', 'GERD', 0)]:
    q = urllib.parse.urlencode(dict(where='1=1', geometry='-22.06,64.079,-21.785,64.170', geometryType='esriGeometryEnvelope', inSR=4326, outSR=4326, spatialRel='esriSpatialRelIntersects', outFields=f, geometryPrecision=7, maxAllowableOffset=tol, f='json', orderByFields='OBJECTID')); o = []
    while True:
        r = get(f'{B}/{i}/query?{q}&resultOffset={len(o)}&resultRecordCount=2000'); a = r.get('features')
        if a is None: sys.exit(f'{n}: {r}')
        o += [(x['attributes'], x.get('geometry')) for x in a]
        if len(a) < 2000 and not r.get('exceededTransferLimit') or not a: break
    json.dump(o, open(D+n+'.json', 'w')); print(n, len(o))
