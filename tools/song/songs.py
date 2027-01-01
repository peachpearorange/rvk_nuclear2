"""Songs for recorded instruments, each with its own beat, scale and players: songs.py NAME OUT
natt (night), vals (settlements), tvisongur (ruins, sung in fifths as in Iceland of old), krain (shops and bars), undir (indoors), velar (machines)"""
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
if name=='natt':
    b=60/52;ins=dict(piano=(0,112,-.1),pad=(49,62,.1),cello=(42,92,.3),choir=(52,48,-.2));wet=100
    A="E5:3 D5:1 | C5:4 | G4:2 C5:1 D5:1 | B4:4 | C5:2 B4:1 A4:1 | D5:3 F5:1 | E5:2 D5:1 B4:1 | A4:4";ca="Am Fmaj7 C Em Am Dm E7 Am".split()
    B="A4:1 C5:1 F5:2 | G5:3 D5:1 | E5:2 B4:2 | C5:4 | D5:1 F5:1 A5:2 | A5:1 G5:1 E5:2 | B4:2 D5:2 | G#4:4";cb="F G Em Am Dm Fmaj7 E7 E7".split();fits(A,ca,4);fits(B,cb,4)
    pv=[57,60,64]
    for k,(m,c,q) in enumerate([(None,["Am","Am"],0),(A,ca,1),(B,cb,2),(A,ca,3),(None,["Am","Am"],4)]):
        t0=[0,2,10,18,26][k]*4*b
        for i,x in enumerate(c):
            r,ch=chord(x);t=t0+i*4*b;l=low(r,33);pv=near(ch,pv,52,70);f=[l+12+(7 if (r+7)%12 in ch else 6),pv[1],pv[2]]
            n('piano',t,3.9*b,l+(0 if q else 12),.42);n('piano',t+b,2.9*b,f[0],.30)
            n('piano',t+2*b,1.9*b,f[1],.27)
            if q!=4: n('piano',t+3*b,b,f[2],.25)
            if q>1:
                for p in pv: n('pad',t,4.05*b,p,.36,0)
            if q==3: n('choir',t,4.05*b,pv[2],.35,0);n('choir',t,4.05*b,pv[0],.3,0)
        if m: sing('piano',m,t0,b,.50 if q!=2 else .56,lag=.02)
        if q==2: sing('piano',m,t0,b,.30,-12)
        if q==3: sing('cello',"r:2 A3:2 | A3:3 G3:1 | E3:4 | G3:2 E3:2 | A3:4 | F3:2 A3:2 | G#3:4 | A3:4",t0,b,.42)
    n('piano',112*b,6,81,.3);n('piano',112*b+.1,6,76,.28)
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
if name=='tvisongur':
    b=60/60;ins=dict(men=(52,118,-.15),men2=(53,92,.2),cello=(42,92,.2),cb=(43,104,-.1),drum=(116,112,0),fiddle=(40,88,.3),low=(48,84,0));wet=110;pv=0
    V="F3:2 G3:1 A3:1 | B3:2 A3:2 | G3:1 A3:1 B3:1 C4:1 | A3:3.6 r:.4 | A3:2 B3:1 C4:1 | D4:2 C4:1 B3:1 | A3:1 G3:1 A3:1 B3:1 | G3:3.6 r:.4 | C4:2 B3:1 A3:1 | B3:2 G3:2 | A3:1 G3:1 F3:1 G3:1 | A3:3.6 r:.4 | F3:1 G3:1 A3:1 B3:1 | C4:2 A3:2 | G3:2 E3:2 | F3:3.6 r:.4"
    U=lambda p:p+(8 if p%12==11 else 7)
    def verse(t0,v,second):
        for t,d,p in tune(V)[0]:
            for i,q,a in (('men',p,v),('men',U(p),v*.92))+((('men2',p+12,v*.5),) if second else ()): n(i,t0+t*b,d*b*1.0,q,a,.02)
            if second: n('cello',t0+t*b,d*b,p-12 if p>52 else p,v*.7)
    verse(2*b,.55,False);t1=(2+64+2)*b
    for i,(r,c) in enumerate([(41,[53,60]),(41,[53,57]),(43,[55,59]),(45,[57,60]),(41,[53,60]),(38,[57,62]),(43,[55,62]),(36,[55,60])]): # a fiddle alone over held notes
        n('cb',t1+i*4*b,4.05*b,r if r>39 else r,.5,0)
        for p in c: n('low',t1+i*4*b,4.05*b,p,.34,0)
    sing('fiddle',"C5:3 D5:1 | A4:3 r:1 | B4:1.5 C5:.5 D5:2 | C5:3 r:1 | F5:3 E5:1 | D5:2 A4:2 | B4:2 D5:2 | E5:3.5 r:.5",t1,b,.50);t2=t1+32*b
    for i in range(16):
        n('drum',t2+i*4*b,2,36,.55);n('drum',t2+i*4*b+2.5*b,1,40,.30)
        if i>7: n('drum',t2+i*4*b+3*b,1,40,.36)
        for p in (41,48) if i%4!=2 else (43,50): n('cb',t2+i*4*b,4.05*b,p,.42,0)
    verse(t2,.66,True);n('cb',t2+64*b,5,41,.4);n('drum',t2+64*b,3,36,.5)
