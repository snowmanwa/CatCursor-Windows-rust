#include "rig_draw.h"
#include "rig_animals.h"
#include "yarn_draw.h"
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <cstring>
using namespace cc;
static void u(uint32_t x){fwrite(&x,4,1,stdout);}int main(int argc,char**argv){if(argc!=6)return 2;int c=atoi(argv[1]),k=atoi(argv[2]),d=atoi(argv[3]),f=atoi(argv[4]);double scale=atof(argv[5]);if(c<0||c>=12||k<0||k>17||!std::isfinite(scale)||scale<=0)return 2;RigEngine e;DrawSink s;if(k>=16){if(c||d||f<0||f>=32)return 2;s.reset(300,300,2*scale);drawYarn(s,f,32,k==17);}else{auto&t=ccgen::allSkins()[c];auto&m=clipTable()[k];if(d<0||d>=m.dirs||f<0||f>=m.count||!skinRenderable(t))return 2;double yaw=m.dirs==1?-PI/4:TAU*d/m.dirs;auto p=makeFramePose(m.key,f,m.count,yaw,strcmp(t.family,"canine_upstream")==0?"retriever":t.coat);double sc=2.*scale*(t.animalScale>0?t.animalScale:(t.spec.scale>0?t.spec.scale:1.));e.setSpec(t.spec,hooksForSkin(t));s.reset(300,300,sc);e.draw(s,p,sc);}fwrite("CCCMD001",1,8,stdout);u(s.buf.size());fwrite(s.buf.data(),8,s.buf.size(),stdout);u(s.images.size());for(auto&i:s.images){u(i.w);u(i.h);u(i.pixels.size());fwrite(i.pixels.data(),4,i.pixels.size(),stdout);}return ferror(stdout)?5:0;}
