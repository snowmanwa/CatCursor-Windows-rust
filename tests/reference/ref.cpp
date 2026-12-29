#include "rig_animals.h"
#include "rig_draw.h"
#include "yarn_draw.h"
#include <iostream>
#include <fstream>
#include <cstdint>
using namespace cc;
static void u(uint32_t x){fwrite(&x,4,1,stdout);}
int main(int argc,char**argv){std::ifstream f(argv[1]);int c,k,d,n;double scale;RigEngine e;DrawSink o;while(f>>c>>k>>d>>n>>scale){if(k>=16){o.reset(300,300,2*scale);drawYarn(o,n,32,k==17);}else{auto&s=ccgen::allSkins()[c];auto&ci=clipTable()[k];double yaw=ci.dirs==1?-PI/4:TAU*d/ci.dirs;auto p=makeFramePose(ci.key,n,ci.count,yaw,strcmp(s.family,"canine_upstream")==0?"retriever":s.coat);auto h=hooksForSkin(s);e.setSpec(s.spec,h);double sc=2*scale*s.animalScale;o.reset(300,300,sc);e.draw(o,p,sc);}u(o.buf.size());fwrite(o.buf.data(),8,o.buf.size(),stdout);u(o.images.size());for(auto&i:o.images){u(i.w);u(i.h);u(i.pixels.size());fwrite(i.pixels.data(),4,i.pixels.size(),stdout);}}}
