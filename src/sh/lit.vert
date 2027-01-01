layout(location=0) in vec3 aP;layout(location=1) in vec4 aN;layout(location=2) in vec4 aC;layout(location=3) in vec2 aUV;layout(location=4) in vec4 aB;
layout(location=5) in vec4 i0;layout(location=6) in vec4 i1;layout(location=7) in vec4 i2;layout(location=8) in vec4 iT;
out vec3 vP;out vec3 vN;out vec4 vC;out vec2 vUV;flat out int vM;out vec3 vL;out vec4 vX;
#ifdef SKIN
uniform vec4 B[108];uniform vec4 HD[4];
#endif
#ifdef DEPTHONLY
uniform mat4 uSh;
#endif
void main(){
  int m=int(aC.a*255.+.5);vec3 p=aP,n=aN.xyz;vX=aB;
#ifdef SKIN
  if(m>=44&&m<=46||m==51){ // head: rig weights in aB, then rides on the head bone
    float jaw=HD[0].x,blink=HD[0].y,smile=HD[0].z;vec3 jp=HD[1].xyz;
    if(m!=46){float a=.255*jaw*aB.x,c=cos(a),n1=sin(a);vec3 q=p-jp;
      p.y+=(c-1.)*q.y-n1*q.z+blink*(.003*aB.z-.012*aB.y)+.0065*smile*aB.w;p.z+=n1*q.y+(c-1.)*q.z+blink*(.0058-.0019*blink)*aB.y-.003*smile*aB.w;p.x+=.004*smile*aB.w*clamp(p.x*110.,-1.,1.);if(m==51){p.z-=.009*jaw*aB.x;p.y+=.003*jaw*aB.x;} // the lower teeth stay behind the lip
      float an=HD[1].w;if(an>.01){ // anger: brows down and together, lower lids up, the upper lip lifted off the teeth
        vec3 e=p.x>0.?HD[2].xyz:HD[3].xyz;float sg=sign(e.x);vec2 k=vec2(p.x*sg-abs(e.x),p.y-e.y);
        if(p.z>e.z-.03){float inn=clamp((.012-k.x)/.030,0.,1.);inn*=inn*(3.-2.*inn);vec2 d=(k-vec2(-.004,.026))/vec2(.024,.013);float b=exp(-dot(d,d))*an;p.y-=b*(.0008+.0088*inn);p.x-=sg*b*.0022*inn*clamp(p.x*sg*90.,0.,1.);p.z+=b*.0022*inn;
          vec2 l=vec2(p.x/.020,(p.y-(e.y-.062))/.009);float u=exp(-dot(l,l))*an*(1.-aB.x);p.y+=u*.0035;p.z+=u*.001;}}
    }else{ // eyeballs turn about their centres
      vec3 e=p.x>0.?HD[2].xyz:HD[3].xyz;vec2 g=vec2(HD[2].w,HD[3].w);vec3 q=p-e;float cy=cos(g.x),sy=sin(g.x),cx=cos(g.y),sx=sin(g.y);
      q=vec3(q.x,cx*q.y-sx*q.z,sx*q.y+cx*q.z);q=vec3(cy*q.x+sy*q.z,q.y,-sy*q.x+cy*q.z);p=e+q;vec3 k=n;k=vec3(k.x,cx*k.y-sx*k.z,sx*k.y+cx*k.z);n=vec3(cy*k.x+sy*k.z,k.y,-sy*k.x+cy*k.z);
    }
    int h=int(HD[0].w)*3;vec4 q=vec4(p,1);p=vec3(dot(B[h],q),dot(B[h+1],q),dot(B[h+2],q));n=vec3(dot(B[h].xyz,n),dot(B[h+1].xyz,n),dot(B[h+2].xyz,n));
  }else{ ivec4 b=ivec4(aB*255.+.5);int a=b.x*3,c=b.y*3;float w=aB.z;vec4 q=vec4(p,1);
    vec4 r0=mix(B[a],B[c],w),r1=mix(B[a+1],B[c+1],w),r2=mix(B[a+2],B[c+2],w);p=vec3(dot(r0,q),dot(r1,q),dot(r2,q));n=vec3(dot(r0.xyz,n),dot(r1.xyz,n),dot(r2.xyz,n));}
#endif
  vL=p;
#ifdef SKIN
  vL=aP;
#endif
  vec4 q=vec4(p,1);vec3 w=vec3(dot(i0,q),dot(i1,q),dot(i2,q));vec3 nn=vec3(dot(i0.xyz,n),dot(i1.xyz,n),dot(i2.xyz,n));
  if(m==28||m==29||m==30){float k=m==29?aB.x*.35:aB.x*.5;float g=sin(TIME*1.7+w.x*.35+w.z*.21)*.5+sin(TIME*3.9+w.x*1.3+w.z*.9)*.25;w.xz+=WIND.xy*k*(.35+WIND.z*(.6+g));w.y-=k*WIND.z*.12;
    if(m!=29)w+=vec3(sin(TIME*6.+aB.y*40.),cos(TIME*5.+aB.y*50.),0)*.012*WIND.z;}
#ifndef SKIN
  if(m==14&&aB.x>.1){float g=sin(TIME*2.1+w.x*.9+w.z*1.3)*.5+.5;w.xz+=WIND.xy*aB.x*(.12+g*.5)*(.2+WIND.z);}
#endif
  vP=w+F[58].xyz;vN=normalize(nn);vC=vec4(aC.rgb*iT.rgb*2.,aN.w*iT.w);vM=m;vUV=aUV/((m>=41&&m!=47&&m!=49&&m!=43)?32767.:128.);
#ifdef DEPTHONLY
  gl_Position=uSh*vec4(w,1);gl_Position.z=max(gl_Position.z,-gl_Position.w); // what stands between the sun and the slab still casts
#else
  gl_Position=VP*vec4(w,1);
#endif
}
