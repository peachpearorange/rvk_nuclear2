layout(location=0) in vec3 aP;layout(location=1) in vec4 aN;layout(location=2) in vec4 aC;layout(location=3) in vec2 aUV;
out vec3 vP;out vec2 vG;void main(){vP=aP;vG=aP.xz;vec4 q=VP*vec4(aP,1);gl_Position=q;}
