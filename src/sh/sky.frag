in vec2 uv;layout(location=0) out vec4 oC;uniform sampler2D tNo;
float n(vec2 p){return texture(tNo,p/256.).r;}
float cl(vec2 p){float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*n(p*256./8.);p=p*2.07+vec2(.13,.07);a*=.5;}return s;}
void main(){vec3 d=normalize(F[54].xyz+F[52].xyz*(uv.x*2.-1.)+F[53].xyz*(uv.y*2.-1.));vec3 c=skyc(d);float night=F[1].w;
  float dk=F[8].w; // 1 at night
  if(d.y>0.){
    if(dk>.02){vec2 s=d.xz/(d.y+.35)*150.;vec2 i=floor(s);vec2 o=h22(i);float r=length(s-i-o);float b=h12(i+7.);c+=vec3(.8,.9,1.)*step(.965,b)*smoothstep(.12,.0,r)*(.6+.4*sin(TIME*3.+b*900.))*dk*smoothstep(0.,.2,d.y)*.8;
      float au=0.;vec2 q=d.xz/(d.y+.12);float w=q.y*.9+sin(q.x*1.1+TIME*.05)*.5+n(q*18.+TIME*.6)*.6;float cu=exp(-pow(abs(w+1.1),1.5)*4.)+.6*exp(-pow(abs(w+.1),1.5)*7.);cu*=.35+.65*n(vec2(q.x*50.+TIME*2.,3.));au=cu*smoothstep(.02,.35,d.y)*F[55].x;
      c+=vec3(.08,.95,.42)*au*.30*dk+vec3(.45,.1,.6)*au*.10*smoothstep(.35,.8,d.y)*dk;}
    // sun disc and moon
    float sd=dot(d,SUND);c+=SUNC*smoothstep(.99993,.99997,sd)*18.*(1.-CLOUD*.9)*F[1].w;
    vec3 md=normalize(F[56].xyz);float mo=dot(d,md);if(mo>.9996){vec3 mx=normalize(cross(md,vec3(0,1,0)));vec2 mp=vec2(dot(d,mx),dot(d,cross(mx,md)))/.028;float r=length(mp);c+=vec3(.75,.8,.9)*smoothstep(1.,.93,r)*(.6+.5*n(mp*20.+9.))*F[56].w;}
    // two cloud decks projected on planes
    float h=max(d.y,.015);vec2 p=d.xz/(h+.10);float fade=smoothstep(.0,.10,d.y);
    vec2 wo=F[55].yz;float hi=cl(p*vec2(.10,.22)+wo*.35+4.);float ci=smoothstep(.50,.85,hi)*.38*(1.-CLOUD);
    c=mix(c,HOR*1.05+SUNC*.22,ci*fade);
    float co=F[6].w;float b=cl(p*.17+wo);float b2=cl(p*.17+wo+SUND.xz*.045);float cov=mix(.62,.20,co);float de=smoothstep(cov,cov+.26,b);
    float li=clamp((b-b2)*3.2+.45,0.,1.4);vec3 cc=mix(HOR*.62+ZEN*.16,HOR*.9+SUNC*.55,li*(1.-co*.65))*(1.-.34*smoothstep(cov+.05,cov+.6,b)*(.4+co*.6));
    c=mix(c,cc,de*fade*(.92));
    c+=SUNC*pow(max(sd,0.),24.)*(1.-de)*.10*F[1].w;
  }
  oC=vec4(c,1);}
