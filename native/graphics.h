#pragma once
#include <windows.h>
#include <objbase.h>
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <functional>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>
#include "placement.h"
#include "clips.h"
#include "frame_cache.h"
#include "frame_png.h"
#include "rig/pose_clips.h"
#include "rig/rig_engine.h"
#include "rig/rig_draw.h"
#include "rig/rig_animals.h"
#include "rig/rig_renderer.h"
#include "rig/yarn_draw.h"

inline void check(bool ok) { if(!ok) throw std::runtime_error("Windows operation failed"); }
inline void hr(HRESULT result) { check(SUCCEEDED(result)); }

// One rasterized animation frame plus its precomputed placement silhouette.
struct Sprite {
    int id=-1, width=0, height=0, x=0, y=0;
    double scale=0;
    HBITMAP image=nullptr;
    placement::Silhouette silhouette;
    size_t bytes() const {return size_t(width)*height*4;}
    Sprite()=default;
    Sprite(const Sprite&)=delete;
    Sprite& operator=(const Sprite&)=delete;
    ~Sprite(){ if(image) DeleteObject(image); }
};

// Realtime vector frame generator plus optional local-bake playback. Callers
// ask for `sprite(id, scale)`:
//  - default: evaluate the C++ rig pose, emit Direct2D commands and rasterize
//    straight at the target display size; rendered frames live in an LRU cache.
//  - local bake mode (readDisk): frames pre-baked on this machine are decoded
//    from the PNG cache instead (much cheaper than vector rasterization), with
//    realtime rendering as a fallback for frames that have not been baked yet.
// The executable embeds no animation frames. A background baker uses a
// separate SpriteSupply configured with writeDisk=true and retain=false to
// render every frame of the selected coat/scale into a staging cache.
class SpriteSupply {
    cc::RigEngine engine;
    RigRenderer renderer;
    cc::DrawSink sink;
    std::unique_ptr<FrameDiskCache> disk;
    Microsoft::WRL::ComPtr<IWICImagingFactory> wic;
    int currentCoat=-1;
    double canvasScale=0;
    int canvasSize=0;
    bool readDisk=false;
    bool writeDisk=false;
    bool retain=true;
    int writeFailures=0;
    // Bound both GDI handles and decoded pixels on high-DPI displays. The cache
    // is dropped when the pet sleeps or is paused. Baked mode keeps a smaller
    // window because WIC PNG decoding is cheap; realtime keeps more frames so
    // vector rasterization is not repeated during motion.
    size_t cacheBudget=32*1024*1024;
    size_t cacheMaxEntries=4096;
    struct Entry { std::shared_ptr<Sprite> sprite; uint64_t lastUse=0; };
    std::vector<Entry> cache;
    uint64_t tick=0;
    size_t used=0;

    void trimCache(){
        while(!cache.empty() && (cache.size()>=cacheMaxEntries || used>cacheBudget)){
            auto victim=std::min_element(cache.begin(),cache.end(),
                [](const Entry& a,const Entry& b){return a.lastUse<b.lastUse;});
            used-=victim->sprite->bytes();
            cache.erase(victim);
        }
    }
    static std::wstring cacheFileName(const char* key,double scale){
        long long v=std::llround(scale*10000.0);
        std::wstring name;
        for(const char* p=key;*p;p++) name.push_back(wchar_t(*p));
        wchar_t tail[32]{};
        swprintf_s(tail,L"_%lld.bin",v);
        return name+tail;
    }
    bool ensureWic(){
        return frame_png::createFactory(wic);
    }
    std::shared_ptr<Sprite> loadFromDisk(const std::wstring& name,int id,double scale){
        if(!disk||!disk->ok()) return nullptr;
        FrameDiskCache::Frame f;
        if(!disk->read(name,uint32_t(id),f)) return nullptr;
        if(f.w<=0||f.h<=0||f.w>2048||f.h>2048) return nullptr;
        if(!ensureWic()) return nullptr;
        std::vector<uint8_t> pixels;
        if(!frame_png::decode(wic.Get(),f.blob.data(),f.blob.size(),f.w,f.h,pixels)) return nullptr;
        if(pixels.size()!=size_t(f.w)*size_t(f.h)*4) return nullptr;
        auto s=std::make_shared<Sprite>();
        s->width=f.w; s->height=f.h; s->x=f.x; s->y=f.y;
        BITMAPINFO info{};
        info.bmiHeader={sizeof(BITMAPINFOHEADER),f.w,-f.h,1,32,BI_RGB};
        void* bits=nullptr;
        s->image=CreateDIBSection(nullptr,&info,DIB_RGB_COLORS,&bits,nullptr,0);
        if(!s->image||!bits) return nullptr;
        std::memcpy(bits,pixels.data(),pixels.size());
        s->silhouette.scan(static_cast<const uint8_t*>(bits),f.w,f.h,f.x,f.y);
        s->id=id; s->scale=scale;
        return s;
    }
    void writeBaked(const std::wstring& name,int id,int x,int y,int w,int h,const uint32_t* pixels){
        if(!writeDisk||!disk) return;
        if(!ensureWic()){ ++writeFailures; return; }
        std::vector<uint8_t> blob;
        if(!frame_png::encode(wic.Get(),pixels,w,h,blob) ||
           !disk->write(name,uint32_t(id),x,y,w,h,blob.data(),blob.size()))
            ++writeFailures;
    }

