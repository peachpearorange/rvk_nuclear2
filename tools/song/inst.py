"""Instruments built from how the real ones work. Everything at 44.1 kHz; each function gives one note as mono samples."""
import numpy as np
from scipy.signal import lfilter, butter, sosfilt, fftconvolve
SR=44100
hz=lambda p:440*2**((p-69)/12)
def res(x,f,q,g=1.):  # one resonance
    w=2*np.pi*f/SR;r=np.exp(-w/(2*q));return lfilter([g*(1-r*r),0,-g*(1-r*r)],[1,-2*r*np.cos(w),r*r],x)
def lp(x,f,n=2): return sosfilt(butter(n,min(f,SR*.45),'low',fs=SR,output='sos'),x)
def hp(x,f,n=2): return sosfilt(butter(n,f,'high',fs=SR,output='sos'),x)
_r=np.random.default_rng(3)
# guitar body: the air in the box, the top plate, then many small modes that die at once
def _body():
    n=int(.25*SR);t=np.arange(n)/SR;h=np.zeros(n);h[0]=.55
    for f,q,g in [(101,14,.055),(196,18,.07),(235,20,.03),(385,24,.035),(520,22,.022),(690,25,.018),(930,28,.014),(1230,30,.012)]: h+=g*np.exp(-np.pi*f/q*t)*np.sin(2*np.pi*f*t)
    for f in _r.uniform(1300,6000,60): h+=.0035*np.exp(-np.pi*f/30*t)*np.sin(2*np.pi*f*t+_r.uniform(0,6))
    return h
BODY=_body();_c={}
def guitar(p,d,v,rr=0):
    k=(round(p),round(v*6),rr%4)
    if k not in _c:
        r=np.random.default_rng(hash(k)%2**32);f=hz(p);L=int(SR*min(5.5,2.2+300/f));out=np.zeros(L)
        for det,dec,mix in [(1.,1.,.62),(1.0006,.55,.38)]:  # the string swings in two planes, one dies sooner
            bright=(.10+.22*(1-v))*min(1,(f/220)**.3);N=SR/(f*det)-bright  # delay, less the filter's own
            n=int(N);fr=N-n;t60=(11*dec)*(110/f)**.62;g=10**(-3/(f*t60))
            e=r.uniform(-1,1,n+2);e=lp(np.concatenate([e,np.zeros(8)]),(500+2900*v+f*2.2)*(.85+.3*r.random()),1)[:n+2]
            pos=max(1,int(N*(.16+.05*r.random())));x=np.zeros(L);x[:len(e)]+=e;x[pos:pos+len(e)]-=e*.9  # where the finger plucks
            a=np.zeros(n+3);a[0]=1;w=np.convolve([1-bright,bright],[1-fr,fr]);a[n:n+3]-=g*w
            out+=mix*lfilter([1],a,x)
        nail=hp(r.normal(size=300)*np.exp(-np.arange(300)/50),1800,1)*.05*v;out[:300]+=nail
        out=fftconvolve(out,BODY)[:L];out/=np.abs(out).max()+1e-9;_c[k]=out
    y=_c[k].copy();n=int((d+.9)*SR);y=y[:n];e=np.ones(len(y));a=int(d*SR)
    if a<len(y): e[a:]=np.exp(-np.arange(len(y)-a)/SR*7)
    return y*e*v
def _saw(ph,dt):  # without the edges that make a digital buzz
    p=ph%1;y=2*p-1;m=p<dt;t=p[m]/dt[m];y[m]-=t+t-t*t-1;m=p>1-dt;t=(p[m]-1)/dt[m];y[m]-=t*t+t+t+1;return y
def _slow(r,n,f): # wandering between -1 and 1
    k=int(n/SR*f)+3;return np.interp(np.arange(n),np.linspace(0,n,k),r.normal(size=k)*.6)
VLN=[(280,9,.9),(460,10,1.),(560,11,.8),(860,8,.5),(1200,6,.5),(2400,3.2,1.1),(3300,5,.45)]
VC=[(104,8,.8),(185,9,1.),(235,10,.8),(440,8,.7),(650,7,.5),(1100,5,.45),(2000,3,.6)]
def bowed(p,d,v,players=8,modes=None,r=_r,short=False,solo=False):
    """a section: every player has their own pitch, vibrato, bow and place"""
    modes=modes or (VLN if p>54 else VC);rel=.12 if short else .45;n=int((d+rel)*SR);t=np.arange(n)/SR;L=np.zeros(n);R=np.zeros(n);f=hz(p)
    for i in range(players):
        late=abs(r.normal())*(.006 if short else .022)*(0 if solo else 1);rate=r.uniform(5.1,6.1);dep=r.uniform(.0035,.0062)*(1.25 if solo else 1);on=np.clip((t-.18-r.random()*.15)/.5,0,1)
        vib=np.sin(2*np.pi*(rate*t+r.random())+.6*_slow(r,n,2))*dep*on if not short else 0
        cents=(0 if solo else r.normal()*4)+_slow(r,n,3)*3-18*np.exp(-t*28)*r.random();fr=f*2**(cents/1200)*(1+vib);dt=np.clip(fr/SR,1e-5,.4);ph=np.cumsum(dt)+r.random()
        att=(.018 if short else (.07 if solo else .16)*r.uniform(.8,1.3)*(1.3-v*.6));e=np.clip((t-late)/att,0,1)**1.4;e*=np.where(t>d,np.exp(-(t-d)*(30 if short else 9)),1)
        if short: e*=.25+.75*np.exp(-t*7)
        press=e*(1+.13*_slow(r,n,4)+(0 if short else .10*np.sin(2*np.pi*rate*t)*on))
        noise=r.normal(size=n)*(.035+.30*np.exp(-np.maximum(t-late,0)*(45 if short else 30)))
        x=(_saw(ph,dt)+lp(noise,5200,1))*press;x=lp(x,1500+4800*v+f*1.5,1)
        pan=.5 if solo else (i+.5)/players;L+=x*np.cos(pan*np.pi/2);R+=x*np.sin(pan*np.pi/2)
    o=[]
    for c in (L,R):
        y=c*.16
        for a,q,g in modes: y=y+res(c,a*(1+.0*a),q,g*.42)
        y=hp(y,f*.7,1);y=lp(y,3600 if p>54 else 2600,1);o.append(y)
    o=np.array(o)/(players**.5);return o*v*.33
