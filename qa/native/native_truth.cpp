// QA only. Compile this against the unmodified pinned upstream Windows/native/rig
// headers using the same x64 MSVC optimizer/runtime as native build.cmd. No
// cursor, input, desktop window, disk cache, registry or network side effects.
#define NOMINMAX
#include "rig_draw.h"
#include "rig_animals.h"
#include "yarn_draw.h"
#include "rig_renderer.h"
#include <fstream>
#include <iomanip>
#include <limits>
#include <cerrno>
#include <climits>
#include <cstdint>
#include <cmath>
#include <cstring>
#include <stdexcept>
#include <vector>
#include <string>
using cc::RigEngine;
using cc::DrawSink;
using V=std::vector<double>;
static_assert(sizeof(double)==8 && sizeof(float)==4 && sizeof(uint32_t)==4,"binary fixture representation");
struct Args{int coat,kind,dir,frame;double scale,k;cc::Pose pose{};};
static int parseInt(const char*s){char*e=nullptr;errno=0;long i=std::strtol(s,&e,10);if(errno||e==s||*e||i<0||i>INT_MAX)throw std::runtime_error("invalid integer");return int(i);}
static double parseScale(const char*s){char*e=nullptr;errno=0;double d=std::strtod(s,&e);if(errno||e==s||*e||!std::isfinite(d)||d<=0||d>4.64)throw std::runtime_error("invalid scale");return d;}
static Args args(char**av,RigEngine& engine){Args a{parseInt(av[0]),parseInt(av[1]),parseInt(av[2]),parseInt(av[3]),parseScale(av[4]),0.,{}};if(a.coat>=ccgen::kSkinCount||a.kind>17)throw std::runtime_error("invalid coat or clip");if(a.kind>=16){if(a.coat||a.dir||a.frame>=32)throw std::runtime_error("invalid ball case");a.k=2.0*a.scale;return a;}
 const auto&skin=ccgen::allSkins()[a.coat];const auto&ci=cc::clipTable()[a.kind];if(!cc::skinRenderable(skin)||a.dir>=ci.dirs||a.frame>=ci.count)throw std::runtime_error("invalid rig case");
 const char* style=std::strcmp(skin.family,"canine_upstream")==0?"retriever":skin.coat;
 double yaw=ci.dirs==1?-cc::PI/4.0:cc::TAU*a.dir/ci.dirs;
 a.pose=cc::makeFramePose(ci.key,a.frame,ci.count,yaw,style);
 double skinScale=skin.animalScale>0?skin.animalScale:(skin.spec.scale>0?skin.spec.scale:1.0);
 a.k=2.0*skinScale*a.scale;
 engine.setSpec(skin.spec,cc::hooksForSkin(skin));return a;}