    std::shared_ptr<const Sprite> find(int id,double scale){
        for(auto& e:cache) if(e.sprite->id==id && std::fabs(e.sprite->scale-scale)<1e-9){
            e.lastUse=++tick;
            return e.sprite;
        }
        return nullptr;
    }
    std::shared_ptr<const Sprite> insert(std::shared_ptr<Sprite> s){
        if(!retain) return s;
        const size_t size=s->bytes();
        if(size>cacheBudget) return s;
        used+=size;
        trimCache();
        Entry e; e.sprite=s; e.lastUse=++tick;
        cache.push_back(std::move(e));
        return s;
    }
    static int initialCanvas(double scale){
        // At most 1.05x the widest skin's scale; a 220-world-unit square gives
        // comfortable clearance, and rasterize() grows it if a frame touches
        // the border.
        int need=int(std::ceil(220.0*2.0*1.05*scale));
        int bucket=((need+63)/64)*64;
        return std::clamp(bucket,192,1024);
    }
    template<class Draw>
    std::shared_ptr<Sprite> rasterize(int id,double scale,double k,const std::wstring& cacheName,Draw draw){
        auto s=std::make_shared<Sprite>();
        if(std::fabs(canvasScale-scale)>1e-9 || canvasSize<=0){
            canvasScale=scale;
            canvasSize=initialCanvas(scale);
        }
        for(;;){
            check(renderer.init(canvasSize,canvasSize));
            const int w=canvasSize,h=canvasSize;
            const int origin=w/2;
            sink.reset(origin,origin,k);
            draw(sink);
            renderer.render(sink);
            const uint8_t* px=static_cast<const uint8_t*>(renderer.bits);
            int x0=w,y0=h,x1=-1,y1=-1;
            for(int y=0;y<h;y++){
                const uint8_t* row=px+size_t(y)*w*4;
                for(int x=0;x<w;x++) if(row[size_t(x)*4+3]){
                    if(x<x0)x0=x; if(x>x1)x1=x;
                    if(y<y0)y0=y; if(y>y1)y1=y;
                }
            }
            if(x0>x1){ // Transparent frame (should not happen for real clips).
                s->width=s->height=1; s->x=s->y=0;
                BITMAPINFO info{};
                info.bmiHeader={sizeof(BITMAPINFOHEADER),1,-1,1,32,BI_RGB};
                void* bits=nullptr;
                s->image=CreateDIBSection(nullptr,&info,DIB_RGB_COLORS,&bits,nullptr,0);
                check(s->image!=nullptr&&bits!=nullptr);
                std::memset(bits,0,4);
                s->id=id; s->scale=scale;
                uint32_t zero=0;
                writeBaked(cacheName,id,0,0,1,1,&zero);
                return s;
            }
            bool clipped=x0<=0||y0<=0||x1>=w-1||y1>=h-1;
            if(clipped && canvasSize<1280){ canvasSize+=64; continue; }
            const int cw=x1-x0+1,ch=y1-y0+1;
            BITMAPINFO info{};
            info.bmiHeader={sizeof(BITMAPINFOHEADER),cw,-ch,1,32,BI_RGB};
            void* bits=nullptr;
            s->image=CreateDIBSection(nullptr,&info,DIB_RGB_COLORS,&bits,nullptr,0);
            check(s->image!=nullptr&&bits!=nullptr);
            const uint8_t* src=px+(size_t(y0)*w+x0)*4;
            uint8_t* dst=static_cast<uint8_t*>(bits);
            for(int y=0;y<ch;y++)
                std::memcpy(dst+size_t(y)*cw*4,src+size_t(y)*w*4,size_t(cw)*4);
            s->width=cw; s->height=ch;
            s->x=x0-origin; s->y=y0-origin;
            s->silhouette.scan(dst,cw,ch,s->x,s->y);
            s->id=id; s->scale=scale;
            writeBaked(cacheName,id,s->x,s->y,cw,ch,reinterpret_cast<const uint32_t*>(dst));
            return s;
        }
    }
    std::shared_ptr<Sprite> decodeBall(bool flipped,int frame,double scale){
        int f=((frame%32)+32)%32;
        double k=2.0*scale;
        int id=(int(flipped?ClipBallFlip:ClipBall)<<16)|(f&0xFFF);
        return rasterize(id,scale,k,cacheFileName("ball",scale),
            [&](cc::DrawSink& ctx){ cc::drawYarn(ctx,f,32,flipped); });
    }
    std::shared_ptr<Sprite> decode(int id,double scale){
        int kind=(id>>16)&0x1F;
        int coat=(id>>12)&0xF;
        int local=id&0xFFF;
        if(kind>=ClipBall) return decodeBall(kind==ClipBallFlip,local,scale);
        check(kind>=0 && kind<ClipBall && coat>=0 && coat<ccgen::kSkinCount && coat<kNumCoats);
        const auto& skins=ccgen::allSkins();
        const auto& skin=skins[coat];
        check(cc::skinRenderable(skin));
        if(currentCoat!=coat){
            engine.setSpec(skin.spec, cc::hooksForSkin(skin));
            currentCoat=coat;
        }
        const auto& ci=cc::clipTable()[kind];
        int dir=ci.count>0?local/ci.count:0;
        int frame=ci.count>0?local%ci.count:0;
        if(dir<0||dir>=ci.dirs) dir=0;
        if(frame<0||frame>=ci.count) frame=0;
        double yaw=ci.dirs==1 ? -cc::PI/4.0 : cc::TAU*dir/ci.dirs;
        const char* styleName=std::strcmp(skin.family,"canine_upstream")==0 ? "retriever" : skin.coat;
        cc::Pose pose=cc::makeFramePose(ci.key,frame,ci.count,yaw,styleName);
        double skinScale=skin.animalScale>0 ? skin.animalScale : (skin.spec.scale>0 ? skin.spec.scale : 1.0);
        double k=2.0*skinScale*scale;
        int ballOrCat=kind;
        return rasterize((ballOrCat<<16)|((coat&15)<<12)|(local&0xFFF),scale,k,
            cacheFileName(coats[coat].key,scale),
            [&](cc::DrawSink& ctx){ engine.draw(ctx,pose,k); });
    }
public:
    static std::vector<int> frameIds(int coat){
        std::vector<int> ids;
        const auto& table=cc::clipTable();
        for(int kind=0;kind<ClipBall;++kind){
            const auto& ci=table[kind];
            Clip c{kind,ci.dirs,ci.count};
            const int n=ci.dirs*ci.count;
            for(int local=0;local<n;++local) ids.push_back(spriteId(coat,c,local));
        }
        const Clip ballC{ClipBall,1,32}, flipC{ClipBallFlip,1,32};
        for(int f=0;f<32;++f){
            ids.push_back(spriteId(0,ballC,f));
            ids.push_back(spriteId(0,flipC,f));
        }
        return ids;
    }
    void init(bool staging=false){
        check(ccgen::kSkinCount==kNumCoats);
        const auto& skins=ccgen::allSkins();
        for(int i=0;i<kNumCoats;i++){
            check(std::strcmp(skins[i].key,coats[i].key)==0);
            check(cc::skinRenderable(skins[i]));
        }
        disk=std::make_unique<FrameDiskCache>();
        disk->init(staging?L"staging":nullptr); // optional; falls back to memory-only if unavailable
    }
    // Playback mode: decode locally baked PNG frames instead of rasterizing.
    void setBakedMode(bool on){
        if(readDisk==on) return;
        readDisk=on;
        cache.clear(); used=0;
        cacheBudget=on ? 16*1024*1024 : 32*1024*1024;
        cacheMaxEntries=on ? 512 : 4096;
        if(on){
            if(disk) disk->closeFiles();
            renderer.shutdown();
            canvasSize=0; canvasScale=0;
        }
    }
    // Worker configuration (separate SpriteSupply on the bake thread).
    void setWriteDisk(bool on){ writeDisk=on; }
    void setRetain(bool on){ retain=on; if(!on){ cache.clear(); used=0; } }
    int writeFailureCount() const { return writeFailures; }
    bool hasBakedSet(int coat,double scale){
        if(!disk||!disk->ok()||coat<0||coat>=kNumCoats) return false;
        const std::wstring catName=cacheFileName(coats[coat].key,scale);
        const std::wstring ballName=cacheFileName("ball",scale);
        for(int id:frameIds(coat)){
            const int kind=(id>>16)&0x1F;
            if(!disk->has(kind>=ClipBall?ballName:catName,uint32_t(id))) return false;
        }
        return true;
    }
    std::wstring diskDirectory() const { return disk?disk->directory():L""; }
    void closeDiskFiles(){ if(disk) disk->closeFiles(); }
    void pruneDisk(const std::vector<std::wstring>& keep){ if(disk) disk->prune(keep); }
    // Drop memory cache and reopen cache files after a completed bake was
    // moved into place; releases Direct2D surfaces until a fallback renders.
    void reloadBaked(){
        if(disk) disk->closeFiles();
        cache.clear(); used=0;
        renderer.shutdown();
        canvasSize=0; canvasScale=0;
    }
    void clearMemory(){ cache.clear(); used=0; }
    // Free all rendered frames and release Direct2D surfaces (sleep, pause).
    void clear(){
        cache.clear();
        used=0;
        renderer.shutdown();
        canvasSize=0;
        canvasScale=0;
    }
    std::shared_ptr<const Sprite> sprite(int id,double scale){
        if(auto hit=find(id,scale)) return hit;
        if(readDisk){
            const int kind=(id>>16)&0x1F;
            const int coat=(id>>12)&0xF;
            if(kind>=ClipBall){
                if(auto s=loadFromDisk(cacheFileName("ball",scale),id,scale)) return insert(s);
            }else if(coat>=0 && coat<kNumCoats){
                if(auto s=loadFromDisk(cacheFileName(coats[coat].key,scale),id,scale)) return insert(s);
            }
        }
        return insert(decode(id,scale));
    }
};

