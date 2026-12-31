in vec2 uv;layout(location=0) out vec4 oC;uniform sampler2D tD;uniform vec4 uT;uniform vec4 uP; // near, far, tan*asp, tan
vec2 sn(vec2 u){vec2 k=vec2(textureSize(tD,0));return (floor(u*k)+.5)/k;} // sample positions sit on texel centres, or rows of false shade appear
float Z(vec2 u){float d=textureLod(tD,u,0.).r*2.-1.;return 2.*uP.x*uP.y/(uP.y+uP.x-d*(uP.y-uP.x));}
vec3 P(vec2 u,float z){return vec3((u*2.-1.)*uP.zw,-1.)*z;}
const int BA[16]=int[16](0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5);
void main(){vec2 px=1./vec2(textureSize(tD,0)),uv=sn(vec2(gl_FragCoord.xy*2.)*px);float z=Z(uv);if(z>120.){oC=vec4(1);return;}vec3 p=P(uv,z);
  vec3 a=P(uv+vec2(px.x,0),Z(uv+vec2(px.x,0)))-p,b=p-P(uv-vec2(px.x,0),Z(uv-vec2(px.x,0)));vec3 dx=abs(a.z)<abs(b.z)?a:b;a=P(uv+vec2(0,px.y),Z(uv+vec2(0,px.y)))-p;b=p-P(uv-vec2(0,px.y),Z(uv-vec2(0,px.y)));vec3 dy=abs(a.z)<abs(b.z)?a:b;vec3 n=normalize(cross(dx,dy));
  float r=clamp(.75/z*.5/uP.w,.004,.14);ivec2 g4=(ivec2(gl_FragCoord.xy)+ivec2(int(uT.x)*5,int(uT.x)*3))&3;float an=float(BA[g4.y*4+g4.x])*.3927,js=(float(BA[(3-g4.x)*4+g4.y])+.5)/16.;float o=0.;
  for(int i=0;i<10;i++){float t=(float(i)+js)/10.;float g=an+float(i)*2.4;vec2 q=uv+vec2(cos(g)*uP.w/uP.z,sin(g))*r*t*t*1.3+vec2(cos(g),sin(g))*px*1.5;q=sn(q);vec3 s=P(q,Z(q))-p;float l2=dot(s,s);o+=max(dot(s,n)-.012*z*.15-.01,0.)/(l2+.02)*sst(1.6,.3,sqrt(l2));}
  float th=0.;for(int i=0;i<4;i++){vec2 e=(i<2?vec2(i*2+2,0):vec2(0,i*2-2))*px;vec2 k=(vec2(Z(sn(uv+e)),Z(sn(uv-e)))-z)/z;th=max(th,sst(.01,.04,min(k.x,k.y)));} // a blade of grass: nothing beside it on either side
  float ao=clamp(1.-o*.27*(1.-.65*th),0.,1.);ao=mix(pow(ao,1.5),1.,sst(80.,120.,z));float zz=z/120.*255.;oC=vec4(ao,floor(zz)/255.,fract(zz),1);}