if name=='krain':
    b=60/80;ins=dict(vibe=(11,108,.2),bass=(32,122,0),gtr=(26,78,-.35),tpt=(59,76,.3),clar=(71,86,-.2),drum=(40,92,0));wet=52;pv=[58,62,65,69]
    A1="F4:1 A4:.67 Bb4:.33 D5:2 | C5:1.67 Eb5:.33 A4:2 | F4:1 A4:.67 C5:.33 B4:1 G4:1 | Bb4:.67 G4:.33 Eb4:1 F4:2 | Ab4:1 Bb4:.67 D5:.33 F5:2 | G5:1 F5:.67 Eb5:.33 Gb5:1 Eb5:1 | D5:1.67 C5:.33 B4:1 D5:1 |"
    c1="Bbmaj7|G7 Cm7|F7 Dm7|G7 Cm7|F7 Bb7 Ebmaj7|Ebm6 Bbmaj7|G7".split();B="F#4:1 A4:.67 C5:.33 D5:2 | r:.67 C5:.33 A4:1 F#4:2 | F4:1 A4:.67 B4:.33 D5:2 | r:.67 B4:.33 G4:1 F4:2 | E4:1 G4:.67 Bb4:.33 C5:2 | r:.67 D5:.33 C5:1 Bb4:2 | A4:1 C5:.67 Eb5:.33 A5:2 | F5:3 r:1";cb="D7 D7 G7 G7 C7 C7 F7 F7".split()
    e1="C5:1 Eb5:1 A4:2";e2="C5:1 G4:.67 A4:.33 Bb4:2";fits(A1+e1,c1+["Cm7|F7"],4);fits(A1+e2,c1+["F7|Bb"],4);fits(B,cb,4);t0=0
    for k,(m,c) in enumerate([(None,["Bbmaj7|G7","Cm7|F7"]),(A1+e1,c1+["Cm7|F7"]),(A1+e2,c1+["F7|Bb"]),(B,cb),(A1+e2,c1+["F7|Bb"]),(None,["Ebmaj7|Ebm6","Bbmaj7"])]):
        for i,x in enumerate(c):
            h=x.split('|');h=h*2 if len(h)==1 else h;last=k==5 and i==1
            for z,y in enumerate(h):
                if last and z: break
                r,ch=chord(y);t=t0+i*4*b+z*2*b;pv=near(ch,pv if len(ch)>3 else pv[:3],53,71);pv=pv if len(pv)>3 else pv+[pv[0]+12]
                l=low(r,34);nx=low((r+7)%12,36);n('bass',t,(.95 if not last else 5)*b,l,.72)
                if last:
                    for q,p in enumerate(pv): n('vibe',t+q*.09,5*b,p+12,.42);n('gtr',t+q*.03,5*b,p,.35)
                    continue
                n('bass',t+b,.85*b,nx if R.random()<.6 else l+(4 if 4 in [(u-r)%12 for u in ch] else 3),.58)
                if R.random()<.3: n('bass',t+1.67*b,.3*b,nx-1 if nx>35 else nx,.42)
                for q,p in enumerate(pv): n('gtr',t+b+q*.007,.35*b,p,.42);n('gtr',t+q*.007,.22*b,p,.25)
            if not last:
                for q,v in ((0,.42),(1,.50),(1.67,.34),(2,.42),(3,.50),(3.67,.34)): n('drum',t0+(i*4+q)*b,.2,51 if k in(3,4) else 42 if q%2==1 else 51,v)
                for q in (1,3): n('drum',t0+(i*4+q)*b,.2,38,.34)
                n('drum',t0+i*4*b,.2,36,.30)
        if k in(1,2): sing('vibe',m,t0,b,.60,leg=1.1)
        if k==2: sing('clar',"r:3 D4:1 | Eb4:2 C4:2 | r:3 F4:1 | G4:2 A3:2 | F4:4 | G4:2 Gb4:2 | F4:2 F4:2 | Eb4:2 D4:2",t0,b,.34)
        if k==3: sing('tpt',B,t0,b,.60)
        if k==4: sing('clar',m,t0,b,.54);sing('vibe',"r:2.67 F5:.33 G5:1 | r:4 | r:2.67 D5:.33 F5:1 | r:4 | r:4 | r:4 | r:2.67 D5:.33 F5:1 | r:4",t0,b,.4)
        t0+=len(c)*4*b