struct Layer {
    HWND hwnd=nullptr;
    HDC dc=CreateCompatibleDC(nullptr);
    int last=-1,opacity=0;
    double zoom=0;
    POINT pos{};
    ~Layer(){DeleteDC(dc);}
    void hide(){if(last!=-1)ShowWindow(hwnd,SW_HIDE);last=-1;}
    // UpdateLayeredWindow keeps its own copy and also moves the window, so a
    // new position reuses the same path as a new frame instead of paying for a
    // separate SetWindowPos on top of the layered update. A stationary layer
    // needs no DIBs.
    void show(const Sprite& s,double x,double y,int alpha=255){
        POINT p{LONG(std::round(x))+s.x,LONG(std::round(y))+s.y};
        if(last==s.id && zoom==s.scale && alpha==opacity && p.x==pos.x && p.y==pos.y) return;
        auto old=SelectObject(dc,s.image);
        SIZE sz{s.width,s.height}; POINT src{};
        BLENDFUNCTION blend{AC_SRC_OVER,0,BYTE(alpha),AC_SRC_ALPHA};
        auto ok=UpdateLayeredWindow(hwnd,nullptr,&p,&sz,dc,&src,0,&blend,ULW_ALPHA);
        SelectObject(dc,old);
        check(ok!=FALSE);
        if(last==-1) ShowWindow(hwnd,SW_SHOWNOACTIVATE);
        pos=p;last=s.id;zoom=s.scale;opacity=alpha;
    }
};