in vec3 vP;in vec3 vN;in vec4 vC;in vec2 vUV;flat in int vM;in vec3 vL;in vec4 vX;
layout(location=0) out vec4 oC;
uniform sampler2DArray tA;uniform sampler2DArray tN;uniform sampler2DArrayShadow tS;uniform sampler2D tG;uniform sampler2D tC;uniform sampler2D tT;uniform sampler2D tH;uniform sampler2D tHR;uniform sampler2D tHE;uniform sampler2D tHA;uniform sampler2D tScr;
uniform vec4 uO; // x: opacity mode, y: outline/hit glow, z: hologram, w: head texture present
const float SC[32]=float[32](2.,2.,1.6,2.5,1.6,1.6,1.8,1.6,1.2,1.2,1.,.8,1.2,1.2,.35,.4,2.4,1.,1.,1.,.3,.6,2.2,1.,1.,.4,.4,2.5,1.,1.,1.,2.);
float vx(vec2 p){return vn(p);}
uniform sampler2D tVn; // random dots: smooth noise for one look-up instead of four hashes
float vt(vec2 p){vec2 i=floor(p),f=p-i;f=f*f*(3.-2.*f);return textureLod(tVn,(i+f+.5)/256.,0.).r;}
float ft(vec2 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*vt(p);p=mat2(1.6,1.2,-1.2,1.6)*p;a*=.5;}return s;}
#define vn vt
#define fbm ft
float shc(vec3 p,vec3 n,float ndl,int c){
  float tx=c==0?.012:c==1?.05:.22;vec3 q=p+n*tx*(2.2-1.2*ndl);int k=12+c*4;vec4 s=mat4(F[k],F[k+1],F[k+2],F[k+3])*vec4(q,1);vec3 u=s.xyz*.5+.5;u.z-=.00004;
  float r=(c==0?1.5:1.1)/float(textureSize(tS,0).x),o=0.;
  o+=texture(tS,vec4(u.xy+vec2(1,.4)*r,c,u.z));o+=texture(tS,vec4(u.xy+vec2(-.4,1)*r,c,u.z));o+=texture(tS,vec4(u.xy+vec2(-1,-.4)*r,c,u.z));o+=texture(tS,vec4(u.xy+vec2(.4,-1)*r,c,u.z));return o*.25;}
float shad(vec3 p,vec3 n,float ndl){ // three maps, each melting into the next
  float d=length(p-CAM);vec3 e=F[11].xyz;int c=d<e.x?0:d<e.y?1:d<e.z?2:3;if(c==3)return 1.;
  float o=shc(p,n,ndl,c),w=c==2?0.:sst(e[c]*.8,e[c]*.99,d);if(w>0.)o=mix(o,shc(p,n,ndl,c+1),w);return c==2?mix(o,1.,sst(.8,1.,d/e.z)):o;}
