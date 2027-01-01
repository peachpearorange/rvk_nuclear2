in vec2 uv;layout(location=0) out vec4 oC;uniform sampler2D tC;uniform sampler2D tAO;uniform sampler2D tB;uniform vec4 uA;uniform vec4 uB;uniform vec4 uC2;
// uA: exposure, blur, hurt, fade ; uB: rad noise, desaturate, vignette, drunk ; uC2: tint
vec3 tm(vec3 x){x*=.92;return clamp((x*(2.35*x+.05))/(x*(2.25*x+.62)+.14),0.,1.);}
void main(){vec2 u=uv;if(uB.w>0.)u+=vec2(sin(TIME*1.3+uv.y*5.),cos(TIME*1.1+uv.x*4.))*.006*uB.w;vec3 c;vec2 px=1./vec2(textureSize(tC,0));
  if(uA.y>0.){c=vec3(0);float w=0.;for(int i=0;i<24;i++){float a=float(i)*2.4,r=sqrt(float(i)/24.);c+=texture(tC,u+vec2(cos(a),sin(a)*1.6)*r*uA.y*.022).rgb;w++;}c/=w;}
  else{float ca=uB.w*.004+uA.z*.002;c=texture(tC,u).rgb;if(ca>0.){c.r=texture(tC,u+(u-.5)*ca).r;c.b=texture(tC,u-(u-.5)*ca).b;}
    vec3 s=texture(tC,u+vec2(px.x,0)).rgb+texture(tC,u-vec2(px.x,0)).rgb+texture(tC,u+vec2(0,px.y)).rgb+texture(tC,u-vec2(0,px.y)).rgb;vec3 lo=min(c,s*.25),hi=max(c,s*.25);c=clamp(c+(c-s*.25)*.10,lo*.8,hi*1.25);}
  c*=mix(1.,texture(tAO,u).r,.88);vec3 b=texture(tB,u).rgb;c=mix(c,b,.055)+b*.02;c*=uA.x;c=tm(c);
  c=pow(c,vec3(1./2.2));float l=dot(c,vec3(.3,.59,.11));c=max(mix(vec3(l),c,1.07),0.);c=mix(c,vec3(l),uB.y);c=mix(c,c*c*(3.-2.*c),.10);c*=uC2.rgb;
  vec2 q=uv-.5;c*=1.-dot(q,q)*(.42+uB.z);c=mix(c,vec3(.32,.02,.01)*(.4+l),uA.z*.75*sst(.28,.74,length(q)));
  // so little noise that one only misses the bands in the sky
  float g=h12(gl_FragCoord.xy+fract(TIME*7.)*91.);c+=(g-.5)*(.004+uB.x*.25);if(uB.x>.0)c+=step(1.-uB.x*.004,h12(floor(gl_FragCoord.xy*.5)+fract(TIME*5.)*77.))*.45;
  c*=1.-uA.w;if(F[10].w>.5)c=F[10].w>1.5?texture(tC,u).rgb:vec3(texture(tAO,u).r);oC=vec4(c,1);}
