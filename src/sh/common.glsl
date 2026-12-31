#version 300 es
#define MAPO vec2(-5228.,-3230.)
#define MAPS vec2(12288.,9216.)
precision highp float; precision highp int; precision highp sampler2D; precision highp sampler2DArray; precision highp sampler2DArrayShadow;
// smoothstep that is also defined when the edges run backwards
float sst(float a,float b,float x){x=clamp((x-a)/(b-a),0.,1.);return x*x*(3.-2.*x);}
vec2 sst(vec2 a,vec2 b,vec2 x){x=clamp((x-a)/(b-a),0.,1.);return x*x*(3.-2.*x);}
vec2 sst(float a,float b,vec2 x){return sst(vec2(a),vec2(b),x);}
vec3 sst(float a,float b,vec3 x){x=clamp((x-a)/(b-a),0.,1.);return x*x*(3.-2.*x);}
uniform vec4 F[84];
#define CAM F[0].xyz
#define TIME F[0].w
#define SUND F[1].xyz
#define SUNC F[2].rgb
#define ZEN F[3].rgb
#define HOR F[4].rgb
#define GND F[5].rgb
#define FOGD F[6].x
#define WET F[6].y
#define SNOW F[6].z
#define CLOUD F[6].w
#define WIND F[7].xyz
#define VP mat4(F[48],F[49],F[50],F[51])
float h12(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec2 h22(vec2 p){vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));q+=dot(q,q.yzx+33.33);return fract((q.xx+q.yz)*q.zy);}
float vn(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h12(i),h12(i+vec2(1,0)),f.x),mix(h12(i+vec2(0,1)),h12(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*vn(p);p=mat2(1.6,1.2,-1.2,1.6)*p;a*=.5;}return s;}
vec3 skyc(vec3 d){ // clear gradient plus sun glow; also used as fog colour and rough reflection
  float y=max(d.y,0.);float s=max(dot(d,SUND),0.);
  vec3 c=mix(HOR,ZEN,1.-exp(-y*4.2));
  c+=SUNC*(.10*pow(s,5.)+.16*pow(s,48.))*(1.-CLOUD*.85)*F[1].w;
  return mix(c,GND,sst(0.,-.25,d.y)*.6);}
vec3 fog(vec3 c,vec3 wp){vec3 v=wp-CAM;float l=length(v);vec3 d=v/max(l,1e-3);
  float k=.012;float a=max(CAM.y,-5.)*k,b=v.y*k;float t=abs(b)<1e-3?1.:(1.-exp(-b))/b;
  float o=FOGD*l*exp(-a)*clamp(t,0.,9.);return mix(skyc(normalize(vec3(d.x,max(d.y,.02),d.z))),c,exp(-o));}