static void draw(RigEngine&engine,DrawSink&sink,const Args&a,int origin){sink.reset(origin,origin,a.k);if(a.kind>=16)cc::drawYarn(sink,a.frame,32,a.kind==17);else engine.draw(sink,a.pose,a.k);}
template<class T>static void put(std::ostream&o,T v){o.write(reinterpret_cast<const char*>(&v),sizeof(v));}
static void bytes(std::ostream&o,const void*p,size_t n){if(n)o.write(static_cast<const char*>(p),static_cast<std::streamsize>(n));if(!o)throw std::runtime_error("output write failed");}
static void u32(std::ostream&o,size_t n){if(n>UINT32_MAX)throw std::runtime_error("too many entries");put<uint32_t>(o,static_cast<uint32_t>(n));}
static void field(std::ostream&o,const char* tag,uint32_t type,const void*p,size_t n,size_t stride){size_t len=strlen(tag);u32(o,len);bytes(o,tag,len);put<uint32_t>(o,type);u32(o,n);bytes(o,p,n*stride);}
static void f64field(std::ostream&o,const char*tag,const double*p,size_t n){field(o,tag,1,p,n,8);}
static void f64field(std::ostream&o,const char*tag,const V&p){f64field(o,tag,p.data(),p.size());}
static void f32field(std::ostream&o,const char*tag,const float*p,size_t n){field(o,tag,2,p,n,4);}
static V poseFields(const cc::Pose&p){V v(70);cc::poseToArray(p,v.data());for(auto ear:{p.earL,p.earR}){v.push_back(ear.fold);v.insert(v.end(),ear.g,ear.g+3);v.push_back(ear.floor);}v.insert(v.end(),{p.reaction,p.hamCheek,p.hamNose,p.rabTip,p.rabNose});return v;}
static void append(V&v,cc::Vec3 q){v.insert(v.end(),{q.x,q.y,q.z});}
static V skeletonFields(const cc::Skeleton&k){V v;for(auto q:{k.root,k.pelvis,k.spine,k.chest,k.neck,k.mid,k.neckCtl,k.back,k.head,k.hx,k.hy,k.hz})append(v,q);v.insert(v.end(),{k.up,k.sl,k.chestAt,k.tailR0,k.tailR1,k.tailN});for(int i=0;i<=int(k.tailN)&&i<13;i++)append(v,k.tail[i]);for(auto e:{k.earL,k.earR}){append(v,e.base);append(v,e.tip);}for(auto l:{k.legFL,k.legFR,k.legBL,k.legBR}){for(auto q:{l.hip,l.knee,l.paw,l.foot,l.toe,l.dir,l.floor})append(v,q);v.insert(v.end(),{double(l.side),double(l.front)});}const auto&r=k.F;v.insert(v.end(),{r.lift,r.kx,r.sq,r.cy,r.sy,r.cp,r.sp,r.cr,r.sr,r.px,r.py,r.pz,r.pivotY});return v;}
static void writeCommands(std::ostream&o,const DrawSink&sink){bytes(o,"CCCMD001",8);u32(o,sink.buf.size());bytes(o,sink.buf.data(),sink.buf.size()*sizeof(double));u32(o,sink.images.size());for(const auto&im:sink.images){put<uint32_t>(o,im.w);put<uint32_t>(o,im.h);u32(o,im.pixels.size());bytes(o,im.pixels.data(),im.pixels.size()*sizeof(uint32_t));}}
static void deep(RigEngine&e,const Args&a,const DrawSink&s,std::ostream&o){bytes(o,"CCGOLD01",8);for(int x:{a.coat,a.kind,a.dir,a.frame})put<uint32_t>(o,x);put<double>(o,a.scale);if(a.kind<16){f64field(o,"pose.raw",poseFields(a.pose)); // no extra call to stateful species hook: deep skeleton is actual post-draw state
 f64field(o,"skeleton",skeletonFields(e.sk));f64field(o,"grid",V{double(e.Z),double(e.FA),double(e.pA),e.uq,e.mq,e.qV,a.k}); V parts;for(int j=0;j<e.Z;j++)parts.push_back(e.partOf[j]);f64field(o,"surface.parts",parts);V segs;for(auto q:e.segs)segs.insert(segs.end(),{double(q.part),double(q.a),double(q.b),double(q.rim)});f64field(o,"surface.segs",segs);
#define RIG_OUT(f) f64field(o,#f,e.f,e.Z)
 RIG_OUT(kA_);RIG_OUT(PA_);RIG_OUT(pq_);RIG_OUT(Uq_);RIG_OUT(Bq_);RIG_OUT(qsh_);RIG_OUT(xq_);RIG_OUT(wq_);RIG_OUT(lV_);RIG_OUT(RV_);RIG_OUT(eV_);RIG_OUT(MV_);RIG_OUT(M_);RIG_OUT(min_);RIG_OUT(Pq_);RIG_OUT(shX_);RIG_OUT(shZ_);RIG_OUT(shDA_);RIG_OUT(shN_);RIG_OUT(shY_);RIG_OUT(shS_);
#undef RIG_OUT
 V proj;for(int i=0;i<e.Z;i++)for(int j=0;j<48;j+=(a.k>3?1:2)){int z=i*48+j;proj.insert(proj.end(),{e.vr[z],e.vg[z],e.vC[z]});}f64field(o,"surface.projected",proj);size_t n=size_t(e.FA)*e.pA;f32field(o,"sdf.final",e.xA.data(),n);f32field(o,"sdf.beforeSmooth",e.eA.data(),n);for(int j=0;j<9;j++)if(e.partUsed[j])f32field(o,("sdf.part"+std::to_string(j)).c_str(),e.fld[j].data(),n);V depths;for(int y=-100;y<=40;y+=10)for(int x=-60;x<=60;x+=10)depths.push_back(e.hq(x,y,0));f64field(o,"projected.depth",depths);
 }f64field(o,"commands",s.buf);f64field(o,"images",V{double(s.images.size())});for(size_t i=0;i<s.images.size();i++){const auto&im=s.images[i];std::string name="image."+std::to_string(i);f64field(o,(name+".dimensions").c_str(),V{double(im.w),double(im.h)});field(o,(name+".pixels").c_str(),3,im.pixels.data(),im.pixels.size(),4);}put<uint32_t>(o,0);}
