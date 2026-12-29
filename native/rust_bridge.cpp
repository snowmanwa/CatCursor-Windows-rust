#define NOMINMAX
#include <windows.h>
#include <shellscalingapi.h>
#include <atomic>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <memory>
#include <stdexcept>
#include <thread>
#include <string>
#include <vector>
#include <cstddef>
#include "rust_bridge.h"
#include "graphics.h"
#include "sounds.h"
#include "gesture.h"
#include "cursors.h"
#include "volume_upstream.inc"

constexpr double pi=3.141592653589793,tau=2*pi;
constexpr double sleepAfter=4.4,sleepCycle=3.6;
#include "pet_upstream.inc"
static_assert(kNumCoats==12,"unexpected upstream coat table");
static_assert(sizeof(CcPetState)==24 && offsetof(CcPetState,dpi)==16,"CcPetState ABI");
static_assert(sizeof(CcBakeStatus)==24 && offsetof(CcBakeStatus,scale)==16,"CcBakeStatus ABI");
namespace {
thread_local char errbuf[512]{};
int32_t fail(int32_t code,const char* why) noexcept {
    std::snprintf(errbuf,sizeof(errbuf),"%s",why?why:"native bridge error");return code;
}
void clearerrbuf() noexcept {errbuf[0]=0;}
struct Apartment {
    bool initialized=false;
    Apartment(){HRESULT hr=CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);if(FAILED(hr))throw std::runtime_error("CoInitializeEx(STA) failed");initialized=true;}
    ~Apartment(){if(initialized)CoUninitialize();}
    Apartment(const Apartment&)=delete; Apartment& operator=(const Apartment&)=delete;
};
struct BakeJob {
    int coat; double scale; uint64_t key;
    int total=0;
    std::atomic<int> done{0};
    std::atomic<bool> cancel{false},finished{false},ok{false};
    std::thread thread;
    BakeJob(int c,double s,uint64_t k,int n):coat(c),scale(s),key(k),total(n){}
    ~BakeJob(){cancel.store(true);if(thread.joinable())thread.join();}
};
uint64_t bake_key(int coat,double scale){return (uint64_t(uint32_t(coat))<<32)|uint32_t(std::llround(scale*10000.));}
std::wstring bake_name(const char* name,double scale){
    std::wstring result;while(*name)result.push_back(wchar_t(*name++));
    return result+L"_"+std::to_wstring(std::llround(scale*10000.))+L".bin";
}
void bake_worker(BakeJob* job) noexcept {
    bool ok=false;
    try {
        SetThreadPriority(GetCurrentThread(),THREAD_PRIORITY_BELOW_NORMAL);
        Apartment apartment;
        SpriteSupply worker;worker.init(true);worker.setWriteDisk(true);worker.setRetain(false);
        const auto ids=SpriteSupply::frameIds(job->coat);
        for(int id:ids){
            if(job->cancel.load())break;
            worker.sprite(id,job->scale);
            if(worker.writeFailureCount()>0)break;
            job->done.fetch_add(1);
        }
        ok=!job->cancel.load()&&worker.writeFailureCount()==0&&job->done.load()==job->total&&worker.hasBakedSet(job->coat,job->scale);
    } catch(...) {ok=false;}
    job->ok.store(ok);job->finished.store(true);
}
struct PetCtx {
    const DWORD owner=GetCurrentThreadId();
    Apartment apartment;
    Pet pet;
    bool ready=false,baked=false,target=false;
    int wantedCoat=0,total=0,state=0;double wantedScale=0.;uint64_t wantedKey=0;
    std::unique_ptr<BakeJob> job;
    ~PetCtx(){job.reset();pet.stopSounds();}
    void abandon(){target=false;state=0;total=0;if(job)job->cancel.store(true);}
    void ensure_target(){
        if(!baked||!pet.screen)return;
        double s=pet.dpi*pet.size/200.;
        uint64_t k=bake_key(pet.coat,s);
        if(target&&wantedKey==k)return;
        if(job)job->cancel.store(true);
        target=true;wantedKey=k;wantedCoat=pet.coat;wantedScale=s;
        total=int(SpriteSupply::frameIds(wantedCoat).size());state=1;
    }
    void remove_stage(int coat,double scale) {
        const auto dir=pet.supply.diskDirectory();if(dir.empty())return;
        const auto stage=dir+L"staging\\";
        DeleteFileW((stage+bake_name(coats[coat].key,scale)).c_str());
        DeleteFileW((stage+bake_name("ball",scale)).c_str());
        RemoveDirectoryW((dir+L"staging").c_str());
    }
    bool publish(int coat,double scale){
        const auto dir=pet.supply.diskDirectory();if(dir.empty())return false;
        const auto stage=dir+L"staging\\";
        const std::vector<std::wstring> names{bake_name(coats[coat].key,scale),bake_name("ball",scale)};
        pet.supply.closeDiskFiles();
        for(const auto& name:names){
            if(!MoveFileExW((stage+name).c_str(),(dir+name).c_str(),MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH)){
                pet.supply.reloadBaked();return false;
            }
        }
        pet.supply.reloadBaked();
        if(!pet.supply.hasBakedSet(coat,scale))return false;
        pet.supply.pruneDisk(names);
        return true;
    }
    void poll_bake() noexcept {
        try {
            if(job&&job->finished.load()){
                if(job->thread.joinable())job->thread.join();
                const int c=job->coat; const double s=job->scale;
                const bool accept=baked&&target&&job->key==wantedKey&&!job->cancel.load();
                const bool ok=job->ok.load();job.reset();
                if(accept)state=ok&&publish(c,s)?2:3;
                remove_stage(c,s);
            }
            if(!baked||!target||job||state!=1)return;
            if(pet.supply.hasBakedSet(wantedCoat,wantedScale)){
                pet.supply.reloadBaked();state=2;return;
            }
            job=std::make_unique<BakeJob>(wantedCoat,wantedScale,wantedKey,total);
            auto* raw=job.get();job->thread=std::thread([raw]{bake_worker(raw);});
        }catch(...){state=3;if(job&&!job->thread.joinable())job.reset();}
    }
};
struct VolCtx {
    const DWORD owner=GetCurrentThreadId();
    Apartment apartment;VolumeMonitor monitor;
};
template<typename C> C* same_thread(void* v){
    if(!v){fail(1,"null context");return nullptr;}
    auto* c=static_cast<C*>(v);if(c->owner!=GetCurrentThreadId()){fail(3,"context must be used on creating thread");return nullptr;}return c;
}
int32_t ctx_error(void* v){return v?3:1;}
bool binary_flag(int32_t v){return v==0||v==1;}
bool stamp(double t){return std::isfinite(t)&&t>=0.;}
template<typename F> int32_t guarded(F&& f) noexcept {
    clearerrbuf();
    try{return f();}catch(const std::exception& ex){return fail(2,ex.what());}catch(...){return fail(2,"unknown C++ exception");}
}
template<typename F> int32_t on_pet(void* ctx,F&& f) noexcept {
    return guarded([&]()->int32_t{auto* c=same_thread<PetCtx>(ctx);if(!c)return ctx_error(ctx);if(!c->ready)return fail(1,"Pet not initialized");return f(*c);});
}
struct BitmapGuard { HBITMAP h=nullptr; ~BitmapGuard(){if(h)DeleteObject(h);} };
struct DcGuard { HDC h=nullptr; ~DcGuard(){if(h)DeleteDC(h);} };
}
extern "C" int32_t cc_pet_new(void** out) noexcept {
    return guarded([&]()->int32_t{if(!out)return fail(1,"null output");*out=nullptr;auto c=std::make_unique<PetCtx>();*out=c.release();return 0;});
}
extern "C" void cc_pet_free(void* ctx) noexcept {
    clearerrbuf();if(!ctx)return;
    auto* c=same_thread<PetCtx>(ctx);if(!c)return;
    try{delete c;}catch(...){fail(2,"Pet destruction failed");}
}
extern "C" int32_t cc_pet_init(void* ctx,void* cat_hwnd,void* yarn_hwnd) noexcept {
    return guarded([&]()->int32_t{
        auto* c=same_thread<PetCtx>(ctx);if(!c)return ctx_error(ctx);
        HWND cat=static_cast<HWND>(cat_hwnd),yarn=static_cast<HWND>(yarn_hwnd);
        if(c->ready||!cat||!yarn||cat==yarn||GetWindowThreadProcessId(cat,nullptr)!=c->owner||GetWindowThreadProcessId(yarn,nullptr)!=c->owner)return fail(1,"invalid Pet layer windows");
        if(!c->pet.cat.dc||!c->pet.yarn.dc)return fail(2,"CreateCompatibleDC failed");
        c->pet.supply.init();c->pet.cat.hwnd=cat;c->pet.yarn.hwnd=yarn;
        c->pet.sound.init();
        c->ready=true;return 0;
    });
}
extern "C" int32_t cc_pet_config(void* ctx,int32_t coat,int32_t size,int32_t opacity,int32_t shapes,int32_t sounds,int32_t baked) noexcept {
    return on_pet(ctx,[&](PetCtx& c)->int32_t{
        if(coat<0||coat>=kNumCoats||(size!=55&&size!=78&&size!=116)||opacity<10||opacity>100||!binary_flag(shapes)||!binary_flag(sounds)||!binary_flag(baked))return fail(1,"invalid pet preference");
        auto& p=c.pet;
        const bool changed=p.coat!=coat||p.size!=size;
        const bool mode=c.baked!=(baked!=0);
        if(changed||mode){c.abandon();p.supply.clearMemory();}
        p.coat=coat;p.size=size;p.opacity=opacity;p.shapes=shapes!=0;p.voice=sounds!=0;
        if(!p.voice)p.stopSounds();
        c.baked=baked!=0;p.supply.setBakedMode(c.baked);return 0;
    });
}
extern "C" int32_t cc_pet_render(void* ctx,int32_t x,int32_t y,double t,double dt,double* out_period) noexcept {
    return on_pet(ctx,[&](PetCtx& c)->int32_t{
        if(!out_period||!stamp(t)||!std::isfinite(dt)||dt<=0.)return fail(1,"invalid render time/output");
        *out_period=0.;
        *out_period=c.pet.render(POINT{LONG(x),LONG(y)},t,std::clamp(dt,.001,.1));
        try {c.ensure_target();c.poll_bake();}catch(...){c.state=3;}
        return 0;
    });
}
extern "C" int32_t cc_pet_play(void* ctx,int32_t action,double t) noexcept {
    return on_pet(ctx,[&](PetCtx& c)->int32_t{
        if(!stamp(t))return fail(1,"invalid animation time");auto& p=c.pet;
        switch(action){
            case ClipPawLeft:p.resetGesture();p.play(black_pawLeft,.42,t);break;
            case ClipPawRight:p.play(black_pawRight,.42,t);break;
            case ClipPawBoth:p.play(black_pawBoth,.52,t);break;
            case ClipRoll:if(p.action.kind!=black_roll.kind||t-p.actionTime>=.64)p.play(black_roll,.64,t);break;
            case ClipMeow:p.play(black_meow,1.1,t);break;
            default:return fail(1,"unsupported animation event");
        }return 0;
    });
}
extern "C" int32_t cc_pet_drag(void* ctx,int32_t held,double t) noexcept {
    return on_pet(ctx,[&](PetCtx& c)->int32_t{if(!binary_flag(held)||!stamp(t))return fail(1,"invalid drag event");if(held)c.pet.drag=true;else c.pet.drop(t);return 0;});
}
extern "C" int32_t cc_pet_reset(void* ctx) noexcept {
    return on_pet(ctx,[](PetCtx& c)->int32_t{
        c.pet.screen=nullptr;c.pet.resetGesture();
        c.pet.cat.last=-1;c.pet.yarn.last=-1;
        ShowWindow(c.pet.yarn.hwnd,SW_HIDE);return 0;
    });
}
extern "C" int32_t cc_pet_clear(void* ctx) noexcept {
    return on_pet(ctx,[](PetCtx& c)->int32_t{c.pet.supply.clear();return 0;});
}
extern "C" int32_t cc_pet_hide(void* ctx) noexcept {
    return on_pet(ctx,[](PetCtx& c)->int32_t{
        ShowWindow(c.pet.cat.hwnd,SW_HIDE);ShowWindow(c.pet.yarn.hwnd,SW_HIDE);
        c.pet.cat.last=-1;c.pet.yarn.last=-1;return 0;
    });
}
extern "C" int32_t cc_pet_stop_sounds(void* ctx) noexcept {
    return on_pet(ctx,[](PetCtx& c)->int32_t{c.pet.stopSounds();return 0;});
}
extern "C" int32_t cc_pet_volume(void* ctx,int32_t up,int32_t audible,double t) noexcept {
    return on_pet(ctx,[&](PetCtx& c)->int32_t{
        if(!stamp(t)||!binary_flag(up)||!binary_flag(audible))return fail(1,"invalid volume event");
        auto& p=c.pet;if(p.drag)return 0;p.play(black_meow,1.1,t);
        if(p.voice)p.sound.call(audio::packForCoat(coats[p.coat].key),up!=0,t,audible!=0);return 0;
    });
}
extern "C" int32_t cc_pet_get_state(void* ctx,CcPetState* out) noexcept {
    return on_pet(ctx,[&](PetCtx& c)->int32_t{
        if(!out)return fail(1,"null state output");*out={int32_t(c.pet.last.x),int32_t(c.pet.last.y),c.pet.drag?1:0,c.pet.dpi};return 0;
    });
}
extern "C" int32_t cc_pet_bake_poll(void* ctx,CcBakeStatus* out) noexcept {
    return on_pet(ctx,[&](PetCtx& c)->int32_t{
        if(!out)return fail(1,"null bake status output");c.poll_bake();
        int done=0;if(c.state==2)done=c.total;else if(c.job&&c.target&&c.job->key==c.wantedKey)done=c.job->done.load();
        *out={c.state,c.total,done,c.target?c.wantedCoat:-1,c.target?c.wantedScale:0.};return 0;
    });
}
extern "C" int32_t cc_pet_cancel_bake(void* ctx) noexcept {
    return on_pet(ctx,[](PetCtx& c)->int32_t{c.abandon();c.poll_bake();return 0;});
}
extern "C" int32_t cc_cursor_rasterize(int32_t shape,int32_t size_px,uint32_t* pixels,uint32_t capacity_pixels) noexcept {
    return guarded([&]()->int32_t{
        if(shape<0||shape>=cursors::SHAPE_COUNT||size_px<1||size_px>1024||!pixels||uint32_t(size_px)*uint32_t(size_px)>capacity_pixels)return fail(1,"invalid cursor bitmap output");
        std::memset(pixels,0,size_t(size_px)*size_px*4);cursors::rasterize(cursors::Shape(shape),size_px,pixels);return 0;
    });
}
extern "C" int32_t cc_cursor_create(int32_t shape,int32_t size_px,void** out) noexcept {
    return guarded([&]()->int32_t{
        if(!out)return fail(1,"null cursor output");*out=nullptr;
        if(shape<0||shape>=cursors::SHAPE_COUNT||size_px<1||size_px>1024)return fail(1,"invalid cursor specification");
        const int n=size_px;std::vector<uint32_t> pixels(size_t(n)*n,0);
        cursors::rasterize(cursors::Shape(shape),n,pixels.data());
        int hx=0,hy=0;cursors::hotspot(cursors::Shape(shape),n,hx,hy);
        BITMAPINFO info{};info.bmiHeader={sizeof(BITMAPINFOHEADER),n,-n,1,32,BI_RGB};
        void* bits=nullptr;BitmapGuard color,mask;DcGuard dc;
        color.h=CreateDIBSection(nullptr,&info,DIB_RGB_COLORS,&bits,nullptr,0);
        mask.h=CreateBitmap(n,n,1,1,nullptr);dc.h=CreateCompatibleDC(nullptr);
        if(!color.h||!bits||!mask.h||!dc.h)return fail(2,"cursor bitmap/DC allocation failed");
        HGDIOBJ old=SelectObject(dc.h,mask.h);if(!old||old==HGDI_ERROR)return fail(2,"cursor mask selection failed");
        BOOL black=PatBlt(dc.h,0,0,n,n,BLACKNESS);SelectObject(dc.h,old);if(!black)return fail(2,"cursor mask paint failed");
        std::memcpy(bits,pixels.data(),pixels.size()*4);
        ICONINFO icon{FALSE,DWORD(hx),DWORD(hy),mask.h,color.h};
        HICON cursor=CreateIconIndirect(&icon);if(!cursor)return fail(2,"CreateIconIndirect failed");
        *out=static_cast<void*>(cursor);return 0;
    });
}
extern "C" uint32_t cc_last_error(void*,uint8_t* dst,uint32_t capacity) noexcept {
    const auto len=std::strlen(errbuf);if(dst&&capacity){size_t n=std::min(len,size_t(capacity-1));std::memcpy(dst,errbuf,n);dst[n]=0;}return uint32_t(len);
}
extern "C" int32_t cc_volume_new(void* hwnd,void** out) noexcept {
    return guarded([&]()->int32_t{
        if(!out)return fail(1,"null volume output");*out=nullptr;HWND w=static_cast<HWND>(hwnd);
        if(!w||GetWindowThreadProcessId(w,nullptr)!=GetCurrentThreadId())return fail(1,"invalid volume notification window");
        auto v=std::make_unique<VolCtx>();if(!v->monitor.start(w))return fail(2,"audio volume notifications unavailable");*out=v.release();return 0;
    });
}
extern "C" void cc_volume_free(void* ctx) noexcept {
    clearerrbuf();if(!ctx)return;auto* c=same_thread<VolCtx>(ctx);if(!c)return;
    try{delete c;}catch(...){fail(2,"volume destruction failed");}
}
extern "C" int32_t cc_volume_reattach(void* ctx) noexcept {
    return guarded([&]()->int32_t{auto* c=same_thread<VolCtx>(ctx);if(!c)return ctx_error(ctx);return c->monitor.reattach()?0:fail(2,"default audio endpoint unavailable");});
}
extern "C" int32_t cc_volume_audible(void* ctx) noexcept {
    clearerrbuf();if(!ctx)return 1;auto* c=same_thread<VolCtx>(ctx);return !c||c->monitor.audibleNow()?1:0;
}
