#define NOMINMAX
#include <windows.h>
#include <shellapi.h>
#include <shellscalingapi.h>
#include <wtsapi32.h>
#include <commctrl.h>
#include <chrono>
#include <cstdlib>
#include <cstring>
#include <atomic>
#include <string>
#include <thread>
#include <vector>
#include <fstream>
#include <memory>
extern "C"{
#include <hidsdi.h>
#include <hidpi.h>
}
#include "graphics.h"
#include "laser.h"
#include "startup.h"
#include "sounds.h"
#include "updates.h"
#include "volume.h"
#include "gesture.h"

constexpr int kSettingsDialog=300;
enum SettingsControl {
    CtlCoat=1001, CtlSize, CtlOpacity, CtlOpacityLabel, CtlPointer,
    CtlShapes, CtlSounds, CtlEconomy, CtlStartup, CtlPause, CtlClose, CtlHint,
    CtlLanguage, CtlLblLanguage, CtlLblCoat, CtlLblSize, CtlLblOpacity, CtlLblPointer,
    CtlUpdates
};
static bool gEnglish=false;
static inline const wchar_t* tr(const wchar_t* chinese,const wchar_t* english){
    return gEnglish?english:chinese;
}
static inline const wchar_t* coatTitle(int i){
    return gEnglish?coats[i].titleEn:coats[i].title;
}
constexpr UINT_PTR kUpdateTimerId=2;
constexpr UINT kUpdateCheckIntervalMs=24u*60u*60u*1000u;
constexpr UINT kUpdateDoneMessage=WM_APP+4;

constexpr double pi=3.141592653589793, tau=2*pi;
constexpr double sleepAfter=4.4, sleepCycle=3.6;
double now(){
    using namespace std::chrono;
    static auto start=steady_clock::now();
    return duration<double>(steady_clock::now()-start).count();
}
// UIPI: raw input (even RIDEV_INPUTSINK) only reaches a process whose
// integrity level is at least the foreground window's. A medium-integrity
// CatCursor therefore receives nothing while an elevated window is in front,
// so wheel rolls, paw clicks and dragging silently stop working there.
// See App::hintElevatedWindow and App::relaunchElevated.
static bool isElevated(){
    HANDLE token=nullptr;
    if(!OpenProcessToken(GetCurrentProcess(),TOKEN_QUERY,&token))return false;
    TOKEN_ELEVATION e{};DWORD n=sizeof(e);
    bool on=GetTokenInformation(token,TokenElevation,&e,n,&n)&&e.TokenIsElevated;
    CloseHandle(token);return on;
}
static DWORD integrityLevel(HANDLE process){
    HANDLE token=nullptr;
    if(!OpenProcessToken(process,TOKEN_QUERY,&token))return 0;
    alignas(TOKEN_MANDATORY_LABEL) BYTE buf[sizeof(TOKEN_MANDATORY_LABEL)+SECURITY_MAX_SID_SIZE]{};
    DWORD n=sizeof(buf),level=0;
    if(GetTokenInformation(token,TokenIntegrityLevel,buf,n,&n)){
        auto label=reinterpret_cast<TOKEN_MANDATORY_LABEL*>(buf);
        level=*GetSidSubAuthority(label->Label.Sid,*GetSidSubAuthorityCount(label->Label.Sid)-1);
    }
    CloseHandle(token);return level;
}
struct Pet {
    SpriteSupply supply;
    Layer cat,yarn;
    HMONITOR screen=nullptr;
    RECT area{};
    double dpi=1,x=0,y=0,angle=-pi/4,phase=0,lastMove=0,actionTime=-10;
    double ballX=0,ballY=0,vx=0,vy=0,spin=0,released=-10,wake=-10;
    int size=78;
    int coat=0,opacity=100;
    bool drag=false,shapes=true,flipped=false;
    POINT last{};
    Clip action{};
    double duration=0;
    audio::Player sound;
    ShakeDetector shake;
    bool gestureSeen=false;
    bool voice=true;
    double gestureX=0,gestureY=0,gestureT=-10,gestureReady=-10;
    bool turnSound=false;

    void stopSounds(){sound.stopAll();turnSound=false;}
    void silenceHappy(){sound.stopHappy();turnSound=false;}
    void resetGesture(){shake.reset();gestureSeen=false;gestureReady=-10;}
    void play(Clip clip,double seconds,double t){
        if(turnSound && clip.kind!=black_purr360.kind){
            sound.stopHappy();turnSound=false;
        }
        action=clip;duration=seconds;actionTime=t;lastMove=t;wake=-10;
    }
    void drop(double t){
        if(!drag)return;
        drag=false; released=t; lastMove=t; resetGesture();
    }
    double render(POINT p,double t,double dt){
        auto monitor=MonitorFromPoint(p,MONITOR_DEFAULTTONEAREST);
        bool changed=monitor!=screen;
        if(changed){
            screen=monitor;
            MONITORINFO info{};info.cbSize=sizeof(info);
            GetMonitorInfo(screen,&info);area=info.rcMonitor;
            UINT a=96,b=96;GetDpiForMonitor(screen,MDT_EFFECTIVE_DPI,&a,&b);
            dpi=a/96.;
        }
        double s=dpi*size/100.;
        if(changed){
            x=p.x+36*s;y=p.y-10*s;last=p;lastMove=t;
            released=-10;vx=vy=0;
        }
        double dx=p.x-last.x,dy=p.y-last.y;
        if(dx||dy){
            if(t-lastMove>4.4)wake=t;
            lastMove=t;
            if(drag){
                shake.reset();gestureSeen=false;
            }else{
                double lx=p.x/dpi,ly=p.y/dpi,ms=t*1000;
                double gap=gestureSeen?std::hypot(lx-gestureX,ly-gestureY):0;
                double age=ms-gestureT;
                if(gestureSeen && gap>150 && age>70)shake.reset();
                gestureX=lx;gestureY=ly;gestureT=ms;gestureSeen=true;
                if(shake.add(lx,ly,ms)){
                    auto r=shake.read(ms);
                    if(r.kind!=ShakeDetector::Kind::None && t>=gestureReady &&
                       !(action.kind==black_spinFall.kind && t-actionTime<duration) &&
                       !(r.kind==ShakeDetector::Kind::Soft &&
                         action.kind==black_purr360.kind && t-actionTime<duration)){
                        gestureReady=t+1.2;
                        if(r.kind==ShakeDetector::Kind::Hard){
                            play(black_spinFall,2.2,t);
                        }else{
                            play(black_purr360,2.6,t);
                            if(voice&&sound.available()){
                                sound.turn(audio::packForCoat(coats[coat].key),2.6);
                                turnSound=true;
                            }
                        }
                        shake.reset();gestureSeen=false;
                    }
                }
            }
        }
        last=p;
        double quiet=t-lastMove;
        double ax=p.x-x,ay=p.y-y;
        double dist=std::hypot(ax,ay);
        double desired=angle;
        if(dist>6*s)desired=std::atan2(ax,ay/.55);
        if(quiet>.35&&!drag)desired=-pi/4;
        angle=std::remainder(angle+std::clamp(std::remainder(desired-angle,tau),-14*dt,14*dt),tau);
        // While dragging, the pointer keeps its real cursor shape (the I-beam
        // when selecting text), so the yarn ball no longer sits on the pointer.
        // The ball disc (radius 20.4 rig units, centre 15.75 units above the
        // sprite anchor) is pushed back along the pointer-to-cat axis until it
        // clears the same 12 logical px pointer circle that resting frames keep
        // clear, and the cat keeps its original 48-unit reach behind the ball.
        // The cat-to-ball spacing keeps the original elliptical (0.42) squash;
        // only the ball's offset from the pointer is measured as true distance.
        double ex=std::sin(angle),ey=.42*std::cos(angle),el=std::hypot(ex,ey);
        double nx=ex/el,ny=ey/el;
        double ballDist=drag?(20.4*s+12*dpi+1.5):0;
        double bcx=p.x-ballDist*nx,bcy=p.y-ballDist*ny;
        double gap=drag?0:36*s;
        double tx=drag?bcx-48*s*ex:p.x-gap*ex;
        double ty=drag?bcy-48*s*ey:p.y-gap*ey;
        tx=std::clamp(tx,area.left+32*s,area.right-32*s);
        // Paw swipes, rolling, spinning and dragging keep the original close
        // hover; resting/travelling frames keep the pointer circle (12 logical
        // px x DPI) and the top strip (44 logical px x DPI) clear of the sprite.
        bool interactive=drag || t-actionTime<duration;
        if(turnSound && !(t-actionTime<duration && action.kind==black_purr360.kind))silenceHappy();
        if(interactive) ty=std::clamp(ty,area.top+80*s,area.bottom-12*s);
        else ty=std::min(ty,area.bottom-12*s);
        double radius=12*dpi+0.5,minTop=area.top+44*dpi;
        double ntx=tx,nty=ty;
        Clip clip=black_idle;
double progress=std::fmod(t/4,1.),hz=60,speed=0;
        int id=-1;
        bool movingClip=false,anchored=false;
        double nextPhase=phase;
        for(int pass=0;pass<3;pass++){
            if(!interactive && id>=0){
                auto fb=supply.sprite(id,s/2);
                if(!fb->silhouette.empty()){
                    placement::place(p.x,p.y,ntx,nty,fb->silhouette,radius,minTop);
                    anchored=true;
                }
            }
            speed=std::hypot(ntx-x,nty-y)/s;
            clip=black_idle;progress=std::fmod(t/4,1.);hz=60;movingClip=false;
            if(drag){
                clip=black_stretch;progress=std::fmod(t/2.8,1.);
            }else if(t-actionTime<duration){
                clip=action;progress=(t-actionTime)/duration;
            }else if(t-wake<.32 && speed<45){
                clip=black_wake;progress=(t-wake)/.32;
            }else if(quiet>=sleepAfter){
                // Finish one breathing cycle, then hold the first sleeping pose.
                clip=black_sleep;
                bool settled=quiet>=sleepAfter+sleepCycle;
                progress=settled?0.:(quiet-sleepAfter)/sleepCycle;
                hz=settled?0:10;
            }else if(quiet>=2.3){
                clip=black_lieDown;progress=(quiet-2.3)/2.1;hz=20;
            }else if(quiet>=1.1){
                clip=black_sit;progress=(quiet-1.1)/4;hz=12;
            }else if(speed>2.5){
                clip=speed>20?black_run:black_walk;movingClip=true;
                nextPhase=std::fmod(phase+dt*(speed>20?2.27:1.39),1.);
                progress=nextPhase;
            }else if(quiet>.85)hz=15;
            int nid=spriteId(coat,clip,clip.at(angle,progress));
            if(nid==id)break;
            id=nid;anchored=false;
        }
        if(movingClip)phase=nextPhase;
        auto fb=supply.sprite(id,s/2);
        if(!interactive && !anchored && !fb->silhouette.empty()){
            placement::place(p.x,p.y,ntx,nty,fb->silhouette,radius,minTop);
            speed=std::hypot(ntx-x,nty-y)/s;
        }
        double follow=1-std::exp(-dt*(drag?28:15));
        if(changed){x=ntx;y=nty;}
        else{
            x+=(ntx-x)*follow;y+=(nty-y)*follow;
            if(speed<.3){x=ntx;y=nty;}
        }
        if(!interactive && !fb->silhouette.empty())
            placement::place(p.x,p.y,x,y,fb->silhouette,radius,minTop);
        int catAlpha=(std::clamp(opacity,10,100)*255+50)/100;
        cat.show(*fb,x,y,catAlpha);
        if(drag || t-released<.9){
            if(drag){
                vx=std::clamp(.65*vx+.35*dx/dt,-1100*s,1100*s);
                vy=std::clamp(.65*vy+.35*dy/dt,-1100*s,1100*s);
                // Mirror the ball sprite when the ball sits to the pointer's
                // left so its loose tail trails away from the pointer instead
                // of curling into the clearance circle. The dead band is kept
                // to ~4.6 degrees: measured against the baked frames, the
                // wrong mirror still keeps >= 12 px at sin <= 0.1 but dips to
                // 11.1 px by sin 0.17.
                if(std::sin(angle)>.08)flipped=true;
                else if(std::sin(angle)<-.08)flipped=false;
                // Sprite anchor is the bottom-centre of the 20.4-unit disc;
                // its centre sits 15.75 units above the anchor.
                ballX=bcx;ballY=bcy+15.75*s;
            }else{
                vx*=std::exp(-5*dt);vy*=std::exp(-5*dt);
                ballX+=vx*dt;ballY+=vy*dt;
            }
            spin=std::fmod(spin+std::hypot(vx,vy)*dt/(tau*17*s),1.);
            int alpha=drag?255:int(255*std::min(1.,(.9-t+released)*2));
            alpha=(alpha*catAlpha+127)/255;
            const Clip& ballClip=flipped?ballFlip:ball;
            auto bs=supply.sprite(spriteId(0,ballClip,ballClip.at(0,spin)),s/2);
            bool yarnWasHidden=yarn.last==-1;
            yarn.show(*bs,ballX,ballY,alpha);
            // Both layers are topmost; raise the cat above the yarn once when
            // the ball appears instead of reordering every frame.
            if(yarnWasHidden) SetWindowPos(cat.hwnd,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER);
            hz=60;
        }else yarn.hide();
        return hz?1/hz:0;
    }
};

