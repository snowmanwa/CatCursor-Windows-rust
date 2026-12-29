#include <cstdio>
#include <cstdlib>
#include <cmath>
#include <cstring>
#include <cstdint>
#include <vector>
#include <string>
#include <stdexcept>
#include <algorithm>
#include "rig_draw.h"
#include "rig_animals.h"
#include "yarn_draw.h"
using namespace cc;
using V=std::vector<double>;
static void u(uint32_t x){fwrite(&x,4,1,stdout);}
static void d(double x){fwrite(&x,8,1,stdout);}
static void s(const char* tag,const double* p,size_t n){u(strlen(tag));fwrite(tag,1,strlen(tag),stdout);u(1);u(n);fwrite(p,8,n,stdout);}
static void s(const char*t,const V&v){s(t,v.data(),v.size());}
static void f(const char*tag,const float*p,size_t n){u(strlen(tag));fwrite(tag,1,strlen(tag),stdout);u(2);u(n);fwrite(p,4,n,stdout);}
static void b(const char*tag,const uint32_t*p,size_t n){u(strlen(tag));fwrite(tag,1,strlen(tag),stdout);u(3);u(n);fwrite(p,4,n,stdout);}
static V pose(const Pose&p){V a(70);poseToArray(p,a.data());for(auto ear:{p.earL,p.earR}){a.push_back(ear.fold);a.insert(a.end(),ear.g,ear.g+3);a.push_back(ear.floor);}a.insert(a.end(),{p.reaction,p.hamCheek,p.hamNose,p.rabTip,p.rabNose});return a;}
static void append(V&v,Vec3 q){v.insert(v.end(),{q.x,q.y,q.z});}
static V skeleton(const Skeleton&k){V v;for(auto q:{k.root,k.pelvis,k.spine,k.chest,k.neck,k.mid,k.neckCtl,k.back,k.head,k.hx,k.hy,k.hz})append(v,q);v.insert(v.end(),{k.up,k.sl,k.chestAt,k.tailR0,k.tailR1,k.tailN});for(int i=0;i<=int(k.tailN)&&i<13;i++)append(v,k.tail[i]);for(auto e:{k.earL,k.earR}){append(v,e.base);append(v,e.tip);}for(auto l:{k.legFL,k.legFR,k.legBL,k.legBR}){for(auto q:{l.hip,l.knee,l.paw,l.foot,l.toe,l.dir,l.floor})append(v,q);v.insert(v.end(),{double(l.side),double(l.front)});}const auto&r=k.F;v.insert(v.end(),{r.lift,r.kx,r.sq,r.cy,r.sy,r.cp,r.sp,r.cr,r.sr,r.px,r.py,r.pz,r.pivotY});return v;}
int main(int argc,char**argv){if(argc!=6)return 2;int c=atoi(argv[1]),k=atoi(argv[2]),dir=atoi(argv[3]),frame=atoi(argv[4]);double sc=atof(argv[5]);if(c<0||c>=12||k<0||k>17||!std::isfinite(sc)||sc<=0)return 2;fwrite("CCGOLD01",1,8,stdout);u(c);u(k);u(dir);u(frame);d(sc);DrawSink sink;if(k>=16){if(c||dir||frame<0||frame>=32)return 2;sink.reset(300,300,2*sc);drawYarn(sink,frame,32,k==17);}else{const auto&si=ccgen::allSkins()[c];const auto&ci=clipTable()[k];if(dir<0||dir>=ci.dirs||frame<0||frame>=ci.count||!skinRenderable(si))return 2;const char*style=strcmp(si.family,"canine_upstream")==0?"retriever":si.coat;const double yaw=ci.dirs==1?-PI/4:TAU*dir/ci.dirs;Pose p=makeFramePose(ci.key,frame,ci.count,yaw,style),q=p;auto hooks=hooksForSkin(si);if(hooks)hooks->pose(q,si.spec);s("pose.raw",pose(p));s("pose.hooked",pose(q));RigEngine eng;eng.setSpec(si.spec,hooks);const double kscale=2*sc*(si.animalScale>0?si.animalScale:(si.spec.scale>0?si.spec.scale:1.0));sink.reset(300,300,kscale);eng.draw(sink,p,kscale);s("skeleton",skeleton(eng.sk));s("grid",V{double(eng.Z),double(eng.FA),double(eng.pA),eng.uq,eng.mq,eng.qV,kscale});V parts;for(int i=0;i<eng.Z;i++)parts.push_back(eng.partOf[i]);s("surface.parts",parts);V segs;for(auto x:eng.segs)segs.insert(segs.end(),{double(x.part),double(x.a),double(x.b),double(x.rim)});s("surface.segs",segs);
#define OUT(a) s(#a,eng.a,eng.Z)
OUT(kA_);OUT(PA_);OUT(pq_);OUT(Uq_);OUT(Bq_);OUT(qsh_);OUT(xq_);OUT(wq_);OUT(lV_);OUT(RV_);OUT(eV_);OUT(MV_);OUT(M_);OUT(min_);OUT(Pq_);OUT(shX_);OUT(shZ_);OUT(shDA_);OUT(shN_);OUT(shY_);OUT(shS_);
#undef OUT
V proj;for(int i=0;i<eng.Z;i++)for(int j=0;j<48;j+=(kscale>3?1:2)){int z=i*48+j;proj.insert(proj.end(),{eng.vr[z],eng.vg[z],eng.vC[z]});}s("surface.projected",proj);size_t n=eng.FA*eng.pA;f("sdf.final",eng.xA.data(),n);f("sdf.beforeSmooth",eng.eA.data(),n);for(int j=0;j<9;j++)if(eng.partUsed[j]){auto name="sdf.part"+std::to_string(j);f(name.c_str(),eng.fld[j].data(),n);}V depths;for(int y=-100;y<=40;y+=10)for(int x=-60;x<=60;x+=10)depths.push_back(eng.hq(x,y,0));s("projected.depth",depths);}
s("commands",sink.buf);s("images",V{double(sink.images.size())});for(size_t i=0;i<sink.images.size();i++){auto&im=sink.images[i];std::string name="image."+std::to_string(i);s((name+".dimensions").c_str(),V{double(im.w),double(im.h)});b((name+".pixels").c_str(),im.pixels.data(),im.pixels.size());}u(0);return ferror(stdout)?5:0;}