def whistle(p,d,v,r=_r,slide=None):
    """a low wooden flute: breath first, then the tone; vibrato that grows; the ends of phrases fall away"""
    n=int((d+.25)*SR);t=np.arange(n)/SR;f=hz(p);on=np.clip((t-.35)/.7,0,1);vb=np.sin(2*np.pi*(4.9*t+.15*_slow(r,n,2)));cents=vb*9*on+_slow(r,n,4)*3-35*np.exp(-t*38)
    if slide: cents=cents+(slide-p)*100*np.exp(-t*55)
    ph=np.cumsum(f*2**(cents/1200)/SR)*2*np.pi;e=np.clip(t/.055,0,1)**.8*np.where(t>d,np.exp(-(t-d)*22),1)*(1-.12*np.exp(-t*9))*(1+.10*vb*on+.05*_slow(r,n,6));b=e*v
    x=np.sin(ph)+(.22+.25*v)*b*np.sin(2*ph+.3)+.34*b*np.sin(3*ph+1)+.05*b*b*np.sin(4*ph)+.03*b*b*np.sin(5*ph)
    nz=r.normal(size=n);br=res(nz,f*1.0,9,.9)+res(nz,f*2,8,.45)+hp(lp(nz,6500,1),2200,1)*.10;x=x*e+br*(e*.20+.55*np.exp(-t*34)*np.clip(t/.008,0,1)*np.clip(1-t/.2,0,1))
    return lp(x,7500,1)*v*.34
def horn(p,d,v,r=_r):
    n=int((d+.3)*SR);t=np.arange(n)/SR;f=hz(p);e=np.clip(t/(.085-.03*v),0,1)**1.5*np.where(t>d,np.exp(-(t-d)*14),1)*(.82+.18*np.exp(-t*3))*(1+.04*_slow(r,n,4));cents=_slow(r,n,3)*4-30*np.exp(-t*40);ph=np.cumsum(f*2**(cents/1200)/SR)*2*np.pi;x=np.zeros(n);b=e*v
    for h in range(1,15):
        if h*f>9000:break
        x+=np.sin(h*ph+h*h*.1)*np.exp(-(h-1)*(.62-.42*b))*(.75 if h==1 else 1)*(1/(1+(h*f/1400)**2)**.3)  # the louder, the brighter
    return (x+lp(r.normal(size=n),1500,1)*.03)*e*v*.17
def bass(p,d,v,r=_r,rr=0): # a double bass, plucked with the flesh of the finger
    y=guitar(p,d,min(v,.45),rr);return lp(y,300,1)*2.6*v/max(min(v,.45),.01)*.5
def skin(f,v,dec,r=_r,slap=.5): # drum head: the modes of a round skin, dropping a little in pitch
    n=int(SR*min(3.,7/dec));t=np.arange(n)/SR;x=np.zeros(n);bend=1+.05*np.exp(-t*25)*v
    for m,a,k in [(1,1,1),(1.5,.7,1.1),(1.98,.55,1.25),(2.44,.35,1.5),(2.9,.2,1.8),(1.35,.25,3)]: x+=a*np.exp(-t*dec*k)*np.sin(2*np.pi*np.cumsum(f*m*bend)/SR+r.random())
    return (x*.5+lp(r.normal(size=n),900+3500*v,1)*np.exp(-t*70)*slap*1.6)*v*.5
def room(x,t60=1.7,wet=.2,seed=5,pre=.018):
    """a hall: single echoes off the walls, then a tail whose treble dies first"""
    r=np.random.default_rng(seed);n=int(SR*t60*1.2);t=np.arange(n)/SR;out=[]
    for c in range(2):
        h=np.zeros(n)
        for lo,hi,k in [(60,300,1.1),(300,1200,1.),(1200,3500,.72),(3500,9000,.42)]: h+=sosfilt(butter(2,[lo,hi],'band',fs=SR,output='sos'),r.normal(size=n))*np.exp(-6.9*t/(t60*k))*(1.1-.2*k)
        h*=np.clip(t/.03,0,1);h*=.09
        for _ in range(14): i=int(SR*r.uniform(.007,.075));h[i]+=r.choice([-1,1])*.55*np.exp(-i/SR*22)
        h=np.concatenate([np.zeros(int(pre*SR)),h]);h/=np.sqrt((h**2).sum());out.append(fftconvolve(x[c]*.75+x[1-c]*.25,h))
    w=np.array(out);o=np.zeros_like(w);o[:,:x.shape[1]]=x;return o+w*wet
def master(x,rms=.115):
    e=np.sqrt(lfilter([1-np.exp(-1/(.15*SR))],[1,-np.exp(-1/(.15*SR))],(x**2).mean(0))+1e-9);th=np.percentile(e,70);g=np.where(e>th,(e/th)**-.35,1.);x=x*g
    a=np.abs(x).max(0);loud=np.sqrt((x[:,e>np.percentile(e,20)[()]]**2).mean());x=x*(rms/loud);return np.tanh(x*.95)/.95 if np.abs(x).max()>.9 else x
