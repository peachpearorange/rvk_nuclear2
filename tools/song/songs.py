"""Songs for recorded instruments, each with its own beat, scale and players: songs.py NAME OUT
natt (night), vals (settlements), krain (shops and bars), gata (ruins on foot), bossa (the vault, offices)"""
import sys,subprocess,re,numpy as np,soundfile as sf,mido
name,out=sys.argv[1:3];R=np.random.default_rng(len(name)*7+3);SR=44100;ev=[];bad=[]
PC=dict(C=0,D=2,E=4,F=5,G=7,A=9,B=11);Q={'':[0,4,7],'m':[0,3,7],'7':[0,4,7,10],'m7':[0,3,7,10],'maj7':[0,4,7,11],'m6':[0,3,7,9],'dim':[0,3,6,9],'sus':[0,5,7],'5':[0,7],'add9':[0,4,7,2]}
def pc(x): return (PC[x[0]]+x.count('#')-x[1:].count('b'))%12
def chord(s): a,_,b=s.partition('/');m=re.match(r'([A-G][#b]?)(.*)',a);r=pc(m[1]);return pc(b) if b else r,[(r+i)%12 for i in Q[m[2]]]
def near(c,prev,lo,hi): # the same number of voices, each going to the closest free note
    o=[]
    for w in prev: o.append(min((p for p in range(lo,hi) if p%12 in c and p not in o),key=lambda p:abs(p-w)))
    return sorted(o)
def low(p,lo): return next(x for x in range(lo,lo+12) if x%12==p)
def n(i,t,d,p,v,j=.008): ev.append((i,max(0,t+R.normal()*j),max(d,.06),int(p),float(np.clip(v*(1+R.normal()*.06),.05,1))))
def tune(s): # "D5:2 r:1 | ..." gives beat, length, note
    t=0;o=[]
    for w in s.replace('|',' ').split():
        a,d=w.split(':');d=float(d)
        if a!='r': o.append((t,d,12*(int(a[-1])+1)+pc(a[:-1])+(0 if not a.startswith('Cb') else 12)))
        t+=d
    return o,t
def sing(i,s,t0,b,v,up=0,leg=.97,lag=0.):
    for t,d,p in tune(s)[0]: n(i,t0+t*b+lag,d*b*leg,p+up,v+.03*(t%2==0)+.006*(p-69))
