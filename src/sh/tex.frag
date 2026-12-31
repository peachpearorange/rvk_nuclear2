// Paints every surface texture once at start-up. Tileable: all noise takes a period.
in vec2 uv;layout(location=0) out vec4 oA;layout(location=1) out vec4 oN;uniform int uL;uniform float uPx;
float ph(vec2 p,float P){p=mod(p,P);return h12(p+float(uL)*17.3+.5);}
float pn(vec2 p,float P){vec2 i=floor(p),f=fract(p);f=f*f*f*(f*(f*6.-15.)+10.);return mix(mix(ph(i,P),ph(i+vec2(1,0),P),f.x),mix(ph(i+vec2(0,1),P),ph(i+vec2(1,1),P),f.x),f.y);}
float pf(vec2 u,float P,int o){float a=.5,s=0.,w=0.;for(int i=0;i<o;i++){s+=a*pn(u*P,P);w+=a;P*=2.;a*=.53;}return s/w;}
vec3 wor(vec2 u,float P){vec2 p=u*P,i=floor(p),f=fract(p);float a=9.,b=9.;float id=0.;for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 g=vec2(x,y),c=mod(i+g,P);vec2 o=h22(c+float(uL)*7.1);float d=length(g+o-f);if(d<a){b=a;a=d;id=h12(c+3.7);}else if(d<b)b=d;}return vec3(a,b-a,id);}
float S(float a,float b,float x){return sst(a,b,x);}
float line(float d,float w){return 1.-S(w*.4,w,abs(d));}
// returns rgb (display space, 0.5 grey = neutral), height in m
vec4 M(vec2 u,out float r){r=.85;vec3 c=vec3(.5);float h=.5;float f=pf(u,4.,6),g=pf(u+.37,16.,5),k=pf(u+.71,64.,3);
 if(uL==0){vec3 w=wor(u,46.);float pit=S(.75,.95,pn(u*70.,70.))*S(.4,.7,f);h=.55+f*.18+g*.12+k*.12-pit*.4;c=vec3(.49,.5,.51)*(.72+f*.35+g*.16+k*.14)-pit*.12;float bd=line(fract(u.y*2.+.01)-.5,.008);h-=bd*.22;c*=1.-bd*.3;r=.86;}
 else if(uL==1){float ch=S(.655,.685,f*.62+g*.42);h=.6+g*.1+k*.22-ch*.35;c=vec3(.52)*(.86+g*.18+k*.1);c=mix(c,vec3(.40,.40,.39)*(.8+k*.4),ch);r=.8;}
 else if(uL==2){float s=sin(u.x*6.28318*21.);h=.5+.5*s;float ru=S(.55,.75,f*.7+pn(vec2(u.x*42.,u.y*3.),42.)*.35);float sc=S(.985,1.,cos(u.x*6.28318*7.))*S(.94,1.,cos(u.y*6.28318*2.));c=vec3(.52)*(.8+.16*s+g*.12);c=mix(c,vec3(.36,.22,.15)*(.7+k*.7),ru*.8);c=mix(c,vec3(.2),sc);r=mix(.5,.95,ru);h+=sc*.3;}
 else if(uL==3){vec3 w=wor(u,90.),w2=wor(u+.3,38.);float st=S(.5,.15,w.x);h=.35+st*.4*w.z+k*.25+S(.35,.1,w2.x)*.25;c=vec3(.235,.24,.25)*(.65+f*.4+k*.2)+st*w.z*.10;r=.82;}
 else if(uL==4){float b=0.;for(int i=0;i<3;i++){float fi=float(i);vec2 q=u*mat2(1,0,0,1);b=max(b,pn(vec2(q.x*110.+pn(q*9.+fi,9.)*6.,q.y*34.+fi*7.),1e4*0.+110.)*(.7+.3*pn(q*28.,28.)));}b=mix(b,pf(u,48.,4),.5);h=b;vec3 dry=vec3(.47,.43,.28),gr=vec3(.29,.34,.17),mo=vec3(.36,.40,.22);c=mix(gr,dry,S(.35,.7,f))*(.45+b*1.05);c=mix(c,mo*(.5+b),S(.55,.75,pf(u+.2,8.,4)));r=.95;}
 else if(uL==5){vec3 w=wor(u,34.);float p=S(.36,.2,w.x)*S(.6,.7,w.z);h=.35+f*.3+g*.25+k*.2+p*.45;c=vec3(.36,.32,.27)*(.55+f*.45+g*.3+k*.2);c=mix(c,vec3(.45,.45,.46)*(.7+w.z*.4),p);r=.95;}
 else if(uL==6){vec3 w=wor(u,22.),w2=wor(u+.4,48.);float a=S(.62,.05,w.x),b=S(.6,.1,w2.x)*.55;h=max(a*(.6+w.z*.5),b);float id=a*(.6+w.z*.5)>b?w.z:w2.z;c=mix(vec3(.30,.31,.33),vec3(.50,.49,.48),id)*(.35+h*.85)*(.85+k*.3);r=.9;}
 else if(uL==7){float n=8.;float pl=floor(u.x*n);float fx=fract(u.x*n);float o=h12(vec2(pl,3.));float gr=pn(vec2(u.x*150.+pn(vec2(u.x*16.,u.y*3.+o*3.),16.)*7.,floor(o*9.)+u.y*5.),150.);float gr2=pn(vec2(u.x*340.,u.y*18.),340.);float en=line(fract(u.y+o)-.5,.003);float gp=S(.0,.035,fx)*S(1.,.965,fx)*(1.-en);h=(.55+gr*.25+gr2*.15)*gp;c=vec3(.47,.39,.31)*(.55+gr*.45+gr2*.2+o*.22)*mix(.2,1.,gp);c=mix(c,vec3(.42,.42,.41)*(.6+gr*.6),S(.5,.8,f)*.6);float na=S(.012,.006,length(vec2(fx-.5,(fract(u.y*2.+o)-.5)*n*.5)));c=mix(c,vec3(.13,.10,.09),na);r=.82;}
 else if(uL==8){float p=S(.45,.62,f*.6+g*.45);h=.5+g*.3+k*.25-p*.2;c=mix(vec3(.42,.27,.18),vec3(.27,.17,.13),p)*(.6+g*.5+k*.35);c=mix(c,vec3(.56,.36,.2),S(.62,.8,k)*.5);r=.92;}
 else if(uL==9){float sc=S(.66,.7,g*.55+f*.5);float sr=0.;for(int i=0;i<4;i++){float a=float(i)*.8+.3;vec2 q=u*24.;float l=pn(vec2(floor(u.x*24.)*0.+q.x*.9+float(i)*5.,q.y*9.),216.);sr=max(sr,S(.95,.99,l));}h=.55+k*.05-sc*.18;c=vec3(.5)*(.9+k*.12+f*.12);c=mix(c,vec3(.35,.22,.16)*(.6+k*.7),sc);c+=sr*.03;r=mix(.42,.9,sc)+k*.08;}
 else if(uL==10){vec2 q=u*vec2(4.,12.);q.x+=.5*mod(floor(q.y),2.);vec2 fr=fract(q);float mo=S(.0,.03,fr.x)*S(1.,.97,fr.x)*S(.0,.09,fr.y)*S(1.,.91,fr.y);float id=h12(mod(floor(q),vec2(4.,12.)));h=mo*(.6+g*.2+k*.2)+(1.-mo)*(.2+k*.1);c=mix(vec3(.45,.45,.44)*(.7+k*.4),vec3(.5)*(.65+id*.4+k*.3),mo);r=.9;}
 else if(uL==11){float t=pn(u*200.,200.);h=.4+t*.5+g*.1;vec2 q=abs(fract(u*4.)-.5);float pa=S(.24,.22,abs(length(q)-.3)*4.)*.5+S(.12,.1,q.x+q.y)*.6;c=vec3(.5)*(.62+t*.4)*(1.-.28*pa)*(.8+f*.35);r=1.;}
 else if(uL==12){vec2 q=u*4.;float ch=mod(floor(q.x)+floor(q.y),2.);vec2 e=abs(fract(q)-.5);float j=S(.497,.488,max(e.x,e.y));h=.6*j+k*.03;c=mix(vec3(.55,.54,.5),vec3(.34,.36,.35),ch)*(.78+f*.3+k*.1)*mix(.4,1.,j);c*=1.-S(.6,.75,g*.6+f*.5)*.35;r=.42+S(.4,.7,f)*.35;}
 else if(uL==13){vec2 q=u*vec2(6.,6.);vec2 e=fract(q)-.5;float an=atan(e.y,e.x),l=length(e);float fl=S(.25,.22,l/(.45+.55*sqrt(abs(cos(an*2.5)))))*(.6+.4*S(.04,.16,l))-.9*S(.055,.04,l)+.8*S(.018,.010,abs(e.x+.05*sin(q.y*6.28318)))*S(.27,.30,l);float st=S(.96,1.,cos(u.x*6.28318*12.));float pe=S(.62,.65,f*.6+g*.45);h=.6-pe*.25+k*.05;c=vec3(.52)*(.88+k*.08)*(1.-fl*.22)*(1.-st*.15);c=mix(c,vec3(.44,.42,.38)*(.8+k*.3),pe);r=.85;}
 else if(uL==14){float a=sin(u.x*6.28318*64.),b=sin(u.y*6.28318*64.);float t=.5+.25*(a*sign(b)+b*sign(a))*.8;h=t*.7+g*.3;c=vec3(.5)*(.62+t*.32+f*.16+k*.12);r=.95;}
 else if(uL==15){vec3 w=wor(u,42.);float cr=S(.0,.12,w.y);h=.3+cr*.5+g*.2;c=vec3(.5)*(.62+cr*.25+f*.25);c=mix(c,c*1.35,S(.6,.8,g));r=.52+f*.2;}
 else if(uL==16){vec3 w=wor(u+f*.05,6.);float hol=S(.28,.1,wor(u,44.).x)*S(.45,.6,f);h=w.y*.25+f*.45+g*.25+k*.15-hol*.3;c=vec3(.33,.335,.35)*(.45+h*.9)-hol*.05;float li=S(.62,.7,pf(u+.5,12.,4));c=mix(c,vec3(.52,.53,.47)*(.7+k*.4),li*.65);r=.9;}
 else if(uL==17){float a=pn(vec2(u.x*22.+pn(u*5.,5.)*5.,u.y*5.),22.),b=pn(vec2(u.x*60.,u.y*14.),60.);h=a*.65+b*.35;c=vec3(.40,.36,.32)*(.35+h*.95);c=mix(c,vec3(.5,.52,.46),S(.6,.75,f)*.4);r=.95;}
 else if(uL==18){h=.5+g*.12+k*.05;c=vec3(.5)*(.85+g*.2+f*.12);c*=1.-S(.62,.78,f)*vec3(.12,.2,.32);r=.9;}
 else if(uL==19){h=.5+k*.05;c=vec3(.5)*(.93+f*.1);c*=1.-S(.6,.8,g)*.2;r=.45+g*.2;}
 else if(uL==20){vec3 w=wor(u,120.),w2=wor(u+.2,90.);h=.6-S(.3,.05,w.x)*.12+S(0.,.2,w2.y)*.09+g*.15;c=vec3(.5)*(.9+f*.14+k*.05);c.gb*=1.-S(.5,.75,g)*.07;r=.55;}
 else if(uL==21){vec3 w=wor(u+f*.1,9.);h=.4+w.y*.4+g*.3;c=vec3(.52,.2,.17)*(.5+f*.5+g*.4);c=mix(c,vec3(.62,.5,.36),S(.6,.75,pf(u+.1,9.,4)));r=.35;}
 else if(uL==22){vec3 w=wor(u+f*.02,7.),w2=wor(u+.3,19.),w3=wor(u+.6,52.);float a=S(.0,.16,w.y)*(.55+w.z*.5),b=S(0.,.2,w2.y)*(.3+w2.z*.45),d=S(0.,.25,w3.y)*(.25+w3.z*.3);h=max(max(a*S(.45,.55,w.z),b*S(.35,.45,w2.z)),d);float id=h==d?w3.z:h==b?w2.z:w.z;c=mix(vec3(.36,.355,.35),vec3(.56,.555,.54),id)*(.32+h*.9)*(.85+k*.3);if(id>.86)c*=vec3(1.05,.72,.6);r=.93;}
 else if(uL==23){vec3 w=wor(u,16.),w2=wor(u+.5,40.);float a=S(.5,.2,w.x),b=S(.5,.2,w2.x);h=.25+f*.35+a*.35*w.z+b*.2+k*.1;c=vec3(.50,.49,.47)*(.5+f*.4+k*.2);c=mix(c,vec3(.42,.44,.47)*(.6+w.z*.6),a*.7);r=.95;}
 else if(uL==24){vec2 q=u*8.;vec2 e=abs(fract(q)-.5);float j=S(.48,.455,max(e.x,e.y));float id=h12(mod(floor(q),8.));float br=S(.93,.95,id);h=j*.6*(1.-br*.7);c=mix(vec3(.36,.35,.33),vec3(.56)*(.92+id*.1),j);c=mix(c,vec3(.45,.43,.4)*(.7+k*.5),br*j);c*=1.-S(.55,.8,f)*.3;r=mix(.9,.22,j);}
 else if(uL==25){float a=pn(vec2(u.x*80.+pn(u*7.,7.)*9.,u.y*20.),80.),b=pn(vec2(u.x*190.+pn(u*9.+3.,9.)*8.,u.y*40.),190.);h=a*.5+b*.5;c=vec3(.5)*(.42+a*.5+b*.35)*(.85+f*.3);r=.95;}
 else if(uL==26){vec3 w=wor(u,12.);h=.4+S(0.,.3,w.y)*.4+k*.15;c=vec3(.5)*(.55+w.z*.3+S(0.,.25,w.y)*.3+f*.2);r=.38+k*.2;}
 else if(uL==27){float bl=S(.55,.6,pf(u,5.,3));h=.5+k*.25+bl*.15+line(fract(u.y*2.5)-.5,.012)*.3;c=vec3(.27,.275,.285)*(.75+f*.35+k*.35);r=.88-bl*.2;}
 else if(uL==31){h=.4+f*.3+g*.3;c=vec3(.30,.28,.26)*(.5+f*.6+g*.4);r=.9;}
 return vec4(c,h);}
