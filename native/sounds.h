#pragma once
// Animal voices: per-species up/down/happy sound tables, embedded WAV loading
// and a two-voice XAudio2 mixer (voice + looping happy sound run independently,
// like the two AVAudioPlayer instances on macOS).
#include <windows.h>
#include <xaudio2.h>
#include <wrl/client.h>
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include "sound_ids.h"
#include "log.h"
#pragma comment(lib,"xaudio2.lib")

namespace audio {

struct Pack {
    const int* up; int upCount;
    const int* down; int downCount;
    int happy;
};

inline Pack packForCoat(const char* key) {
    static const int catUp[]{IDR_SND_MEOW1,IDR_SND_MEOW2,IDR_SND_MEOW3,IDR_SND_MEOW4};
    static const int catDown[]{IDR_SND_MEW1,IDR_SND_MEW2};
    static const int dogUp[]{IDR_SND_BARK1,IDR_SND_BARK2,IDR_SND_BARK3,IDR_SND_BARK4};
    static const int dogDown[]{IDR_SND_BOOF1,IDR_SND_BOOF2};
    static const int pugUp[]{IDR_SND_ARF1,IDR_SND_ARF2,IDR_SND_ARF3};
    static const int pugDown[]{IDR_SND_BOOF1,IDR_SND_BOOF2};
    static const int dachUp[]{IDR_SND_RUFF1,IDR_SND_RUFF2,IDR_SND_RUFF3};
    static const int dachDown[]{IDR_SND_BOOF1,IDR_SND_BOOF2};
    static const int retrUp[]{IDR_SND_WUF1,IDR_SND_WUF2,IDR_SND_WUF3};
    static const int retrDown[]{IDR_SND_BOOF1,IDR_SND_BOOF2};
    static const int hamsterUp[]{IDR_SND_SQUEAK1,IDR_SND_SQUEAK2,IDR_SND_SQUEAK3,IDR_SND_SQUEAK4};
    static const int hamsterDown[]{IDR_SND_PEEP1,IDR_SND_PEEP2};
    static const int rabbitUp[]{IDR_SND_THUMP1,IDR_SND_THUMP2,IDR_SND_THUMP3};
    static const int rabbitDown[]{IDR_SND_THUMPLOW1,IDR_SND_THUMPLOW2};
    if(key && !std::strcmp(key,"dog"))       return {dogUp,4,dogDown,2,IDR_SND_PANT};
    if(key && !std::strcmp(key,"pug"))       return {pugUp,3,pugDown,2,IDR_SND_PANT};
    if(key && !std::strcmp(key,"dachshund")) return {dachUp,3,dachDown,2,IDR_SND_PANT};
    if(key && !std::strcmp(key,"retriever")) return {retrUp,3,retrDown,2,IDR_SND_PANT};
    if(key && !std::strcmp(key,"hamster"))   return {hamsterUp,4,hamsterDown,2,IDR_SND_NIBBLE};
    if(key && !std::strcmp(key,"rabbit"))    return {rabbitUp,3,rabbitDown,2,IDR_SND_MUNCH};
    return {catUp,4,catDown,2,IDR_SND_PURR};
}

struct Wav {
    WAVEFORMATEX fmt{};
    const BYTE* data=nullptr;
    DWORD bytes=0;
    double seconds=0;
};

inline bool parseWav(const void* memory, DWORD length, Wav& out) {
    const BYTE* p=static_cast<const BYTE*>(memory);
    if(length<12||std::memcmp(p,"RIFF",4)||std::memcmp(p+8,"WAVE",4))return false;
    const BYTE* fmt=nullptr;DWORD fmtSize=0;
    DWORD pos=12;
    while(pos+8<=length){
        DWORD size=*reinterpret_cast<const DWORD*>(p+pos+4);
        const BYTE* body=p+pos+8;
        if(pos+8+size>length)break;
        if(!std::memcmp(p+pos,"fmt ",4)&&size>=16){fmt=body;fmtSize=size;}
        if(!std::memcmp(p+pos,"data",4)){out.data=body;out.bytes=size;}
        pos+=8+size+(size&1);
    }
    if(!fmt||!fmtSize||!out.data)return false;
    // Standard PCM fmt chunks are 16 bytes and omit cbSize; copy the fixed
    // part into a zero-initialised WAVEFORMATEX for XAudio2.
    std::memcpy(&out.fmt,fmt,16);
    out.fmt.cbSize=0;
    if(out.fmt.wFormatTag!=1||out.fmt.nChannels!=1||out.fmt.wBitsPerSample!=16||!out.fmt.nAvgBytesPerSec)return false;
    out.seconds=double(out.bytes)/out.fmt.nAvgBytesPerSec;
    return out.seconds>0;
}

inline bool loadWav(int resourceId,Wav& out) {
    HMODULE module=GetModuleHandleW(nullptr);
    HRSRC res=FindResourceW(module,MAKEINTRESOURCEW(resourceId),RT_RCDATA);
    if(!res)return false;
    HGLOBAL handle=LoadResource(module,res);
    if(!handle)return false;
    DWORD size=SizeofResource(module,res);
    const void* data=LockResource(handle);
    return data && parseWav(data,size,out);
}

class Player {
    Microsoft::WRL::ComPtr<IXAudio2> engine;
    IXAudio2MasteringVoice* master=nullptr;
    IXAudio2SourceVoice* voice=nullptr;
    IXAudio2SourceVoice* happy=nullptr;
    WAVEFORMATEX format{};
    bool ready=false;
    double lastUp=-10,lastDown=-10;
    bool happyOn=false;
    static void releaseVoice(IXAudio2SourceVoice*& v){
        if(v){v->Stop(0);v->FlushSourceBuffers();v->DestroyVoice();v=nullptr;}
    }
    void play(IXAudio2SourceVoice* v,const Wav& w,float volume,UINT32 loops=0){
        if(!v)return;
        v->Stop(0);v->FlushSourceBuffers();
        XAUDIO2_BUFFER buffer{};
        buffer.Flags=XAUDIO2_END_OF_STREAM;
        buffer.AudioBytes=w.bytes;
        buffer.pAudioData=w.data;
        buffer.LoopCount=loops;
        v->SetVolume(volume);
        if(FAILED(v->SubmitSourceBuffer(&buffer))||FAILED(v->Start(0)))
            ccLog(L"audio: playback failed");
    }
public:
    bool init(){
        if(ready)return true;
        // All shipped WAVs are 44.1 kHz mono 16-bit PCM (see Resources/Sounds).
        Wav probe;
        if(!loadWav(IDR_SND_MEOW1,probe)){ccLog(L"audio: missing WAV resources");return false;}
        format=probe.fmt;
        HRESULT r=XAudio2Create(&engine,0,XAUDIO2_DEFAULT_PROCESSOR);
        if(FAILED(r)){ccLog(L"audio: XAudio2Create failed 0x%08lX",r);return false;}
        r=engine->CreateMasteringVoice(&master);
        if(FAILED(r)){ccLog(L"audio: mastering voice failed 0x%08lX",r);return false;}
        for(IXAudio2SourceVoice** slot:{&voice,&happy}){
            r=engine->CreateSourceVoice(slot,&format);
            if(FAILED(r)){ccLog(L"audio: source voice failed 0x%08lX",r);releaseVoice(happy);releaseVoice(voice);return false;}
        }
        ready=true;
        return true;
    }
    ~Player(){
        releaseVoice(happy);releaseVoice(voice);
        if(master&&engine){engine->StopEngine();master->DestroyVoice();master=nullptr;}
        engine.Reset();
    }
    // A one-shot animal call with the upstream cooldowns (0.7 s up, 0.35 s down).
    void call(const Pack& pack,bool up,double now,bool audible){
        if(!ready||!audible||!pack.upCount)return;
        double& last=up?lastUp:lastDown;
        if(now-last<(up?.7:.35))return;
        last=now;
        int id=up?pack.up[std::rand()%pack.upCount]:pack.down[std::rand()%pack.downCount];
        Wav w;
        if(loadWav(id,w))play(voice,w,.65f);
    }
    // Happy sound loops for the 2.6 s purr360 action, independently of voices.
    void turn(const Pack& pack,double seconds){
        if(!ready)return;
        Wav w;
        if(!loadWav(pack.happy,w))return;
        UINT32 loops=UINT32(std::max(0.,std::ceil(seconds/w.seconds)-1.));
        if(loops>255)loops=255;
        play(happy,w,.45f,loops);
        happyOn=true;
    }
    void stopHappy(){
        if(happy){happy->Stop(0);happy->FlushSourceBuffers();}
        happyOn=false;
    }
    void stopAll(){
        stopHappy();
        if(voice){voice->Stop(0);voice->FlushSourceBuffers();}
        lastUp=lastDown=-10;
    }
    bool available()const{return ready;}
};

} // namespace audio