def fits(s,ch,per): # strong beats have to belong to the chord under them
    for t,d,p in tune(s)[0]:
        c=ch[int(t//per)%len(ch)].split('|');c=c[int(t%per//(per/len(c)))]
        if (t%per==0 or d>=2) and p%12 not in chord(c)[1]: bad.append((t,p,c))
if name=='natt': # a lullaby in six, everything touched lightly
    e=60/150;ins=dict(piano=(0,74,-.1),harp=(46,84,-.3),pad=(49,58,.1),cello=(42,80,.3),flute=(73,62,.25));wet=85
    A="E5:2 D5:1 C5:3 | A4:2 C5:1 E5:3 | D5:2 C5:1 B4:2 G4:1 | C5:5 r:1 | C5:2 D5:1 E5:2 G5:1 | F5:3 D5:3 | C5:2 B4:1 D5:2 B4:1 | C5:5 r:1";ca="C Am G C Am Dm G7 C".split()
    B="A4:2 B4:1 C5:3 | E5:2 D5:1 B4:3 | A4:2 C5:1 F5:3 | E5:5 r:1 | F5:2 E5:1 D5:2 F5:1 | E5:2 D5:1 C5:3 | Ab4:2 C5:1 F5:2 Eb5:1 | D5:5 r:1";cb="F Em F C Dm C/E Fm G7".split();fits(A,ca,6);fits(B,cb,6);pv=[55,60,64];t0=0
    for k,(m,c) in enumerate([(0,["C","Am"]),(A,ca),(A,ca),(B,cb),(A,ca),(B,cb),(A,ca),(0,["F","Fm","C"])]):
        for i,x in enumerate(c):
            r,ch=chord(x);t=t0+i*6*e;pv=near(ch,pv,52,68);l=low(r,40);end=k==7 and i==2
            for z,p in enumerate([l,pv[0],pv[1],pv[2],pv[1],pv[0]]): n('harp',t+z*(e if not end else e*1.5),(6-z if z==0 else 2.5)*e*(1 if not end else 3),p,.34 if z==0 else .22+.03*(z==3))
            if k>1:
                for p in pv: n('pad',t,6.05*e,p,.32,0)
        if k in(1,3,4,6): sing('piano',m,t0,e,.24 if k!=3 else .28,leg=1.15,lag=.015)
        if k==2: sing('flute',m,t0,e,.34)
        if k==5: sing('cello',m,t0,e,.40,-12)
        if k==6: sing('flute',"r:3 G5:3 | r:3 C5:3 | r:3 D5:3 | G5:5 r:1 | r:3 C5:3 | A5:3 F5:3 | D5:3 F5:3 | E5:5 r:1",t0,e,.24)
        t0+=len(c)*6*e
if name=='vals':
    b=60/126;ins=dict(acc=(21,92,-.2),fiddle=(40,96,.3),guitar=(24,104,-.35),bass=(32,112,.05),clar=(71,84,.2),pizz=(45,70,.35));wet=48
    A="D5:2 B4:1 | G4:2 A4:1 | C5:1.5 B4:.5 A4:1 | B4:3 | E5:2 B4:1 | C5:1.5 B4:.5 A4:1 | F#4:2 A4:1 | D5:3 | D5:2 B4:1 | G4:2 B4:1 | E5:1.5 D5:.5 C5:1 | Eb5:2 C5:1 | D5:1 B4:1 G4:1 | A4:2 F#4:1 | G4:2.7 r:.3 | r:3"
    ca="G G C G Em Am D7 D7 G G C Cm G/D D7 G G".split()
    B="G5:1.5 F#5:.5 E5:1 | B4:3 | A4:1.5 B4:.5 D#5:1 | F#5:3 | G5:1.5 F#5:.5 E5:1 | B4:2 E5:1 | C#5:1 E5:1 G5:1 | F#5:3 | E5:1 G5:1 E5:1 | D5:2 B4:1 | C5:1 E5:1 C5:1 | B4:3 | C5:1 B4:1 C5:1 | E5:2 G5:1 | F#5:2 E5:1 | C5:2.6 r:.4";cb="Em Em B7 B7 Em Em A7 D7 C G/B Am G C C#dim D7 D7".split();fits(A,ca,3);fits(B,cb,3);pv=[59,62,67];t0=0
    H="B4:2 G4:1 | D4:2 F#4:1 | G4:1.5 G4:.5 F#4:1 | G4:3 | G4:2 G4:1 | A4:1.5 G4:.5 E4:1 | D4:2 F#4:1 | F#4:3 | B4:2 G4:1 | D4:2 G4:1 | C5:1.5 B4:.5 G4:1 | C5:2 G4:1 | B4:1 G4:1 D4:1 | F#4:2 D4:1 | D4:3 | r:3"
    for k,(m,c) in enumerate([(0,ca[:4]),(A,ca),(A,ca),(B,cb),(A,ca),(0,["G","D7","G"])]):
        for i,x in enumerate(c):
            r,ch=chord(x);t=t0+i*3*b;pv=near(ch,pv,55,70);l=low(r,36);end=k==5 and i==2
            n('bass',t,(1.3 if not end else 4)*b,l if i%2==0 or r!=chord(c[i-1])[0] else low((r+7)%12,33),.66)
            for h in ((1,2) if not end else (0,)):
                for z,p in enumerate(pv): n('guitar',t+h*b+z*.011,(.7 if not end else 5)*b,p,.48 if h==1 else .40)
            if k in(3,4) and not end: n('pizz',t+b,.3*b,pv[2]+12,.35);n('pizz',t+2*b,.3*b,pv[1]+12,.3)
        if k==1: sing('acc',A,t0,b,.56,leg=.93)
        if k==2: sing('fiddle',A,t0,b,.56);sing('acc',H,t0,b,.36)
        if k==3: sing('clar',B,t0,b,.52,leg=.94);sing('acc',B,t0,b,.32,-12)
        if k==4: sing('acc',A,t0,b,.58,leg=.93);sing('fiddle',H,t0,b,.44);sing('clar',A,t0,b,.34,-12)
        t0+=len(c)*3*b
if name=='krain':
    b=60/80;ins=dict(vibe=(11,108,.2),bass=(32,98,0),gtr=(24,58,-.35),tpt=(59,76,.3),clar=(71,86,-.2),drum=(40,50,0));wet=52;pv=[58,62,65,69]
    A1="F4:1 A4:.67 Bb4:.33 D5:2 | C5:1.67 Eb5:.33 A4:2 | F4:1 A4:.67 C5:.33 B4:1 G4:1 | Bb4:.67 G4:.33 Eb4:1 F4:2 | Ab4:1 Bb4:.67 D5:.33 F5:2 | G5:1 F5:.67 Eb5:.33 Gb5:1 Eb5:1 | D5:1.67 C5:.33 B4:1 D5:1 |"
    c1="Bbmaj7|G7 Cm7|F7 Dm7|G7 Cm7|F7 Bb7 Ebmaj7|Ebm6 Bbmaj7|G7".split();B="F#4:1 A4:.67 C5:.33 D5:2 | r:.67 C5:.33 A4:1 F#4:2 | F4:1 A4:.67 B4:.33 D5:2 | r:.67 B4:.33 G4:1 F4:2 | E4:1 G4:.67 Bb4:.33 C5:2 | r:.67 D5:.33 C5:1 Bb4:2 | A4:1 C5:.67 Eb5:.33 A5:2 | F5:3 r:1";cb="D7 D7 G7 G7 C7 C7 F7 F7".split()
    e1="C5:1 Eb5:1 A4:2";e2="C5:1 G4:.67 A4:.33 Bb4:2";fits(A1+e1,c1+["Cm7|F7"],4);fits(A1+e2,c1+["F7|Bb"],4);fits(B,cb,4);t0=0
    for k,(m,c) in enumerate([(None,["Bbmaj7|G7","Cm7|F7"]),(A1+e1,c1+["Cm7|F7"]),(A1+e2,c1+["F7|Bb"]),(B,cb),(A1+e2,c1+["F7|Bb"]),(None,["Ebmaj7|Ebm6","Bbmaj7"])]):
        for i,x in enumerate(c):
            h=x.split('|');h=h*2 if len(h)==1 else h;last=k==5 and i==1
            for z,y in enumerate(h):
                if last and z: break
                r,ch=chord(y);t=t0+i*4*b+z*2*b;pv=near(ch,pv if len(ch)>3 else pv[:3],53,71);pv=pv if len(pv)>3 else pv+[pv[0]+12]
                l=low(r,34);nx=low((r+7)%12,36);n('bass',t,(.98 if not last else 5)*b,l,.46)
                if last:
                    for q,p in enumerate(pv): n('vibe',t+q*.09,5*b,p+12,.42);n('gtr',t+q*.03,5*b,p,.35)
                    continue
                n('bass',t+b,.85*b,nx if R.random()<.6 else l+(4 if 4 in [(u-r)%12 for u in ch] else 3),.36)
                if R.random()<.3: n('bass',t+1.67*b,.3*b,nx-1 if nx>35 else nx,.42)
                for q,p in enumerate(pv): n('gtr',t+(0 if z==0 else b)+q*.02,1.5*b,p,.24)
            if not last:
                for q,v in ((1,.24),(1.67,.12),(3,.24),(3.67,.12)): n('drum',t0+(i*4+q)*b,.2,51 if k in(3,4) else 42 if q%2==1 else 51,v)
                pass
                pass
        if k in(1,2): sing('vibe',m,t0,b,.60,leg=1.1)
        if k==2: sing('clar',"r:3 D4:1 | Eb4:2 C4:2 | r:3 F4:1 | G4:2 A3:2 | F4:4 | G4:2 Gb4:2 | F4:2 F4:2 | Eb4:2 D4:2",t0,b,.34)
        if k==3: sing('tpt',B,t0,b,.60)
        if k==4: sing('clar',m,t0,b,.54);sing('vibe',"r:2.67 F5:.33 G5:1 | r:4 | r:2.67 D5:.33 F5:1 | r:4 | r:4 | r:4 | r:2.67 D5:.33 F5:1 | r:4",t0,b,.4)
        t0+=len(c)*4*b
if name=='gata': # walking through the town: a song without words in a minor key that opens into major
    b=60/88;ins=dict(guitar=(24,104,-.3),bass=(32,92,.05),clar=(71,70,.2),str=(48,74,0),fiddle=(40,84,.3),acc=(21,62,-.15));wet=75
    A="B4:1.5 E5:.5 G5:2 | F#5:1 E5:1 D5:1.5 B4:.5 | C5:1.5 D5:.5 E5:1 C5:1 | B4:3.5 r:.5 | A4:1.5 B4:.5 C5:1 E5:1 | D5:1 B4:1 G4:2 | A4:1.5 B4:.5 C5:1 A4:1 | B4:3.5 r:.5"
    ca="Em Bm C G Am G Am B7".split();A2=A.rsplit('|',2)[0]+"| F#4:1.5 G4:.5 A4:1 F#4:1 | E4:3.5 r:.5";c2=ca[:6]+["B7","Em"]
    B="D5:1.5 G5:.5 B5:2 | A5:1 G5:1 F#5:1 D5:1 | E5:1.5 F#5:.5 G5:1 E5:1 | D5:3.5 r:.5 | C5:1.5 D5:.5 E5:1 G5:1 | F#5:1 E5:1 D#5:2 | E5:1.5 F#5:.5 G5:1 B5:1 | F#5:3.5 r:.5";cb="G D C G C B7 Em B7".split()
    for m,c in((A,ca),(A2,c2),(B,cb)): fits(m,c,4)
    pv=[55,59,64];t0=0
    for k,(m,c) in enumerate([(0,["Em","Em"]),(A,ca),(A2,c2),(B,cb),(A2,c2),(B,cb),(A2,c2),(0,["C","Am","Em"])]):
        for i,x in enumerate(c):
            r,ch=chord(x);t=t0+i*4*b;pv=near(ch,pv,54,69);l=low(r,40);end=k==7 and i==2;n('bass',t,(2.8 if not end else 5)*b,l-12 if l>44 else l,.44)
            if end:
                for z,p in enumerate([l]+pv+[71,76]): n('guitar',t+z*.09,5,p,.42)
                continue
            n('bass',t+3*b,.9*b,low((r+7)%12,31),.30)
            for z,p in enumerate([l,pv[0],pv[2],pv[1],low((r+7)%12,45),pv[0],pv[2],pv[1]]): n('guitar',t+z*b/2,(1.8 if z%4==0 else 1.2)*b,p,.50 if z==0 else .40 if z==4 else .30)
            if k>1:
                for p in pv: n('str',t,4.05*b,p,.30 if k<5 else .38,0)
        if k in(1,2,4): sing('clar' if k<3 else 'fiddle',m,t0,b,.26 if k<3 else .48)
        if k==3: sing('fiddle',m,t0,b,.50)
        if k==5: sing('fiddle',m,t0,b,.52);sing('clar',m,t0,b,.24,-12)
        if k==6: sing('clar',m,t0,b,.28);sing('acc',m,t0,b,.30,-12)
        t0+=len(c)*4*b
if name=='bossa': # the kind of record an office would have had on
    b=60/116;ins=dict(gtr=(24,84,-.3),bass=(32,92,0),flute=(73,84,.2),vibe=(11,84,.3),str=(48,62,0),tpt=(59,66,-.15),shk=(40,40,0));wet=55
    A="C5:3 A4:1 | G4:1.5 E4:2.5 | F4:1 A4:1 C5:1.5 E5:.5 | D5:3.5 r:.5 | B4:1.5 D5:1.5 F5:1 | E5:2 C5:1 G4:1 | A4:1.5 C5:1.5 D5:1 | B4:3.5 r:.5"
    ca="Fmaj7 Em7 Dm7 G7 G7 Cmaj7 Am7 G7".split();A2=A.rsplit('|',2)[0]+"| F4:1.5 A4:1.5 B4:1 | C5:3.5 r:.5";c2=ca[:6]+["Dm7|G7","Cmaj7"]
    B="Eb5:3 D5:1 | C5:1.5 Ab4:2.5 | G4:1 Bb4:1 D5:1.5 Eb5:.5 | F5:3.5 r:.5 | E5:3 D5:1 | C5:1.5 A4:2.5 | F4:1 A4:1 C5:1.5 D5:.5 | B4:3.5 r:.5";cb="Fm7 Fm7 Ebmaj7 Bb7 Am7 Am7 Dm7 G7".split()
    for m,c in((A,ca),(A2,c2),(B,cb)): fits(m,c,4)
    pv=[55,59,62,64];t0=0
    for k,(m,c) in enumerate([(0,["Dm7","G7","Cmaj7","Cmaj7"]),(A,ca),(A2,c2),(B,cb),(A2,c2),(A,ca),(B,cb),(A2,c2),(0,["Fmaj7","Cmaj7"])]):
        for i,x in enumerate(c):
            t=t0+i*4*b;end=k==8 and i==1;h=x.split('|')
            for z,y in enumerate(h):
                r,ch=chord(y);pv=near(ch,pv,52,70);u=t+z*2*b;l=low(r,36);n('bass',u,(1.4 if not end else 5)*b,l,.48)
                if end:
                    for q,p in enumerate(pv): n('gtr',u+q*.06,5,p,.36);n('vibe',u+.3+q*.1,5,p+12,.28)
                    continue
                if len(h)==1: n('bass',u+1.5*b,.45*b,low((r+7)%12,36),.32);n('bass',u+2*b,1.4*b,low((r+7)%12,36),.42);n('bass',u+3.5*b,.45*b,l,.3)
                for q in ([0,1.5,3] if i%2==0 else [.5,2,3]) if len(h)==1 else [0,1.5]:
                    for g,p in enumerate(pv): n('gtr',u+q*b+g*.006,.8*b,p,.34)
                if k>2 and k!=5:
                    for p in pv[1:]: n('str',u,4.05*b/len(h),p,.3,0)
            if not end and k:
                for q in range(8): n('shk',t+q*b/2,.1,82 if 0 else 42,.16 if q%4==0 else .09)
        if k in(1,2): sing('flute',m,t0,b,.46,0)
        if k in(3,6): sing('vibe' if k==3 else 'flute',m,t0,b,.46,leg=1.1)
        if k==4: sing('flute',m,t0,b,.46);sing('vibe',"r:2 E5:1 C5:1 | r:4 | r:3 A4:1 | B4:2 r:2 | r:4 | r:2 G5:1 E5:1 | r:4 | G4:1 B4:1 E5:2",t0,b,.30)
        if k==5: sing('tpt',m,t0,b,.46)
        if k==7: sing('flute',m,t0,b,.46);sing('vibe',m,t0,b,.34,-12)
        t0+=len(c)*4*b
names=list(ins);chan=lambda i:9 if i in('drum','shk') else names.index(i)
end=max(t+d for _,t,d,_,_ in ev)+3.5;m=mido.MidiFile(ticks_per_beat=480);tr=mido.MidiTrack();m.tracks.append(tr);q=[];cc=lambda c,a,v:mido.Message('control_change',channel=c,control=a,value=int(v))
for i in names:
    c=chan(i);g,vol,pan=ins[i];q+=[(0,0,mido.Message('program_change',channel=c,program=g)),(0,0,cc(c,7,vol)),(0,0,cc(c,10,64+60*pan)),(0,0,cc(c,91,wet if i not in('bass','drum','shk') else wet*.5))]
    if i in('pad','choir','low','trem','str','flute','cello','fiddle','horn','clar','bcl','men','men2','tpt','acc','cb'): # those that hold a note come in from nothing and ease off
        tt=np.arange(0,end,.03);w=np.ones(len(tt));far=-9
        for t,d in sorted({(round(t,2),round(d,2)) for k,t,d,p,v in ev if k==i}):
            bed=i in('pad','choir','low','trem','cb','str');new=t-far>1.;rise=(3. if bed else .9) if new else .35;lo=(.05 if bed else .25) if new else .75
            if new or d>.9 and not bed: k=(tt>=t-.03)&(tt<t+rise);w[k]=np.minimum(w[k],lo+(1-lo)*np.sin(np.clip((tt[k]-t)/rise,0,1)*np.pi/2)**2)
            if d>.9 and not bed: k=(tt>t+d*.7)&(tt<=t+d);w[k]*=1-.35*(tt[k]-t-d*.7)/(d*.3)
            far=max(far,t+d)
        old=-1
        for a,g in zip(tt,w):
            g=int(127*g**.5)
            if g!=old: q.append((a,0,cc(c,11,g)));old=g
for i,t,d,p,v in ev: q+=[(t,2,mido.Message('note_on',channel=chan(i),note=p,velocity=int(min(127,24+v*120)))),(t+d,1,mido.Message('note_off',channel=chan(i),note=p))]
q+=[(0,0,cc(chan('piano'),64,0))] if 'piano' in ins else [];q.sort(key=lambda x:(x[0],x[1]));l=0
for t,_,g in q: k=int(t*960);g.time=k-l;l=k;tr.append(g)
tr.append(mido.MetaMessage('end_of_track',time=3000));m.save(out+'.mid');subprocess.run(['fluidsynth','-ni','-g','0.5','-r',str(SR),'-o','synth.reverb.room-size=0.65','-o','synth.reverb.level=0.55','-F',out+'_raw.wav','/usr/share/sounds/sf2/FluidR3_GM.sf2',out+'.mid'],capture_output=True)
from inst import master
x,_=sf.read(out+'_raw.wav');x=master(x.T[:,:int(end*SR)],.10);k=int(2.5*SR);x[:,-k:]*=np.linspace(1,0,k)**1.5;sf.write(out+'.wav',x.T,SR,subtype='PCM_16')
print('%-10s %4.0f s, %4d notes, peak %.2f, off the chord %s, loud'%(name,x.shape[1]/SR,len(ev),np.abs(x).max(),bad[:6]),' '.join('%.2f'%np.sqrt((x[:,i:i+SR*10]**2).mean()) for i in range(0,x.shape[1]-SR*10,SR*10)))
