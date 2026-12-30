layout(location=0) in vec2 aP;layout(location=1) in vec2 aU;layout(location=2) in vec4 aC;layout(location=3) in vec4 aK;uniform vec4 uS;out vec2 vU;out vec4 vC;out vec4 vK;out vec2 vS;
void main(){vU=aU;vC=aC;vK=aK*255.;vS=aP;gl_Position=vec4(aP/uS.xy*2.-1.,0,1);gl_Position.y*=uS.z;}
