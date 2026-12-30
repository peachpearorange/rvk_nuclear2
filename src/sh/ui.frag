in vec2 vU;in vec4 vC;in vec4 vK;in vec2 vS;layout(location=0) out vec4 oC;uniform sampler2D tT;uniform sampler2D tX;uniform vec4 uS;
void main(){int k=int(vK.x+.5);vec4 c=vC;if(k==1)c.a*=smoothstep(.06,.62,texture(tT,vU).r);else if(k==2){float r=length(vU);float e=fwidth(r);c.a*=smoothstep(1.,1.-e*1.5,r)*(vK.y>0.?smoothstep(vK.y/255.-e*1.5,vK.y/255.,r):1.);}else if(k==3)c=vec4(texture(tX,vU).rgb,1.)*c;else if(k==4){vec2 q=abs(vU)-1.;c.a*=1.;}
 oC=vec4(c.rgb*c.a,c.a);}