constexpr int numCoats=sizeof(coats)/sizeof(coats[0]);
static_assert(numCoats==kNumCoats);

struct App {
    Pet pet;
    Laser laser;
    Layer dot;
    Sprite dotSprite;
    VolumeMonitor volume;
    NOTIFYICONDATA tray{};
    HWND control=nullptr,dialog=nullptr;
    HINSTANCE instance=nullptr;
    HANDLE timer=nullptr;
    HWINEVENTHOOK foregroundHook=nullptr;
    static constexpr UINT repairMessage=WM_APP+2;
    static constexpr UINT bakeDoneMessage=WM_APP+3;
    struct BakeJob {
        std::thread thread;
        std::atomic<bool> cancel{false};
        std::atomic<int> done{0};
        std::atomic<bool> ok{false};
        std::vector<int> ids;
        int total=0,coat=0;
        double scale=0;
        uint64_t generation=0,key=0;
    };
    std::shared_ptr<BakeJob> bake;
    uint64_t bakeGeneration=0,bakeReadyKey=0,bakeFailedKey=0;
    static inline App* activeInstance=nullptr;
    static void CALLBACK onForegroundChanged(HWINEVENTHOOK,DWORD,HWND,LONG,LONG,DWORD,DWORD){
        if(activeInstance && activeInstance->control) PostMessageW(activeInstance->control,repairMessage,0,0);
    }
    UINT taskbar=RegisterWindowMessage(L"TaskbarCreated");
    bool paused=false,held=false,dirty=true,quit=false,benchmark=false,failed=false;
    bool elevated=false,hinted=false;
    double hintTime=-10;
    DWORD selfIL=0;
    bool baked=false,sounds=true,idleTest=false,sleeping=false,english=false,updatesEnabled=true;
    bool updateDialogOpen=false;
    std::atomic<bool> updateChecking{false};
    int opacity=100,pointer=0; // pointer: 0 laser cursor, 1 system pointer, 2 system pointer + red dot
    bool suppress=false;
    POINT down{};
    double fps=0;
    std::wstring prefs;
    void settings(bool save){
        if(save){
            std::ofstream file(prefs.c_str());
            file<<coats[pet.coat].key<<"\n"<<pet.size<<"\n"<<(pet.shapes?1:0)<<"\n"
                <<"fps=60\n"
                <<"sounds="<<(sounds?1:0)<<"\n"
                <<"opacity="<<opacity<<"\n"
                <<"pointer="<<pointer<<"\n"
                <<"baked="<<(baked?1:0)<<"\n"
                <<"updates="<<(updatesEnabled?1:0)<<"\n"
                <<"language="<<(english?"en":"zh-Hans")<<"\n";
        }else{
            std::ifstream file(prefs.c_str());
            std::string coat;int s,sh=1;
            if(file>>coat>>s){
                for(int i=0;i<numCoats;++i)if(coat==coats[i].key)pet.coat=i;
                if(s==55||s==78||s==116)pet.size=s;
                if(file>>sh)pet.shapes=sh!=0;
                std::string option;
                if(file>>option)baked=option=="fps=30"; // legacy 30-frame low-CPU setting
                while(file>>option){
                    if(option.rfind("baked=",0)==0)baked=std::atoi(option.c_str()+6)!=0;
                    else if(option.rfind("sounds=",0)==0)sounds=std::atoi(option.c_str()+7)!=0;
                    else if(option.rfind("opacity=",0)==0)opacity=std::clamp(std::atoi(option.c_str()+8),10,100);
                    else if(option.rfind("pointer=",0)==0)pointer=std::clamp(std::atoi(option.c_str()+8),0,2);
                    else if(option.rfind("updates=",0)==0)updatesEnabled=std::atoi(option.c_str()+8)!=0;
                    else if(option.rfind("language=",0)==0)english=option.substr(9)=="en";
                }
            }
        }
        pet.opacity=opacity;
        pet.voice=sounds;
        gEnglish=english;
    }
    double spriteScale() const { return pet.dpi*pet.size/200.0; }
    static uint64_t targetKey(int coat,double scale) {
        return (uint64_t(uint32_t(coat))<<32)|uint32_t(std::llround(scale*10000.0));
    }
    static void bakeThreadProc(HWND control,BakeJob* job) {
        HRESULT co=CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
        SetThreadPriority(GetCurrentThread(),THREAD_PRIORITY_BELOW_NORMAL);
        bool ok=false;
        try{
            SpriteSupply worker;
            worker.init(true);
            worker.setWriteDisk(true);
            worker.setRetain(false);
            const double scale=job->scale;
            for(int id:job->ids){
                if(job->cancel.load(std::memory_order_relaxed)) break;
                worker.sprite(id,scale);
                job->done.fetch_add(1,std::memory_order_relaxed);
                if(worker.writeFailureCount()>0) break;
            }
            ok=!job->cancel.load() && worker.writeFailureCount()==0 &&
               job->done.load()==int(job->ids.size());
        }catch(const std::exception& e){
            ccLog(L"bake worker exception: %hs",e.what());
        }catch(...){ ccLog(L"bake worker exception"); }
        job->ok.store(ok);
        if(SUCCEEDED(co))CoUninitialize();
        if(control)PostMessageW(control,bakeDoneMessage,WPARAM(job->generation),0);
    }
    std::wstring bakeHint() const {
        if(bake){
            int total=bake->total,done=bake->done.load();
            wchar_t buf[64];
            swprintf_s(buf,tr(L"本地烘焙 %d%%",L"Local baking %d%%"),
                total>0?done*100/total:0);
            return buf;
        }
        return tr(L"更改即时生效并自动保存",L"Changes apply instantly and are saved automatically");
    }
    void removeStaging() {
        std::wstring dir=pet.supply.diskDirectory();
        if(dir.empty())return;
        std::wstring staging=dir+L"staging\\";
        WIN32_FIND_DATAW fd{};
        HANDLE h=FindFirstFileW((staging+L"*").c_str(),&fd);
        if(h!=INVALID_HANDLE_VALUE){
            do{
                if(fd.cFileName[0]==L'.'&&(!fd.cFileName[1]||(fd.cFileName[1]==L'.'&&!fd.cFileName[2])))continue;
                if(!(fd.dwFileAttributes&FILE_ATTRIBUTE_DIRECTORY))
                    DeleteFileW((staging+fd.cFileName).c_str());
            }while(FindNextFileW(h,&fd));
            FindClose(h);
        }
        RemoveDirectoryW((dir+L"staging").c_str());
    }
    void cancelBake() {
        if(!bake)return;
        bake->cancel.store(true);
        if(bake->thread.joinable())bake->thread.join();
        bake.reset();
    }
    void startBake(int coat,double scale,uint64_t key) {
        cancelBake();
        auto job=std::make_shared<BakeJob>();
        job->coat=coat;job->scale=scale;job->key=key;
        job->generation=++bakeGeneration;
        job->ids=SpriteSupply::frameIds(coat);
        job->total=int(job->ids.size());
        HWND w=control;BakeJob* raw=job.get();
        bake=job;
        bake->thread=std::thread([w,raw]{ bakeThreadProc(w,raw); });
        ccLog(L"bake start coat=%d scale=%.4f frames=%d",coat,scale,job->total);
    }
    bool finalizeBake() {
        std::wstring dir=pet.supply.diskDirectory();
        if(dir.empty())return false;
        std::wstring staging=dir+L"staging\\";
        pet.supply.closeDiskFiles();
        std::vector<std::wstring> keep;
        bool ok=true;
        WIN32_FIND_DATAW fd{};
        HANDLE h=FindFirstFileW((staging+L"*.bin").c_str(),&fd);
        if(h!=INVALID_HANDLE_VALUE){
            do{
                std::wstring name=fd.cFileName;
                if(MoveFileExW((staging+name).c_str(),(dir+name).c_str(),
                               MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH)){
                    keep.push_back(name);
                }else{
                    ccLog(L"bake move failed name=%ls err=%lu",name.c_str(),GetLastError());
                    ok=false;
                }
            }while(FindNextFileW(h,&fd));
            FindClose(h);
        }else ok=false;
        if(!ok||keep.size()<2)return false;
        pet.supply.pruneDisk(keep);
        removeStaging();
        return true;
    }
    void finishBake(uint64_t generation) {
        if(!bake||bake->generation!=generation)return;
        if(bake->thread.joinable())bake->thread.join();
        const int coat=bake->coat;const double scale=bake->scale;const uint64_t key=bake->key;
        const bool ok=bake->ok.load();
        bake.reset();
        if(!baked){ removeStaging(); return; }
        const double cur=spriteScale();
        if(coat!=pet.coat||targetKey(coat,scale)!=targetKey(pet.coat,cur)){
            removeStaging();
            return;
        }
        if(!ok){
            bakeFailedKey=key;
            ccLog(L"bake failed coat=%d scale=%.4f",coat,scale);
        }else if(finalizeBake()){
            bakeReadyKey=key;
            pet.supply.reloadBaked();
            dirty=true;
            ccLog(L"bake ready coat=%d scale=%.4f",coat,scale);
        }else{
            bakeFailedKey=key;
            ccLog(L"bake finalize failed coat=%d scale=%.4f",coat,scale);
        }
        refreshSettings();
    }
    void ensureBake() {
        if(benchmark)return;
        if(!baked){ cancelBake(); bakeReadyKey=0; return; }
        if(paused||!pet.screen)return;
        const double scale=spriteScale();
        const uint64_t key=targetKey(pet.coat,scale);
        if(bake&&bake->key==key&&!bake->cancel)return;
        if(bake){ cancelBake(); bakeReadyKey=0; }
        if(key==bakeReadyKey||key==bakeFailedKey)return;
        if(pet.supply.hasBakedSet(pet.coat,scale)){
            bakeReadyKey=key;
            pet.supply.reloadBaked();
            dirty=true;
            ccLog(L"bake reuse coat=%d scale=%.4f",pet.coat,scale);
            return;
        }
        startBake(pet.coat,scale,key);
    }
    void onBakeTargetChanged() {
        if(!baked)return;
        cancelBake();
        bakeReadyKey=0;bakeFailedKey=0;
        pet.supply.clearMemory();
        ensureBake();
        refreshSettings();
    }
    void setBaked(bool on) {
        if(baked==on)return;
        baked=on;
        bakeFailedKey=0;bakeReadyKey=0;
        if(!on){ cancelBake(); removeStaging(); }
        pet.supply.setBakedMode(on);
        dirty=true;
        if(on)ensureBake();
        refreshSettings();
    }
    void initDotSprite(){
        int n=GetSystemMetrics(SM_CXCURSOR);
        std::vector<uint32_t> pixels(size_t(n)*n,0);
        cursors::rasterize(cursors::DOT,n,pixels.data());
        BITMAPINFO info{};
        info.bmiHeader={sizeof(BITMAPINFOHEADER),n,-n,1,32,BI_RGB};
        void* data=nullptr;
        dotSprite.image=CreateDIBSection(nullptr,&info,DIB_RGB_COLORS,&data,nullptr,0);
        check(dotSprite.image!=nullptr&&data!=nullptr);
        std::memcpy(data,pixels.data(),pixels.size()*sizeof(uint32_t));
        dotSprite.width=dotSprite.height=n;
        dotSprite.id=0;dotSprite.scale=0;dotSprite.x=dotSprite.y=0;
    }
    void applyPointer(){
        if(paused||benchmark){laser.set(0);dot.hide();return;}
        if(pointer==0){
            laser.setAdaptive(pet.shapes);
            laser.set(1);
            dot.hide();
        }else{
            laser.set(0);
            if(pointer!=2)dot.hide();
        }
    }
    void updateDot(POINT p,bool visible){
        if(benchmark)return;
        if(pointer==2&&!paused&&visible&&dotSprite.image){
            int n=dotSprite.width;
            dot.show(dotSprite,double(p.x)-n/2.0,double(p.y)-n/2.0,255);
        }else dot.hide();
    }
    void listen(bool enabled){
        DWORD flags=enabled?RIDEV_INPUTSINK:RIDEV_REMOVE;
        RAWINPUTDEVICE mouse{1,2,flags,enabled?control:nullptr};
        check(RegisterRawInputDevices(&mouse,1,sizeof(mouse))!=FALSE);
        // Precision touchpad contacts (usage 0x0D/0x05), best effort: systems
        // without such a device simply never deliver these reports.
        RAWINPUTDEVICE touchpad{0x0D,0x05,flags,enabled?control:nullptr};
        RegisterRawInputDevices(&touchpad,1,sizeof(touchpad));
    }
    void pause(){
        paused=!paused;
        listen(!paused);
        held=pet.drag=false;
        if(paused){
            swprintf_s(tray.szTip,L"%s · %s",tr(L"猫猫光标",L"CatCursor"),
                tr(L"已暂停",L"Paused"));
            Shell_NotifyIcon(NIM_MODIFY,&tray);
            laser.set(0);pet.cat.hide();pet.yarn.hide();dot.hide();
            pet.stopSounds();pet.resetGesture();
            CancelWaitableTimer(timer);
            pet.supply.clear();
        }else{
            pet.screen=nullptr;dirty=true;
            applyPointer();
        }
        refreshSettings();
        ccLog(paused?L"paused":L"resumed");
    }
    void menu(){
        HMENU m=CreatePopupMenu();
        auto add=[&](UINT id,const wchar_t* name,bool on=false){
            AppendMenu(m,MF_STRING|(on?MF_CHECKED:0),id,name);
        };
        add(1,tr(L"设置…",L"Settings…"));
        AppendMenu(m,MF_SEPARATOR,0,nullptr);
        HMENU animals=CreatePopupMenu();
        for(int i=0;i<numCoats;++i)
            AppendMenuW(animals,MF_STRING|(pet.coat==i?MF_CHECKED:0),10+i,coatTitle(i));
        AppendMenuW(m,MF_POPUP,reinterpret_cast<UINT_PTR>(animals),tr(L"动物",L"Animal"));
        AppendMenu(m,MF_SEPARATOR,0,nullptr);
        add(55,tr(L"小",L"Small"),pet.size==55);
        add(78,tr(L"中",L"Medium"),pet.size==78);
        add(116,tr(L"大",L"Large"),pet.size==116);
        AppendMenu(m,MF_SEPARATOR,0,nullptr);
        add(5,tr(L"指针形状随场景变化",L"Adaptive Pointer Shapes"),pet.shapes);
        add(2,tr(L"动物音效",L"Animal Sounds"),sounds);
        add(7,tr(L"使用本地烘焙数据（低 CPU）",L"Use Local Baked Frames (Low CPU)"),baked);
        add(8,tr(L"开机静默自启",L"Launch Silently at Login"),
            startup::state(startup::command())==startup::State::on);
        if(!elevated){
            AppendMenu(m,MF_SEPARATOR,0,nullptr);
            add(6,tr(L"以管理员身份重启（可响应管理员窗口）",
                     L"Restart as Administrator (works in elevated windows)"));
        }
        AppendMenu(m,MF_SEPARATOR,0,nullptr);
        add(3,paused?tr(L"恢复猫猫光标",L"Resume CatCursor")
                  :tr(L"暂停并恢复系统指针",L"Pause and Restore System Pointer"));
        add(4,tr(L"退出",L"Exit"));
        POINT p{};GetCursorPos(&p);SetForegroundWindow(control);
        int id=TrackPopupMenu(m,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,control,nullptr);
        DestroyMenu(m);PostMessage(control,WM_NULL,0,0);
        if(id==1){openSettings();return;}
        if(id==8){startup::toggle(control,startup::command());return;}
        if(id==6){relaunchElevated();return;}
        if(id==2){sounds=!sounds;pet.voice=sounds;if(!sounds)pet.stopSounds();}
        if(id==3)pause();
        if(id==4)quit=true;
        if(id>=10&&id<10+numCoats){pet.coat=id-10;pet.stopSounds();pet.resetGesture();onBakeTargetChanged();}
        if(id==55||id==78||id==116){pet.size=id;onBakeTargetChanged();}
        if(id==5){pet.shapes=!pet.shapes;if(pointer==0)applyPointer();}
        if(id==7)setBaked(!baked);
        if(id){
            settings(true);
            dirty=true;
            refreshSettings();
        }
    }
    std::wstring trayName() const {
        return elevated?tr(L"猫猫光标（管理员）",L"CatCursor (Administrator)")
                       :tr(L"猫猫光标",L"CatCursor");
    }
    void refreshTrayText(){
        if(paused){
            swprintf_s(tray.szTip,L"%s · %s",trayName().c_str(),tr(L"已暂停",L"Paused"));
        }else if(sleeping){
            swprintf_s(tray.szTip,L"%s · %s",trayName().c_str(),tr(L"熟睡中",L"Sleeping"));
        }else{
            swprintf_s(tray.szTip,L"%s",trayName().c_str());
        }
        if(tray.hWnd)Shell_NotifyIcon(NIM_MODIFY,&tray);
    }
    void refreshSettings(){
        if(!dialog)return;
        suppress=true;
        SetWindowTextW(dialog,tr(L"猫猫光标设置",L"CatCursor Settings"));
        SetDlgItemTextW(dialog,CtlLblLanguage,tr(L"语言",L"Language"));
        SetDlgItemTextW(dialog,CtlLblCoat,tr(L"动物",L"Animal"));
        SetDlgItemTextW(dialog,CtlLblSize,tr(L"大小",L"Size"));
        SetDlgItemTextW(dialog,CtlLblOpacity,tr(L"动物和毛线球不透明度",L"Pet and Yarn Opacity"));
        SetDlgItemTextW(dialog,CtlLblPointer,tr(L"指针模式",L"Pointer"));
        SetDlgItemTextW(dialog,CtlShapes,tr(L"指针形状随场景变化",L"Adaptive Pointer Shapes"));
        SetDlgItemTextW(dialog,CtlSounds,tr(L"动物音效",L"Animal Sounds"));
        SetDlgItemTextW(dialog,CtlEconomy,tr(L"使用本地烘焙数据（低 CPU）",L"Use Local Baked Frames (Low CPU)"));
        SetDlgItemTextW(dialog,CtlStartup,tr(L"开机静默自启",L"Launch Silently at Login"));
        SetDlgItemTextW(dialog,CtlUpdates,tr(L"更新提醒",L"Update Notifications"));
        SetDlgItemTextW(dialog,CtlClose,tr(L"关闭",L"Close"));
        SendDlgItemMessageW(dialog,CtlLanguage,CB_RESETCONTENT,0,0);
        for(const wchar_t* item:{L"简体中文",L"English"})
            SendDlgItemMessageW(dialog,CtlLanguage,CB_ADDSTRING,0,reinterpret_cast<LPARAM>(item));
        SendDlgItemMessageW(dialog,CtlLanguage,CB_SETCURSEL,english?1:0,0);
        SendDlgItemMessageW(dialog,CtlCoat,CB_RESETCONTENT,0,0);
        for(int i=0;i<numCoats;++i)
            SendDlgItemMessageW(dialog,CtlCoat,CB_ADDSTRING,0,reinterpret_cast<LPARAM>(coatTitle(i)));
        SendDlgItemMessageW(dialog,CtlCoat,CB_SETCURSEL,pet.coat,0);
        SendDlgItemMessageW(dialog,CtlSize,CB_RESETCONTENT,0,0);
        for(const wchar_t* item:{tr(L"小",L"Small"),tr(L"中",L"Medium"),tr(L"大",L"Large")})
            SendDlgItemMessageW(dialog,CtlSize,CB_ADDSTRING,0,reinterpret_cast<LPARAM>(item));
        SendDlgItemMessageW(dialog,CtlSize,CB_SETCURSEL,pet.size==55?0:pet.size==116?2:1,0);
        SendDlgItemMessageW(dialog,CtlOpacity,TBM_SETPOS,TRUE,opacity);
        wchar_t label[16];swprintf_s(label,L"%d%%",opacity);
        SetDlgItemTextW(dialog,CtlOpacityLabel,label);
        SendDlgItemMessageW(dialog,CtlPointer,CB_RESETCONTENT,0,0);
        for(const wchar_t* item:{tr(L"激光光标",L"Laser Cursor"),
                                 tr(L"系统指针",L"System Pointer"),
                                 tr(L"系统指针和红点",L"System Pointer and Laser Dot")})
            SendDlgItemMessageW(dialog,CtlPointer,CB_ADDSTRING,0,reinterpret_cast<LPARAM>(item));
        SendDlgItemMessageW(dialog,CtlPointer,CB_SETCURSEL,pointer,0);
        CheckDlgButton(dialog,CtlShapes,pet.shapes?BST_CHECKED:BST_UNCHECKED);
        EnableWindow(GetDlgItem(dialog,CtlShapes),pointer==0);
        CheckDlgButton(dialog,CtlSounds,sounds?BST_CHECKED:BST_UNCHECKED);
        CheckDlgButton(dialog,CtlEconomy,baked?BST_CHECKED:BST_UNCHECKED);
        CheckDlgButton(dialog,CtlStartup,startup::state(startup::command())==startup::State::on?BST_CHECKED:BST_UNCHECKED);
        CheckDlgButton(dialog,CtlUpdates,updatesEnabled?BST_CHECKED:BST_UNCHECKED);
        SetDlgItemTextW(dialog,CtlPause,paused?tr(L"恢复",L"Resume"):tr(L"暂停",L"Pause"));
        SetDlgItemTextW(dialog,CtlHint,bakeHint().c_str());
        suppress=false;
    }
    void onOpacityScroll(HWND bar){
        if(!dialog||suppress||bar!=GetDlgItem(dialog,CtlOpacity))return;
        int v=std::clamp(int(SendDlgItemMessageW(dialog,CtlOpacity,TBM_GETPOS,0,0)),10,100);
        if(v==opacity)return;
        opacity=v;pet.opacity=v;
        wchar_t label[16];swprintf_s(label,L"%d%%",v);
        SetDlgItemTextW(dialog,CtlOpacityLabel,label);
        dirty=true;
        settings(true);
    }
    void onSettingsCommand(WPARAM wp){
        int id=LOWORD(wp),code=HIWORD(wp);
        if(suppress||!dialog)return;
        if(code==CBN_SELCHANGE&&id==CtlLanguage){
            int i=int(SendDlgItemMessageW(dialog,CtlLanguage,CB_GETCURSEL,0,0));
            bool en=i==1;
            if(en!=english){
                english=en;gEnglish=en;
                settings(true);
                refreshSettings();
                refreshTrayText();
            }
        }else if(code==CBN_SELCHANGE&&id==CtlCoat){
            int i=int(SendDlgItemMessageW(dialog,CtlCoat,CB_GETCURSEL,0,0));
            if(i>=0&&i<numCoats&&i!=pet.coat){
                pet.coat=i;pet.stopSounds();pet.resetGesture();
                dirty=true;settings(true);onBakeTargetChanged();
            }
        }else if(code==CBN_SELCHANGE&&id==CtlSize){
            static constexpr int sizes[3]={55,78,116};
            int i=int(SendDlgItemMessageW(dialog,CtlSize,CB_GETCURSEL,0,0));
            if(i>=0&&i<3&&pet.size!=sizes[i]){pet.size=sizes[i];dirty=true;settings(true);onBakeTargetChanged();}
        }else if(code==CBN_SELCHANGE&&id==CtlPointer){
            int i=int(SendDlgItemMessageW(dialog,CtlPointer,CB_GETCURSEL,0,0));
            if(i>=0&&i<3&&i!=pointer){
                pointer=i;applyPointer();
                EnableWindow(GetDlgItem(dialog,CtlShapes),pointer==0);
                dirty=true;settings(true);
            }
        }else if(code==BN_CLICKED){
            if(id==CtlShapes){
                pet.shapes=IsDlgButtonChecked(dialog,CtlShapes)==BST_CHECKED;
                if(pointer==0)applyPointer();
                settings(true);
            }else if(id==CtlSounds){
                sounds=IsDlgButtonChecked(dialog,CtlSounds)==BST_CHECKED;
                pet.voice=sounds;
                if(!sounds)pet.stopSounds();
                settings(true);
            }else if(id==CtlEconomy){
                setBaked(IsDlgButtonChecked(dialog,CtlEconomy)==BST_CHECKED);
                settings(true);
            }else if(id==CtlStartup){
                startup::toggle(dialog,startup::command());
                refreshSettings();
            }else if(id==CtlUpdates){
                updatesEnabled=IsDlgButtonChecked(dialog,CtlUpdates)==BST_CHECKED;
                settings(true);
                if(updatesEnabled){
                    scheduleUpdates();
                }else if(control){
                    KillTimer(control,kUpdateTimerId);
                }
            }else if(id==CtlPause){
                pause();
            }else if(id==CtlClose){
                DestroyWindow(dialog);
            }
        }
    }
    static INT_PTR CALLBACK settingsProc(HWND w,UINT msg,WPARAM wp,LPARAM lp){
        App* self=reinterpret_cast<App*>(GetWindowLongPtrW(w,GWLP_USERDATA));
        if(msg==WM_INITDIALOG){
            self=reinterpret_cast<App*>(lp);
            SetWindowLongPtrW(w,GWLP_USERDATA,reinterpret_cast<LONG_PTR>(self));
            self->dialog=w;
            self->refreshSettings();
            SetTimer(w,1,300,nullptr);
            return TRUE;
        }
        if(!self)return FALSE;
        try{
            if(msg==WM_COMMAND){self->onSettingsCommand(wp);return TRUE;}
            if(msg==WM_HSCROLL){self->onOpacityScroll(reinterpret_cast<HWND>(lp));return TRUE;}
            if(msg==WM_TIMER&&wp==1){
                SetDlgItemTextW(w,CtlHint,self->bakeHint().c_str());
                return TRUE;
            }
            if(msg==WM_CLOSE){DestroyWindow(w);return TRUE;}
            if(msg==WM_DESTROY){KillTimer(w,1);if(self->dialog==w)self->dialog=nullptr;return TRUE;}
        }catch(...){ccLog(L"exception in settings dialog msg=0x%04X",msg);}
        return FALSE;
    }
    void openSettings(){
        if(dialog){
            ShowWindow(dialog,SW_SHOWNORMAL);SetForegroundWindow(dialog);refreshSettings();
            return;
        }
        dialog=CreateDialogParamW(instance,MAKEINTRESOURCEW(kSettingsDialog),nullptr,settingsProc,reinterpret_cast<LPARAM>(this));
        if(!dialog){ccLog(L"settings: CreateDialogParam failed err=%lu",GetLastError());return;}
        ShowWindow(dialog,SW_SHOWNORMAL);
        SetForegroundWindow(dialog);
    }
    bool moved() const {
        POINT p{};
        return GetCursorPos(&p) && (p.x!=pet.last.x || p.y!=pet.last.y);
    }
    // Relaunch this exe elevated (UAC): only an administrator CatCursor can
    // read raw input while an elevated window is in the foreground. The new
    // instance starts with --elevated and waits for our single-instance mutex.
    void relaunchElevated(){
        wchar_t exe[MAX_PATH]{};
        GetModuleFileNameW(nullptr,exe,MAX_PATH);
        SHELLEXECUTEINFOW si{};
        si.cbSize=sizeof(si);
        si.fMask=SEE_MASK_NOCLOSEPROCESS|SEE_MASK_FLAG_NO_UI;
        si.lpVerb=L"runas";
        si.lpFile=exe;
        si.lpParameters=L"--elevated";
        si.nShow=SW_SHOWNORMAL;
        if(ShellExecuteExW(&si)){
            if(si.hProcess)CloseHandle(si.hProcess);
            quit=true;
        }
    }
    // Start a background check against the project's GitHub Releases. The
    // worker only knows the hidden control HWND, so a failing/exiting window
    // can never leave it touching freed App state.
    void checkForUpdates(){
        if(benchmark||!updatesEnabled||updateChecking.exchange(true))return;
        HWND target=control;
        std::thread([target]{
            std::wstring current=updates::executableVersion();
            auto* result=new updates::CheckResult(updates::fetchLatestRelease(current));
            if(!PostMessageW(target,kUpdateDoneMessage,0,reinterpret_cast<LPARAM>(result)))
                delete result;
        }).detach();
    }
    void scheduleUpdates(){
        if(benchmark||!updatesEnabled)return;
        SetTimer(control,kUpdateTimerId,kUpdateCheckIntervalMs,nullptr);
        checkForUpdates();
    }
    void showUpdateDialog(const updates::CheckResult& result){
        if(updateDialogOpen||!updatesEnabled)return;
        updateDialogOpen=true;
        wchar_t content[512]{};
        swprintf_s(content,
            tr(L"当前版本为 %ls，新版本为 %ls。请前往 GitHub 下载适合 Windows 的压缩包。选择「稍后提醒」将在 24 小时后再次检查。",
               L"You are using %ls. %ls is available on GitHub. Choose Remind Me Later to check again in 24 hours."),
            result.current.c_str(),result.tag.c_str());
        TASKDIALOG_BUTTON buttons[]={
            {1001,tr(L"打开发布页",L"Open Release Page")},
            {1002,tr(L"稍后提醒",L"Remind Me Later")}
        };
        TASKDIALOGCONFIG config{};
        config.cbSize=sizeof(config);
        config.hwndParent=dialog?dialog:control;
        config.dwFlags=TDF_ALLOW_DIALOG_CANCELLATION;
        config.pszWindowTitle=tr(L"猫猫光标",L"CatCursor");
        config.pszMainIcon=TD_INFORMATION_ICON;
        config.pszMainInstruction=tr(L"猫猫光标有新版本",L"CatCursor Update Available");
        config.pszContent=content;
        config.pButtons=buttons;
        config.cButtons=2;
        config.nDefaultButton=1001;
        int clicked=0;
        HRESULT hr=TaskDialogIndirect(&config,nullptr,nullptr,&clicked);
        if(SUCCEEDED(hr)&&clicked==1001){
            ShellExecuteW(nullptr,L"open",result.url.c_str(),nullptr,nullptr,SW_SHOWNORMAL);
        }else if(FAILED(hr)){
            int answer=MessageBoxW(dialog?dialog:control,content,
                tr(L"猫猫光标有新版本",L"CatCursor Update Available"),
                MB_YESNO|MB_ICONINFORMATION);
            if(answer==IDYES)
                ShellExecuteW(nullptr,L"open",result.url.c_str(),nullptr,nullptr,SW_SHOWNORMAL);
        }
        if(control&&updatesEnabled)SetTimer(control,kUpdateTimerId,kUpdateCheckIntervalMs,nullptr);
        updateDialogOpen=false;
    }
    void onUpdateResult(updates::CheckResult* raw){
        std::unique_ptr<updates::CheckResult> result(raw);
        updateChecking=false;
        if(!result||!result->ok||!result->newer||benchmark||!updatesEnabled)return;
        showUpdateDialog(*result);
    }
    // Once per run: if the foreground window belongs to a higher-integrity
    // process, explain why wheel/click animations stopped and offer the fix.
    void hintElevatedWindow(double t){
        if(elevated||hinted||t-hintTime<.6)return;
        hintTime=t;
        HWND fg=GetForegroundWindow();
        DWORD pid=0;
        if(fg)GetWindowThreadProcessId(fg,&pid);
        HANDLE p=pid?OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid):nullptr;
        if(!p)return;
        DWORD level=integrityLevel(p);
        CloseHandle(p);
        if(level<=selfIL)return;
        hinted=true;
        NOTIFYICONDATA n{};
        n.cbSize=sizeof(n);n.hWnd=control;n.uID=1;n.uFlags=NIF_INFO;n.dwInfoFlags=NIIF_INFO;
        wcscpy_s(n.szInfoTitle,tr(L"猫猫光标",L"CatCursor"));
        wcscpy_s(n.szInfo,tr(
            L"当前窗口以管理员身份运行，猫猫收不到滚轮和点击。可右键托盘图标选择“以管理员身份重启”。",
            L"The foreground window is running as administrator, so CatCursor cannot receive wheel or click input. Right-click the tray icon and choose “Restart as Administrator”."));
        Shell_NotifyIcon(NIM_MODIFY,&n);
    }
    // Touchpad scrolling does not always reach us as mouse input: for some
    // apps (豆包) Windows turns a two-finger scroll into "high precision wheel"
    // raw input, but pointer-aware apps (Chrome, Firefox, WorkBuddy/Electron)
    // consume it as WM_POINTERWHEEL and emit no wheel raw event at all. The
    // Windows Precision Touchpad HID collection (usage 0x0D/0x05) reports the
    // raw finger contacts globally, so read those directly and turn
    // two-finger swipes into the same roll animation.
    struct PtpDev {
        HANDLE h=nullptr;
        std::vector<BYTE> raw;
        PHIDP_PREPARSED_DATA pp=nullptr;
        USHORT links=0;
        double rangeX=0,rangeY=0;
    };
    std::vector<PtpDev> ptp;
    bool ptpTrack=false;
    double ptpPrevX=0,ptpPrevY=0,ptpAccX=0,ptpAccY=0,ptpAccT=-1,ptpLast=-10;
    PtpDev* ptpDevice(HANDLE h){
        for(auto& d:ptp)if(d.h==h)return d.pp?&d:nullptr;
        PtpDev d;d.h=h;
        UINT sz=0;
        if(GetRawInputDeviceInfoW(h,RIDI_PREPARSEDDATA,nullptr,&sz)!=UINT(-1)&&sz){
            d.raw.resize(sz);
            if(GetRawInputDeviceInfoW(h,RIDI_PREPARSEDDATA,d.raw.data(),&sz)!=UINT(-1)){
                d.pp=reinterpret_cast<PHIDP_PREPARSED_DATA>(d.raw.data());
                HIDP_CAPS caps{};
                if(HidP_GetCaps(d.pp,&caps)!=HIDP_STATUS_SUCCESS||caps.UsagePage!=0x0D||caps.Usage!=0x05){
                    d.pp=nullptr;
                }else{
                    d.links=caps.NumberLinkCollectionNodes;
                    USHORT n=caps.NumberInputValueCaps;
                    std::vector<HIDP_VALUE_CAPS> vc(n?n:1);
                    if(n&&HidP_GetValueCaps(HidP_Input,vc.data(),&n,d.pp)==HIDP_STATUS_SUCCESS)
                        for(USHORT i=0;i<n;i++){
                            if(vc[i].IsRange||vc[i].UsagePage!=0x01)continue;
                            if(vc[i].NotRange.Usage==0x30&&!d.rangeX)d.rangeX=vc[i].LogicalMax;
                            if(vc[i].NotRange.Usage==0x31&&!d.rangeY)d.rangeY=vc[i].LogicalMax;
                        }
                    if(d.rangeX<=0)d.rangeX=4096;
                    if(d.rangeY<=0)d.rangeY=4096;
                }
            }
        }
        ptp.push_back(std::move(d));
        return ptp.back().pp?&ptp.back():nullptr;
    }
    void touchInput(const RAWINPUT* ri){
        const auto& hd=ri->data.hid;
        if(!hd.dwSizeHid||!hd.dwCount)return;
        PtpDev* d=ptpDevice(ri->header.hDevice);
        if(!d)return;
        double t=now();
        for(DWORD c=0;c<hd.dwCount;c++){
            const BYTE* report=hd.bRawData+c*hd.dwSizeHid;
            double sx=0,sy=0;int n=0;
            for(USHORT link=1;link<d->links&&n<16;link++){
                USHORT us[16];ULONG un=16;
                if(HidP_GetUsages(HidP_Input,0x0D,link,us,&un,d->pp,(PCHAR)report,hd.dwSizeHid)!=HIDP_STATUS_SUCCESS)continue;
                bool tip=false;
                for(ULONG k=0;k<un;k++)if(us[k]==0x42)tip=true;
                if(!tip)continue;
                ULONG x=0,y=0;
                if(HidP_GetUsageValue(HidP_Input,0x01,link,0x30,&x,d->pp,(PCHAR)report,hd.dwSizeHid)!=HIDP_STATUS_SUCCESS)continue;
                if(HidP_GetUsageValue(HidP_Input,0x01,link,0x31,&y,d->pp,(PCHAR)report,hd.dwSizeHid)!=HIDP_STATUS_SUCCESS)continue;
                sx+=x;sy+=y;n++;
            }
            if(n!=2){ptpTrack=false;ptpAccX=ptpAccY=0;continue;}
            double cx=sx/2,cy=sy/2;
            if(ptpTrack&&t-ptpLast<.12){
                double dx=(cx-ptpPrevX)/d->rangeX,dy=(cy-ptpPrevY)/d->rangeY;
                // Ignore implausible single-frame jumps (contact re-ordering).
                if(std::fabs(dx)<.25&&std::fabs(dy)<.25){ptpAccX+=dx;ptpAccY+=dy;}
            }else{
                ptpAccX=ptpAccY=0;ptpAccT=t;
            }
            ptpTrack=true;ptpPrevX=cx;ptpPrevY=cy;ptpLast=t;
            // Only count motion within a half-second window so slow drift of
            // resting fingers cannot accumulate into a scroll.
            if(t-ptpAccT>.5){ptpAccX=ptpAccY=0;ptpAccT=t;}
            // ~4% of the touchpad span: a real swipe reaches it within a few
            // frames while ghost edge contacts stay below 2%.
            constexpr double threshold=.04;
            if(std::fabs(ptpAccY)>=threshold||std::fabs(ptpAccX)>=threshold){
                ptpAccX=ptpAccY=0;ptpAccT=t;
                if(pet.action.kind!=black_roll.kind||t-pet.actionTime>=.64){
                    pet.play(black_roll,.64,t);dirty=true;
                }
            }
        }
    }
    std::vector<BYTE> rawbuf;
    void onVolume(bool up){
        if(paused||benchmark)return;
        double t=now();
        if(pet.drag)return;
        pet.play(black_meow,1.1,t);
        if(sounds)pet.sound.call(audio::packForCoat(coats[pet.coat].key),up,t,volume.audibleNow());
        dirty=true;
    }
    void input(HRAWINPUT h){
        if(paused||benchmark)return;
        UINT len=0;
        GetRawInputData(h,RID_INPUT,nullptr,&len,sizeof(RAWINPUTHEADER));
        if(len<sizeof(RAWINPUT))len=sizeof(RAWINPUT);
        if(rawbuf.size()<len)rawbuf.resize(len);
        if(GetRawInputData(h,RID_INPUT,rawbuf.data(),&len,sizeof(RAWINPUTHEADER))==UINT(-1))return;
        auto* ri=reinterpret_cast<RAWINPUT*>(rawbuf.data());
        if(ri->header.dwType==RIM_TYPEHID){touchInput(ri);return;}
        auto& m=ri->data.mouse;
        auto f=m.usButtonFlags;
        if(!f&&!m.lLastX&&!m.lLastY&&!(m.usFlags&MOUSE_MOVE_ABSOLUTE))return;
        // Raw motion can continue with a clipped pointer, e.g. in a game.
        if(!f && sleeping && !moved())return;
        dirty=true;
        if(!f)return;
        double t=now();
        if(f&RI_MOUSE_LEFT_BUTTON_DOWN){
            GetCursorPos(&down);held=true;pet.resetGesture();pet.play(black_pawLeft,.42,t);
        }
        if(f&RI_MOUSE_LEFT_BUTTON_UP){
            held=false;pet.drop(t);
            if(pointer==0)laser.set(1);
        }
        if(f&RI_MOUSE_RIGHT_BUTTON_DOWN)pet.play(black_pawRight,.42,t);
        if(f&RI_MOUSE_MIDDLE_BUTTON_DOWN)pet.play(black_pawBoth,.52,t);
        if(f&(RI_MOUSE_WHEEL|RI_MOUSE_HWHEEL)){
            if(pet.action.kind!=black_roll.kind || t-pet.actionTime>=.64)
                pet.play(black_roll,.64,t);
        }
    }
    static LRESULT CALLBACK proc(HWND w,UINT msg,WPARAM wp,LPARAM lp){
        auto self=reinterpret_cast<App*>(GetWindowLongPtr(w,GWLP_USERDATA));
        if(self)try{
            if(msg==WM_INPUT)self->input(reinterpret_cast<HRAWINPUT>(lp));
            if(msg==WM_DISPLAYCHANGE || (msg==WM_DPICHANGED && w==self->control) ||
               (msg==WM_POWERBROADCAST && wp==PBT_APMRESUMEAUTOMATIC)){
                self->pet.screen=nullptr;
                self->dirty=true;
            }
            if(msg==WM_WTSSESSION_CHANGE){
                if(wp==WTS_SESSION_LOCK)ccLog(L"session locked");
                if(wp==WTS_SESSION_UNLOCK)self->wakeUp(L"session unlock");
            }
            if(msg==WM_POWERBROADCAST && (wp==PBT_APMRESUMEAUTOMATIC||wp==PBT_APMRESUMESUSPEND))
                self->wakeUp(L"power resume");
            if(msg==WM_APP+1 && !self->benchmark){
                if(lp==WM_RBUTTONUP)self->menu();
                if(lp==WM_LBUTTONDBLCLK)self->pause();
            }
            if(msg==self->taskbar&&!self->benchmark)Shell_NotifyIcon(NIM_ADD,&self->tray);
            if(msg==self->repairMessage && !self->benchmark)self->repairOverlay();
            if(msg==self->bakeDoneMessage && !self->benchmark)self->finishBake(uint64_t(wp));
            if(msg==kUpdateDoneMessage && !self->benchmark)
                self->onUpdateResult(reinterpret_cast<updates::CheckResult*>(lp));
            if(msg==WM_TIMER && wp==kUpdateTimerId && !self->benchmark)
                self->checkForUpdates();
            if(msg==kVolumeMessage&&!self->benchmark)self->onVolume(wp!=0);
            if(msg==kDeviceMessage&&!self->benchmark)self->volume.reattach();
            if(msg==kMuteMessage&&!self->benchmark)self->pet.stopSounds();
            if(msg==WM_CLOSE||msg==WM_ENDSESSION){
                ccLog(msg==WM_CLOSE?L"quit: WM_CLOSE":L"quit: WM_ENDSESSION");
                self->quit=true;return 0;
            }
        }catch(...){ccLog(L"exception in window proc msg=0x%04X",msg);self->failed=self->quit=true;}
        return DefWindowProc(w,msg,wp,lp);
    }
    void init(HINSTANCE hinst){
        instance=hinst;
        pet.supply.init();
        pet.supply.setBakedMode(baked);
        WNDCLASS cls{};
        cls.lpfnWndProc=proc;cls.hInstance=hinst;cls.lpszClassName=L"CatCursor.Native";
        check(RegisterClass(&cls)!=0);
        auto window=[&](DWORD extra){
            HWND w=CreateWindowEx(WS_EX_TOOLWINDOW|extra,cls.lpszClassName,L"CatCursor",
                WS_POPUP,0,0,1,1,nullptr,nullptr,hinst,nullptr);
            check(w!=nullptr);
            SetWindowLongPtr(w,GWLP_USERDATA,reinterpret_cast<LONG_PTR>(this));
            return w;
        };
        control=window(0);
        DWORD overlay=WS_EX_NOACTIVATE|WS_EX_TRANSPARENT|WS_EX_LAYERED|WS_EX_TOPMOST;
        pet.yarn.hwnd=window(overlay);pet.cat.hwnd=window(overlay);dot.hwnd=window(overlay);
        initDotSprite();
        INITCOMMONCONTROLSEX icc{sizeof(icc),ICC_BAR_CLASSES|ICC_STANDARD_CLASSES};
        InitCommonControlsEx(&icc);
        timer=CreateWaitableTimerEx(nullptr,nullptr,CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,TIMER_ALL_ACCESS);
        if(!timer)timer=CreateWaitableTimer(nullptr,FALSE,nullptr);
        check(timer!=nullptr);
        // Include the real recovery process in measurements. Its event stays
        // unset for the whole benchmark, so neither process changes the cursor.
        laser.init();
        if(benchmark)return;
        activeInstance=this;
        foregroundHook=SetWinEventHook(EVENT_SYSTEM_FOREGROUND,EVENT_SYSTEM_FOREGROUND,nullptr,
            onForegroundChanged,0,0,WINEVENT_OUTOFCONTEXT|WINEVENT_SKIPOWNPROCESS);
        if(!foregroundHook)ccLog(L"SetWinEventHook failed err=%lu",GetLastError());
        wchar_t folder[MAX_PATH]{};
        GetEnvironmentVariable(L"LOCALAPPDATA",folder,MAX_PATH);
        prefs=std::wstring(folder)+L"\\CatCursor";
        CreateDirectory(prefs.c_str(),nullptr);prefs+=L"\\preferences.txt";
        settings(false);
        pet.supply.setBakedMode(baked);
        elevated=isElevated();
        selfIL=integrityLevel(GetCurrentProcess());
        ccLog(L"start: args=[%ls] elevated=%d",GetCommandLineW(),elevated?1:0);
        if(!WTSRegisterSessionNotification(control,NOTIFY_FOR_THIS_SESSION))
            ccLog(L"WTSRegisterSessionNotification failed err=%lu",GetLastError());
        pet.sound.init();
        volume.start(control);
        listen(true);
        tray.cbSize=sizeof(tray);tray.hWnd=control;tray.uID=1;
        tray.uFlags=NIF_MESSAGE|NIF_ICON|NIF_TIP;tray.uCallbackMessage=WM_APP+1;
        tray.hIcon=LoadIcon(hinst,MAKEINTRESOURCE(101));
        wcscpy_s(tray.szTip,trayName().c_str());
        check(Shell_NotifyIcon(NIM_ADD,&tray)!=FALSE);
        applyPointer();
        scheduleUpdates();
    }
    ~App(){
        ccLog(L"exit: destructor, restoring cursor");
        cancelBake();
        pet.stopSounds();
        if(control)KillTimer(control,kUpdateTimerId);
        if(foregroundHook){UnhookWinEvent(foregroundHook);foregroundHook=nullptr;}
        if(activeInstance==this)activeInstance=nullptr;
        if(dialog){DestroyWindow(dialog);dialog=nullptr;}
        laser.set(0);
        if(tray.hWnd)Shell_NotifyIcon(NIM_DELETE,&tray);
        if(timer)CloseHandle(timer);
        for(auto w:{dot.hwnd,pet.cat.hwnd,pet.yarn.hwnd,control})if(w)DestroyWindow(w);
    }
    // After a session unlock or a resume from sleep the desktop may have
    // reloaded the default cursor scheme and a layered window's content may
    // be gone, so reinstall the laser cursors and force all layers to be
    // pushed again (Layer::show does UpdateLayeredWindow + ShowWindow).
    void wakeUp(const wchar_t* why){
        pet.screen=nullptr;dirty=true;
        if(!paused){
            pet.cat.last=-1;pet.yarn.last=-1;dot.last=-1;
            if(pointer==0){
                laser.setAdaptive(pet.shapes);
                laser.reapply();
            }else{
                laser.set(0);
                if(pointer!=2)dot.hide();
            }
            keepTopmost();
        }
        ccLog(L"wake (%ls)",why);
    }
    // Topmost is a one-shot style at creation: if Windows or another window
    // manager repositions the overlay after a non-topmost window (or rewrites
    // its extended style) the WS_EX_TOPMOST bit is silently cleared and the
    // cat sits behind every normal window for good. Re-assert it whenever it
    // goes missing, and re-show a layer that should still be visible.
    void keepTopmost(){
        if(paused)return;
        for(Layer* layer:{&pet.yarn,&pet.cat,&dot}){
            HWND w=layer->hwnd;
            if(!w)continue;
            if(!(GetWindowLongPtr(w,GWL_EXSTYLE)&WS_EX_TOPMOST))
                SetWindowPos(w,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER|SWP_NOSENDCHANGING);
            if(layer->last!=-1 && !IsWindowVisible(w))
                ShowWindow(w,SW_SHOWNOACTIVATE);
        }
        // Keep the cat above the yarn and the red pointer dot above both.
        if(pet.yarn.last!=-1 && pet.cat.hwnd)
            SetWindowPos(pet.cat.hwnd,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER|SWP_NOSENDCHANGING);
        if(dot.last!=-1 && dot.hwnd)
            SetWindowPos(dot.hwnd,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER|SWP_NOSENDCHANGING);
    }
    void repairOverlay(){ keepTopmost(); }
    void run(){
        double last=-1,deadline=0,armed=-1,report=0,shortest=1,worst=0,lastHealth=-10;
        int frames=0,total=0;
        double nextProbe=0;
        int sleepFrames=0;
        HANDLE waits[]{timer,laser.guard};
        double start=now();
        while(!quit){
            MSG msg;
            for(int i=0;i<64 && PeekMessage(&msg,nullptr,0,0,PM_REMOVE);++i){
                if(dialog && IsDialogMessageW(dialog,&msg))continue;
                TranslateMessage(&msg);DispatchMessage(&msg);
            }
            if(quit)break;
            double t=now();
            if(!paused){
                // Window-manager z-order/style can be changed without any
                // notification we subscribe to; a cheap 2 s fallback covers the
                // gaps while the foreground hook handles the common case.
                if(t-lastHealth>=2){ repairOverlay(); lastHealth=t; }
                const double interval=1./60;
                // WM_INPUT normally wakes us immediately. Also detect remote
                // or programmatic cursor moves without scheduling new frames.
                if(sleeping && t>=nextProbe){
                    nextProbe=t+1;
                    bool changed=idleTest ? t-start>=18 : moved();
                    if(changed)dirty=true;
                }
                if(dirty){
                    if(sleeping){report=t;frames=0;worst=0;}
                    sleeping=false;
                    deadline=last+interval;
                    dirty=false;
                }
                if(!sleeping && t>=deadline && t-last>=interval){
                    POINT p=pet.last;GetCursorPos(&p);
                    if(benchmark){
                        double u=t-start;
                        if(u>=(idleTest?20:10)){
                            std::ofstream out("benchmark.txt");
                            out<<"seconds "<<u<<" frames "<<total<<" fps "<<total/u<<" minimum_interval_ms "<<shortest*1000<<"\n";
                            if(idleTest){
                                out<<"sleep_frames "<<sleepFrames<<"\n";
                                check(sleepFrames==0 && pet.last.x==760);
                            }
                            check(shortest>=interval && total>0);break;
                        }
                        if(idleTest){
                            // Hold still until t=18 s, then check the wake path.
                            p={u>=18?760L:700L,600};
                            if(u>=9 && u<18)++sleepFrames;
                        }else{
                            p={LONG(700+350*sin(u*4)),LONG(600+210*sin(u*6))};
                            pet.drag=u>=3&&u<6;
                            if(u>=6&&pet.released<0)pet.released=t;
                            if(u>=8&&pet.actionTime<0)pet.play(black_roll,.64,t);
                        }
                    }else{
                        if(held && !(GetAsyncKeyState(VK_LBUTTON)&0x8000)){
                            held=false;pet.drop(t);
                        }
                        if(held && std::hypot(p.x-down.x,p.y-down.y)>=3)pet.drag=true;
                    }
                    double dt=std::clamp(t-last,.001,.1);
                    double period=pet.render(p,t,dt);
                    if(!benchmark)ensureBake();
                    if(!benchmark){
                        if(pointer==0)laser.set(1);
                        updateDot(p,!pet.drag);
                        hintElevatedWindow(t);
                    }
                    if(total){
                        double gap=t-last;
                        shortest=std::min(shortest,gap);
                        worst=std::max(worst,gap);
                    }
                    ++total;++frames;last=t;deadline=t+std::max(interval,period);
                    if(period==0){
                        sleeping=true;
                        nextProbe=t+1;
                        pet.supply.clear();
                        if(armed>=0)CancelWaitableTimer(timer);
                        armed=-1;
                        if(!benchmark){
                            swprintf_s(tray.szTip,L"%s · %s",trayName().c_str(),
                                tr(L"熟睡中",L"Sleeping"));
                            Shell_NotifyIcon(NIM_MODIFY,&tray);
                        }
                    }else if(!benchmark&&t-report>=2){
                        fps=frames/(t-report);frames=0;report=t;
                        if(bake){
                            int bt=bake->total,bd=bake->done.load();
                            swprintf_s(tray.szTip,L"%s · %s %d%% (%d/%d)",trayName().c_str(),
                                tr(L"本地烘焙",L"Baking"),
                                bt>0?bd*100/bt:0,bd,bt);
                        }else{
                            swprintf_s(tray.szTip,L"%s · %.1f FPS · %s %.0f ms",
                                trayName().c_str(),fps,
                                tr(L"最长帧间隔",L"Longest frame"),worst*1000);
                        }
                        worst=0;
                        Shell_NotifyIcon(NIM_MODIFY,&tray);
                    }
                }
                // Never catch up with a burst after a missed deadline.
                if(!sleeping && armed!=deadline){
                    LARGE_INTEGER due;
                    due.QuadPart=-std::max(1LL,(long long)std::ceil((deadline-now())*1e7));
                    check(SetWaitableTimer(timer,&due,0,nullptr,nullptr,FALSE)!=FALSE);
                    armed=deadline;
                }
            }else armed=-1;
            DWORD timeout=sleeping&&!paused?DWORD(std::max(1.,std::ceil((nextProbe-now())*1000))):INFINITE;
            DWORD result=MsgWaitForMultipleObjectsEx(2,waits,timeout,QS_ALLINPUT,MWMO_INPUTAVAILABLE);
            if(result==WAIT_OBJECT_0)armed=-1;
            check(result!=WAIT_FAILED && result!=WAIT_OBJECT_0+1);
        }
        ccLog(L"main loop finished: quit=%d failed=%d",quit?1:0,failed?1:0);
        check(!failed);
    }
};

