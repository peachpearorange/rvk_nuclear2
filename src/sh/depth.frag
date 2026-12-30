in vec3 vP;in vec3 vN;in vec4 vC;in vec2 vUV;flat in int vM;in vec3 vL;in vec4 vX;uniform sampler2DArray tA;uniform sampler2D tHA;
void main(){if(vM>=28&&vM<=30){if(texture(tA,vec3(vUV,vM)).a<.4)discard;}else if(vM==45){if(texture(tHA,vUV).a<.4)discard;}else if(vM==43||vM==41||vM==50)discard;}
