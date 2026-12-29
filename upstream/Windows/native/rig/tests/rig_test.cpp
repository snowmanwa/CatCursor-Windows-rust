// Native C++ rig prototype harness: pure C++ pose+geometry+commands -> Direct2D.
#define NOMINMAX
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <d2d1.h>
#include <wincodec.h>
#include <wrl/client.h>
#include <psapi.h>
#include <timeapi.h>
#include <cstdio>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <cstdlib>
#include <cmath>
#include <string>
#include <vector>
#include <algorithm>
#include "pose_clips.h"
#include "rig_engine.h"
#include "rig_draw.h"
#include "rig_animals.h"
#include "yarn_draw.h"

#include "../rig_renderer.h"

using namespace cc;
using Renderer = RigRenderer;


static const struct { const char* key; int dirs; int count; } CLIPS[] = {
    {"walk", 16, 24}, {"run", 16, 20}, {"idle", 16, 6}, {"stretch", 16, 8},
    {"pawLeft", 8, 15}, {"pawRight", 8, 15}, {"pawBoth", 8, 18},
    {"sit", 1, 18}, {"lieDown", 1, 40}, {"sleep", 1, 36}, {"wake", 1, 26},
    {"roll", 1, 26}, {"spinFall", 1, 74}, {"purr360", 1, 56}, {"meow", 1, 28}
};
static const int NCLIPS = (int)(sizeof(CLIPS) / sizeof(CLIPS[0]));

static double nowSec() {
    static LARGE_INTEGER freq{};
    if (!freq.QuadPart) QueryPerformanceFrequency(&freq);
    LARGE_INTEGER t; QueryPerformanceCounter(&t);
    return double(t.QuadPart) / double(freq.QuadPart);
}
static double fileTimeSec(const FILETIME& ft) {
    ULARGE_INTEGER u; u.LowPart = ft.dwLowDateTime; u.HighPart = ft.dwHighDateTime;
    return double(u.QuadPart) / 1e7;
}
static HWND makeHiddenLayered(int w, int h) {
    WNDCLASSW wc{};
    wc.lpfnWndProc = DefWindowProcW; wc.hInstance = GetModuleHandleW(nullptr);
    wc.lpszClassName = L"CCNativeRigWindow";
    RegisterClassW(&wc);
    HWND hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                                wc.lpszClassName, L"CCNativeRig", WS_POPUP, 40, 40, w, h,
                                nullptr, nullptr, wc.hInstance, nullptr);
    if (hwnd) ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    return hwnd;
}

static void renderOne(RigEngine& eng, DrawSink& sink, const char* clip, double yaw, int f, int count, double scale, double ox, double oy, const char* styleCoat = nullptr) {
    Pose p = makeFramePose(clip, f, count, yaw, styleCoat);
    sink.reset(ox, oy, scale);
    eng.draw(sink, p, scale);
}

