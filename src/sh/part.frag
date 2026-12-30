in vec2 vU;in vec4 vC;in vec3 vP;flat in vec4 vK;layout(location=0) out vec4 oC;uniform sampler2D tNo;
void main(){int k=int(vK.x+.5);float r=length(vU);vec4 c=vC;vec3 lit=mix(HOR,ZEN,.4)*.9+SUNC*.35+F[8].rgb;
 if(k==0){float n=texture(tNo,vU*.16+vK.w).r;float a=smoothstep(1.,.1,r+(n-.5)*.9);c.a*=a;c.rgb*=lit;}            // smoke, dust
 else if(k==1){c.rgb*=(exp(-r*r*5.)+.25*exp(-r*r*40.))*c.a*smoothstep(1.,.6,r);c.a=0.;}                              // glow
 else if(k==2){float n=texture(tNo,vU*.22+vec2(vK.w,vK.w*1.7-TIME*.0)).r;float a=smoothstep(.95,.2,r+(n-.5)*1.3);c.rgb=mix(vec3(2.2,.5,.08),vec3(6.,3.6,1.2),a)*c.rgb*a;c.a*=0.;} // fire
 else if(k==3){float a=smoothstep(1.,.75,abs(vU.x));c.rgb*=a*c.a;c.a=0.;}                                            // tracer, beam
 else if(k==4){float n=texture(tNo,vU*.09+vK.w).r+texture(tNo,vU*.3+vK.w).r*.5;float a=smoothstep(.52,.44,r*.62+(n-.72)*.8);if(a<.02)discard;c.a*=a;c.rgb*=lit*(.6+n*.5);} // splat on surface
 else if(k==5){float a=smoothstep(.42,.3,r);float cr=smoothstep(.16,.02,abs(texture(tNo,vec2(atan(vU.y,vU.x)*.35+vK.w,r*.05)).r-.5))*smoothstep(1.,.3,r);float rim=smoothstep(.85,.4,r);c=vec4(mix(vec3(.30)*lit,vec3(.012),a),max(max(a,cr*.55),rim*.35)*c.a);} // bullet hole
 else if(k==6){c.rgb*=lit*.9;c.a*=smoothstep(1.,.3,abs(vU.x))*smoothstep(1.,.7,abs(vU.y));}                          // rain
 else if(k==7){c.a*=smoothstep(1.,.35,r);c.rgb*=lit*1.6;}                                                            // snow
 else if(k==8){float a=atan(vU.y,vU.x);float s=pow(abs(cos(a*2.5+vK.w)),9.)*.8+.25;float f=smoothstep(s,s*.15,r);c.rgb*=(f*1.0+exp(-r*r*18.)*2.5)*c.a;c.a=0.;} // muzzle star
 else if(k==9){float a=smoothstep(1.,.0,r);c=vec4(0,0,0,a*a*c.a);}                                                   // contact shadow
 float l=length(vP-CAM);if(c.a>0.)c.rgb=mix(fog(c.rgb,vP),c.rgb,.3);oC=vec4(c.rgb*(c.a>0.?c.a:1.),c.a);}
