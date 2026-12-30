layout(location=0) in vec4 aP;layout(location=1) in vec4 aC;layout(location=2) in vec4 aK;layout(location=3) in vec4 aD;out vec2 vU;out vec4 vC;out vec3 vP;flat out vec4 vK;
void main(){vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1&1)*2.-1.;vec3 r=normalize(F[52].xyz),u=normalize(F[53].xyz);float c=cos(aK.y),s=sin(aK.y);vec2 k=mat2(c,s,-s,c)*q;vec3 p=aP.xyz;
 if(aK.z>0.){vec3 d=aD.xyz;vec3 si=normalize(cross(d,CAM-p));p+=d*(q.y*.5+.5)*aK.z+si*q.x*aP.w;}else if(aD.w>.5){vec3 n=aD.xyz;vec3 a=abs(n.y)>.9?vec3(1,0,0):normalize(cross(vec3(0,1,0),n));vec3 b=cross(n,a);p+=(a*k.x+b*k.y)*aP.w;}else p+=(r*k.x+u*k.y)*aP.w;
 vP=p;vU=q;vC=aC;vK=aK;gl_Position=VP*vec4(p,1);if(aD.w>.5&&aK.z<=0.)gl_Position.z-=.0006*gl_Position.w*min(1.,2./gl_Position.w);}
