#define NOMINMAX
#include <windows.h>
#include <cassert>
#include <cmath>
#include <vector>
#include <thread>
#include <cstdio>
#include "rust_bridge.h"
int main(){
 for(int s=0;s<10;s++) for(int n:{32,48,64}){std::vector<uint32_t> p(n*n);assert(cc_cursor_rasterize(s,n,p.data(),(uint32_t)p.size())==0);bool opaque=false;for(auto q:p){auto a=q>>24;opaque|=a!=0;assert((q&255)<=a&&((q>>8)&255)<=a&&((q>>16)&255)<=a);}assert(opaque);void* cursor=nullptr;assert(cc_cursor_create(s,n,&cursor)==0&&cursor);DestroyCursor(static_cast<HCURSOR>(cursor));}
 assert(cc_cursor_rasterize(10,32,nullptr,0)==1);assert(cc_pet_new(nullptr)==1);
 constexpr DWORD ex=WS_EX_LAYERED|WS_EX_TRANSPARENT|WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW|WS_EX_TOPMOST;
 HWND cat=CreateWindowExW(ex,L"STATIC",L"",WS_POPUP,0,0,1,1,nullptr,nullptr,GetModuleHandleW(nullptr),nullptr),yarn=CreateWindowExW(ex,L"STATIC",L"",WS_POPUP,0,0,1,1,nullptr,nullptr,GetModuleHandleW(nullptr),nullptr);assert(cat&&yarn);void* c=nullptr;assert(cc_pet_new(&c)==0&&cc_pet_init(c,cat,yarn)==0);assert(cc_pet_config(c,12,78,100,1,0,0)==1);int wrong=0;std::thread th([&]{CcPetState s{};wrong=cc_pet_get_state(c,&s);});th.join();assert(wrong==3);
 POINT p{};GetCursorPos(&p);double t=10,period=0;for(int coat=0;coat<12;coat++){assert(cc_pet_config(c,coat,78,100,1,0,0)==0);for(int event:{8,9,10,14,15}){assert(cc_pet_play(c,event,t)==0);assert(cc_pet_render(c,p.x,p.y,t+.12,.016,&period)==0&&std::isfinite(period)&&period>0);t+=2;} assert(cc_pet_drag(c,1,t)==0);assert(cc_pet_render(c,p.x,p.y,t+.016,.016,&period)==0);assert(cc_pet_drag(c,0,t+.1)==0);t+=2;}
 CcPetState state{};CcBakeStatus b{};assert(cc_pet_get_state(c,&state)==0&&state.drag==0&&state.dpi>0);assert(cc_pet_bake_poll(c,&b)==0&&b.state==0);assert(cc_pet_hide(c)==0&&cc_pet_clear(c)==0);cc_pet_free(c);DestroyWindow(cat);DestroyWindow(yarn);std::puts("PASS 10 shapes x 3 sizes, 12 coats x 5 actions, drag, wrong-thread and invalid-input guard");return 0;
}
