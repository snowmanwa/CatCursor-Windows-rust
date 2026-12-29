#pragma once
// Background update check against this project's GitHub Releases. This header
// only performs network/version work; the caller posts results back to the
// UI thread before showing any dialog. No local data is sent beyond the
// ordinary GitHub API request (with a plain "CatCursor" User-Agent).
#define NOMINMAX
#include <windows.h>
#include <winhttp.h>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

namespace updates {
struct Version {
    int parts[4]{0,0,0,0};
};
inline bool parseVersion(const std::wstring& text,Version& out){
    out=Version{};
    size_t i=0;
    if(!text.empty() && (text[0]==L'v' || text[0]==L'V')) i=1;
    int n=0;
    while(i<text.size() && n<4){
        if(text[i]<L'0' || text[i]>L'9') return false;
        int value=0;
        while(i<text.size() && text[i]>=L'0' && text[i]<=L'9'){
            value=value*10+int(text[i]-L'0');
            if(value>100000) return false;
            ++i;
        }
        out.parts[n++]=value;
        if(i==text.size()) break;
        if(text[i]!=L'.') return false;
        ++i;
        if(i==text.size()) return false;
    }
    return n>0 && i==text.size();
}
inline int compareVersion(const Version& a,const Version& b){
    for(int i=0;i<4;i++){
        if(a.parts[i]<b.parts[i]) return -1;
        if(a.parts[i]>b.parts[i]) return 1;
    }
    return 0;
}
inline bool isNewer(const std::wstring& installed,const std::wstring& releaseTag){
    Version a,b;
    if(!parseVersion(installed,a) || !parseVersion(releaseTag,b)) return false;
    return compareVersion(b,a)>0;
}
inline std::wstring executableVersion(){
    wchar_t path[MAX_PATH]{};
    if(!GetModuleFileNameW(nullptr,path,MAX_PATH)) return L"";
    DWORD dummy=0;
    DWORD size=GetFileVersionInfoSizeW(path,&dummy);
    if(!size) return L"";
    std::vector<BYTE> data(size);
    if(!GetFileVersionInfoW(path,0,size,data.data())) return L"";
    VS_FIXEDFILEINFO* info=nullptr;
    UINT len=0;
    if(!VerQueryValueW(data.data(),L"\\",reinterpret_cast<LPVOID*>(&info),&len)||!info)
        return L"";
    wchar_t text[64]{};
    swprintf_s(text,L"%u.%u.%u",
        unsigned(HIWORD(info->dwFileVersionMS)),
        unsigned(LOWORD(info->dwFileVersionMS)),
        unsigned(HIWORD(info->dwFileVersionLS)));
    return text;
}
// Check the latest published release (not a draft or prerelease): GitHub's
// releases/latest page redirects to /releases/tag/<tag>. Reading the redirect
// avoids the unauthenticated API rate limit (which is easy to hit on a shared
// NAT address) and gives us the tag directly.
struct CheckResult {
    bool ok=false;
    bool newer=false;
    std::wstring current;
    std::wstring tag;
    std::wstring url;
};
inline std::wstring trimTag(const std::wstring& location){
    const std::wstring marker=L"/releases/tag/";
    size_t at=location.find(marker);
    if(at==std::wstring::npos) return L"";
    std::wstring tag=location.substr(at+marker.size());
    size_t cut=tag.find_first_of(L"?#/");
    if(cut!=std::wstring::npos) tag.resize(cut);
    while(!tag.empty() && (tag.back()==L' '||tag.back()==L'\r'||tag.back()==L'\n')) tag.pop_back();
    return tag;
}
inline CheckResult fetchLatestRelease(const std::wstring& current){
    CheckResult result;
    result.current=current;
    HINTERNET session=WinHttpOpen(L"CatCursor",
#ifdef WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
#else
        WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
#endif
        WINHTTP_NO_PROXY_NAME,WINHTTP_NO_PROXY_BYPASS,0);
    if(!session) return result;
    WinHttpSetTimeouts(session,5000,5000,5000,10000);
    HINTERNET connection=WinHttpConnect(session,L"github.com",INTERNET_DEFAULT_HTTPS_PORT,0);
    if(!connection){ WinHttpCloseHandle(session); return result; }
    HINTERNET request=WinHttpOpenRequest(connection,L"GET",
        L"/libook/CatCursor-Windows/releases/latest",nullptr,WINHTTP_NO_REFERER,
        WINHTTP_DEFAULT_ACCEPT_TYPES,WINHTTP_FLAG_SECURE);
    if(!request){
        WinHttpCloseHandle(connection);WinHttpCloseHandle(session);return result;
    }
    DWORD redirectPolicy=WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
    WinHttpSetOption(request,WINHTTP_OPTION_REDIRECT_POLICY,&redirectPolicy,sizeof(redirectPolicy));
    const wchar_t* headers=L"User-Agent: CatCursor\r\nAccept: text/html\r\n";
    WinHttpAddRequestHeaders(request,headers,(DWORD)-1,WINHTTP_ADDREQ_FLAG_ADD|WINHTTP_ADDREQ_FLAG_REPLACE);
    BOOL sent=WinHttpSendRequest(request,WINHTTP_NO_ADDITIONAL_HEADERS,0,
        WINHTTP_NO_REQUEST_DATA,0,0,0);
    BOOL received=sent && WinHttpReceiveResponse(request,nullptr);
    DWORD status=0;
    if(received){
        DWORD size=sizeof(status);
        WinHttpQueryHeaders(request,WINHTTP_QUERY_STATUS_CODE|WINHTTP_QUERY_FLAG_NUMBER,
            WINHTTP_HEADER_NAME_BY_INDEX,&status,&size,WINHTTP_NO_HEADER_INDEX);
    }
    if(received && status>=300 && status<400){
        wchar_t location[1024]{};
        DWORD length=sizeof(location);
        if(WinHttpQueryHeaders(request,WINHTTP_QUERY_LOCATION,WINHTTP_HEADER_NAME_BY_INDEX,
                location,&length,WINHTTP_NO_HEADER_INDEX)){
            std::wstring url(location);
            std::wstring tag=trimTag(url);
            if(!tag.empty()){
                result.tag=tag;
                result.url=url;
                result.newer=isNewer(current,tag);
                result.ok=true;
            }
        }
    }
    WinHttpCloseHandle(request);
    WinHttpCloseHandle(connection);
    WinHttpCloseHandle(session);
    return result;
}
} // namespace updates