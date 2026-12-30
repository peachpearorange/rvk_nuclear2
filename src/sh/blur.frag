in vec2 uv;layout(location=0) out vec4 oC;uniform sampler2D tI;uniform int uMode;uniform vec4 uD;
void main(){vec2 px=1./vec2(textureSize(tI,0));
 if(uMode==0){vec4 c=texture(tI,uv);float s=c.r,w=1.;for(int i=-2;i<=2;i++)for(int j=-2;j<=2;j++){vec2 a=texture(tI,uv+vec2(i,j)*px).rg;float k=smoothstep(.02,.0,abs(a.g-c.g)/(c.g+.002)*.08);s+=a.r*k;w+=k;}oC=vec4(s/w,c.g,0,1);}
 else if(uMode==1){vec3 c=vec3(0);for(int i=0;i<4;i++){vec2 o=vec2(i&1,i>>1)*2.-1.;vec3 s=texture(tI,uv+o*px).rgb;s=min(s,vec3(30));c+=s/(1.+max(s.r,max(s.g,s.b))*uD.y);}c*=.25;float l=max(c.r,max(c.g,c.b));if(uD.x>0.)c*=smoothstep(uD.x*.5,uD.x*1.5,l);oC=vec4(c,1);}
 else{vec3 c=texture(tI,uv).rgb*4.;for(int i=0;i<4;i++){vec2 o=vec2(i&1,i>>1)*2.-1.;c+=texture(tI,uv+o*px*1.2).rgb*2.;}c+=texture(tI,uv+vec2(2.,0)*px).rgb+texture(tI,uv-vec2(2.,0)*px).rgb+texture(tI,uv+vec2(0,2.)*px).rgb+texture(tI,uv-vec2(0,2.)*px).rgb;oC=vec4(c/16.,1);}}
