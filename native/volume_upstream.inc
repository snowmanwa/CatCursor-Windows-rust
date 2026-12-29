#pragma once
// Listens to the default output device's master volume and mute state through
// WASAPI. It never opens a capture stream and never records audio: only the
// scalar volume/mute notifications are observed. Changes are posted to the
// control window so all state changes stay on the UI thread.
#include <windows.h>
#include <mmdeviceapi.h>
#include <endpointvolume.h>
#include <propkey.h>
#include <wrl/client.h>
#include <atomic>
#include <cmath>
#include "log.h"

inline constexpr UINT kVolumeMessage=WM_APP+5;  // wParam: 1 = up, 0 = down
inline constexpr UINT kDeviceMessage=WM_APP+6;  // default render device changed
inline constexpr UINT kMuteMessage=WM_APP+7;    // output became muted / zero

class VolumeMonitor : public IAudioEndpointVolumeCallback, public IMMNotificationClient {
    std::atomic<ULONG> refs{1};
    HWND target=nullptr;
    Microsoft::WRL::ComPtr<IMMDeviceEnumerator> enumerator;
    Microsoft::WRL::ComPtr<IAudioEndpointVolume> endpoint;
    std::atomic<float> last{1.f};
    std::atomic<bool> hasLast{false};
    std::atomic<bool> audible{true};

    bool attach(){
        if(endpoint){
            endpoint->UnregisterControlChangeNotify(this);
            endpoint.Reset();
        }
        Microsoft::WRL::ComPtr<IMMDevice> device;
        if(FAILED(enumerator->GetDefaultAudioEndpoint(eRender,eConsole,&device))||!device){
            hasLast=false;
            return false;
        }
        if(FAILED(device->Activate(__uuidof(IAudioEndpointVolume),CLSCTX_ALL,nullptr,&endpoint))||!endpoint){
            hasLast=false;
            return false;
        }
        float value=1.f;BOOL mute=FALSE;
        endpoint->GetMasterVolumeLevelScalar(&value);
        endpoint->GetMute(&mute);
        // The initial value of a freshly attached device must never count as a
        // volume adjustment.
        last=value;hasLast=true;
        bool now=!mute&&value>0;
        bool was=audible.exchange(now);
        if(was&&!now&&target)PostMessageW(target,kMuteMessage,0,0);
        endpoint->RegisterControlChangeNotify(this);
        return true;
    }
public:
    bool start(HWND hwnd){
        target=hwnd;
        HRESULT r=CoCreateInstance(__uuidof(MMDeviceEnumerator),nullptr,CLSCTX_ALL,IID_PPV_ARGS(enumerator.GetAddressOf()));
        if(FAILED(r)||!enumerator){ccLog(L"volume: MMDeviceEnumerator failed 0x%08lX",r);return false;}
        enumerator->RegisterEndpointNotificationCallback(this);
        if(!attach())ccLog(L"volume: no default render endpoint yet");
        return true;
    }
    bool reattach(){
        if(!enumerator)return false;
        bool ok=attach();
        if(!ok)ccLog(L"volume: default render endpoint unavailable");
        return ok;
    }
    bool audibleNow()const{return audible.load();}
    ~VolumeMonitor(){
        if(endpoint)endpoint->UnregisterControlChangeNotify(this);
        if(enumerator)enumerator->UnregisterEndpointNotificationCallback(this);
    }
    // IUnknown (owned by App; Release keeps the stack object alive)
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID riid,void** pp)override{
        if(!pp)return E_POINTER;
        if(riid==__uuidof(IUnknown)||riid==__uuidof(IAudioEndpointVolumeCallback)){
            *pp=static_cast<IAudioEndpointVolumeCallback*>(this);AddRef();return S_OK;
        }
        if(riid==__uuidof(IMMNotificationClient)){
            *pp=static_cast<IMMNotificationClient*>(this);AddRef();return S_OK;
        }
        *pp=nullptr;return E_NOINTERFACE;
    }
    ULONG STDMETHODCALLTYPE AddRef()override{return ++refs;}
    ULONG STDMETHODCALLTYPE Release()override{return refs.load();}
    // IAudioEndpointVolumeCallback
    HRESULT STDMETHODCALLTYPE OnNotify(PAUDIO_VOLUME_NOTIFICATION_DATA data)override{
        if(!data)return S_OK;
        float value=data->fMasterVolume;
        bool now=!data->bMuted&&value>0;
        bool was=audible.exchange(now);
        float old=last.exchange(value);
        bool had=hasLast.exchange(true);
        if(was&&!now&&target)PostMessageW(target,kMuteMessage,0,0);
        if(had&&std::fabs(value-old)>0.0001f&&target)
            PostMessageW(target,kVolumeMessage,value>old?1:0,0);
        return S_OK;
    }
    // IMMNotificationClient: only default render-device changes matter.
    HRESULT STDMETHODCALLTYPE OnDeviceStateChanged(LPCWSTR,DWORD)override{return S_OK;}
    HRESULT STDMETHODCALLTYPE OnDeviceAdded(LPCWSTR)override{return S_OK;}
    HRESULT STDMETHODCALLTYPE OnDeviceRemoved(LPCWSTR)override{return S_OK;}
    HRESULT STDMETHODCALLTYPE OnDefaultDeviceChanged(EDataFlow flow,ERole, LPCWSTR)override{
        if(flow==eRender&&target)PostMessageW(target,kDeviceMessage,0,0);
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnPropertyValueChanged(LPCWSTR,const PROPERTYKEY)override{return S_OK;}
};