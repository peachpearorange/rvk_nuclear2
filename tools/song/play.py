"""One arrangement, two orchestras: play.py TUNE.json built|recorded OUT [BPM] [CALM 0-2]: 1 thins the guitar and softens everything, 2 also leaves out the horn and most of the strings.
SOFT=0.7 keeps the guitar and makes all others that much quieter; they fade in, phrase by phrase"""
import json,sys,os,subprocess,numpy as np,soundfile as sf
from tunes import chord
tune=json.load(open(sys.argv[1]));how=sys.argv[2];out=sys.argv[3];R=np.random.default_rng(11);bpm=float(sys.argv[4]) if len(sys.argv)>4 else tune['bpm'];calm=int(sys.argv[5]) if len(sys.argv)>5 else 0;soft=float(os.environ.get('SOFT',0));E=60/bpm/3;ev=[]
def at(e): # time of an eighth note: the pulse breathes, and slows at the end of each section and at the close
    k=e/12;s=0.
    for end in (10,18,26,34): s+=.22*min(max((k-(end-.6))/.6,0),1)
    return e*E+s+.9*max(0,(k-34.5)/1.5)**2+.25
def add(i,e,d,p,v,j=.008):
    if calm: v*=.82 if i!='whistle' else .9
    if soft and i!='guitar': v*=soft**.5;j*=.5
    if calm>1 and (i=='horn' or i=='pad' and sec(e)<2): return
    t=at(e)+R.normal()*j;ev.append((i,max(t,0),max(at(e+d)-at(e),.08),int(p),float(np.clip(v*(1+R.normal()*.05),.05,1))))
