in vec3 vP;layout(location=0) out vec4 oC;uniform sampler2D tNo;uniform sampler2D tH;uniform vec4 uW;uniform vec4 uC;
void main(){vec3 V=CAM-vP;float d=length(V);V/=d;vec2 gu=(vP.xz-vec2(-1900.,-1950.))/4096.;bool in_=all(greaterThan(gu,vec2(0)))&&all(lessThan(gu,vec2(1)));
  float bed=in_?texture(tH,gu).r:-7.;float dep=vP.y-bed;if(in_&&dep<-.02)discard;
  vec2 p=vP.xz;float am=uW.w>0.?.35:1.;vec2 n=vec2(0);float t=TIME;
  n+=(texture(tNo,p/23.+t*vec2(.013,.008)).gb-.5)*.55;n+=(texture(tNo,p/7.1-t*vec2(.021,-.017)).gb-.5)*.42;n+=(texture(tNo,p/91.+t*.004).gb-.5)*.6;n+=(texture(tNo,p/2.1+t*vec2(-.05,.03)).gb-.5)*.22;
  n*=am*(.55+WIND.z*.6)/(1.+d*.0025);vec3 N=normalize(vec3(n.x,1.,n.y));
  float fr=.02+.98*pow(1.-max(dot(N,V),0.),5.);vec3 R=reflect(-V,N);R.y=abs(R.y);vec3 re=skyc(R);
  vec3 deep=mix(vec3(.012,.035,.045),uC.rgb,uC.a);vec3 amb=mix(HOR,ZEN,.5);vec3 sc=deep*(amb*2.2+SUNC*max(SUND.y,0.)*1.1);
  vec3 bedc=vec3(.10,.095,.08)*(amb+SUNC*max(SUND.y,0.)*.8);float tr=exp(-max(dep,0.)/max(V.y,.2)*(uC.a>.5?1.6:.42));sc=mix(sc,bedc,tr*.85);
  float gl=pow(max(dot(normalize(V+SUND),N),0.),380.)*F[1].w;vec3 c=mix(sc,re,fr)+SUNC*gl*3.;
  float wv=sin(dep*7.-t*1.3+texture(tNo,p/17.).r*7.);float fo=smoothstep(.55,.0,dep)*(.45+.55*smoothstep(.1,.8,wv))*smoothstep(.3,.62,texture(tNo,p/3.3+t*.01).r+.12);if(uW.w<=0.)c=mix(c,(amb+SUNC*.6)*.75,fo*.8);
  oC=vec4(fog(c,vP),clamp(1.-tr*.55+fr,0.,1.)*smoothstep(-.02,.10,dep));}
