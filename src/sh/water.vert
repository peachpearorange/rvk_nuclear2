layout(location=0) in vec3 aP;uniform vec4 uW;out vec3 vP;
void main(){vec3 p=aP;if(uW.w>0.)p=vec3(uW.x+aP.x*uW.w,uW.y+aP.y*uW.w,uW.z+aP.z*uW.w);else{p.xz+=floor(CAM.xz/8.)*8.;p.y=uW.y;float d=length(p.xz-CAM.xz);p.y+=(sin(p.x*.21+TIME*.9)+sin(p.z*.27+p.x*.11-TIME*1.1))*.10*(1.-sst(150.,500.,d));}vP=p;gl_Position=VP*vec4(p,1);}
