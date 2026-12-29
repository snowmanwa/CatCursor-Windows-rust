// Shared Direct2D command-sink rasterizer for the native C++ rig.
// Used by both the golden test harness and the desktop application.
#pragma once
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <d2d1.h>
#include <wincodec.h>
#include <wrl/client.h>
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <vector>
#include "rig_engine.h"

using Microsoft::WRL::ComPtr;
using cc::DrawSink;

inline void rigHrCheck(HRESULT r, const char* what) {
    if (FAILED(r)) throw std::runtime_error(std::string("Direct2D/WIC failure at ") + what);
}
inline std::wstring rigUtf8ToWide(const char* s) {
    if (!s) return L"";
    int n = MultiByteToWideChar(CP_UTF8, 0, s, -1, nullptr, 0);
    if (n <= 0) return L"";
    std::wstring w((size_t)n, L'\0');
    MultiByteToWideChar(CP_UTF8, 0, s, -1, &w[0], n);
    while (!w.empty() && w.back() == L'\0') w.pop_back();
    return w;
}
static const double PI_ = 3.14159265358979323846;
static const double TAU_ = 6.28318530717958647692;

struct Mat { float a=1,b=0,c=0,d=1,e=0,f=0; };
static Mat mul(const Mat& m, const Mat& n) {
    return { m.a*n.a + m.c*n.b, m.b*n.a + m.d*n.b, m.a*n.c + m.c*n.d, m.b*n.c + m.d*n.d,
             m.a*n.e + m.c*n.f + m.e, m.b*n.e + m.d*n.f + m.f };
}
static D2D1_MATRIX_3X2_F toD2D(const Mat& m) { return D2D1_MATRIX_3X2_F{ m.a, m.b, m.c, m.d, m.e, m.f }; }
struct Seg { int type; float v[6]; };

struct RigRenderer {
    ~RigRenderer() { shutdown(); }
    ComPtr<ID2D1Factory> factory;
    ComPtr<ID2D1DCRenderTarget> rt;
    ComPtr<ID2D1StrokeStyle> strokeStyles[3][3];
    HDC dc = nullptr; HBITMAP dib = nullptr; HGDIOBJ oldBmp = nullptr; void* bits = nullptr;
    int w = 0, h = 0;
    std::vector<Seg> path;
    size_t lastSegs = 0;
    size_t lastOps = 0;
    size_t lastClips = 0;
    std::vector<ComPtr<ID2D1Layer>> layerPool;
    size_t layerActive = 0;
    std::vector<size_t> saveLayers;
    std::unordered_map<uint32_t, ComPtr<ID2D1SolidColorBrush>> brushes;
    std::vector<ComPtr<ID2D1Bitmap>> bitmaps;