float leafa(vec2 u,vec2 c,float a,float l,float w,out float d){vec2 p=u-c;p=mat2(cos(a),-sin(a),sin(a),cos(a))*p;float t=p.x/l;d=abs(p.y);if(t<0.||t>1.)return 0.;float wd=w*sin(3.1416*pow(t,.75))*(1.+.12*sin(t*60.));return S(wd,wd*.8,abs(p.y));}
void main(){float r;
 if(uL==28||uL==30||uL==29){vec3 c=vec3(.3,.36,.16);float a=0.;float h=.5;
  if(uL==28){for(int i=0;i<46;i++){vec2 q=h22(vec2(i,3.3));float an=q.x*6.283;vec2 ce=vec2(.5)+(h22(vec2(i,9.1))-.5)*.74;float d;float l=leafa(uv,ce,an,.12+.07*q.y,.036,d);if(l>.3){a=l;float v=.55+.6*h12(vec2(i,1.));c=mix(vec3(.30,.38,.15),vec3(.46,.45,.17),h12(vec2(i,5.))*.6)*v*(1.-.35*S(.006,.0,d));h=v;}}
   for(int i=0;i<6;i++){vec2 q=h22(vec2(i,7.7));vec2 d2=normalize(q-.5);vec2 p=uv-.5;float l=dot(p,d2);float ds=abs(dot(p,vec2(-d2.y,d2.x)));if(l>0.&&l<.42&&ds<.006*(1.-l)&&a<.3){a=1.;c=vec3(.24,.19,.15);}}}
  else if(uL==30){for(int i=0;i<7;i++){float fi=float(i);vec2 b=vec2(.5,.02+fi*.02);float an=(fi-3.)*.3;vec2 d2=vec2(sin(an),cos(an));vec2 p=uv-b;float l=dot(p,d2),s=dot(p,vec2(d2.y,-d2.x));float L=.92-abs(fi-3.)*.09;if(l>0.&&l<L){float w=.085*S(L,L*.55,l)*S(0.,.12,l);float ne=S(.35,.6,pn(vec2(l*95.-abs(s)*70.,fi*9.+sign(s)*3.),1000.));if(abs(s)<w&&ne>.3||abs(s)<.005){a=1.;c=vec3(.17,.26,.15)*(.6+.8*ne)*(.8+.5*l);if(abs(s)<.005)c=vec3(.25,.19,.14);h=ne;}}}}
  else{for(int i=0;i<64;i++){vec2 q=h22(vec2(i,2.3));float x0=.06+.88*q.x,le=.45+.53*q.y,be=(h12(vec2(i,8.))-.5)*.42;float t=(1.-uv.y)/le;if(t>1.)continue;float x=x0+be*t*t;float w=.0085*(1.-t*t*.9);float d=abs(uv.x-x);if(d<w){a=1.;float s=h12(vec2(i,4.));c=mix(vec3(.36,.38,.18),vec3(.62,.55,.34),s)*(.38+.75*t);h=t;}if(i<9&&t>.78&&d<w*3.2*S(1.,.85,t)){a=1.;c=vec3(.50,.40,.28)*(.8+.4*h12(vec2(uv.y*90.,i)));}}}
  oA=vec4(c,a);oN=vec4(.5,.5,h,1.);return;}
 vec4 a=M(uv,r);float e=uPx,q;float hx=M(uv+vec2(e,0),q).a,hy=M(uv+vec2(0,e),q).a,hX=M(uv-vec2(e*3.,0),q).a,hY=M(uv-vec2(0,e*3.),q).a;
 float am=uL==2?.05:uL==3?.55:uL==19||uL==9?.5:uL==20?.4:uL==1?.6:1.;vec2 n=vec2(a.a-hx,a.a-hy)/e*.0062*am+vec2(hX-a.a,hY-a.a)/e*.0012*am;if(uL==2)n=vec2(-cos(uv.x*6.28318*21.)*.75,0)+vec2(a.a-hx,a.a-hy)*.1;
 n=clamp(n,-1.,1.);float cav=clamp(1.-(max(hx,max(hy,max(hX,hY)))-a.a)*1.4,.35,1.);
 oA=vec4(clamp(a.rgb,0.,1.),clamp(r,.05,1.));oN=vec4(n*.5+.5,clamp(a.a,0.,1.),cav);}