vec3 ggx(vec3 N,vec3 V,vec3 L,float r,vec3 f0){vec3 H=normalize(V+L);float a=r*r,nh=max(dot(N,H),0.),nl=max(dot(N,L),0.),nv=max(dot(N,V),.05),vh=max(dot(V,H),0.);float d=nh*nh*(a*a-1.)+1.;float D=a*a/(3.14159*d*d);float k=a*.5+.06;float G=1./((nl*(1.-k)+k)*(nv*(1.-k)+k)*4.);return (f0+(1.-f0)*pow(1.-vh,5.))*D*G*nl;}
void main(){
  vec3 V=CAM-vP;float dist=length(V);V/=max(dist,1e-4);vec3 N=normalize(vN);if(!gl_FrontFacing&&vM!=28)N=-N;
  vec3 alb=vC.rgb*vC.rgb;float rough=.8,ao=1.,metal=0.,sky=max(vC.a,0.),alpha=1.,sss=0.,micro=1.;vec3 emi=vec3(0);int m=vM;
  vec3 dpx=dFdx(vP),dpy=dFdy(vP);
#ifdef TERRAIN
  vec2 uw=vP.xz;vec2 gu=uw-MAPO;vec2 jit=(vec2(vn(uw*1.7),vn(uw*1.7+31.))-.5)*1.6+(vec2(vn(uw*7.),vn(uw*7.+3.))-.5)*.7;
  bool wide=uO.x>.5;vec4 g=wide?texture(tC,gu/MAPS):texture(tG,gu/2048.);vec4 gj=wide?texelFetch(tC,clamp(ivec2(gu/4.+jit),ivec2(0),ivec2(MAPS/4.)-1),0):texelFetch(tG,ivec2(gu+jit)&2047,0);
  if(g.a>.93)discard;
  vec3 gn=cross(dpx,dpy);if(dot(gn,CAM-vP)*sign(gn.y)<0.)discard; // the ground is never seen from below, as in a cellar
  float road=(g.r-.5)*16.,path=(g.g-.5)*16.;int cls=int(gj.b*255.+.5);float rub=clamp(g.a*1.25,0.,1.);
  float n1=vn(uw*.13),n2=vn(uw*.9),n3=vn(uw*4.);
  int la=4,lb=5;float w=sst(.62,.9,n1*.6+n2*.5);vec3 ta=vec3(.70,.76,.66),tb=vec3(.66,.66,.67);
  if(cls==4||cls==13||cls==16){la=3;lb=6;w=sst(.62,.8,n2*.7+n1*.4);ta=vec3(1.05);}
  else if(cls==15){la=0;lb=5;w=sst(.62,.86,n2*.45+n1*.35+n3*.3);ta=vec3(.50,.505,.52);}
  else if(cls==9){la=16;lb=4;w=sst(.5,.7,n1);ta=vec3(1);}
  else if(cls==12){la=5;lb=6;w=n2*.5;ta=vec3(1.2,1.15,1.02);}
  else if(cls==14||cls==3){la=6;lb=5;}
  else if(cls==5||cls==6||cls==11){la=5;lb=4;w=sst(.3,.6,n2*.6+n1*.4);ta=vec3(.8,.82,.7);}
  else if(cls==7){la=5;lb=6;w=.5*n2;ta=vec3(.5,.52,.48);}
  else if(cls==17){la=5;lb=26;w=sst(.55,.75,n1*.5+n2*.5);ta=vec3(.55,.52,.5);tb=vec3(.4);} // scorched
  bool slab=vn(uw*.0055)<.56,walk=path<.12&&road>0.&&road<2.6; // the old quarters lay slabs, the newer ones pour a strip
  if(path<.12){la=0;lb=5;w=sst(.7,.84,n2*.6+n3*.25+n1*.25);ta=slab?vec3(.50,.505,.50):vec3(.54,.54,.53);if(!walk){la=3;ta=vec3(1.02);}}
  if(road<0.){la=3;lb=6;w=sst(.86,.96,n2*.5+n1*.4+n3*.1);ta=vec3(.945,.94,.915);tb=vec3(.7);}
  if(rub>.12){float k=sst(.12,.5,rub+n3*.25-.1);if(k>w||k>.5){lb=22;w=k;tb=vec3(1);}}
  float sa=la==3?1.15:SC[la];vec2 ua=uw/sa,ub=uw/SC[lb];vec4 A=texture(tA,vec3(ua,la)),A2=texture(tA,vec3(ub,lb));if(la==3||la==4)A.rgb*=textureLod(tA,vec3(ua,la),11.).rgb/max(textureLod(tA,vec3(ua,la),6.).rgb,.05);vec4 nA=texture(tN,vec3(ua,la)),nB=texture(tN,vec3(ub,lb));
  w=clamp((w-.5)*2.+(nB.b-nA.b)*1.2+.5,0.,1.);
  vec3 col=mix(A.rgb*A.rgb*ta*ta,A2.rgb*A2.rgb*tb*tb,w);rough=mix(A.a,A2.a,w);vec4 nt=mix(nA,nB,w);
  // paving slabs, kerb shade, road wear, tyre-dark lanes, cracks
  if(walk&&w<.6){vec2 z=slab?vec2(.6,.4):vec2(3.1);vec2 s=uw/z;if(slab)s.x+=.5*floor(mod(s.y,2.));vec2 f=(.5-abs(fract(s)-.5))*z;float j=sst(.006,.02+dist*.0015,min(f.x,f.y));col*=mix(mix(.55,1.,sst(10.,50.,dist)*.6),1.,j)*(slab?.84+.32*h12(floor(s)):.9+.2*h12(floor(s)));
    float k=sst(.2,.17,road);col=mix(col,vec3(.115,.115,.112)*(.8+.4*n3),k);col*=mix(.55,1.,sst(.0,.05,abs(road-.2)));}
  if(road<0.){col*=.82+.3*vn(uw*.37);float cr=abs(vn(uw*.55)-.5)+abs(vn(uw*2.1)-.5)*.35;col*=mix(mix(.42,1.,sst(.4,.6,vn(uw*.045+3.))),1.,sst(.0,.03,cr));col*=mix(.66,1.,sst(0.,.35,-road));
    float d=-road,z=vn(uw*.028+7.);vec2 e=vec2(d-1.05,d-1.95);float tr=step(0.,-e.x*e.y)*step(.52,z);col*=mix(1.,.70,tr); // a trench dug for pipes and closed again
    col*=mix(.6,1.,max(sst(.0,.05,min(abs(e.x),abs(e.y))),1.-step(.52,z)));
    vec2 q=mat2(.94,.34,-.34,.94)*uw/vec2(6.7,9.3),c=floor(q);float id=h12(c+.5);vec2 sz=vec2(.08+.14*fract(id*7.),.05+.16*fract(id*13.)),b=abs(q-c-.5)-sz;float in_=max(b.x,b.y);if(id<.2){col*=mix(1.,id<.14?.72:1.18,step(in_,0.));col*=mix(.55,1.,sst(0.,.008,abs(in_)));}
    vec2 m0=uw/14.3,mc=floor(m0);float mr=length((m0-mc-.25-.5*h22(mc+3.))*14.3);if(d>.7){col=mix(col,vec3(.035,.032,.03)*(1.+.5*step(.5,fract(mr*14.))),step(mr,.31));col*=mix(.5,1.,sst(0.,.03,abs(mr-.33)));}}
  if(la==4)col=mix(vec3(dot(col,vec3(.3,.6,.1))),col,mix(.62,.5,w))*vec3(.86,.93,.95);
  if(la!=3&&la!=0)col*=.75+.5*vn(uw*.05);
  if(cls==17&&road>0.)col=mix(vec3(dot(col,vec3(.3,.6,.1))),col,.38)*(.34+.75*vn(uw*.021)*vn(uw*.09+9.)+.28*n2);
  alb=col*2.4;ao=nt.a;vec2 nn=(nt.rg*2.-1.)*(1.-sst(60.,300.,dist)*.6);N=normalize(N+vec3(nn.x,0,nn.y)*1.1);
  if(vP.y<1.1){float k=sst(1.1,.35,vP.y+n2*.4);alb*=mix(1.,.42,k);rough=mix(rough,.35,k);}
  {vec3 L=SUND;float h0=nt.b;vec2 o=L.xz/max(L.y,.25)*.022;float h1=texture(tN,vec3((uw+o)/(w>.5?SC[lb]:sa),w>.5?lb:la)).b;micro=1.-clamp((h1-h0-.06)*3.,0.,.75)*(1.-sst(12.,40.,dist));}
#else
  bool peb=m==33;if(peb)m=1;
  if(m<32){
    vec2 uv=vUV/SC[m];vec4 A=texture(tA,vec3(uv,m)),nt=texture(tN,vec3(uv,m));
    if(m>=28&&m<=30){alpha=A.a;alb=mix(alb,vec3(dot(alb,vec3(.3,.59,.11)))*vec3(.98,1.02,.90),m==29?.42:.22);rough=.75;sss=.6;if(alpha<.42)discard;}else rough=A.a;
    if(peb){vec2 q=vUV/.21;vec4 P=texture(tA,vec3(q,6));P.rgb*=.40/max(textureLod(tA,vec3(q,6),5.).rgb,.05);nt=texture(tN,vec3(q,6));A.rgb=mix(vec3(.50),P.rgb*1.3,.5);rough=.9;}
    alb*=A.rgb*A.rgb*4.;if(m<2||m==27)alb*=.80;if(m==7)alb=mix(vec3(dot(alb,vec3(.3,.6,.1))),alb,.62);ao=nt.a;metal=m==9?.35:m==8?.12:0.;
    // tangent frame from derivatives
    vec2 d1=dFdx(vUV),d2=dFdy(vUV);vec3 q1=cross(dpy,N),q2=cross(N,dpx);vec3 T=q1*d1.x+q2*d2.x,Bt=q1*d1.y+q2*d2.y;float iv=inversesqrt(max(max(dot(T,T),dot(Bt,Bt)),1e-20));mat3 TB=mat3(T*iv,Bt*iv,N);
    vec2 nn=(nt.rg*2.-1.);vec3 Ng=N;N=normalize(TB*vec3(nn*1.15,1.));
    vec3 Lt=SUND*TB;if(Lt.z>.05&&dist<30.&&m<28){float h1=texture(tN,vec3(uv+Lt.xy/max(Lt.z,.3)*.014/SC[m],m)).b;micro=1.-clamp((h1-nt.b-.05)*3.2,0.,.8)*(1.-sst(10.,30.,dist));}
    if(m==0||m==1||m==2||m==10||m==27||m==23||m==24){ // weather stains, streaks and hairline cracks on built things
      vec2 s=abs(Ng.y)>.7?vP.xz:vec2(dot(vP,normalize(cross(vec3(0,1,0),Ng)+1e-5)),vP.y);float st=fbm(s*.35),dr=vn(vec2(s.x*3.1,s.y*.22))*vn(vec2(s.x*.7,s.y*.6));
      float wz=.45+.9*vn(vP.xz*.021+11.);alb*=mix(1.,.66,sst(.47,.82,st)*.55*wz);alb*=mix(1.,.72,sst(.36,.72,dr)*(1.-abs(Ng.y))*wz);
      if(m<2&&!peb){float k=sst(.56,.72,vn(s*.21+5.))*wz;if(k>0.&&dist<60.){float c=abs(vx(s*.6+fbm(s*1.3)*1.6)-.5);alb*=mix(1.,mix(.4,1.,sst(.0,.010+dist*.0004,c)),k*sst(60.,40.,dist));}}
      float moss=sst(.55,.8,fbm(s*.8+7.))*sst(.2,.9,Ng.y)*sst(.55,.9,sky);alb=mix(alb,vec3(.055,.065,.03),moss*.8);
    }
  }else if(m==40){emi=alb*vX.x*24.;alb*=.1;rough=.3;}
  else if(m==41||m==50){float a=texture(tT,vUV).r;if(a<.35)discard;if(m==50)emi=alb*5.;rough=.6;alpha=1.;}
  else if(m==42){vec3 s=texture(tScr,vUV).rgb;emi=pow(s,vec3(1.75))*1.7;alb=vec3(.01);rough=.15;micro=0.;}
  else if(m==43){rough=.06;alb*=.3;alpha=.32;metal=0.;}
  else if(m==47){metal=1.;rough=.28;}
  else if(m==49){rough=.55;}
  else if(m==51){rough=.4;sss=.3;ao=.3;sky*=.55;}
  else if(m==44&&uO.w>.5){vec4 A=texture(tH,vUV),R=texture(tHR,vUV);alb=A.rgb*A.rgb*vec3(.80,.82,.84);rough=clamp(A.a,.2,1.);ao=R.b;sss=R.a;
    vec4 po=texture(tN,vec3(vUV*22.,20));vec2 d1=dFdx(vUV),d2=dFdy(vUV);vec3 q1=cross(dpy,N),q2=cross(N,dpx);vec3 T=q1*d1.x+q2*d2.x,Bt=q1*d1.y+q2*d2.y;float iv=inversesqrt(max(max(dot(T,T),dot(Bt,Bt)),1e-20));
    vec2 k=(R.rg*2.-1.)*1.1+(po.rg*2.-1.)*.28*(1.-sst(1.5,5.,dist));N=normalize(N-T*iv*k.x-Bt*iv*k.y);}
  else if(m==46){vec4 A=texture(tHE,vUV);alb=A.rgb*A.rgb;rough=.07;sss=.2;}
  else if(m==45){vec4 A=texture(tHA,vUV);alpha=A.a;if(alpha<.3)discard;alb*=A.rgb*A.rgb*1.35;float su=vUV.x*620.+sin(vUV.y*9.)*2.,sf=fract(su);su=floor(su);float st=mix(fract(sin(su*12.9898)*43758.5),fract(sin((su+1.)*12.9898)*43758.5),sf*sf*(3.-2.*sf));st=mix(st,.5,sst(.35,1.4,fwidth(vUV.x)*620.));alb*=.62+.76*st;alb/=1.+alb*.5;rough=.42;sss=.2;}
  if(uO.x>.5&&m!=43)alpha=uO.x>1.5?.55:alpha;
#endif
  if(m==29)N=normalize(N*.35+vec3(0,1,0)); // blades catch light like the ground they stand on
  // wetness and snow settle from above on whatever sees the sky
  float open=sst(.55,.95,sky);float wt=WET*open*(.5+.5*max(N.y,0.));alb*=1.-.45*wt;rough=mix(rough,.18,wt*.75);
  float sn=SNOW*open*sst(.35,.8,N.y+vn(vP.xz*2.)*.35-.1);if(m<32){alb=mix(alb,vec3(.82,.86,.92),sn);rough=mix(rough,.7,sn);}
  vec3 f0=mix(vec3(.04),alb,metal);vec3 dif=alb*(1.-metal);
  float vis=sky*mix(sky,1.,.35);float ndl=dot(N,SUND);vec3 L=SUND;
  vec3 amb=mix(GND,mix(HOR,ZEN,.45),N.y*.5+.5)*vis;
  amb+=F[8].rgb*(.6+.4*N.y); // light that leaks into rooms
  vec3 c=dif*amb*ao;
  float sh=(ndl>0.||sss>0.)&&sky>.02?shad(vP,normalize(vN)*(gl_FrontFacing||m==28?1.:-1.),max(ndl,0.)):0.;
  if(sss>0.){vec3 wr=vec3(.42,.16,.08)*sss;vec3 dd=clamp((ndl+wr)/(1.+wr),0.,1.);c+=dif*SUNC*dd*sh*micro;if(m>=28&&m<=30)c+=dif*SUNC*vec3(.72,.86,.42)*pow(max(dot(-V,L),0.),3.)*.8*sh;}
  else c+=dif*SUNC*max(ndl,0.)*sh*micro;
  if(sh>.004&&ndl>0.)c+=ggx(N,V,L,rough,f0)*SUNC*sh*micro;
  vec3 R=reflect(-V,N);float fr=pow(1.-max(dot(N,V),0.),5.);vec3 rf=f0+(max(vec3(1.-rough),f0)-f0)*fr;
  c+=rf*mix(skyc(R),amb,rough)*vis*ao*(1.-rough*.6);
  if(metal>.5)c+=rf*F[8].rgb;
  for(int i=0;i<12;i++){vec4 p=F[24+i*2];if(p.w<=0.)break;vec3 l=p.xyz-vP;float d2=dot(l,l);if(d2>p.w*p.w)continue;float d=sqrt(d2);l/=d;float at=1.-d2/(p.w*p.w);at*=at/(.35+d2);vec3 lc=F[25+i*2].rgb*at;float nl=dot(N,l);nl=sss>0.?clamp((nl+.25)/1.25,0.,1.):max(nl,0.);c+=(dif*nl+(m==42?vec3(0):ggx(N,V,l,rough,f0)))*lc;}
  if(F[9].w>0.&&m!=42){vec3 l=F[9].xyz-vP;float d2=dot(l,l);float d=sqrt(d2);l/=d;float ca=dot(-l,F[10].xyz);float sp=sst(.90,.985,ca)*(.72+.28*sst(.93,.99,ca))+.05*sst(.6,.95,ca);sp*=F[9].w*2.6/(1.+d2*.028);vec3 lc=vec3(1.,.93,.80)*sp;float nl=max(dot(N,l),0.);c+=(dif*nl+ggx(N,V,l,rough,f0)*.7)*lc*mix(ao,1.,.3);}
#ifdef SKIN
  if(uO.y>1.5){ // those who shine, from pale and starved (bl 0) to swollen (bl 1): light through thin skin with the veins dark against it; then burnt skin lit from the chest; then bright sacs on dark skin
    float e=uO.y-2.,bl=floor(e/10.)*.1,k=e-bl*100.;bool sk=m==20||m==44||m==51;vec3 q=vL*11.+.35*vec3(vn(vL.yz*19.),vn(vL.xz*17.+4.),vn(vL.xy*19.+8.));
    if(sk){float a=vn(q.xy+q.zz*.8),b=vn(q.zy*.9+q.xx*.7+9.),a2=vn(q.xz*2.3+q.yy*1.7+3.),ve=max(1.-sst(.0,.07,abs(a-b)),.7*(1.-sst(.0,.06,abs(a2-.5)))),pa=sst(.30,.75,vn(vL.xy*9.+vL.zz*7.)*.6+vn(vL.yz*23.+5.)*.4);
      float lu=dot(vC.rgb,vec3(.3333)),co=m==44?.75:exp(-pow(length((vL-vec3(0.,1.27,.04))*vec3(1.1,1.5,1.)),2.)*9.),f4=sst(.10,.45,bl)*(1.-sst(.60,.95,bl)),hi=sst(.55,.95,bl);bool sac=m==20&&vC.b<.25&&vC.r>.8;float fb=vn(vec2(vL.x*95.+vL.z*70.,vL.y*mix(19.,70.,sst(.5,.9,bl))))*.6+vn(vL.xy*64.+vL.zz*57.)*.4,cr=sst(.25,.62,fb);float lc=dot(c,vec3(.3,.55,.15));c=mix(c,lc*vec3(1.06,1.,.80),.8)*(.40+.85*cr);pa*=.45+.75*cr;
      vec3 g0=vec3(.56,.66,.20)*(.30+.55*pa)*(1.-.88*ve)*(.55+.6*co),g1=vec3(.14,1.,.20)*(pa*pa*pa*(.15+2.6*co)+.03)*(1.-.5*ve),g2=vec3(.05,.34,.24)*(.25+.5*pa)+vec3(.75,1.,.10)*sst(.62,.85,pa)*(.25+.6*co);
      vec3 g=mix(mix(g0,g1,f4),g2,hi)*sst(.04,.5,lu);c*=mix(mix(vec3(.95,.92,.62)*(1.-.62*ve),vec3(.22,.21,.14),f4),vec3(.10,.23,.21),hi)*sst(.0,.35,lu);
      if(sac){float r=pow(max(dot(N,V),0.),1.6),sp=vn(vL.xy*130.+vL.zz*90.);c*=.30;g=mix(vec3(.10,.42,.05),vec3(.95,1.,.30)*1.7,r)*(.55+.6*sp)*(.5+.8*vn(vL.xy*16.+vL.zz*13.));}emi+=g*k*1.15;}
    else if(m==46){c*=.5;emi+=vec3(.75,1.,.25)*k*mix(.10,2.2,sst(.15,.5,bl));}}
#endif
  c+=emi;
  if(uO.y>0.&&uO.y<1.5)c=mix(c,vec3(.35,1.,.5)*(.25+pow(1.-abs(dot(N,V)),2.)*1.2),uO.y*.55);
  if(uO.z>0.){float ln=.75+.25*sin(gl_FragCoord.y*1.6+TIME*3.);float f=pow(1.-abs(dot(N,V)),1.6);c=vec3(.12,1.,.42)*(.18+f*1.5+dot(alb,vec3(.35)))*ln*1.6;if(uO.z>1.5){float y=vP.y;float sl=1.-N.y;bool ter=uO.z<2.5;vec3 gn=normalize(vN);sl=1.-gn.y;float fy=y/4.,ct=1.-sst(0.,1.4,abs(fract(fy)-.5)/max(fwidth(fy),.004));vec2 gr=abs(fract(vP.xz/256.)-.5)/max(fwidth(vP.xz/256.),vec2(1e-4));float gl=1.-sst(0.,1.2,min(gr.x,gr.y));vec4 mg=texture(tC,(vP.xz-MAPO)/MAPS);float mr=ter?1.-sst(-.3,.5,(mg.r-.5)*16.):0.;c=ter?vec3(.03,.42,.17)*(.05+ct*.35+sl*1.2+gl*.18+mr*.75):vec3(.10,.95,.42)*(.10+.62*max(dot(gn,normalize(vec3(.6,.5,.5))),0.)+.16*gn.y);if(ter&&y<.25)c=vec3(.02,.16,.13)*(.35+.3*step(.92,fract(vP.z/24.)));oC=vec4(c,1.);return;}oC=vec4(c,.8);return;}
#ifndef NOFOG
  c=fog(c,vP);
#endif
#ifdef MSAA_A2C
  if(m>=28&&m<=30||m==45)alpha=clamp((alpha-.42)/max(fwidth(alpha),.02)+.5,.15,1.);
#endif
  if(F[10].w>1.5)c=vec3(sh)*vec3(1,.9,.8)+.02;
  oC=vec4(c,m==43?mix(.25,.9,fr):alpha);
}
