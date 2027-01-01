"""Music for a fight, for recorded instruments: fight.py 1|2|3 OUT
1 the orchestra at full speed; 2 slow and heavy, mostly drums, low strings and brass; 3 the riding song gone dark, for few players. Made so that the end runs into the start."""
import sys,subprocess,numpy as np,soundfile as sf,mido
k=int(sys.argv[1]);out=sys.argv[2];R=np.random.default_rng(20+k);SR=44100;ev=[]
I=dict(low=(48,118,-.25),cb=(43,112,.2),vln=(48,104,.15),trem=(44,100,.1),spic=(45,90,.3),horn=(60,112,-.35),tbn=(57,92,.35),timp=(47,118,-.1),taiko=(116,127,.0),choir=(52,70,0),cello=(42,120,.3),guitar=(24,112,-.3),whistle=(79,84,.25))
bpm=[132,100,112][k-1];q=60/bpm;e=q/2;bars=[32,24,32][k-1];bar=4*q if k<3 else 6*e;L=bars*bar
def n(i,t,d,p,v): ev.append((i,max(0,t+R.normal()*.006),d,int(p),float(np.clip(v*(1+R.normal()*.07),.08,1))))
roots=[38,38,34,36,38,41,43,45];ch=[[62,65,69],[62,65,69],[62,65,70],[60,64,67],[62,65,69],[60,65,69],[62,67,70],[61,64,69]]
T=[[(0,3,62),(3,1,65)],[(0,2,69),(2,2,67)],[(0,3,65),(3,1,62)],[(0,4,64)],[(0,3,62),(3,1,65)],[(0,2,72),(2,2,69)],[(0,2,70),(2,1,67),(3,1,65)],[(0,4,64)]]
for b in range(bars):
    t=b*bar;part=b//8;j=b%8;r=roots[j];c=ch[j]
    if k==1:
        soft=part==2 and j<4
        for i,v in [(0,1),(3,.72),(6,.85)]:
            n('taiko',t+i*e,.5,41 if i==0 else 45,v*(.55 if soft else .95))
            if i!=3: n('timp',t+i*e,.5,r,v*.7)
        if part and not soft:
            for i in (2,5,7): n('taiko',t+i*e,.3,52,.42)
        for i,p in enumerate([0,0,12,0,7,0,12,10]):
            v=.80 if i%3==0 else .55;n('low',t+i*e,e*.55,r+12+p,v*(.7 if soft else 1));n('cb',t+i*e,e*.5,r+(p if p!=10 else 0),v*.8)
            if part and not soft: n('spic',t+i*e,e*.5,c[(i*2+b)%3]+12,v*.6)
        if soft:
            for p in c: n('trem',t,bar,p,.5)
        elif part in(0,2) and j%2==0:
            for p in (r+12,r+19): n('horn',t,1.6*e,p,.85);n('tbn',t,1.6*e,p,.6);n('horn',t+3*e,1.2*e,p,.7)
        if part in(1,3):
            for x,l,p in T[j]:
                n('horn',t+x*q,l*q*.96,p,.85);n('tbn',t+x*q,l*q*.96,p-12,.6)
                if part==3: n('vln',t+x*q,l*q*.98,p+12,.8);n('choir',t+x*q,l*q,p,.5)
        if j==7:
            for i in range(8): n('timp',t+bar-(8-i)*e/2,.2,45 if i%2==0 else 38,.35+.07*i)
    if k==2:
        half=b%2;r=[38,38,36,34,38,39,41,33][j];c=[[57,62,65],[57,62,65],[55,60,64],[58,62,65],[57,62,65],[58,63,67],[57,60,65],[57,61,64]][j];full=part==1 or part==2 and j>3
        for i,v in ([(0,1),(1.5,.5),(4,.8),(7,.5)] if half==0 else [(0,.95),(3,.55),(4,.8),(6,.6),(7,.7)]): n('taiko',t+i*e,.6,38 if i==0 else 43,v)
        n('timp',t,.8,r+(12 if r<36 else 0),.85)
        if full: n('timp',t+6*e,.5,r+(12 if r<36 else 0),.55)
        n('cb',t,bar*.98,r,.75);n('low',t,bar*.98,r+12,.6)
        for i in range(8):
            if i not in (0,4) or full: n('cello',t+i*e,e*.6,r+12+[0,0,1,0,0,3,1,0][i],.5+.15*(i%4==2))
        if part!=0 or j>3:
            for p in c: n('trem',t,bar*1.01,p,.42+.05*j)
        if full:
            for x,l,p in [[(0,4,62)],[(0,2,65),(2,2,62)],[(0,4,60)],[(0,3,62),(3,1,60)],[(0,4,57)],[(0,2,63),(2,2,67)],[(0,4,65)],[(0,2,64),(2,2,61)]][j]: n('tbn',t+x*q,l*q*.95,p-12,.75);n('horn',t+x*q,l*q*.95,p,.8)
        if part==2 and j>3:
            for p in c: n('choir',t,bar,p,.5)
    if k==3: # six eighths to the bar
        C=[(38,[57,62,65]),(34,[58,62,65]),(43,[58,62,67]),(45,[57,61,64]),(40,[55,58,64]),(43,[58,62,67]),(45,[57,61,64]),(38,[57,62,65])];r,c=C[j];full=part in(1,3)
        for i,v in [(0,1),(3,.62),(5,.45)]: n('taiko',t+i*e,.5,43 if i==0 else 50,v*(.85 if full else .62))
        for i in range(6):
            p=[r+12,c[0],c[1],c[2],c[1],c[0]][i];n('guitar',t+i*e,1.6*e,p,.85 if i==0 else .7 if i==3 else .5);n('cello',t+i*e,e*.5,r+[12,12,24,12,19,12][i]-(12 if r>40 else 0),.72 if i%3==0 else .48)
        n('cb',t,2.8*e,r if r<45 else 33,.75);n('cb',t+3*e,2.6*e,r if r<45 else 33,.55)
        if full:
            for p in c: n('low',t,bar*1.01,p,.42)
            n('timp',t,.6,r,.6)
        M=[[(0,2.4,65),(2.5,.5,67),(3,1.5,69),(4.5,1.5,74)],[(0,4,70),(4,2,65)],[(0,2.4,67),(2.5,.5,69),(3,1.5,70),(4.5,1.5,67)],[(0,5.4,69)],[(0,2.4,67),(2.5,.5,65),(3,1.5,64),(4.5,1.5,67)],[(0,3,70),(3,1.5,69),(4.5,1.5,67)],[(0,3,69),(3,1.5,67),(4.5,1.5,64)],[(0,5.4,62)]][j]
        if part: 
            for x,l,p in M:
                if part==1: n('cello',t+x*e,l*e*.98,p-12,.85)
                if part==2: n('whistle',t+x*e,l*e*.96,p,.6)
                if part==3: n('vln',t+x*e,l*e*1.,p,.8);n('horn',t+x*e,l*e*.95,p-12,.62)