if name=='undir':
    b=60/63;ins=dict(cb=(43,112,0),pizz=(45,88,.3),cel=(8,70,-.35),trem=(44,84,.1),clar=(71,92,-.1),piano=(0,92,-.2),timp=(47,96,.1),choir=(52,50,0));wet=115
    M="E3:1.5 F3:.5 B3:2 | Bb3:1 A3:1 F3:2 | E3:3.5 r:.5 | r:4";N="B3:1.5 C4:.5 F4:2 | E4:1 D#4:1 B3:2 | C4:1 B3:1 A3:1 F3:1 | E3:3.5 r:.5"
    for i in range(28):
        t=i*4*b;r=[40,40,40,41,40,40,38,39][i%8]-(12 if i%8<3 else 0);n('cb',t,4.05*b,max(r,28),.50,0)
        if i%4==0: n('timp',t,1,40,.34);n('timp',t+.35*b,1,40,.22)
        if 3<i<26 and i%2==1:
            for q,p in zip((0,.5,1.5,2.5),[(64,65,71,70),(76,71,77,64),(65,64,59,58)][i//2%3]): n('pizz',t+q*b,.2,p,.44 if i>11 else .34)
        if i%4==2:
            for q,p in enumerate([(88,89),(83,94),(95,88,89)][i//4%3]): n('cel',t+(1+q*.75)*b,2,p,.36)
        if i%8 in(6,7) and i>7:
            for p in (59,60,65): n('trem',t,4.05*b,p,.40+.1*(i%8==7),0)
        if 11<i<24 and i%4==0: n('piano',t+2*b,5,28,.5);n('piano',t+2*b,5,29,.34)
        if i>15:
            for p in (52,59): n('choir',t,4.05*b,p,.4,0)
    for k,(m,at,up) in enumerate([(M,2,0),(M,8,0),(N,12,0),(M,18,12),(N,22,0)]): sing('clar',m,at*4*b,b,.50,up)
if name=='velar':
    e=60/196;ins=dict(mar=(12,118,-.35),vibe=(11,84,.35),cel=(8,72,.15),pizz=(45,88,.25),bcl=(71,84,-.1),horn=(60,80,-.2),low=(48,70,0),mus=(10,74,-.25),drum=(116,80,0));wet=70;pv=[57,61,64]
    pr="A A G/A G/A D/A D/A Fmaj7 G".split();L=["E5:7","C#5:4 A4:3","D5:7","B4:7","F#5:4 E5:3","D5:7","C5:4 E5:3","D5:7"];assert [*map(lambda s:tune(s)[1],L)]==[7]*8
    for i in range(50):
        t=i*7*e;x=pr[i%8] if i<48 else "A";r,ch=chord(x);pv=near(ch,pv,56,70);a,c,g=pv;end=i>=48;q=i//8
        if end and i==49: break
        P=[a,g,c,g,a,c+12,g]
        for z,p in enumerate(P):
            n('mar',t+z*e,.9*e,p,.66 if z in(0,2,4) else .46,.004)
        if i>=4 and not end:
            for z in (0,2,4): n('pizz',t+z*e,e,low(r,36)+(12 if z==2 else 0),.50 if z==0 else .36,.004)
        if i>=8 and not end:
            for z,p in zip((1,3,5,6),(c+12,a+12,g+12,c+12)): n('vibe',t+z*e,2*e,p,.42,.004)
        if q in(2,3,5) :
            for z in (0,3): n('mus',t+z*e+(e if i%2 else 0),2*e,[g,a][z>0]+24,.42,.004)
        if q in(2,3,4,5) and not end: sing('bcl' if q==2 else 'horn' if q==3 else 'cel' if q==4 else 'horn',L[i%8],t,e,.50,-12 if q in(2,3,5) else 12)
        if q in(3,5) and not end:
            for p in pv: n('low',t,7.05*e,p,.36,0)
            n('drum',t,.5,45,.45);n('drum',t+4*e,.5,52,.3)
    for z,p in enumerate((45,57,64,69,73,81)): n('mar',48*7*e+7*e+z*.05,2,p,.5)
    n('vibe',49*7*e,4,69,.4);n('vibe',49*7*e,4,76,.36)
names=list(ins);chan=lambda i:9 if i=='drum' and ins[i][0]==40 else names.index(i)
end=max(t+d for _,t,d,_,_ in ev)+3.5;m=mido.MidiFile(ticks_per_beat=480);tr=mido.MidiTrack();m.tracks.append(tr);q=[];cc=lambda c,a,v:mido.Message('control_change',channel=c,control=a,value=int(v))
for i in names:
    c=chan(i);g,vol,pan=ins[i];q+=[(0,0,mido.Message('program_change',channel=c,program=g)),(0,0,cc(c,7,vol)),(0,0,cc(c,10,64+60*pan)),(0,0,cc(c,91,wet if i not in('bass','drum') else wet*.5))]
    if i in('pad','choir','low','trem','cello','fiddle','horn','clar','bcl','men','men2','tpt','acc','cb'): # those that hold a note come in from nothing and ease off
        tt=np.arange(0,end,.03);w=np.ones(len(tt));far=-9
        for t,d in sorted({(round(t,2),round(d,2)) for k,t,d,p,v in ev if k==i}):
            bed=i in('pad','choir','low','trem','cb');new=t-far>1.;rise=(3. if bed else .9) if new else .35;lo=(.05 if bed else .25) if new else .75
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
