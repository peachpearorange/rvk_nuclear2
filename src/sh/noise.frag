in vec2 uv;layout(location=0) out vec4 oC;
float q(vec2 p,float P){p=mod(p,P);return h12(p+.5);}float pn(vec2 p,float P){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(q(i,P),q(i+vec2(1,0),P),f.x),mix(q(i+vec2(0,1),P),q(i+vec2(1,1),P),f.x),f.y);}
float H(vec2 u){float a=.5,s=0.,P=8.;for(int i=0;i<5;i++){s+=a*pn(u*P+float(i)*3.,P);P*=2.;a*=.5;}return s/.97;}
void main(){float e=1./256.;float h=H(uv);oC=vec4(h,.5+(h-H(uv+vec2(e,0)))*6.,.5+(h-H(uv+vec2(0,e)))*6.,1);}