int WINAPI wWinMain(HINSTANCE instance,HINSTANCE,LPWSTR args,int){
    if(!wcsncmp(args,L"--guard ",8))return guardMain(args);
    if(!wcscmp(args,L"--restore"))return restoreScheme()?0:1;
    // --elevated: started from the tray menu's "restart as administrator"; the
    // previous instance is still exiting, so give its mutex time to vanish.
    int tries=wcsstr(args,L"--elevated")?150:1;
    // Benchmarks never install cursors or listen to input, so they get their
    // own mutex and can run while a real CatCursor instance is in the tray.
    bool benchmark=!wcscmp(args,L"--benchmark")||!wcscmp(args,L"--benchmark-30")||
                   !wcscmp(args,L"--benchmark-baked")||!wcscmp(args,L"--benchmark-idle");
    HANDLE single=nullptr;
    bool taken=false;
    for(int i=0;i<tries;i++){
        single=CreateMutex(nullptr,FALSE,benchmark?L"Local\\CatCursor.Windows.Bench":L"Local\\CatCursor.Windows");
        if(!single)return 2;
        taken=GetLastError()==ERROR_ALREADY_EXISTS;
        if(!taken)break;
        CloseHandle(single);single=nullptr;
        Sleep(40);
    }
    if(taken||!single)return 2;
    if(FAILED(CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED)))return 1;
    int code=0;
    try{
        App app;
        app.idleTest=!wcscmp(args,L"--benchmark-idle");
        app.baked=!wcscmp(args,L"--benchmark-30")||!wcscmp(args,L"--benchmark-baked");
        app.benchmark=app.idleTest||app.baked||!wcscmp(args,L"--benchmark");
        app.init(instance);app.run();
    }catch(...){
        code=1;
        ccLog(L"fatal: exception escaped main loop");
        if(!*args)MessageBox(nullptr,L"猫猫光标运行失败，已尝试恢复系统指针。",L"猫猫光标",MB_ICONERROR);
    }
    ccLog(L"process exit code=%d",code);
    CoUninitialize();CloseHandle(single);return code;
}