static void crop(RigEngine&e,const Args&a,DrawSink&sink,std::ostream&o){ // Same SpriteSupply::initialCanvas/rasterize as pinned graphics.h; reruns actual draw on each enlargement.
 int need=int(std::ceil(220.0*2.0*1.05*a.scale));int canvasSize=std::clamp(((need+63)/64)*64,192,1024);RigRenderer rr;
 bytes(o,"CCROP001",8);
 for(;;){if(!rr.init(canvasSize,canvasSize))throw std::runtime_error("Direct2D init failed");const int w=canvasSize,h=canvasSize,origin=w/2;draw(e,sink,a,origin);rr.render(sink);const uint8_t* px=static_cast<const uint8_t*>(rr.bits);int x0=w,y0=h,x1=-1,y1=-1;
  for(int y=0;y<h;y++){const uint8_t* row=px+size_t(y)*w*4;for(int x=0;x<w;x++)if(row[size_t(x)*4+3]){x0=std::min(x0,x);x1=std::max(x1,x);y0=std::min(y0,y);y1=std::max(y1,y);}}
  if(x0>x1){put<int32_t>(o,0);put<int32_t>(o,0);put<uint32_t>(o,1);put<uint32_t>(o,1);put<uint32_t>(o,0);return;}
  const bool clipped=x0<=0||y0<=0||x1>=w-1||y1>=h-1;if(clipped&&canvasSize<1280){canvasSize+=64;continue;}const int cw=x1-x0+1,ch=y1-y0+1;put<int32_t>(o,x0-origin);put<int32_t>(o,y0-origin);put<uint32_t>(o,cw);put<uint32_t>(o,ch);const uint8_t* src=px+(size_t(y0)*w+x0)*4;for(int y=0;y<ch;y++)bytes(o,src+size_t(y)*w*4,size_t(cw)*4);return;
 }}
struct ComScope{HRESULT hr=CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);ComScope(){if(FAILED(hr))throw std::runtime_error("COM initialization failed");}~ComScope(){if(SUCCEEDED(hr))CoUninitialize();}};
int main(int argc,char**argv){try{if(argc!=8)throw std::runtime_error("Usage: native_truth.exe commands|raw600|crop|deep coat kind dir frame scale output");std::string mode=argv[1];if(mode!="commands"&&mode!="raw600"&&mode!="crop"&&mode!="deep")throw std::runtime_error("unknown mode");RigEngine engine;DrawSink sink;const Args a=args(argv+2,engine);std::ofstream out(argv[7],std::ios::binary|std::ios::trunc);if(!out)throw std::runtime_error("cannot create output");if(mode=="commands"||mode=="deep"){draw(engine,sink,a,300);if(mode=="commands")writeCommands(out,sink);else deep(engine,a,sink,out);}else{ComScope com;if(mode=="crop")crop(engine,a,sink,out);else{RigRenderer renderer;if(!renderer.init(600,600))throw std::runtime_error("Direct2D init failed");draw(engine,sink,a,300);renderer.render(sink);bytes(out,renderer.bits,600u*600u*4u);}}out.flush();if(!out)return 4;return 0;}catch(const std::exception&e){fprintf(stderr,"native_truth: %s\n",e.what());return 5;}}
