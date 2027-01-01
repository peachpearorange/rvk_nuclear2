in vec2 uv;layout(location=0) out vec4 oC;uniform sampler2D tNo;
float n(vec2 p){return texture(tNo,p/256.).r;}
float cl(vec2 p){float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*n(p*256./8.);p=p*2.07+vec2(.13,.07);a*=.5;}return s;}
void main(){vec3 d=normalize(F[54].xyz+F[52].xyz*(uv.x*2.-1.)+F[53].xyz*(uv.y*2.-1.));vec3 c=skyc(d);
  float dk=F[8].w; // 1 at night
  c*=mix(1.,.55,dk*sst(0.,.3,d.y)); // no lamps are lit in the city
  if(d.y>0.){
    if(dk>.02){vec2 s=d.xz/(d.y+.35)*150.;float hz=dk*sst(0.,.2,d.y);
      float mw=dot(d,normalize(vec3(.62,.30,-.72))),mb=exp(-mw*mw*26.);float mn=cl(s*.05+9.),ml=sst(.42,.62,cl(s*.11+2.)); // the band of the galaxy, with its dark lanes
      c+=vec3(.055,.060,.078)*mb*sst(.30,.62,mn)*(1.-.75*ml*exp(-mw*mw*90.))*hz;
      for(int k=0;k<2;k++){vec2 z=s*(k==0?1.:1.9);vec2 i=floor(z);vec2 o=.15+.7*h22(i+float(k)*31.);float r=length(z-i-o);float b=h12(i+7.+float(k)*13.);float m=k==0?pow(sst(.955,1.,b),3.)*2.6+.35*step(.955,b):.22*step(.90-.10*mb,b);
        c+=mix(vec3(.72,.84,1.),vec3(1.,.86,.70),h12(i+3.)*h12(i+5.))*m*sst(k==0?.13:.17,.0,r)*(k==0?.75+.25*sin(TIME*3.+b*900.):1.)*hz;}
      float au=0.;vec2 q=d.xz/(d.y+.12);float w=q.y*.9+sin(q.x*1.1+TIME*.05)*.5+n(q*18.+TIME*.6)*.6;float cu=exp(-pow(abs(w+1.1),1.5)*4.)+.6*exp(-pow(abs(w+.1),1.5)*7.);cu*=.35+.65*n(vec2(q.x*50.+TIME*2.,3.));au=cu*sst(.02,.35,d.y)*F[55].x;
      c+=vec3(.08,.95,.42)*au*.30*dk+vec3(.45,.1,.6)*au*.10*sst(.35,.8,d.y)*dk;}
    // sun disc and moon
    float sd=dot(d,SUND);c+=SUNC*sst(.99993,.99997,sd)*18.*(1.-CLOUD*.9)*F[1].w;
    vec3 md=normalize(F[56].xyz);float mo=dot(d,md);if(mo>.9996){vec3 mx=normalize(cross(md,vec3(0,1,0)));vec2 mp=vec2(dot(d,mx),dot(d,cross(mx,md)))/.028;float r=length(mp);float disc=sst(1.,.965,r);vec3 mm=vec3(mp,sqrt(max(1.-r*r,0.)));
      vec2 w=mp+.10*vec2(cl(mp*3.+2.),cl(mp*3.+7.))-.05;float sea=0.; // the dark plains, about where they lie
      vec4 pl[7]=vec4[7](vec4(-.38,.42,.34,1.),vec4(.14,.44,.22,1.),vec4(.36,.22,.25,1.),vec4(.66,.28,.13,.9),vec4(-.60,.02,.36,.8),vec4(.56,-.06,.19,.8),vec4(-.24,-.38,.22,.75));
      for(int i=0;i<7;i++)sea=max(sea,pl[i].w*sst(pl[i].z,pl[i].z*.62,length(w-pl[i].xy)));
      float al=mix(.98,.46,sea)*(.80+.42*cl(mp*9.+4.));float ry=length(mp-vec2(-.08,-.70)),ra=atan(mp.y+.70,mp.x+.08);al+=.30*sst(.075,.04,ry)+.16*exp(-ry*2.2)*sst(.55,.75,n(vec2(ra*26.,3.))); // the young crater in the south and its rays
      for(int k=0;k<3;k++){vec2 q=mp*(5.+6.*float(k)),i=floor(q);vec2 o=.25+.5*h22(i+float(k)*9.);float cr=length(q-i-o)/(.10+.22*h12(i+4.));al+=(.14*sst(1.35,1.,cr)*sst(.75,1.,cr)-.16*sst(.95,.5,cr))*step(.45,h12(i+8.))*(1.-sea*.6);}
      float lit=sst(-.06,.50,dot(mm,normalize(vec3(.66,.20,.62))));
      c=mix(c,c*.3+vec3(.86,.88,.90)*al*(.02+lit)*1.05,disc*F[56].w);}
    // two cloud decks projected on planes
    float h=max(d.y,.015);vec2 p=d.xz/(h+.10);float fade=sst(.0,.10,d.y);
    vec2 wo=F[55].yz;float hi=cl(p*vec2(.10,.22)+wo*.35+4.);float ci=sst(.50,.85,hi)*.38*(1.-CLOUD);
    c=mix(c,HOR*1.05+SUNC*.22,ci*fade);
    float co=F[6].w;vec2 wq=p*.27+wo;float fine=cl(wq*4.3+3.)-.48;float b=cl(wq)+fine*.24;float b2=cl(wq+SUND.xz*.045)+fine*.14;float cov=mix(.585,.20,co);float de=sst(cov,cov+mix(.11,.26,sst(.55,.9,co)),b);
    float li=clamp((b-b2)*3.6+.50,0.,1.3);float gr=dot(HOR,vec3(.3,.6,.1));vec3 lo=mix(HOR,vec3(gr)*vec3(.94,1.,1.08),.55);vec3 cc=mix(lo*.60,lo*.78+SUNC*.34,li*(1.-co*.65))*(1.-.42*sst(cov+.04,cov+.34,b)*(.55+co*.45));
    c=mix(c,cc,de*fade*(.92));
    c+=SUNC*pow(max(sd,0.),24.)*(1.-de)*.10*F[1].w;
  }
  oC=vec4(c*(1.+(h12(gl_FragCoord.xy)-.5)*.03),1);}