def voice(pcs,root,lo=52,hi=69): # four notes under the fingers, near each other
    c=[p for p in range(lo,hi) if p%12 in pcs];k=max(len(c)-4,0);return (c[k//2:k//2+4] if len(c)>=4 else (c*4)[:4])
bars=[];prev=None
for b,c in enumerate(tune['chords']):
    h=c.split('|')
    for q,x in enumerate(h): bars.append((b*12+q*6,12//len(h),chord(x)))
sec=lambda e:-1 if e<24 else min(int((e-24)//96),4)
for e,n,(root,pcs,bs) in bars:
    s=sec(e);lv=[.50,.56,.46,.58,.42][s] if s>=0 else .5;f=voice(pcs,root);low=next(p for p in range(40,52) if p%12==bs)
    if s==4 and e>=420: # the last chord is rolled
        for i,p in enumerate([low]+f+[f[-1]+12-(f[-1]+12)%12+root]): ev.append(('guitar',at(e)+i*.07,4.,int(p),.5-.03*i))
    else:
        pat=[low,f[0],f[1],f[2],f[3],f[2],low+(12 if low<45 else 0) if n==12 else 0,f[1],f[2],f[3],f[2],f[1]][:n]
        for i,p in enumerate(pat):
            if calm and i not in ((0,2,4,6,8) if calm==1 else (0,2,4,7)): continue
            add('guitar',e+i,n-i if p==low or calm>1 else 4.5 if calm else 2.6,p,lv*(1.12 if i==0 else .92 if i==6 else .66 if i%3==0 else .55)*(1+.06*np.sin(e/48)))
    if s>=1 and s<4 or s==4:  # held strings, each voice moving to the nearest note
        want=prev or [55,59,64];v=[]
        for w in want:
            c=sorted((abs(p-w),p) for p in range(50,70) if p%12 in pcs and p not in v);v.append(c[0][1])
        prev=sorted(v)
        for p in prev: add('pad',e,n+.3,p,[0,.30,.40,.44,.28][s],.0)
if tune['bass']:
    for e,d,p in tune['bass']: add('bass',e,d*.95,p,.55 if sec(e)>=0 else .42)
else:
    for e,n,(root,pcs,bs) in bars:
        low=next(p for p in range(33,45) if p%12==bs)
        add('bass',e,(11 if calm else 5) if n==12 else n,low,.55)
        if n==12 and not calm: add('bass',e+6,5,next((p for p in range(low+3,low+10) if p%12 in pcs),low),.40)
for i,(e,d,p) in enumerate(tune['melody']):
    s=sec(e);v=.50+.012*(p-69)+.05*(d>=4)
    if s in(0,): add('whistle',e,d*.97,p,v)
    if s==1: add('cello',e,d*.99,p-12,v+.06)
    if s==2: add('cello' if calm>1 else 'violins',e,d*1.02,p-12 if calm>1 else p,v+.08,.0);add('horn',e,d*.95,p-12,v-.06)
    if s>=3: add('violins',e,d*1.02,p,v,.0);add('whistle',e,d*.97,p+(12 if p<69 and calm<2 else 0) if s==3 else p,v-.06)
for e,d,p in tune['counter']:
    s=sec(e)
    if s==1: add('whistle',e,d*.95,p+12,.38)
    elif s==2: add('cello',e,d*.97,p-12 if p>66 else p,.40)
    elif s>=3: add('cello',e,d*.97,p,.46)
end=max(t+d for _,t,d,_,_ in ev)+3.5;ev.sort(key=lambda x:x[1])
G=dict(guitar=.62,bass=.52,whistle=.50,cello=.62,violins=.72,pad=.50,horn=.55);PAN=dict(guitar=-.28,bass=.05,whistle=.22,cello=.35,violins=0,pad=0,horn=-.35)
if how=='built':
    from inst import *
    mix=np.zeros((2,int(end*SR)));far=np.zeros_like(mix);r=np.random.default_rng(9);last={}
    for k,(i,t,d,p,v) in enumerate(ev):
        if i=='guitar': y=guitar(p,d,v,k)
        elif i=='bass': y=bass(p,d,v,rr=k)
        elif i=='whistle': l=last.get(i);y=whistle(p,d,v,slide=l[1] if l and t-l[0]<.06 and abs(l[1]-p)<4 else None)
        elif i=='cello': y=bowed(p,d,v,1,VC,solo=True).mean(0)*1.5
        elif i=='horn': y=horn(p,d,v)
        else: y=bowed(p,d,v,9 if i=='violins' else 5)
        last[i]=(t+d,p)
        if y.ndim==1: a=(PAN[i]+1)*np.pi/4;y=np.array([y*np.cos(a),y*np.sin(a)])*1.3
        y=y*G[i];s=int(t*SR);n=min(y.shape[1],mix.shape[1]-s);(far if i in('violins','pad','horn') else mix)[:,s:s+n]+=y[:,:n]
    a=room(mix,1.5,.20);b=room(far,1.9,.42,8,.03);n=min(a.shape[1],b.shape[1],mix.shape[1]);x=master(a[:,:n]+b[:,:n])
else:
    import mido
    SR=44100;pr=dict(guitar=24,bass=32,whistle=79,cello=42,violins=48,pad=49,horn=60);m=mido.MidiFile(ticks_per_beat=480);tr=mido.MidiTrack();m.tracks.append(tr);q=[]
    for c,(i,p) in enumerate(pr.items()): q+=[(0,0,mido.Message('program_change',channel=c,program=p)),(0,0,mido.Message('control_change',channel=c,control=10,value=int(64+PAN[i]*60))),(0,0,mido.Message('control_change',channel=c,control=7,value=dict(guitar=108,bass=100,whistle=84,cello=104,violins=100,pad=74,horn=78)[i])),(0,0,mido.Message('control_change',channel=c,control=91,value=75 if i in('violins','pad','horn') else 45))]
    for i,t,d,p,v in ev: c=list(pr).index(i);vv=int(min(127,30+v*120));q+=[(t,2,mido.Message('note_on',channel=c,note=p,velocity=vv)),(t+d,1,mido.Message('note_off',channel=c,note=p))]
    if soft: # the players come in from nothing, and every long note swells a little; the strings of a new section take two bars
        for i in pr:
            if i in('guitar','bass'): continue
            c=list(pr).index(i);N=sorted({(round(t,2),d) for k,t,d,p,v in ev if k==i});tt=np.arange(0,end,.03);g=np.ones(len(tt));far=-99.
            for t,d in N:
                new=t-far>1.2;long=t-far>6;rise=5. if long and i in('pad','violins') else 2.2 if new else .7;lo=.03 if new else .62
                if new or d>1.1 and i!='pad': k=(tt>=t-.03)&(tt<t+rise);x=np.clip((tt[k]-t)/rise,0,1);g[k]=np.minimum(g[k],lo+(1-lo)*np.sin(x*np.pi/2)**2)
                if d>1.1 and i!='pad': k=(tt>t+d*.72)&(tt<=t+d);g[k]*=1-.4*(tt[k]-t-d*.72)/(d*.28)
                far=max(far,t+d)
            g*=soft**.5;old=-1
            for a,b in zip(tt,g):
                w=int(127*b**.5)
                if w!=old: q.append((a,0,mido.Message('control_change',channel=c,control=11,value=w)));old=w
    q.sort(key=lambda x:(x[0],x[1]));l=0
    for t,_,g in q: k=int(t*960);g.time=k-l;l=k;tr.append(g)
    tr.append(mido.MetaMessage('end_of_track',time=3000));m.save(out+'.mid');subprocess.run(['fluidsynth','-ni','-g','0.5','-r','44100','-o','synth.reverb.room-size=0.62','-o','synth.reverb.level=0.5','-F',out+'_raw.wav','/usr/share/sounds/sf2/FluidR3_GM.sf2',out+'.mid'],capture_output=True);from inst import master;x,_=sf.read(out+'_raw.wav');x=master(x.T[:,:int(end*SR)])
n=int(2.5*44100);x[:,-n:]*=np.linspace(1,0,n)**1.5
sf.write(out+'.wav',x.T,44100,subtype='PCM_16');print(out,'%.0f s'%(x.shape[1]/44100),'peak %.2f'%np.abs(x).max(),len(ev),'notes')
