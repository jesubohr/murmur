#version 330
uniform vec2 size, center;
uniform float diameter, blink, chrome, light, split;
uniform vec3 rot;
out vec4 col;
mat2 spin(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
float blend(float a,float b,float k){
 float h=max(k-abs(a-b),0.)/k;
 return min(a,b)-h*h*.25*k;
}
float body(vec3 p){
 p.x+=split*sin(floor(p.y*5.)*4.);
 vec3 q=p;
 q.x=abs(q.x)-.593;
 q.y+=.093;
 float d=length(q*vec3(1.22,1.,1.14))-.504;
 float m=length(p*vec3(1.28,1.,1.44))-.787;
 d=blend(d,m,.172);
 vec3 v=p-vec3(-.598,-.452,0.);
 float s=clamp(dot(v,vec3(-.272,-.38,0.))/.217,0.,1.);
 v-=vec3(-.272*s+.069*sin(s*3.14159),-.38*s,0.);
 return blend(d,length(v)-mix(.194,.047,s),.112)*.67;
}
float eyes(vec3 p){
 p.x-=split*-sin(floor(p.y*5.)*4.);
 p.y-=.014+.195*p.x;
 p.x-=.255*p.y;
 p.x=abs(p.x)-.151;
 p.y-=clamp(p.y,-.106*blink,.106*blink);
 p.y/=max(.16,blink);
 return max(length(p.xy)-.084,.25-p.z);
}
float map(vec3 p){
 float d=body(p),e=eyes(p);
 return min(-blend(-d,e-.008,.019),max(d+.024,e+.004));
}
vec3 norm(vec3 p){
 vec2 e=vec2(.001,0.);
 return normalize(vec3(map(p+e.xyy)-map(p-e.xyy),map(p+e.yxy)-map(p-e.yxy),map(p+e.yyx)-map(p-e.yyx)));
}
vec3 env(vec3 r){
 float h=r.y+.17*r.x+.12*r.z;
 vec3 v=mix(vec3(.026,.018,.080),vec3(.52,.51,.59),smoothstep(.04,.97,h));
 v+=vec3(.77,.85,1.)*smoothstep(.29,.38,h)*(1.-smoothstep(.45,.51,h));
 v+=vec3(.92,.91,1.)*smoothstep(-.75,-.71,h)*(1.-smoothstep(-.69,-.17,h));
 v+=vec3(.42,.2,1.)*smoothstep(-.18,-.12,h)*(1.-smoothstep(-.12,-.03,h));
 v+=vec3(.95,1.,1.)*smoothstep(.82,.875,abs(r.x+.24*r.y))*smoothstep(-.55,-.43,r.y);
 return v;
}
vec3 rotate(vec3 v){
 v.xy=spin(rot.z)*v.xy;v.yz=spin(rot.x)*v.yz;v.xz=spin(rot.y)*v.xz;return v;
}
void main(){
 vec2 uv=(gl_FragCoord.xy-center)/diameter*vec2(2.,-2.);
 if(length(uv)>1.42){col=vec4(0);return;}
 vec3 ro=rotate(vec3(0,0,5.)),rd=rotate(normalize(vec3(uv,-5.)));
 float t=3.56;
 for(int i=0;i<88;i++){float d=map(ro+rd*t);t+=d;if(d<.00015||t>6.36)break;}
 vec3 p=ro+rd*t;
 if(t>6.36||map(p)>.001){col=vec4(0);return;}
 vec3 n=norm(p);
 vec3 N=vec3(dot(n,rotate(vec3(1,0,0))),dot(n,rotate(vec3(0,1,0))),dot(n,rotate(vec3(0,0,1))));
 vec3 r=reflect(normalize(vec3(uv,-5.)),N);
 float f=pow(1.-max(0.,dot(n,-rd)),3.);
 float key=dot(N,normalize(vec3(-.6,.87,.46)));
 float b=smoothstep(-.84,.8,key);
 vec3 clay=mix(vec3(.48,.4,.82),vec3(.974,.978,1.),b);
 clay+=vec3(.34,.35,.22)*pow(max(0.,dot(N,normalize(vec3(-.4,-.92,.14)))),4.);
 clay+=vec3(.31,.17,.08)*pow(max(0.,dot(N,normalize(vec3(.9,-.6,.11)))),4.);
 clay=mix(clay,vec3(.84,.94,1.),f);
 clay+=.095*pow(max(0.,dot(r,normalize(vec3(-.62,.69,.36)))),14.);
 clay+=.028*env(r);
 vec3 c=mix(clay,env(r)*.94+.11*b+f*.52,chrome);
 if(eyes(p)<.004)c=vec3(.205,.024,.68)+vec3(.15,.05,.33)*b+env(r)*.115;
 float ao=clamp(.52+.74*body(p+n*.19)/.19,0.,1.);
 c*=mix(.78,1.,ao);
 c*=smoothstep(-.95,.1,light+.4*N.y-.24*N.x);
 c+=vec3(.41,.61,1.)*f*(1.-smoothstep(-1.,.1,light));
 col=vec4(c,1.);
}