    bool init(int W, int H) {
        if (w == W && h == H && rt) return true;
        shutdown();
        w = W; h = H;
        D2D1_FACTORY_OPTIONS opt{};
        HRESULT r = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, __uuidof(ID2D1Factory), &opt,
                                      reinterpret_cast<void**>(factory.GetAddressOf()));
        if (FAILED(r)) return false;
        BITMAPINFO bi{};
        bi.bmiHeader = { sizeof(BITMAPINFOHEADER), W, -H, 1, 32, BI_RGB, 0, 0, 0, 0, 0 };
        dc = CreateCompatibleDC(nullptr);
        void* data = nullptr;
        dib = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &data, nullptr, 0);
        if (!dib || !data) return false;
        bits = data;
        oldBmp = SelectObject(dc, dib);
        D2D1_RENDER_TARGET_PROPERTIES props{};
        props.pixelFormat.format = DXGI_FORMAT_B8G8R8A8_UNORM;
        props.pixelFormat.alphaMode = D2D1_ALPHA_MODE_PREMULTIPLIED;
        props.dpiX = 96.0f; props.dpiY = 96.0f;
        r = factory->CreateDCRenderTarget(&props, &rt);
        if (FAILED(r)) return false;
        RECT rc{ 0, 0, W, H };
        rt->BindDC(dc, &rc);
        rt->SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        return true;
    }
    ID2D1StrokeStyle* strokeStyle(int cap, int join) {
        cap = std::clamp(cap, 0, 2); join = std::clamp(join, 0, 2);
        if (!strokeStyles[cap][join]) {
            D2D1_STROKE_STYLE_PROPERTIES p{};
            p.startCap = cap == 1 ? D2D1_CAP_STYLE_ROUND : cap == 2 ? D2D1_CAP_STYLE_SQUARE : D2D1_CAP_STYLE_FLAT;
            p.endCap = p.startCap; p.dashCap = p.startCap;
            p.lineJoin = join == 1 ? D2D1_LINE_JOIN_ROUND : join == 2 ? D2D1_LINE_JOIN_BEVEL : D2D1_LINE_JOIN_MITER;
            p.miterLimit = 10.0f;
            p.dashStyle = D2D1_DASH_STYLE_SOLID;
            HRESULT r = factory->CreateStrokeStyle(&p, nullptr, 0, &strokeStyles[cap][join]);
            if (FAILED(r)) rigHrCheck(r, "CreateStrokeStyle");
        }
        return strokeStyles[cap][join].Get();
    }
    ID2D1SolidColorBrush* solidBrush(uint32_t argb, float alphaMul) {
        uint32_t a8 = (uint32_t)std::clamp((int)std::lround(((argb >> 24) & 255) / 255.0f * alphaMul * 255.0f), 0, 255);
        uint32_t key = (a8 << 24) | (argb & 0xFFFFFFu);
        auto it = brushes.find(key);
        if (it != brushes.end()) return it->second.Get();
        ComPtr<ID2D1SolidColorBrush> brush;
        HRESULT r = rt->CreateSolidColorBrush(
            D2D1_COLOR_F{((argb >> 16) & 255) / 255.0f, ((argb >> 8) & 255) / 255.0f,
                         (argb & 255) / 255.0f, a8 / 255.0f}, &brush);
        rigHrCheck(r, "CreateBrush");
        auto* raw = brush.Get();
        brushes.emplace(key, std::move(brush));
        return raw;
    }
    HRESULT buildGeometry(ID2D1PathGeometry** out, bool winding) {
        ComPtr<ID2D1PathGeometry> geo;
        HRESULT r = factory->CreatePathGeometry(&geo);
        if (FAILED(r)) return r;
        ComPtr<ID2D1GeometrySink> sink;
        r = geo->Open(&sink);
        if (FAILED(r)) return r;
        sink->SetFillMode(winding ? D2D1_FILL_MODE_WINDING : D2D1_FILL_MODE_ALTERNATE);
        bool inFig = false, hasPoint = false;
        float curX = 0, curY = 0, figX = 0, figY = 0;
        auto startFig = [&](float x, float y) {
            if (inFig) sink->EndFigure(D2D1_FIGURE_END_OPEN);
            sink->BeginFigure(D2D1_POINT_2F{x, y}, D2D1_FIGURE_BEGIN_FILLED);
            inFig = true; hasPoint = true; figX = curX = x; figY = curY = y;
        };
        auto ensureFig = [&]() { if (!inFig) startFig(curX, curY); };
        for (const Seg& s : path) {
            switch (s.type) {
            case 8: startFig(s.v[0], s.v[1]); break;
            case 9:
                if (!hasPoint) { startFig(s.v[0], s.v[1]); break; }
                ensureFig();
                if (curX != s.v[0] || curY != s.v[1]) { sink->AddLine(D2D1_POINT_2F{s.v[0], s.v[1]}); curX = s.v[0]; curY = s.v[1]; }
                break;
            case 10: {
                if (!hasPoint) startFig(0, 0);
                ensureFig();
                D2D1_QUADRATIC_BEZIER_SEGMENT q{ {s.v[0], s.v[1]}, {s.v[2], s.v[3]} };
                sink->AddQuadraticBezier(&q); curX = s.v[2]; curY = s.v[3];
                break;
            }
            case 11: {
                if (!hasPoint) startFig(0, 0);
                ensureFig();
                D2D1_BEZIER_SEGMENT b{ {s.v[0], s.v[1]}, {s.v[2], s.v[3]}, {s.v[4], s.v[5]} };
                sink->AddBezier(&b); curX = s.v[4]; curY = s.v[5];
                break;
            }
            case 12:
                if (inFig) { sink->EndFigure(D2D1_FIGURE_END_CLOSED); inFig = false; curX = figX; curY = figY; }
                break;
            case 13: {
                float cx = s.v[0], cy = s.v[1], rad = s.v[2];
                double a0 = s.v[3], a1 = s.v[4]; bool ccw = s.v[5] != 0;
                if (rad <= 0) break;
                double delta = a1 - a0;
                if (!ccw) { if (delta >= TAU_) delta = TAU_; else { delta = std::fmod(delta, TAU_); if (delta < 0) delta += TAU_; } }
                else { if (delta <= -TAU_) delta = -TAU_; else { delta = std::fmod(delta, TAU_); if (delta > 0) delta -= TAU_; } }
                if (std::fabs(delta) < 1e-9) break;
                double sx = cx + rad * std::cos(a0), sy = cy + rad * std::sin(a0);
                if (!hasPoint) startFig((float)sx, (float)sy);
                else {
                    ensureFig();
                    if (std::fabs(curX - sx) > 1e-3f || std::fabs(curY - sy) > 1e-3f) {
                        sink->AddLine(D2D1_POINT_2F{(float)sx, (float)sy}); curX = (float)sx; curY = (float)sy;
                    }
                }
                int pieces = std::max(1, (int)std::ceil(std::fabs(delta) / (PI_ / 2)));
                D2D1_SWEEP_DIRECTION dir = delta > 0 ? D2D1_SWEEP_DIRECTION_CLOCKWISE : D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE;
                for (int k = 1; k <= pieces; k++) {
                    double a = a0 + delta * k / pieces;
                    D2D1_ARC_SEGMENT arc{};
                    arc.point = D2D1_POINT_2F{(float)(cx + rad * std::cos(a)), (float)(cy + rad * std::sin(a))};
                    arc.size = D2D1_SIZE_F{rad, rad};
                    arc.sweepDirection = dir; arc.arcSize = D2D1_ARC_SIZE_SMALL;
                    sink->AddArc(&arc); curX = arc.point.x; curY = arc.point.y;
                }
                break;
            }
            default: break;
            }
        }
        if (inFig) sink->EndFigure(D2D1_FIGURE_END_OPEN);
        lastSegs = path.size();
        sink->Close();
        *out = geo.Detach();
        return S_OK;
    }
    void render(const DrawSink& sink) {
        const double* c = sink.buf.data();
        size_t n = sink.buf.size();
        rt->BeginDraw();
        rt->SetTransform(toD2D(Mat{}));
        D2D1_COLOR_F transparent{ 0, 0, 0, 0 };
        rt->Clear(&transparent);
        Mat m; std::vector<Mat> stack; path.clear();
        layerActive = 0; saveLayers.clear(); bitmaps.clear();
        size_t i = 0, totalSegs = 0, drawOps = 0, clipOps = 0;
        auto popLayers = [&](size_t mark) {
            while (layerActive > mark) { rt->PopLayer(); --layerActive; }
        };
        auto makeStops = [&](std::vector<D2D1_GRADIENT_STOP>& gs, const double* p, int count, float alphaMul) {
            gs.resize(count);
            for (int k = 0; k < count; k++) {
                double off = *p++;
                uint32_t argb = (uint32_t)*p++;
                float a = ((argb >> 24) & 255) / 255.0f * alphaMul;
                gs[k].position = (float)off;
                gs[k].color = D2D1_COLOR_F{ ((argb >> 16) & 255) / 255.0f, ((argb >> 8) & 255) / 255.0f,
                                            (argb & 255) / 255.0f, a };
            }
        };
        while (i < n) {
            int op = (int)c[i++];
            switch (op) {
            case 1: stack.push_back(m); saveLayers.push_back(layerActive); break;
            case 2:
                if (!stack.empty()) { m = stack.back(); stack.pop_back(); }
                if (!saveLayers.empty()) { popLayers(saveLayers.back()); saveLayers.pop_back(); }
                break;
            case 3: { float x = (float)c[i++], y = (float)c[i++]; m = mul(m, Mat{1,0,0,1,x,y}); break; }
            case 4: { float r = (float)c[i++]; float co = std::cos(r), si = std::sin(r); m = mul(m, Mat{co,si,-si,co,0,0}); break; }
            case 5: { float x = (float)c[i++], y = (float)c[i++]; m = mul(m, Mat{x,0,0,y,0,0}); break; }
            case 6: { Mat t{(float)c[i],(float)c[i+1],(float)c[i+2],(float)c[i+3],(float)c[i+4],(float)c[i+5]}; i += 6; m = mul(m, t); break; }
            case 7: path.clear(); break;
            case 8: path.push_back(Seg{8, {(float)c[i], (float)c[i+1], 0,0,0,0}}); i += 2; break;
            case 9: path.push_back(Seg{9, {(float)c[i], (float)c[i+1], 0,0,0,0}}); i += 2; break;
            case 10: path.push_back(Seg{10, {(float)c[i], (float)c[i+1], (float)c[i+2], (float)c[i+3], 0,0}}); i += 4; break;
            case 11: path.push_back(Seg{11, {(float)c[i], (float)c[i+1], (float)c[i+2], (float)c[i+3], (float)c[i+4], (float)c[i+5]}}); i += 6; break;
            case 12: path.push_back(Seg{12, {0,0,0,0,0,0}}); break;
            case 13: path.push_back(Seg{13, {(float)c[i], (float)c[i+1], (float)c[i+2], (float)c[i+3], (float)c[i+4], (float)c[i+5]}}); i += 6; break;
            case 14: {
                uint32_t argb = (uint32_t)c[i++]; float alphaMul = (float)c[i++]; int evenodd = (int)c[i++];
                if (path.empty()) break;
                float a = ((argb >> 24) & 255) / 255.0f * alphaMul;
                if (a <= 0) break;
                ComPtr<ID2D1PathGeometry> geo;
                HRESULT r = buildGeometry(&geo, evenodd == 0);
                if (FAILED(r)) { rigHrCheck(r, "FillGeometry build"); break; }
                ID2D1SolidColorBrush* brush = solidBrush(argb, alphaMul);
                rt->SetTransform(toD2D(m));
                rt->FillGeometry(geo.Get(), brush);
                totalSegs += lastSegs; drawOps++;
                break;
            }
            case 15: {
                uint32_t argb = (uint32_t)c[i++]; float alphaMul = (float)c[i++]; float lw = (float)c[i++];
                int cap = (int)c[i++], join = (int)c[i++];
                if (path.empty() || lw <= 0) break;
                float a = ((argb >> 24) & 255) / 255.0f * alphaMul;
                if (a <= 0) break;
                ComPtr<ID2D1PathGeometry> geo;
                HRESULT r = buildGeometry(&geo, true);
                if (FAILED(r)) { rigHrCheck(r, "StrokeGeometry build"); break; }
                ID2D1SolidColorBrush* brush = solidBrush(argb, alphaMul);
                rt->SetTransform(toD2D(m));
                rt->DrawGeometry(geo.Get(), brush, lw, strokeStyle(cap, join));
                totalSegs += lastSegs; drawOps++;
                break;
            }
            case 16: { // OP_IMAGE
                int idx = (int)c[i++];
                float dx = (float)c[i++], dy = (float)c[i++], dw = (float)c[i++], dh = (float)c[i++];
                if (idx < 0 || idx >= (int)sink.images.size()) break;
                const auto& img = sink.images[idx];
                D2D1_BITMAP_PROPERTIES bp{};
                bp.pixelFormat.format = DXGI_FORMAT_B8G8R8A8_UNORM;
                bp.pixelFormat.alphaMode = D2D1_ALPHA_MODE_PREMULTIPLIED;
                ComPtr<ID2D1Bitmap> bmp;
                HRESULT r = rt->CreateBitmap(D2D1_SIZE_U{(UINT32)img.w, (UINT32)img.h}, img.pixels.data(),
                                             (UINT32)img.w * 4, &bp, &bmp);
                if (FAILED(r)) { rigHrCheck(r, "CreateBitmap image"); break; }
                rt->SetTransform(toD2D(m));
                rt->DrawBitmap(bmp.Get(), D2D1_RECT_F{dx, dy, dx + dw, dy + dh}, 1.0f,
                               D2D1_BITMAP_INTERPOLATION_MODE_LINEAR);
                drawOps++;
                break;
            }
            case 17: { // OP_CLIP
                int evenodd = (int)c[i++];
                if (path.empty()) break;
                ComPtr<ID2D1PathGeometry> geo;
                HRESULT r = buildGeometry(&geo, evenodd == 0);
                if (FAILED(r)) { rigHrCheck(r, "ClipGeometry build"); break; }
                D2D1_LAYER_PARAMETERS lp{};
                lp.contentBounds = D2D1_RECT_F{0, 0, (float)w, (float)h};
                lp.geometricMask = geo.Get();
                lp.maskAntialiasMode = D2D1_ANTIALIAS_MODE_PER_PRIMITIVE;
                lp.maskTransform = toD2D(m);
                lp.opacity = 1.0f;
                lp.opacityBrush = nullptr;
                rt->SetTransform(toD2D(Mat{}));
                if (layerActive >= layerPool.size()) {
                    ComPtr<ID2D1Layer> layer;
                    r = rt->CreateLayer(nullptr, &layer);
                    if (FAILED(r)) break;
                    layerPool.push_back(std::move(layer));
                }
                rt->PushLayer(&lp, layerPool[layerActive++].Get());
                ++clipOps;
                break;
            }
            case 18: { // OP_RECT solid
                uint32_t argb = (uint32_t)c[i++]; float alphaMul = (float)c[i++];
                float x = (float)c[i++], y = (float)c[i++], w = (float)c[i++], h = (float)c[i++];
                float a = ((argb >> 24) & 255) / 255.0f * alphaMul;
                if (a <= 0) break;
                rt->SetTransform(toD2D(m));
                rt->FillRectangle(D2D1_RECT_F{x, y, x + w, y + h}, solidBrush(argb, alphaMul));
                drawOps++;
                break;
            }
            case 19: { // OP_RECT_LINEAR
                uint32_t argb = (uint32_t)c[i++]; float alphaMul = (float)c[i++];
                float x = (float)c[i++], y = (float)c[i++], w = (float)c[i++], h = (float)c[i++];
                float x0 = (float)c[i++], y0 = (float)c[i++], x1 = (float)c[i++], y1 = (float)c[i++];
                int ns = (int)c[i++];
                std::vector<D2D1_GRADIENT_STOP> gs; makeStops(gs, c + i, ns, alphaMul); i += ns * 2;
                ComPtr<ID2D1GradientStopCollection> stops;
                rigHrCheck(rt->CreateGradientStopCollection(gs.data(), (UINT32)gs.size(), &stops), "Linear stops");
                D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES gp{ D2D1_POINT_2F{x0, y0}, D2D1_POINT_2F{x1, y1} };
                ComPtr<ID2D1LinearGradientBrush> brush;
                rigHrCheck(rt->CreateLinearGradientBrush(gp, stops.Get(), &brush), "Linear brush");
                rt->SetTransform(toD2D(m));
                rt->FillRectangle(D2D1_RECT_F{x, y, x + w, y + h}, brush.Get());
                drawOps++;
                break;
            }
            case 20: { // OP_RECT_RADIAL
                uint32_t argb = (uint32_t)c[i++]; float alphaMul = (float)c[i++];
                float x = (float)c[i++], y = (float)c[i++], w = (float)c[i++], h = (float)c[i++];
                float cx = (float)c[i++], cy = (float)c[i++], r0 = (float)c[i++], r1 = (float)c[i++];
                int ns = (int)c[i++];
                std::vector<D2D1_GRADIENT_STOP> gs; makeStops(gs, c + i, ns, alphaMul); i += ns * 2;
                if (r1 > 0.0001f && r0 > 0.0f) {
                    float off = std::min(0.99f, r0 / r1);
                    for (int k = 0; k < ns; k++) gs[k].position = gs[k].position * (1.0f - off) + off;
                }
                ComPtr<ID2D1GradientStopCollection> stops;
                rigHrCheck(rt->CreateGradientStopCollection(gs.data(), (UINT32)gs.size(), &stops), "Radial stops");
                D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES gp{ D2D1_POINT_2F{cx, cy}, D2D1_POINT_2F{0, 0}, r1, r1 };
                ComPtr<ID2D1RadialGradientBrush> brush;
                rigHrCheck(rt->CreateRadialGradientBrush(gp, stops.Get(), &brush), "Radial brush");
                rt->SetTransform(toD2D(m));
                rt->FillRectangle(D2D1_RECT_F{x, y, x + w, y + h}, brush.Get());
                drawOps++;
                break;
            }
            default: std::fprintf(stderr, "unknown op %d at %zu\n", op, i - 1); std::exit(1);
            }
        }
        while (layerActive > 0) { rt->PopLayer(); --layerActive; }
        lastSegs = totalSegs;
        lastOps = drawOps;
        lastClips = clipOps;
        HRESULT hr = rt->EndDraw();
        if (FAILED(hr)) rigHrCheck(hr, "EndDraw");
    }
    bool present(HWND hwnd, int x, int y) {
        POINT dst{x, y}, src{0, 0}; SIZE sz{w, h};
        BLENDFUNCTION bf{AC_SRC_OVER, 0, 255, AC_SRC_ALPHA};
        return UpdateLayeredWindow(hwnd, nullptr, &dst, &sz, dc, &src, 0, &bf, ULW_ALPHA) != FALSE;
    }
    bool savePng(const char* outPath) {
        std::vector<uint8_t> bgra((size_t)w * h * 4);
        const uint8_t* src = static_cast<const uint8_t*>(bits);
        for (size_t i = 0; i < (size_t)w * h; i++) {
            uint8_t b = src[i*4], g = src[i*4+1], r = src[i*4+2], a = src[i*4+3];
            if (a == 0) { bgra[i*4]=bgra[i*4+1]=bgra[i*4+2]=bgra[i*4+3]=0; continue; }
            bgra[i*4] = (uint8_t)std::min(255, (b*255 + a/2)/a);
            bgra[i*4+1] = (uint8_t)std::min(255, (g*255 + a/2)/a);
            bgra[i*4+2] = (uint8_t)std::min(255, (r*255 + a/2)/a);
            bgra[i*4+3] = a;
        }
        ComPtr<IWICImagingFactory> wic;
        HRESULT hr = CoCreateInstance(CLSID_WICImagingFactory, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&wic));
        if (FAILED(hr)) return false;
        ComPtr<IWICStream> stream;
        if (FAILED(wic->CreateStream(&stream))) return false;
        std::wstring wp = rigUtf8ToWide(outPath);
        if (FAILED(stream->InitializeFromFilename(wp.c_str(), GENERIC_WRITE))) return false;
        ComPtr<IWICBitmapEncoder> enc;
        if (FAILED(wic->CreateEncoder(GUID_ContainerFormatPng, nullptr, &enc))) return false;
        if (FAILED(enc->Initialize(stream.Get(), WICBitmapEncoderNoCache))) return false;
        ComPtr<IWICBitmapFrameEncode> frame;
        if (FAILED(enc->CreateNewFrame(&frame, nullptr))) return false;
        if (FAILED(frame->Initialize(nullptr))) return false;
        if (FAILED(frame->SetSize(w, h))) return false;
        WICPixelFormatGUID fmt = GUID_WICPixelFormat32bppBGRA;
        if (FAILED(frame->SetPixelFormat(&fmt))) return false;
        if (FAILED(frame->WritePixels(h, w * 4, (UINT)bgra.size(), bgra.data()))) return false;
        if (FAILED(frame->Commit())) return false;
        if (FAILED(enc->Commit())) return false;
        return true;
    }
    void shutdown() {
        if (dc && oldBmp) { SelectObject(dc, oldBmp); oldBmp = nullptr; }
        if (dib) { DeleteObject(dib); dib = nullptr; }
        if (dc) { DeleteDC(dc); dc = nullptr; }
        rt.Reset();
        brushes.clear();
        layerPool.clear();
        layerActive = 0;
        for (auto& row : strokeStyles) for (auto& s : row) s.Reset();
        factory.Reset();
    }
};