int main(int argc, char** argv) {
    CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
    int rc = 0;
    RigEngine eng;
    DrawSink sink;
    const char* skinKey = "black";
    for (int i = 1; i < argc; i++) {
        if (!std::strcmp(argv[i], "--skin") && i + 1 < argc) skinKey = argv[++i];
    }
    if (argc >= 2 && !std::strcmp(argv[1], "--list-skins")) {
        const ccgen::SkinDef* skins = ccgen::allSkins();
        for (int i = 0; i < ccgen::kSkinCount; i++) {
            const ccgen::SkinDef& s = skins[i];
            std::printf("%-10s renderable=%d scale=%.2f hooks=0x%02X family=%-16s title=%s\n",
                        s.key, cc::skinRenderable(s) ? 1 : 0, s.animalScale, s.jsHooks, s.family, s.title);
        }
        CoUninitialize();
        return 0;
    }
    const ccgen::SkinDef* activeSkin = cc::findSkin(skinKey);
    if (!activeSkin) { std::fprintf(stderr, "unknown skin: %s\n", skinKey); return 2; }
    const char* styleName = std::strcmp(activeSkin->family, "canine_upstream") == 0 ? "retriever" : activeSkin->coat;
    if (!cc::skinRenderable(*activeSkin)) {
        std::fprintf(stderr, "skin %s (%s, hooks=0x%02X) is not renderable natively yet\n", activeSkin->key, activeSkin->family, activeSkin->jsHooks);
        return 3;
    }
    eng.setSpec(activeSkin->spec, cc::hooksForSkin(*activeSkin));
    const double skinScale = activeSkin->spec.scale > 0 ? activeSkin->spec.scale : 1.0;
    if (argc >= 5 && !std::strcmp(argv[1], "--dump-sk")) {
        renderOne(eng, sink, argv[2], 0, std::atoi(argv[3]), std::atoi(argv[4]), 2.0, 300, 300, styleName);
        std::printf("grid FA=%d pA=%d uq=%.4f mq=%.3f qV=%.3f Z=%d segs=%zu\n", eng.FA, eng.pA, eng.uq, eng.mq, eng.qV, eng.Z, eng.segs.size());
        {
            float mn=1e9,mx=-1e9; int neg=0,pos=0;
            for (int ii=0; ii<eng.FA*eng.pA; ii++){ float v=eng.xA[ii]; mn=std::min(mn,v); mx=std::max(mx,v); if(v<0)neg++; else pos++; }
            std::printf("xA min=%.2f max=%.2f neg=%d pos=%d\n", mn,mx,neg,pos);
        }
        {
            std::vector<RigEngine::Poly> polys;
            eng.zq(eng.xA, eng.spec.outline, 6, polys);
            std::printf("sticker contours=%zu\n", polys.size());
            for (size_t pi = 0; pi < polys.size() && pi < 8; pi++) {
                double x0=1e9,x1=-1e9,y0=1e9,y1=-1e9;
                for (size_t j=0;j+1<polys[pi].size();j+=2){x0=std::min(x0,polys[pi][j]);x1=std::max(x1,polys[pi][j]);y0=std::min(y0,polys[pi][j+1]);y1=std::max(y1,polys[pi][j+1]);}
                std::printf("  spoly%zu n=%zu x[%.1f,%.1f] y[%.1f,%.1f]\n", pi, polys[pi].size()/2, x0,x1,y0,y1);
            }
        }
        {
            std::vector<RigEngine::Poly> polys;
            eng.zq(eng.xA, 0, 1, polys);
            std::printf("base contours=%zu\n", polys.size());
            for (size_t pi = 0; pi < polys.size() && pi < 8; pi++) {
                double x0=1e9,x1=-1e9,y0=1e9,y1=-1e9;
                for (size_t j=0;j+1<polys[pi].size();j+=2){x0=std::min(x0,polys[pi][j]);x1=std::max(x1,polys[pi][j]);y0=std::min(y0,polys[pi][j+1]);y1=std::max(y1,polys[pi][j+1]);}
                std::printf("  poly%zu n=%zu x[%.1f,%.1f] y[%.1f,%.1f]\n", pi, polys[pi].size()/2, x0,x1,y0,y1);
            }
        }
        std::printf("head %.6f %.6f %.6f\n", eng.sk.head.x, eng.sk.head.y, eng.sk.head.z);
        std::printf("earL base %.4f %.4f %.4f tip %.4f %.4f %.4f\n", eng.sk.earL.base.x, eng.sk.earL.base.y, eng.sk.earL.base.z, eng.sk.earL.tip.x, eng.sk.earL.tip.y, eng.sk.earL.tip.z);
        std::printf("earR base %.4f %.4f %.4f tip %.4f %.4f %.4f\n", eng.sk.earR.base.x, eng.sk.earR.base.y, eng.sk.earR.base.z, eng.sk.earR.tip.x, eng.sk.earR.tip.y, eng.sk.earR.tip.z);
        std::printf("chest %.4f %.4f %.4f pelvis %.4f %.4f %.4f\n", eng.sk.chest.x, eng.sk.chest.y, eng.sk.chest.z, eng.sk.pelvis.x, eng.sk.pelvis.y, eng.sk.pelvis.z);
        for (int i = 0; i <= 12; i++) {
            const auto& v = eng.sk.tail[i];
            std::printf("tail%d %.6f %.6f %.6f\n", i, v.x, v.y, v.z);
        }
        CoUninitialize();
        return 0;
    }
    if (argc >= 5 && !std::strcmp(argv[1], "--dump-pose")) {
        Pose p = makeFramePose(argv[2], std::atoi(argv[3]), std::atoi(argv[4]), 0, styleName);
        std::printf("tail lift=%.9f side=%.9f curlUp=%.9f curlSide=%.9f wave=%.9f phase=%.9f ground=%.3f\n",
            p.tail.lift, p.tail.side, p.tail.curlUp, p.tail.curlSide, p.tail.wave, p.tail.phase, p.tail.ground);
        std::printf("head x=%.9f y=%.9f z=%.9f pitch=%.9f yaw=%.9f roll=%.9f\n",
            p.head.x, p.head.y, p.head.z, p.head.pitch, p.head.yaw, p.head.roll);
        std::printf("mouth open=%.9f earR splay=%.9f pitch=%.9f earL splay=%.9f pitch=%.9f\n", p.mouth.open, p.earR.splay, p.earR.pitch, p.earL.splay, p.earL.pitch);
        std::printf("pelvis x=%.9f y=%.9f z=%.9f roll=%.9f chest x=%.9f y=%.9f z=%.9f roll=%.9f\n",
            p.pelvis.x, p.pelvis.y, p.pelvis.z, p.pelvis.roll, p.chest.x, p.chest.y, p.chest.z, p.chest.roll);
        std::printf("root x=%.9f y=%.9f z=%.9f yaw=%.9f pitch=%.9f roll=%.9f pivotY=%.9f squash=%.9f\n",
            p.root.x, p.root.y, p.root.z, p.root.yaw, p.root.pitch, p.root.roll, p.root.pivotY, p.root.squash);
        std::printf("eyes open=%.9f happy=%.9f shadow alpha=%.6f scale=%.9f fx meow=%.6f loud=%.6f purr=%.6f zzz=%.6f phase=%.6f\n",
            p.eyes.open, p.eyes.happy, p.shadow.alpha, p.shadow.scale, p.fx.meow, p.fx.loud, p.fx.purr, p.fx.zzz, p.fx.phase);
        std::printf("legs FL %.6f %.6f %.6f %.4f FR %.6f %.6f %.6f %.4f BL %.6f %.6f %.6f %.4f BR %.6f %.6f %.6f %.4f\n",
            p.legFL.x, p.legFL.y, p.legFL.z, p.legFL.curl, p.legFR.x, p.legFR.y, p.legFR.z, p.legFR.curl,
            p.legBL.x, p.legBL.y, p.legBL.z, p.legBL.curl, p.legBR.x, p.legBR.y, p.legBR.z, p.legBR.curl);
        CoUninitialize();
        return 0;
    }
    if (argc >= 2 && !std::strcmp(argv[1], "bench")) {
        int seconds = argc >= 3 ? std::atoi(argv[2]) : 10;
        const int W = 240, H = 216;
        const double scale = 1.25 * skinScale, ox = 120.0, oy = 150.0;
        Renderer rnd;
        if (!rnd.init(W, H)) { std::fprintf(stderr, "renderer init failed\n"); return 1; }
        HWND hwnd = makeHiddenLayered(W, H);
        int clipIdx = 0, f = 0, d = 0;
        auto step = [&](double& cppMs, double& d2dMs, double& updMs, size_t& cmds, bool presentNow) -> bool {
            const auto& cl = CLIPS[clipIdx];
            double yaw = cl.dirs == 1 ? -PI_ / 4 : TAU_ * d / cl.dirs;
            double t0 = nowSec();
            renderOne(eng, sink, cl.key, yaw, f, cl.count, scale, ox, oy, styleName);
            double t1 = nowSec();
            rnd.render(sink);
            double t2 = nowSec();
            if (presentNow && !rnd.present(hwnd, 40, 40)) return false;
            double t3 = nowSec();
            cppMs += (t1 - t0) * 1000.0; d2dMs += (t2 - t1) * 1000.0; updMs += (t3 - t2) * 1000.0;
            cmds += sink.buf.size();
            f++; d = (d + 1) % std::max(1, cl.dirs);
            if (f >= cl.count) { f = 0; clipIdx = (clipIdx + 1) % NCLIPS; }
            return true;
        };
        double wc = 0, wd = 0, wu = 0; size_t wcmd = 0;
        for (int i = 0; i < 48; i++) if (!step(wc, wd, wu, wcmd, true)) return 1;
        timeBeginPeriod(1);
        const double period = 1.0 / 60.0;
        FILETIME c0, e0, k0, u0, c1, e1, k1, u1;
        GetProcessTimes(GetCurrentProcess(), &c0, &e0, &k0, &u0);
        double cpu0 = fileTimeSec(k0) + fileTimeSec(u0);
        double first = 0, next = nowSec(), prevStart = 0;
        double sumC = 0, sumD = 0, sumU = 0, minInt = 1e9, maxInt = 0, sumInt = 0;
        size_t sumCmd = 0; uint64_t frames = 0;
        double startWait = nowSec();
        while (true) {
            double now = nowSec();
            if (first > 0 && now >= first + seconds) break;
            double rem = next - now;
            if (rem > 0.0003) { if (rem > 0.0022) Sleep(1); else SwitchToThread(); continue; }
            double t0 = nowSec();
            if (first == 0) first = t0;
            if (!step(sumC, sumD, sumU, sumCmd, true)) return 1;
            double t1 = nowSec();
            if (frames > 0) {
                double iv = (t0 - prevStart) * 1000.0;
                minInt = std::min(minInt, iv); maxInt = std::max(maxInt, iv); sumInt += iv;
            }
            prevStart = t0; frames++; next += period;
            if (next < t0 + 0.0005) next = t0 + period;
        }
        double span = nowSec() - first;
        GetProcessTimes(GetCurrentProcess(), &c1, &e1, &k1, &u1);
        double cpu = fileTimeSec(k1) + fileTimeSec(u1) - cpu0;
        timeEndPeriod(1);
        PROCESS_MEMORY_COUNTERS_EX pmc{};
        pmc.cb = sizeof(pmc);
        GetProcessMemoryInfo(GetCurrentProcess(), reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&pmc), sizeof(pmc));
        double fps = frames / span;
        double cpuPct = 100.0 * cpu / span;
        double avgInt = frames > 1 ? sumInt / (frames - 1) : 0;
        double wall = nowSec() - startWait;
        std::printf("bench seconds=%.2f frames=%llu fps=%.2f cpu_one_core=%.2f%% private_mib=%.2f working_set_mib=%.2f\n",
                    span, (unsigned long long)frames, fps, cpuPct, pmc.PrivateUsage / 1048576.0, pmc.WorkingSetSize / 1048576.0);
        std::printf("timing_ms native=%.3f d2d=%.3f present=%.3f total_render=%.3f interval_avg=%.3f min=%.3f max=%.3f cmd_values=%.0f\n",
                    sumC / frames, sumD / frames, sumU / frames, (sumC + sumD + sumU) / frames,
                    avgInt, minInt, maxInt, double(sumCmd) / frames);
        std::printf("last_segs=%zu last_ops=%zu last_clips=%zu\n", rnd.lastSegs, rnd.lastOps, rnd.lastClips);
        (void)wall;
        DestroyWindow(hwnd);
        rnd.shutdown();
    } else if (argc >= 4 && !std::strcmp(argv[1], "yarn")) {
        const char* out = argv[2];
        int frame = std::atoi(argv[3]);
        int flip = argc > 4 ? std::atoi(argv[4]) : 0;
        int size = argc > 5 ? std::atoi(argv[5]) : 600;
        double scale = argc > 6 ? std::atof(argv[6]) : 2.0;
        RigRenderer rnd;
        if (!rnd.init(size, size)) { std::fprintf(stderr, "renderer init failed\n"); return 1; }
        DrawSink sink;
        sink.reset(size * 0.5, size * 0.5, scale);
        cc::drawYarn(sink, frame, 32, flip != 0);
        rnd.render(sink);
        if (!rnd.savePng(out)) { std::fprintf(stderr, "savePng failed\n"); rc = 1; }
        rnd.shutdown();
    } else if (argc >= 8 && !std::strcmp(argv[1], "render")) {
        const char* out = argv[2];
        const char* clip = argv[3];
        int yawIdx = std::atoi(argv[4]), dirs = std::atoi(argv[5]);
        int f = std::atoi(argv[6]), count = std::atoi(argv[7]);
        int size = argc >= 9 ? std::atoi(argv[8]) : 600;
        double scale = argc >= 10 ? std::atof(argv[9]) : 2.0;
        double yaw = dirs == 1 ? -PI_ / 4 : TAU_ * yawIdx / dirs;
        Renderer rnd;
        if (!rnd.init(size, size)) { std::fprintf(stderr, "renderer init failed\n"); return 1; }
        renderOne(eng, sink, clip, yaw, f, count, scale * skinScale, size * 0.5, size * 0.5, styleName);
        rnd.render(sink);
        if (!rnd.savePng(out)) { std::fprintf(stderr, "savePng failed\n"); rc = 1; }
        else {
            std::printf("rendered %s clip=%s yawIdx=%d frame=%d cmds=%zu segs=%zu\n", out, clip, yawIdx, f, sink.buf.size(), rnd.lastSegs);
        }
        rnd.shutdown();
    } else {
        std::fprintf(stderr, "usage: rig_test render <out.png> <clip> <yawIdx> <dirs> <frame> <count> [size] [scale]\n"
                             "       rig_test bench [seconds]\n");
        rc = 2;
    }
    CoUninitialize();
    return rc;
}




