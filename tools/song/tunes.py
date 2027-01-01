import json,re,random,math
N=dict(C=0,D=2,E=4,F=5,G=7,A=9,B=11)
Q={'':[0,4,7],'m':[0,3,7],'7':[0,4,7,10],'m7':[0,3,7,10],'maj7':[0,4,7,11],'sus4':[0,5,7],'add9':[0,4,7,14],'dim':[0,3,6]}
def chord(s):
    a,_,b=s.partition('/');m=re.match(r'([A-G][#b]?)(.*)',a);pc=lambda x:(N[x[0]]+x.count('#')-x[1:].count('b'))%12;root=pc(m[1]);return root,[(root+i)%12 for i in Q[m[2]]],pc(b) if b else root
# 1: the tune that is in the game now, note for note
def mine():
    T=lambda l,sec:[[ (2+sec*8)*12+b*3,d*3,p] for b,d,p in l]
    ta=[(0,1.67,66),(1.67,.33,67),(2,1,69),(3,1,74),(4,2.67,71),(6.67,1.33,66),(8,1.67,67),(9.67,.33,69),(10,1,71),(11,1,67),(12,3.6,69),(16,1.67,67),(17.67,.33,66),(18,1,64),(19,1,67),(20,2,71),(22,1,69),(23,1,67),(24,2.67,69),(26.67,.67,67),(27.33,.67,66),(28,3.6,64)]
    tb=[(0,1.67,66),(1.67,.33,67),(2,1,69),(3,1,74),(4,2.67,71),(6.67,1.33,66),(8,1.67,67),(9.67,.33,69),(10,1,71),(11,1,74),(12,3.6,73),(16,2,71),(18,1,69),(19,1,67),(20,2,70),(22,1,69),(23,1,67),(24,1.67,66),(25.67,.33,64),(26,2,61),(28,3.8,62)]
    tc=[(0,2,74),(2,1,73),(3,1,71),(4,3.4,69),(8,2,71),(10,1,74),(11,1,76),(12,2.67,78),(14.67,1.33,74),(16,2,76),(18,1,74),(19,1,71),(20,3,69),(23,1,66),(24,2,67),(26,1,71),(27,1,74),(28,3.7,73)]
    a='D Bm G A Em G A7 A'.split();b='D Bm G A Em Gm A7 D'.split();c='Bm D/F# G D Em D/F# G A7'.split()
    return dict(title='mine',bpm=73,chords=['D','G']+a+b+c+b+['D','D'],melody=T(ta,0)+T(tb,1)+T(tc,2)+T(tb,3),counter=[],bass=[])
# 3: nobody's taste, only rules: thousands of small changes, each kept if the tune scores better
def search(seed=4,steps=60000):
    R=random.Random(seed);A='G Em C D Bm C Am D7'.split();B='G Em C D Bm Cm D7 G'.split();C='C D Bm Em C Cm G/B D7'.split();scale=[7,9,11,0,2,4,6]
    rh=[[3,3,6],[5,1,3,3],[6,3,3],[3,3,3,3],[8,4],[2,1,3,6],[9,3]];ends=[[11],[9]]
    prog=A+B+C+B;pcs=[chord(c)[1] for c in prog]
    notes=[p for p in range(60,80) if p%12 in scale]
    def build(g): # bars 1-3 and 5-6 share their rhythm, sections 1, 2 and 4 their opening
        m=[];sec=[g['a'],g['a'][:4]+g['b'],g['c'],g['a'][:4]+g['b']]
        for s,x in enumerate(sec):
            for b in range(8):
                r=g['r'][s==2][b];t=0
                for d,p in zip(r,x[b]): m.append([(s*8+b)*12+t,d,p]);t+=d
        return m
    def bar(r): return [R.choice(notes) for _ in r]
    def mk():
        g={'r':[]}
        for k in range(2): x,y,z=R.choice(rh),R.choice(rh),R.choice(rh);g['r'].append([x,y,x,ends[k],x,y,z,ends[k]])
        g['a']=[bar(r) for r in g['r'][0]];g['b']=[bar(r) for r in g['r'][0][4:]];g['c']=[bar(r) for r in g['r'][1]];return g
    def score(g):
        m=build(g);s=0.;P=[n[2] for n in m]
        for i,(t,d,p) in enumerate(m):
            c=pcs[t//12];on=p%12 in c
            if t%6==0: s+=1.6 if on else (-.6 if i+1<len(m) and 0<p-m[i+1][2]<3 and m[i+1][2]%12 in pcs[m[i+1][0]//12] else -4)
            if d>=6: s+=.8 if on else -4
            if p%12==0 and c==chord('Cm')[1]: s+=.5
            if 11 in [p%12] and c==chord('D7')[1] and d>3: s-=2
            if i:
                j=abs(p-P[i-1]);s+=[-.9,1.0,1.1,.8,.5,.4,-1.5,.3,-.4,-.3,-3,-4,-1][min(j,12)]
                if i>1 and abs(P[i-1]-P[i-2])>4: s+=.9 if (p-P[i-1])*(P[i-1]-P[i-2])<0 and j<4 else -1.2
        for sec in range(4):
            x=[n[2] for n in m if sec*96<=n[0]<sec*96+96];s-=abs(max(x)-min(x)-11)*.5
        for a,b in ((g['a'][0],g['a'][2]),(g['a'][0],g['a'][4]),(g['c'][0],g['c'][2])): # the motif comes back on another step
            iv=lambda x:[q-p for p,q in zip(x,x[1:])];s+=3*sum(1-min(abs(u-v),3)/1.5 for u,v in zip(iv(a),iv(b)))/max(len(a)-1,1);s-=2*(a==b)
        hi=max(P);s-=3*(P.count(hi)-1);s+=4*(hi in sum(g['c'],[]));s-=6*(hi in sum(g['a'],[]));s+=4*(P[-1]%12==7);s-=abs(sum(P)/len(P)-69.5)*2;s-=3*(g['a'][7][0]%12==7);return s
    best=None
    for run in range(4):
        g=mk();v=score(g);import copy
        for k in range(steps//4):
            T=3*(1-k/(steps/4))+.05;h=copy.deepcopy(g);x=R.choice([h['a'],h['b'],h['c']])
            if R.random()<.06: q=mk();h=q if R.random()<.05 else h
            b=R.randrange(len(x));i=R.randrange(len(x[b]));x[b][i]=R.choice([n for n in notes if abs(n-x[b][i])<6]);w=score(h)
            if w>v or R.random()<math.exp((w-v)/T): g,v=h,w
        if best is None or v>best[0]: best=(v,g)
        print('search',run,round(v,1))
    return dict(title='search',bpm=70,chords=['G','C']+prog+['G','G'],melody=[[t+24,d-(.4 if d>3 else 0),p] for t,d,p in build(best[1])],counter=[],bass=[])
if __name__=='__main__': json.dump(mine(),open('mine.json','w'));json.dump(search(),open('search.json','w'));print(json.load(open('search.json'))['melody'][:24])
