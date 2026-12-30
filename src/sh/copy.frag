in vec2 uv;layout(location=0) out vec4 oC;uniform sampler2D tI;uniform vec4 uD;
void main(){vec3 c=texture(tI,uv).rgb;if(uD.x>.5){ // screen with scanlines and curved glow
  vec2 q=uv-.5;float s=.86+.14*sin(uv.y*uD.y*3.14159);c*=s*(1.-dot(q,q)*.7);c+=vec3(.010,.022,.014);}oC=vec4(c,1);}
