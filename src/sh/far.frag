in vec3 vP;in vec2 vG;layout(location=0) out vec4 oC;uniform sampler2D tE;uniform sampler2D tNo;uniform vec4 uE;
float H(vec2 p){return texture(tE,(p-uE.xy)/uE.zw).r;}
void main(){vec2 p=vG;float e=22.;float nn=texture(tNo,p/900.).r,n2=texture(tNo,p/3600.).r,n3=texture(tNo,p/260.).r;
  float hc=H(p),hx=H(p+vec2(e,0)),hz=H(p+vec2(0,e)),hX=H(p-vec2(e,0)),hZ=H(p-vec2(0,e));vec3 N=normalize(vec3(hX-hx,2.*e,hZ-hz));
  float curv=(hx+hz+hX+hZ)*.25-hc; // positive in gullies
  float slope=1.-N.y;vec2 fall=normalize(N.xz+1e-4);float gul=texture(tNo,vec2(dot(p,vec2(-fall.y,fall.x))/420.,dot(p,fall)/5200.)).r;float g2=texture(tNo,vec2(dot(p,vec2(-fall.y,fall.x))/150.,dot(p,fall)/2600.)).r;
  float st=smoothstep(.06,.25,slope);N=normalize(N+vec3(-fall.y,0,fall.x)*((gul-.5)*.9+(g2-.5)*.6)*st+vec3(nn-.5,0,n3-.5)*.12);
  float y=vP.y;vec3 grass=vec3(.115,.125,.062),heath=vec3(.13,.115,.085),rock=vec3(.115,.115,.125),scree=vec3(.17,.16,.155);
  vec3 c=mix(grass,heath,smoothstep(.3,.7,n2));c=mix(c,scree,smoothstep(150.,420.,y+n2*160.));
  float band=.5+.5*sin(y*.105+n2*3.+nn);c=mix(c,rock*(.7+.5*band),smoothstep(.16,.34,slope+(nn-.5)*.15));
  float line=mix(560.,40.,F[57].x);float sn=smoothstep(-90.,190.,y-line+curv*26.+(gul-.5)*-240.*st+(nn-.5)*160.)*smoothstep(.52,.22,slope);sn=max(sn,smoothstep(1.,4.,curv+(.5-gul)*3.)*smoothstep(line-280.,line+120.,y)*.95);
  c=mix(c,vec3(.80,.85,.93),clamp(sn,0.,1.));
  if(y<2.5)c=mix(vec3(.05,.055,.055),c,smoothstep(.3,2.5,y));
  float nd=max(dot(N,SUND),0.);float cs=mix(1.,.35+.65*smoothstep(.35,.62,texture(tNo,p/9000.+F[55].yz*.6).r),1.-abs(CLOUD*2.-1.));
  vec3 a=mix(GND,mix(HOR,ZEN,.45),N.y*.5+.5);vec3 L=c*(SUNC*nd*cs+a*(1.-clamp(curv*.06,0.,.45)));
  oC=vec4(fog(L,vP),1);}