m=mido.MidiFile(ticks_per_beat=480);tr=mido.MidiTrack();m.tracks.append(tr);Q=[];names=list(I)
chan=lambda i:names.index(i)+(names.index(i)>=9)
for i in names:
    for a,b in ((0,mido.Message('program_change',channel=chan(i),program=I[i][0])),(7,I[i][1]),(10,int(64+60*I[i][2])),(91,40 if i in('taiko','timp','guitar','spic','cb') else 65)): Q.append((0,0,b if a==0 else mido.Message('control_change',channel=chan(i),control=a,value=b)))
for lap in (0,L): # twice round, so that the second lap begins in the echo of the first
    for i,t,d,p,v in ev: Q+=[(t+lap,2,mido.Message('note_on',channel=chan(i),note=p,velocity=int(min(127,22+v*105)))),(t+lap+d,1,mido.Message('note_off',channel=chan(i),note=p))]
Q.sort(key=lambda x:(x[0],x[1]));l=0
for t,_,g in Q: a=int(t*960);g.time=a-l;l=a;tr.append(g)
tr.append(mido.MetaMessage('end_of_track',time=2000));m.save(out+'.mid');subprocess.run(['fluidsynth','-ni','-g','0.4','-r',str(SR),'-o','synth.reverb.room-size=0.6','-o','synth.reverb.level=0.55','-F',out+'_raw.wav','/usr/share/sounds/sf2/FluidR3_GM.sf2',out+'.mid'],capture_output=True)
from inst import master
x,_=sf.read(out+'_raw.wav');y=master(x.T,.13);x=y[:,int(L*SR):int(2*L*SR)];w=int(.012*SR);f=np.linspace(0,1,w);x=x.copy();x[:,-w:]=x[:,-w:]*(1-f)+y[:,int(L*SR)-w:int(L*SR)]*f;sf.write(out+'.wav',x.T,SR,subtype='PCM_16')
sf.write(out+'_game.wav',y[:,int((L-.2)*SR):int((2*L+.2)*SR)].T,SR,subtype='PCM_16') # with a little before and after, so that the loop can be cut inside the file
g=np.abs(x[:,0]-x[:,-1]).max();print(k,'%.1f s'%(x.shape[1]/SR),'peak %.2f'%np.abs(x).max(),'seam %.3f'%g,' '.join('%.2f'%np.sqrt((x[:,i:i+SR*6]**2).mean()) for i in range(0,x.shape[1]-SR*6,SR*6)))
