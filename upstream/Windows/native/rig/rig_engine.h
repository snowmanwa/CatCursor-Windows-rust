// Native C++ geometry/render-command engine for CatCursor's standard cat rig.
// Mirrors the generic CatRig pipeline in Resources/cat.js:
//   pose -> skeleton solve -> ellipsoid SDF field -> iso-contours -> Canvas2D commands.
// Animal-specific numbers live in AnimalSpec/ColorSpec so future species can be
// data-driven; the drawing pipeline itself is shared.
#pragma once
#include "pose_clips.h"
#include <cstdint>
#include <cstring>
#include <vector>
#include <array>

namespace cc {

// ---------------- Vec3 ----------------
struct Vec3 { double x=0, y=0, z=0; };
inline Vec3 v3(double x, double y, double z) { return {x, y, z}; }
inline Vec3 operator+(Vec3 a, Vec3 b) { return {a.x+b.x, a.y+b.y, a.z+b.z}; }
inline Vec3 operator-(Vec3 a, Vec3 b) { return {a.x-b.x, a.y-b.y, a.z-b.z}; }
inline Vec3 operator*(Vec3 a, double s) { return {a.x*s, a.y*s, a.z*s}; }
inline Vec3 operator*(double s, Vec3 a) { return {a.x*s, a.y*s, a.z*s}; }
inline double dot(Vec3 a, Vec3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
inline Vec3 cross(Vec3 a, Vec3 b) { return {a.y*b.z - a.z*b.y, a.z*b.x - a.x*b.z, a.x*b.y - a.y*b.x}; }
inline double len3(Vec3 a) { return std::sqrt(a.x*a.x + a.y*a.y + a.z*a.z); }
inline Vec3 norm3(Vec3 a, Vec3 fallback = {0,0,1}) {
    double l = len3(a);
    return l > 1e-6 ? Vec3{a.x/l, a.y/l, a.z/l} : fallback;
}
inline Vec3 mix3(Vec3 a, Vec3 b, double t) { return {lerp(a.x,b.x,t), lerp(a.y,b.y,t), lerp(a.z,b.z,t)}; }
inline Vec3 qbez(Vec3 a, Vec3 b, Vec3 c, double t) {
    double k = 1 - t;
    return a*(k*k) + b*(2*k*t) + c*(t*t);
}
inline Vec3 rotAxis(Vec3 o, Vec3 q, double y) {
    double F = std::cos(y), J = std::sin(y), G = dot(o, q) * (1 - F);
    Vec3 X = cross(q, o);
    return o*F + X*J + q*G;
}

struct Proj { double x, y, depth; };
constexpr double ELEV = 22.0 * DEG;
constexpr double SE = 0.37460659341591201476; // sin(22 deg)
constexpr double CE = 0.92718385456678740081; // cos(22 deg)
inline Proj project(const Vec3& p) { return {p.x, p.z * SE - p.y * CE, p.z * CE + p.y * SE}; }

// ---------------- colors & animal data ----------------
struct Col { double r=0, g=0, b=0; };
inline Col rgbHex(uint32_t v) { return {(double)((v>>16)&255), (double)((v>>8)&255), (double)(v&255)}; }
struct ColorSpec {
    uint32_t fur = 0x050505, rim = 0x414141, eye = 0xEAB73C, lid = 0xEAB73C, mouth = 0xA32A38;
    uint32_t sticker = 0xF6F6F3, ink = 0x050505;
    bool hasPupil = false; uint32_t pupil = 0;
    uint32_t spin0 = 0xFFFFFF, spin1 = 0x3E3E3E;
    // Extra coat colours used by species-specific hooks.
    bool hasStripe = false; uint32_t stripe = 0;
    bool socks = false;
    uint32_t ear = 0, tan = 0, cream = 0, pink = 0, light = 0, nose = 0, tongue = 0, back = 0, tip = 0;
};

struct AnimalSpec {
    Vec3 skull{26, 20, 21.5};
    double thigh=11.5, shin=11, upper=10.5, fore=10.5;
    double tailN=12, tailLen=52, tailR0=4.5, tailR1=1.7;
    double outline=3.1;
    double eyeAz=0.485, eyeEl=0.12, eyeR=5.6, eyeW=1.5;
    double spinEl=0.99, spinR=7.4, spokeL=5.4, spokeW=3.5;
    double pelvisR[2] = {14.8, 19};
    double midR[2] = {14.4, 19};
    double chestR[2] = {14.6, 16.4};
    double neckR[2] = {10.6, 12.6};
    double frontR[2] = {7.4, 6.4};
    double backR[2][2] = {{8.6, 12}, {7.2, 9.5}};
    double pawR = 5.1;
    double footR[3] = {4.5, 7, 5.2};
    double earMelt = 2.0;
    double headScale = 0.8, headPull = 0.85;
    const char* word = "MEOW";
    const char* kind = "";
    double scale = 1;
    bool eyes = true, mouth = true;
    bool earLoose = false;
    double bubble = 0;
    ColorSpec colors;
};

// ---------------- species hooks ----------------
struct Skeleton;
struct DrawSink;
class RigEngine;

// Hook capability bits; keep in sync with tools/export_animals.cjs.
enum HookBit : uint32_t {
    HK_FACE = 1u << 0, HK_FACE_UNDER = 1u << 1, HK_EARS = 1u << 2, HK_SKULL = 1u << 3,
    HK_PAINT = 1u << 4, HK_POSE = 1u << 5, HK_LUMPS = 1u << 6,
};
struct HookEar {
    double x=0, y=0, z=0, a=0, b=0, hw=0, hh=0, th=0;
};
struct HookSkullLump { double x=0, y=0, z=0, rx=0, ry=0, rz=0; };
struct HookLump { double px=0, py=0, pz=0, r=0; bool free=false; };

// Animal-specific behaviour follows the upstream CatRig.addAnimal contract:
// data (AnimalSpec) drives the shared pipeline, while only unusual anatomy or
// painting lives in a reusable family adapter. Each hook family should be
// implemented once and shared by every breed/coat in that family.
struct AnimalHooks {
    virtual ~AnimalHooks() = default;
    virtual const char* family() const { return "standard"; }
    // Bitmask of custom JS hooks this adapter actually replaces.
    virtual uint32_t supports() const { return 0; }
    // Mirrors CatRig animal.pose(pose, api): return a modified copy of pose
    // before the skeleton is solved.
    virtual void pose(Pose&, const AnimalSpec&) const {}
    // Return true and fill `out` to replace the standard ear shape loop.
    virtual bool ears(int /*side*/, const Pose::Ear&, bool /*hi*/, const AnimalSpec&, std::vector<HookEar>& /*out*/) const { return false; }
    // Return true and fill head-space skull lump groups to replace the single
    // default skull ellipsoid.
    virtual bool skull(const Pose&, const AnimalSpec&, std::vector<std::vector<HookSkullLump>>& /*out*/) const { return false; }
    // Return true and fill body-space lump groups added as body surfaces.
    virtual bool lumps(const Skeleton&, const Pose&, const AnimalSpec&, std::vector<std::vector<HookLump>>& /*out*/) const { return false; }
    // Custom coat painting (inside the fur silhouette) and face decals (after
    // standard eyes, before standard mouth). Return true when handled.
    virtual bool paint(RigEngine&, DrawSink&, const Pose&, bool /*hi*/) const { return false; }
    virtual bool faceUnder(RigEngine&, DrawSink&, const Pose&, double /*F*/, bool /*hi*/) const { return false; }
    virtual bool face(RigEngine&, DrawSink&, const Pose&, double /*F*/, bool /*hi*/) const { return false; }
};

inline AnimalSpec blackCatSpec(const char* coat = "black") {
    AnimalSpec s;
    if (coat && std::strcmp(coat, "orange") == 0) {
        s.colors.fur = 0xEE8E35; s.colors.rim = 0xB4520F; s.colors.eye = 0xFFF3D6;
        s.colors.lid = 0x4A1F06; s.colors.hasPupil = true; s.colors.pupil = 0x1D0D04;
        s.colors.spin0 = 0xFFFFFF; s.colors.spin1 = 0xBE5C14;
        s.colors.hasStripe = true; s.colors.stripe = 0xC55F14; s.colors.mouth = 0x6B1420;
    }
    return s;
}

// ---------------- Canvas2D command sink ----------------
enum Op : int {
    OP_SAVE=1, OP_RESTORE=2, OP_TRANSLATE=3, OP_ROTATE=4, OP_SCALE=5,
    OP_TRANSFORM=6, OP_BEGIN=7, OP_MOVE=8, OP_LINE=9, OP_QUAD=10,
    OP_BEZIER=11, OP_CLOSE=12, OP_ARC=13, OP_FILL=14, OP_STROKE=15,
    OP_IMAGE=16, OP_CLIP=17, OP_RECT=18, OP_RECT_LINEAR=19, OP_RECT_RADIAL=20
};

struct DrawSink {
    struct ImageBuf { int w = 0, h = 0; std::vector<uint32_t> pixels; }; // BGRA premultiplied
    struct GradStop { double t; uint32_t argb; };
    std::vector<double> buf;
    std::vector<ImageBuf> images;
    struct State {
        uint32_t fill = 0xFF000000, stroke = 0xFF000000;
        double alpha = 1, lw = 1;
        int cap = 0, join = 0; // 0 butt/miter, 1 round
    };
    State st;
    struct Entry { State st; double m[6]; };
    std::vector<Entry> stack;
    double M[6] = {1,0,0,1,0,0};

    void put(double v) { buf.push_back(v); }
    static void mulMat(double m[6], double a, double b, double c, double d, double e, double f) {
        double r0 = m[0]*a + m[2]*b, r1 = m[1]*a + m[3]*b;
        double r2 = m[0]*c + m[2]*d, r3 = m[1]*c + m[3]*d;
        double r4 = m[0]*e + m[2]*f + m[4], r5 = m[1]*e + m[3]*f + m[5];
        m[0]=r0; m[1]=r1; m[2]=r2; m[3]=r3; m[4]=r4; m[5]=r5;
    }
    void reset(double ox, double oy, double sc) {
        buf.clear(); images.clear(); stack.clear(); st = State{};
        M[0]=1; M[1]=0; M[2]=0; M[3]=1; M[4]=0; M[5]=0;
        translate(ox, oy); scale(sc, sc);
    }
    void save() { stack.push_back({st, {M[0],M[1],M[2],M[3],M[4],M[5]}}); put(OP_SAVE); }
    void restore() {
        if (!stack.empty()) { st = stack.back().st; std::memcpy(M, stack.back().m, sizeof(M)); stack.pop_back(); }
        put(OP_RESTORE);
    }
    void translate(double x, double y) { put(OP_TRANSLATE); put(x); put(y); mulMat(M,1,0,0,1,x,y); }
    void scale(double x, double y) { put(OP_SCALE); put(x); put(y); mulMat(M,x,0,0,y,0,0); }
    void rotate(double a) { put(OP_ROTATE); put(a); mulMat(M,std::cos(a),std::sin(a),-std::sin(a),std::cos(a),0,0); }
    void transform(double a, double b, double c, double d, double e, double f) {
        put(OP_TRANSFORM); put(a); put(b); put(c); put(d); put(e); put(f); mulMat(M,a,b,c,d,e,f);
    }
    void beginPath() { put(OP_BEGIN); }
    void moveTo(double x, double y) { put(OP_MOVE); put(x); put(y); }
    void lineTo(double x, double y) { put(OP_LINE); put(x); put(y); }
    void quadraticCurveTo(double cx, double cy, double x, double y) { put(OP_QUAD); put(cx); put(cy); put(x); put(y); }
    void bezierCurveTo(double c1x, double c1y, double c2x, double c2y, double x, double y) {
        put(OP_BEZIER); put(c1x); put(c1y); put(c2x); put(c2y); put(x); put(y);
    }
    void closePath() { put(OP_CLOSE); }
    void arc(double x, double y, double r, double a0, double a1, bool ccw=false) {
        put(OP_ARC); put(x); put(y); put(r); put(a0); put(a1); put(ccw ? 1 : 0);
    }
    void fill() { put(OP_FILL); put((double)st.fill); put(clamp(st.alpha)); put(0); }
    void stroke() {
        put(OP_STROKE); put((double)st.stroke); put(clamp(st.alpha)); put(std::max(0.0, st.lw));
        put(st.cap == 1 ? 1 : 0); put(st.join == 1 ? 1 : 0);
    }
    // Canvas-like extended primitives used by species coat painters.
    // `argb` pixels are straight-alpha RGBA packed as 0xAARRGGBB.
    void drawImageRGBA(const std::vector<uint32_t>& argb, int w, int h, double dx, double dy, double dw, double dh) {
        if (w <= 0 || h <= 0 || argb.empty()) return;
        ImageBuf img; img.w = w; img.h = h; img.pixels.resize((size_t)w * h);
        for (int i = 0; i < w * h; i++) {
            uint32_t c = argb[i];
            uint32_t a = c >> 24, r = (c >> 16) & 255, g = (c >> 8) & 255, b = c & 255;
            uint32_t pr = (r * a + 127) / 255, pg = (g * a + 127) / 255, pb = (b * a + 127) / 255;
            img.pixels[i] = (a << 24) | (pr << 16) | (pg << 8) | pb; // BGRA premultiplied memory order
        }
        int idx = (int)images.size();
        images.push_back(std::move(img));
        put(OP_IMAGE); put(idx); put(dx); put(dy); put(dw); put(dh);
    }
    void clip(bool evenodd = false) { put(OP_CLIP); put(evenodd ? 1 : 0); }
    void fillRect(double x, double y, double w, double h) {
        put(OP_RECT); put((double)st.fill); put(clamp(st.alpha)); put(x); put(y); put(w); put(h);
    }
    void fillRectLinear(double x, double y, double w, double h,
                        double x0, double y0, double x1, double y1, const std::vector<GradStop>& stops) {
        put(OP_RECT_LINEAR); put((double)st.fill); put(clamp(st.alpha)); put(x); put(y); put(w); put(h);
        put(x0); put(y0); put(x1); put(y1); put((double)stops.size());
        for (const auto& s : stops) { put(s.t); put((double)s.argb); }
    }
    void fillRectRadial(double x, double y, double w, double h,
                        double cx, double cy, double r0, double r1, const std::vector<GradStop>& stops) {
        put(OP_RECT_RADIAL); put((double)st.fill); put(clamp(st.alpha)); put(x); put(y); put(w); put(h);
        put(cx); put(cy); put(r0); put(r1); put((double)stops.size());
        for (const auto& s : stops) { put(s.t); put((double)s.argb); }
    }
    double scaleX() const { return std::hypot(M[0], M[1]); }

    static uint32_t rgba(double r, double g, double b, double a) {
        auto c = [](double v) -> uint32_t { double x = std::floor(v + 0.5); return (uint32_t)(x < 0 ? 0 : (x > 255 ? 255 : x)); };
        uint32_t al = c(clamp(a) * 255.0);
        return (al << 24) | (c(r) << 16) | (c(g) << 8) | c(b);
    }
    void setFill(uint32_t argb) { st.fill = argb; }
    void setStroke(uint32_t argb) { st.stroke = argb; }
};

// ---------------- skeleton ----------------
struct RootXf {
    double lift = 0, kx = 1, sq = 1;
    double cy=1, sy=0, cp=1, sp=0, cr=1, sr=0;
    double px=0, py=0, pz=0, pivotY=0;
    Vec3 rot(double p, double T, double R) const {
        double iA = p*cr - T*sr, W = p*sr + T*cr;
        double b = W*cp - R*sp, qA = W*sp + R*cp;
        return {iA*cy + qA*sy, b, -iA*sy + qA*cy};
    }
    Vec3 dir(const Vec3& p) const { return rot(p.x, p.y, p.z); }
    Vec3 vec(const Vec3& p) const { return rot(p.x*kx, p.y*sq, p.z*kx); }
    Vec3 pt(const Vec3& p) const {
        Vec3 t = rot(p.x*kx, p.y*sq - pivotY, p.z*kx);
        return {t.x + px, t.y + pivotY + py + lift, t.z + pz};
    }
};

inline RootXf makeRootXf(const Pose::Root& r) {
    RootXf f;
    f.sq = clamp(r.squash == 0 ? 1.0 : r.squash, 0.4, 2.0);
    f.kx = 1.0 / std::sqrt(f.sq);
    f.pivotY = r.pivotY;
    f.cy = std::cos(r.yaw); f.sy = std::sin(r.yaw);
    f.cp = std::cos(r.pitch); f.sp = std::sin(r.pitch);
    f.cr = std::cos(r.roll); f.sr = std::sin(r.roll);
    f.px = r.x; f.py = r.y; f.pz = r.z;
    return f;
}

struct LegNode {
    Vec3 hip, knee, paw, foot, toe, dir, floor;
    int side = 1; bool front = true;
};
struct EarNode { Vec3 base, tip; };

struct Skeleton {
    RootXf F;
    Vec3 root, pelvis, spine, chest, neck, mid, neckCtl, back, head;
    Vec3 hx, hy, hz;
    double up = 0, sl = 0, chestAt = 0;
    Vec3 tail[13];
    EarNode earL, earR;
    LegNode legFL, legFR, legBL, legBR;
    Vec3 dir(const Vec3& p) const { return F.dir(p); }
    Vec3 hp(double x, double y, double z) const { return head + hx*x + hy*y + hz*z; }
    double tailR0 = 4.5, tailR1 = 1.7, tailN = 12;
    double tr(double n) const { return lerp(tailR0, tailR1, std::pow(clamp(n, 0.0, tailN) / tailN, 0.9)); }
};

struct IKResult { Vec3 knee, paw; };
inline IKResult legIK(const Vec3& o, const Vec3& Q, double y, double F, const Vec3& J) {
    Vec3 G = Q - o;
    double X = len3(G);
    const double A = (y + F) * 0.985;
    Vec3 e = Q;
    if (X > A) {
        double R = std::min(X / A, 1.7);
        y *= R; F *= R;
        if (X > A * 1.7) { e = o + G * ((A * 1.7) / X); G = e - o; X = A * 1.7; }
    }
    Vec3 a = norm3(G, {0,-1,0});
    double c = std::max(X, std::fabs(y - F) + 0.5);
    Vec3 h = J + a * (-dot(J, a));
    if (len3(h) < 0.05) h = Vec3{0,1,0} + a * (-a.y);
    h = norm3(h, {0,1,0});
    double p = clamp((y*y - F*F + c*c) / (2*c), -y, y);
    double T = std::sqrt(std::max(0.0, y*y - p*p));
    return {o + a * p + h * T, e};
}

struct EarShape { double x, y, z, hw, th, a, b; };
inline EarShape earShape(double side, double pitch, double splay, double y) {
    auto A_ = [](double o, double Q, double yy) {
        double x = std::min(o / 34.0, 1.0);
        return Q * std::pow(1.0 - std::pow(1.0 - x, yy), 0.86);
    };
    double fo = 1 + A_(y, 10.4, 1.9);
    double fi = 1 + A_(y, 12.5, 1.6);
    double th = 1 + A_(y, 9.5, 1.5);
    double J = ss(-y, -34, -10);
    double G = 15.5 + (fo - fi) / 2.0;
    double X = 41.0 - y;
    double A = -2.5 + 0.06 * y;
    const double e = 15, a = 13, c = -2;
    double h = -pitch * J;
    double p = -splay * J;
    double T = G - e, R = X - a, iA = A - c, W;
    W = R * std::cos(h) - iA * std::sin(h);
    iA = R * std::sin(h) + iA * std::cos(h);
    R = W;
    W = T * std::cos(p) - R * std::sin(p);
    R = T * std::sin(p) + R * std::cos(p);
    T = W;
    return {side * (e + T), a + R, c + iA, (fo + fi) / 2.0, th, h, side * p};
}

inline Skeleton solveSkeleton(const Pose& Q, const AnimalSpec& spec, const AnimalHooks* hooks = nullptr) {
    Skeleton o;
    RootXf y = makeRootXf(Q.root);
    Vec3 F = {Q.pelvis.x, Q.pelvis.y, Q.pelvis.z};
    Vec3 J = {Q.chest.x, Q.chest.y, Q.chest.z};
    Vec3 G = J - F;
    Vec3 X = norm3(G);
    double A = len3(G);
    double e = ss(X.y, 0.05, 0.85);
    Vec3 a = norm3({G.x, 0, std::max(G.z, -6.0) + 9 + 6 * e});
    Vec3 c = {a.z, 0, -a.x};
    auto hfun = [&](Vec3 Yq, double CA, double sq, double Vq, double Mq, double Jq) {
        double sV = std::cos(Jq), CV = std::sin(Jq);
        double cV = CA * sq, UV = -Vq;
        double dV = cV * sV - UV * CV, GV = cV * CV + UV * sV;
        return Yq + Vec3{0, GV, 0} + c * dV + a * Mq;
    };
    Vec3 p = norm3(Vec3{-a.x * e, 1 - e, -a.z * e} - X * dot(Vec3{-a.x * e, 1 - e, -a.z * e}, X), {0,1,0});
    Vec3 mid = mix3(F, J, 0.5);
    double T = clamp(1.5 + (28 - A) * 0.35, -2, 7);
    Vec3 R = mid + p * T;
    double iA = 8 - std::min(y.pt(F).y - y.py, y.pt(J).y - y.py);
    y.lift = std::max(0.0, iA);

    // head basis
    Vec3 W = {Q.head.x, Q.head.y, Q.head.z};
    double b = std::cos(Q.head.yaw), qA = std::sin(Q.head.yaw);
    double i = std::cos(Q.head.pitch), I = std::sin(Q.head.pitch);
    double E = std::cos(Q.head.roll), S = std::sin(Q.head.roll);
    auto U = [&](double Yq, double CA, double sq) {
        double Vq = Yq * E - CA * S, Mq = Yq * S + CA * E;
        double Jq = Mq * i - sq * I, sV = Mq * I + sq * i;
        return Vec3{Vq * b + sV * qA, Jq, -Vq * qA + sV * b};
    };
    const double m = spec.headScale;
    Vec3 D = y.vec(U(m, 0, 0));
    Vec3 u = y.vec(U(0, m, 0));
    Vec3 k = y.vec(U(0, 0, m));
    Vec3 f = y.pt(mix3(J, W, spec.headPull));
    Vec3 v = spec.skull;
    double BA = std::hypot(D.y * v.x, u.y * v.y, k.y * v.z);
    f.y += std::max(0.0, BA - (f.y - y.py));
    auto uA = [&](double x, double yy, double z) { return f + D * x + u * yy + k * z; };

    // legs
    auto solveLeg = [&](const Pose::Leg& Vq, int side, bool front) -> LegNode {
        Vec3 Mq = front ? hfun(J, side, 8.6, 5 + 1 * e, 1 + 9.5 * e, Q.chest.roll)
                        : hfun(F, side, 9.2 + 2 * e, 5 - 4 * e, 2.5 * e, Q.pelvis.roll);
        double Jq = ss(Vq.y, 4, 16);
        double sV = clamp(Vq.curl, 0, 1);
        Vec3 CV = norm3(Vec3{0.1 * side, 0, 1} + a * 0.6);
        Vec3 cV = {Vq.x, Vq.y + 4.6, Vq.z};
        Vec3 UV = norm3(cV - Mq, {0,-1,0});
        Vec3 dV = cross(UV, c);
        double GV = front ? -1.0 : 1.0;
        Vec3 FV = norm3(dV * GV + (front ? Vec3{0,1,0} : a) * (0.7 * GV * dot(UV, c) * dot(UV, c)) + c * (0.28 * side));
        IKResult KV = front ? legIK(Mq, cV, spec.upper, spec.fore, FV) : legIK(Mq, cV, spec.thigh, spec.shin, FV);
        Vec3 LV = norm3(norm3(KV.paw - KV.knee, {0,-1,0}) + a * (front ? 0.9 : 0.0));
        Vec3 fV = norm3(mix3(CV, LV, Jq * 0.85), CV);
        fV = norm3(mix3(fV, {0,-1,-0.25}, sV * 0.8), CV);
        Vec3 TV = KV.paw + fV * 1.8; TV.y -= 0.2;
        LegNode ln;
        ln.hip = y.pt(Mq); ln.knee = y.pt(KV.knee); ln.paw = y.pt(KV.paw);
        ln.foot = y.pt(TV); ln.toe = y.pt(TV + fV * 6.5);
        ln.dir = fV; ln.side = side; ln.front = front; ln.floor = y.pt(cV);
        return ln;
    };
    o.legFL = solveLeg(Q.legFL, 1, true);
    o.legFR = solveLeg(Q.legFR, -1, true);
    o.legBL = solveLeg(Q.legBL, 1, false);
    o.legBR = solveLeg(Q.legBR, -1, false);

    // tail
    {
        const Pose::Tail& O = Q.tail;
        const int H = std::min(12, std::max(1, (int)std::lround(spec.tailN)));
        const double aA = spec.tailLen / H;
        Vec3 MA = {-a.x * std::cos(O.lift), std::sin(O.lift), -a.z * std::cos(O.lift)};
        Vec3 x = {a.x * std::sin(O.lift), std::cos(O.lift), a.z * std::sin(O.lift)};
        MA = rotAxis(MA, {0,1,0}, -O.side);
        x = rotAxis(x, {0,1,0}, -O.side);
        Vec3 gA = F + X * (-9 - 1 * e) + a * (-3 - 7 * e) + p * (3 * (1 - e));
        MA = y.dir(MA); x = y.dir(x);
        Vec3 TA[13];
        TA[0] = y.pt(gA);
        double NA = Q.root.y;
        double Cq = clamp(O.ground, 0, 1);
        if (Cq) TA[0].y = std::max(TA[0].y, lerp(TA[0].y, NA + spec.tailR0, Cq));
        double sA = 0;
        Vec3 Yq = y.dir(rotAxis({-a.x, 0, -a.z}, {0,1,0}, -O.side));
        double cax = std::hypot(Yq.x, Yq.z);
        double dAx = cax > 0.05 ? Yq.x / cax : 0.0;
        double dAz = cax > 0.05 ? Yq.z / cax : 1.0;
        for (int n = 1; n <= H; n++) {
            Vec3 CA = cross(x, MA);
            double sq = (double)n / H;
            double Vq = O.wave * std::sin(O.phase - 3.6 * sq) * (0.15 + 0.85 * sq);
            double Mq = O.curlSide / H + (Vq - sA);
            double Jq = O.curlUp / H;
            sA = Vq;
            Vec3 sV = norm3(MA + CA * (-std::tan(clamp(Mq, -1.2, 1.2))));
            Vec3 CV = Vec3{sV.x * std::cos(Jq), sV.y * std::cos(Jq), sV.z * std::cos(Jq)} + x * std::sin(Jq);
            x = norm3(x + sV * (-std::sin(Jq) / std::max(0.2, std::cos(Jq))));
            MA = norm3(CV);
            x = norm3(x - MA * dot(x, MA));
            Vec3 cV = TA[n - 1];
            Vec3 UV = cV + MA * aA;
            double dV = NA + lerp(spec.tailR0, spec.tailR1, std::pow(n / (double)H, 0.9));
            if (Cq && UV.y < dV) {
                Vec3 GV = UV, FV = x;
                double KV = clamp((dV - UV.y) / aA, 0, 1);
                double LV = lerp(UV.y, dV, Cq);
                double fV = clamp(LV - cV.y, -aA, aA);
                double TV = std::sqrt(std::max(0.05, aA * aA - fV * fV));
                double ZV = std::max(0.0, 0.45 - (MA.x * dAx + MA.z * dAz));
                double zV = MA.x + dAx * ZV, WV = MA.z + dAz * ZV;
                double jV = std::hypot(zV, WV);
                zV /= jV; WV /= jV;
                UV = {cV.x + zV * TV, LV, cV.z + WV * TV};
                MA = norm3(UV - cV);
                x = x + Vec3{0,1,0} * (3 * KV * Cq);
                x = norm3(x - MA * dot(x, MA), {0,1,0});
                if (Cq < 1) {
                    UV = mix3(GV, UV, Cq);
                    MA = norm3(UV - cV);
                    x = mix3(FV, x, Cq);
                    x = norm3(x - MA * dot(x, MA), FV);
                }
            }
            double GV = std::hypot(MA.x, MA.z);
            double FV = dAx * (1 - GV) + MA.x;
            double KV = dAz * (1 - GV) + MA.z;
            double LV = std::hypot(FV, KV); if (LV == 0) LV = 1;
            dAx = FV / LV; dAz = KV / LV;
            TA[n] = UV;
        }
        for (int i = 0; i < 13; i++) o.tail[i] = TA[i];
    }

    o.tailR0 = spec.tailR0; o.tailR1 = spec.tailR1; o.tailN = spec.tailN;
    o.F = y;
    o.root = {Q.root.x, Q.root.y, Q.root.z};
    o.pelvis = y.pt(F);
    o.chest = y.pt(J);
    o.spine = y.pt(mix3(mix3(F, J, 0.5), R, 0.5));
    Vec3 Dq = J + X * 6.0;
    o.mid = y.pt(R);
    o.neckCtl = y.pt(Dq);
    o.back = y.dir(p);
    o.up = e; o.sl = A; o.chestAt = 0;
    o.neck = mix3(y.pt(Dq), f, 0.45);
    o.head = f; o.hx = D; o.hy = u; o.hz = k;
    auto solveEar = [&](int side, const Pose::Ear& pe) -> EarNode {
        std::vector<HookEar> custom;
        if (hooks && hooks->ears(side, pe, false, spec, custom) && !custom.empty()) {
            const HookEar& tipH = custom.front();
            const HookEar& baseH = custom.back();
            return {uA(baseH.x, baseH.y, baseH.z), uA(tipH.x, tipH.y, tipH.z)};
        }
        EarShape b = earShape(side, pe.pitch, pe.splay, 25);
        EarShape t = earShape(side, pe.pitch, pe.splay, 0);
        return {uA(b.x, b.y, b.z), uA(t.x, t.y, t.z)};
    };
    o.earL = solveEar(1, Q.earL);
    o.earR = solveEar(-1, Q.earR);
    return o;
}

// ---------------- RigEngine ----------------
struct Surface { int part, a, b, rim; };

class RigEngine {
public:
    static constexpr int MAXS = 200;
    static constexpr int L = 48;
    AnimalSpec spec;
    const AnimalHooks* hooks = nullptr;
    Skeleton sk;

    // surfaces
    int Z = 0;
    std::vector<Surface> segs;
    int partOf[MAXS]{};
    double kA_[MAXS]{}, PA_[MAXS]{}, pq_[MAXS]{}, Uq_[MAXS]{};
    double Bq_[MAXS]{}, qsh_[MAXS]{}, xq_[MAXS]{}, wq_[MAXS]{};
    double lV_[MAXS]{}, RV_[MAXS]{}, eV_[MAXS]{}, MV_[MAXS]{}, M_[MAXS]{}, min_[MAXS]{}, Pq_[MAXS]{};
    double shX_[MAXS]{}, shZ_[MAXS]{}, shDA_[MAXS]{}, shN_[MAXS]{}, shY_[MAXS]{}, shS_[MAXS]{};
    double vr[MAXS*L]{}, vg[MAXS*L]{}, vC[MAXS*L]{}, vw[MAXS*L]{};
    double cosL[L]{}, sinL[L]{};

    // grid / fields
    double uq = 1, mq = 0, qV = 0;
    int FA = 0, pA = 0;
    std::vector<float> fld[9];
    std::vector<float> xA, eA, yA;
    std::vector<int32_t> tq;
    int bufCap = 0;
    double chestAt = 0;

    RigEngine() {
        for (int i = 0; i < L; i++) { double a = (i / (double)L) * TAU; cosL[i] = std::cos(a); sinL[i] = std::sin(a); }
    }
    explicit RigEngine(const AnimalSpec& s) : spec(s) {
        for (int i = 0; i < L; i++) { double a = (i / (double)L) * TAU; cosL[i] = std::cos(a); sinL[i] = std::sin(a); }
    }
    void setSpec(const AnimalSpec& s, const AnimalHooks* h = nullptr) { spec = s; hooks = h; }

    // --- surface creation (jq) ---
    int jq(int part, Vec3 Q, double y, double F, double J, double G, double X, double A, double e, bool hasFloor) {
        int a = Z++;
        if (hasFloor) {
            double E = std::sqrt(std::max(0.0, G));
            double S = Q.y - e;
            if (S < E) {
                double U = std::max(0.3, S / E);
                double m = std::pow(U, -0.22);
                F *= U * m; X *= U * m;
                G *= U * U;
                y *= m * m; J *= m * m; A *= m * m;
            }
        }
        partOf[a] = part; pq_[a] = Q.y; kA_[a] = Q.x;
        PA_[a] = Q.z * SE - Q.y * CE;
        Uq_[a] = Q.z * CE + Q.y * SE;
        double c = y;
        double h = J * SE - F * CE;
        double p = A * SE * SE - 2 * X * SE * CE + G * CE * CE;
        double T = J * CE + F * SE;
        double R = A * SE * CE + X * (SE * SE - CE * CE) - G * SE * CE;
        double iA = A * CE * CE + 2 * X * SE * CE + G * SE * SE;
        Bq_[a] = c; qsh_[a] = h; xq_[a] = p;
        double W = std::max(c * p - h * h, 1e-6);
        lV_[a] = p / W; RV_[a] = -h / W; eV_[a] = c / W;
        MV_[a] = lV_[a] * T + RV_[a] * R;
        M_[a] = RV_[a] * T + eV_[a] * R;
        min_[a] = std::max(0.0, iA - (MV_[a] * T + M_[a] * R));
        Pq_[a] = c + p;
        wq_[a] = std::sqrt((c + p) / 2.0);
        double bb = std::exp(-std::max(0.0, Q.y) / 34.0);
        double qA = 0.34 * bb, i = 0.13 * bb, I = 34.0 * (1 - bb);
        shX_[a] = Q.x + 0.34 * I;
        shZ_[a] = Q.z + 0.13 * I;
        shDA_[a] = y + 2 * qA * F + qA * qA * G;
        shN_[a] = J + qA * X + i * F + qA * i * G;
        shY_[a] = A + 2 * i * X + i * i * G;
        {
            double E = (shDA_[a] + shY_[a]) / 2.0;
            double S = std::hypot((shDA_[a] - shY_[a]) / 2.0, shN_[a]);
            shS_[a] = std::sqrt(std::max(0.0, part >= 7 ? E + S : E - S));
        }
        return a;
    }

    void YA(const Skeleton& o, const Pose& Q, bool hi) {
        Z = 0; segs.clear();
        RootXf J = o.F;
        double G = o.up, X = Q.root.y;
        Vec3 A = J.vec({1,0,0}), e = J.vec({0,1,0}), a = J.vec({0,0,1});
        double p0 = dot(A,A), p1 = dot(A,e), p2 = dot(A,a), p3 = dot(e,e), p4 = dot(e,a), p5 = dot(a,a);
        auto T = [&](int part, Vec3 O, double H, double aA, bool hasFloor = true) {
            double MA = H * H;
            return jq(part, O, p0*MA, p1*MA, p2*MA, p3*MA, p4*MA, p5*MA, aA, hasFloor);
        };
        auto R = [&](int part, int a_, int b_, int rim) { segs.push_back({part, a_, b_, rim}); };
        int iA = 0;
        auto W = [&](int N) { R(6, N, Z - 1, iA++ ? 0 : 2); };
        int b = Z;
        double qA = clamp(std::pow(28.0 / std::max(o.sl, 8.0), 0.25), 0.93, 1.13);
        double I = lerp(spec.pelvisR[0], spec.pelvisR[1], G) * qA;
        double E = lerp(spec.midR[0], spec.midR[1], G) * qA;
        double S = lerp(spec.chestR[0], spec.chestR[1], G) * qA;
        double U = lerp(spec.neckR[0], spec.neckR[1], G);
        int m = hi ? 10 : 5, D = hi ? 8 : 3;
        for (int N = 0; N <= m; N++) {
            double O = (double)N / m;
            T(0, qbez(o.pelvis, o.mid, o.chest, O), (1-O)*(1-O)*I + 2*O*(1-O)*E + O*O*S, X);
        }
        for (int N = 1; N <= D; N++) {
            double O = (double)N / D;
            T(0, qbez(o.chest, o.neckCtl, o.head, O), lerp(S, U, std::sqrt(O)), X);
        }
        R(0, b, Z - 1, 0);
        chestAt = b + m;
        const LegNode* legs[4] = {&o.legFL, &o.legFR, &o.legBL, &o.legBR};
        for (int O = 0; O < 4; O++) {
            const LegNode& H = *legs[O];
            bool front = H.front;
            Vec3 aA = mix3(H.hip, front ? o.chest : o.pelvis, 0.22);
            b = Z;
            Vec3 MA_ = H.knee * 1.7 - (H.hip + H.paw) * 0.35;
            double x = front ? spec.frontR[0] : lerp(spec.backR[0][0], spec.backR[0][1], G);
            double gA = front ? spec.frontR[1] : lerp(spec.backR[1][0], spec.backR[1][1], G);
            double TA = spec.pawR;
            int NA = hi ? 8 : 4;
            for (int Dq = 0; Dq <= NA; Dq++) {
                double bq = (double)Dq / NA;
                T(1 + O, qbez(aA, MA_, H.paw, bq), (1-bq)*(1-bq)*x + 2*bq*(1-bq)*gA + bq*bq*TA, X);
            }
            Vec3 Cq = J.vec(H.dir);
            double K = spec.footR[0] * spec.footR[0];
            double sA = spec.footR[1] * spec.footR[1] - K;
            double KA = spec.footR[2] * spec.footR[2] - K;
            Vec3 dA = norm3(cross({0,1,0}, H.dir), {1,0,0});
            Vec3 dAv = J.vec(dA);
            jq(1 + O, H.foot,
               p0*K + Cq.x*Cq.x*sA + dAv.x*dAv.x*KA,
               p1*K + Cq.x*Cq.y*sA + dAv.x*dAv.y*KA,
               p2*K + Cq.x*Cq.z*sA + dAv.x*dAv.z*KA,
               p3*K + Cq.y*Cq.y*sA + dAv.y*dAv.y*KA,
               p4*K + Cq.y*Cq.z*sA + dAv.y*dAv.z*KA,
               p5*K + Cq.z*Cq.z*sA + dAv.z*dAv.z*KA,
               X, true);
            R(1 + O, b, Z - 1, 1);
        }
        // tail
        b = Z;
        const int u = std::min(12, std::max(1, (int)std::lround(spec.tailN)));
        for (int N = 0; N <= u; N++) {
            T(5, o.tail[N], o.tr(N), X, false);
            if (hi && N < u) {
                Vec3 O_ = o.tail[std::max(0, N - 1)], H_ = o.tail[N], aA = o.tail[N + 1], MA_ = o.tail[std::min(u, N + 2)];
                T(5, ((O_ * -1) + H_ * 9 + aA * 9 + MA_ * -1) * (1.0 / 16.0), o.tr(N + 0.5), X, false);
            }
        }
        R(5, b, Z - 1, 1);
        // skull
        Vec3 hX = o.hx, hY = o.hy, hZ = o.hz;
        b = Z;
        auto AA = [&](int N, Vec3 O_, Vec3 H1, Vec3 H2, Vec3 H3, double x, double gA, double TA) {
            double NA = x * x, Cq = gA * gA, K = TA * TA;
            jq(N, O_,
               H1.x*H1.x*NA + H2.x*H2.x*Cq + H3.x*H3.x*K,
               H1.x*H1.y*NA + H2.x*H2.y*Cq + H3.x*H3.y*K,
               H1.x*H1.z*NA + H2.x*H2.z*Cq + H3.x*H3.z*K,
               H1.y*H1.y*NA + H2.y*H2.y*Cq + H3.y*H3.y*K,
               H1.y*H1.z*NA + H2.y*H2.z*Cq + H3.y*H3.z*K,
               H1.z*H1.z*NA + H2.z*H2.z*Cq + H3.z*H3.z*K,
               0, false);
        };
        AA(6, o.head, hX, hY, hZ, spec.skull.x, spec.skull.y, spec.skull.z);
        std::vector<std::vector<HookSkullLump>> skullGroups;
        if (hooks && hooks->skull(Q, spec, skullGroups)) {
            for (const auto& group : skullGroups) {
                W(b);
                b = Z;
                for (const auto& L : group)
                    AA(6, o.hp(L.x, L.y, L.z), hX, hY, hZ, L.rx, L.ry, L.rz);
            }
        }
        W(b);
        std::vector<std::vector<HookLump>> lumpGroups;
        if (hooks && hooks->lumps(o, Q, spec, lumpGroups)) {
            for (const auto& group : lumpGroups) {
                b = Z;
                for (const auto& L : group)
                    jq(0, Vec3{L.px, L.py, L.pz}, p0*L.r*L.r, p1*L.r*L.r, p2*L.r*L.r,
                       p3*L.r*L.r, p4*L.r*L.r, p5*L.r*L.r, L.free ? 0.0 : X, !L.free);
                R(0, b, Z - 1, 0);
            }
        }
        struct EarRef { int part; int side; const Pose::Ear* pose; };
        EarRef ears[2] = {{7, 1, &Q.earL}, {8, -1, &Q.earR}};
        for (auto& er : ears) {
            b = Z;
            std::vector<HookEar> customEars;
            bool useCustom = hooks && hooks->ears(er.side, *er.pose, hi, spec, customEars);
            int MA = useCustom ? (int)customEars.size() : (hi ? 12 : 6);
            for (int x = 0; x < MA; x++) {
                HookEar NA;
                double hh = 0;
                if (useCustom) {
                    NA = customEars[x];
                    hh = NA.hh;
                } else {
                    double gA = MA > 1 ? (double)x / (MA - 1) : 0.0;
                    double TA = 25 * (0.4 * gA + 0.6 * gA * gA);
                    EarShape es = earShape(er.side, er.pose->pitch, er.pose->splay, TA);
                    NA = {es.x, es.y, es.z, es.a, es.b, es.hw, 0, es.th};
                    hh = 1 + 0.03 * TA;
                }
                double Cq = std::cos(NA.a), K = std::sin(NA.a);
                double sA = std::cos(NA.b), dA = std::sin(NA.b);
                auto Bf = [&](double KA, double Dq, double bq) {
                    double QV = Dq * Cq - bq * K, hV = Dq * K + bq * Cq;
                    double Yq = KA * sA - QV * dA, CA = KA * dA + QV * sA;
                    return hX * Yq + hY * CA + hZ * hV;
                };
                Vec3 H1 = Bf(1,0,0), H2 = Bf(0,1,0), H3 = Bf(0,0,1);
                AA(er.part, o.hp(NA.x, NA.y, NA.z), H1, H2, H3, NA.hw, hh, NA.th);
            }
            R(er.part, b, Z - 1, 3);
            if (!(useCustom && spec.earLoose)) {
                int b2 = Z - 1;
                AA(6, o.head, hX, hY, hZ, spec.skull.x * 0.995, spec.skull.y * 0.995, spec.skull.z * 0.995);
                R(er.part, b2, Z - 1, 0);
            }
        }
    }

    // --- projection vertices (vq) ---
    void vq(int step) {
        for (int Q = 0; Q < Z; Q++) {
            double y = Bq_[Q], F = qsh_[Q], J = xq_[Q], G = kA_[Q], X = PA_[Q];
            int A = Q * L;
            for (int e = 0; e < L; e += step) {
                double a = cosL[e], c = sinL[e];
                double h = y*a + F*c, p = F*a + J*c;
                double T = std::sqrt(std::max(0.0, h*a + p*c));
                vr[A+e] = G + h/T; vg[A+e] = X + p/T; vC[A+e] = G*a + X*c + T;
            }
        }
    }

    // --- depth query (hq) ---
    double hq(double x, double y, int mask) const {
        double F = -1e9;
        for (int J = 0; J < Z; J++) {
            if ((mask >> partOf[J]) & 1) continue;
            double G = x - kA_[J], X = y - PA_[J];
            if (G*G + X*X > Pq_[J]) continue;
            double A = 1 - (G*G*lV_[J] + 2*G*X*RV_[J] + X*X*eV_[J]);
            if (A <= 0) continue;
            double e = Uq_[J] + MV_[J]*G + M_[J]*X + std::sqrt(std::max(0.0, A * min_[J]));
            if (e > F) F = e;
        }
        return F;
    }

    // --- shadow grid + draw (oq) ---
    double shadowF = 0, shadowJ = 1;
    void prepShadow(const Pose& Q) {
        shadowF = clamp(Q.shadow.alpha, 0, 1) * 0.16;
        shadowJ = Q.shadow.scale;
        if (shadowF <= 0.002) return;
        int G = 8, e = 4;
        double X = Q.root.x, A = Q.root.z;
        for (int a = 0; a < Z; a++) {
            int c = a * L;
            double h = X + (shX_[a] - X) * shadowJ;
            double p = A + (shZ_[a] - A) * shadowJ;
            double T = shDA_[a] * shadowJ * shadowJ, R = shN_[a] * shadowJ * shadowJ, iA = shY_[a] * shadowJ * shadowJ;
            for (int W = 0; W < L; W += e) {
                double b = cosL[W], qA = sinL[W];
                double i = T*b + R*qA, I = R*b + iA*qA;
                double E = std::sqrt(std::max(0.0, i*b + I*qA));
                vr[c+W] = h + i/E; vg[c+W] = p + I/E; vC[c+W] = h*b + p*qA + E; vw[c+W] = E * 0.95;
            }
        }
        double alpha = 1 - std::pow(1 - shadowF, 1.0 / G);
        // toFixed(5) rounding as JS does on the rgba string
        alpha = std::round(alpha * 1e5) / 1e5;
        shadowArgb = DrawSink::rgba(0, 0, 0, alpha);
    }
    uint32_t shadowArgb = 0;

    void drawShadow(DrawSink& ctx) {
        if (shadowF <= 0.002) return;
        int G = 8, e = 4;
        ctx.save();
        ctx.transform(1, 0, 0, SE, 0, 0);
        ctx.setFill(shadowArgb);
        for (int a = 0; a < G; a++) {
            double c = lerp(-4.5, 4.5, a / (double)(G - 1));
            ctx.beginPath();
            for (const auto& h : segs) {
                int p = (h.part >= 7 && h.b > h.a) ? (h.b - h.a)
                      : (h.a == h.b) ? 1
                      : (h.part == 5) ? 2 : 1;
                int T = std::min(h.b + 1, h.a + 1); // JS lA(h.b, h.a+1) = max(h.b, h.a+1)
                T = std::max(h.b, h.a + 1);
                for (int R = h.a; R < T; R += p) {
                    int iA = std::min(R + p, h.b);
                    int W = R * L, b = iA * L;
                    double qA = c * (0.55 + std::max(0.0, pq_[R]) / 38.0);
                    double i = c * (0.55 + std::max(0.0, pq_[iA]) / 38.0);
                    if (!(qA < -shS_[R] && i < -shS_[iA])) {
                        for (int I = 0; I < L; I += e) {
                            double E = cosL[I], S = sinL[I];
                            double U = vC[W+I], m = vC[b+I];
                            double D = lerp(qA, -vw[W+I], 1.0);
                            // JS lA(qA, -w[W+I]) = max(qA, -w)
                            D = std::max(qA, -vw[W+I]);
                            double u = std::max(i, -vw[b+I]);
                            bool k = U + D >= m + u;
                            int f = (k ? W : b) + I;
                            double v = k ? D : u;
                            if (I) ctx.lineTo(vr[f] + E*v, vg[f] + S*v);
                            else ctx.moveTo(vr[f] + E*v, vg[f] + S*v);
                        }
                        ctx.closePath();
                    }
                }
            }
            ctx.fill();
        }
        ctx.restore();
    }

    // --- grid setup (mA) ---
    static constexpr double XA = 7, Sq = 30;
    void mA(double o) {
        double Q = 1e9, y = 1e9, F = -1e9, J = -1e9;
        for (int X = 0; X < Z; X++) {
            double A = std::sqrt(std::max(0.0, Bq_[X]));
            double e = std::sqrt(std::max(0.0, xq_[X]));
            Q = std::min(Q, kA_[X] - A);
            F = std::max(F, kA_[X] + A);
            y = std::min(y, PA_[X] - e);
            J = std::max(J, PA_[X] + e);
        }
        uq = o > 3 ? 0.55 : clamp(3.2 / o, 1.0, 1.25);
        mq = std::floor((Q - XA) / uq) * uq;
        qV = std::floor((y - XA) / uq) * uq;
        FA = (int)std::ceil((F + XA - mq) / uq) + 1;
        pA = (int)std::ceil((J + XA - qV) / uq) + 1;
        int G = FA * pA;
        if (G > bufCap) {
            bufCap = (int)std::ceil(G * 1.3);
            for (int i = 0; i < 9; i++) fld[i].resize(bufCap);
            xA.resize(bufCap); eA.resize(bufCap); yA.resize(bufCap);
            tq.resize(bufCap * 2);
        }
    }

    // --- SDF add (bA) ---
    double wbuf[L]{};
    void bA(std::vector<float>& o, int Q, int y, double F, double J, double G = 0) {
        int X = Q * L, A = y * L;
        double* e = wbuf;
        int a = L / 8;
        for (int D = 0; D < L; D += F) e[D] = std::max(vC[X+D], vC[A+D]) - G;
        double c = std::max(0.0, std::floor((-e[L/2] - XA - mq) / uq));
        double h = std::min((double)(FA - 1), std::ceil((e[0] + XA - mq) / uq));
        double p = std::max(0.0, std::floor((-e[(L*3)/4] - XA - qV) / uq));
        double T = std::min((double)(pA - 1), std::ceil((e[L/4] + XA - qV) / uq));
        double R = e[0], iA = e[a], W = e[2*a], b = e[3*a], qA = e[4*a], i = e[5*a], I = e[6*a], E = e[7*a];
        double S = (kA_[Q] + kA_[y]) / 2, U = (PA_[Q] + PA_[y]) / 2;
        double m = std::max(

            std::sqrt(std::max(0.0, std::max(Bq_[Q], xq_[Q]) * 1.0 + std::abs(qsh_[Q]))),
            std::sqrt(std::max(0.0, std::max(Bq_[y], xq_[y]) + std::abs(qsh_[y])))
        ) + std::hypot(kA_[Q] - kA_[y], PA_[Q] - PA_[y]) / 2 - G;
        int c0 = (int)c, h0 = (int)h, p0 = (int)p, T0 = (int)T;
        for (int D = p0; D <= T0; D++) {
            double u = qV + D * uq;
            double k = (u - U) * (u - U);
            for (int f = c0; f <= h0; f++) {
                double v = mq + f * uq;
                int BA = D * FA + f;
                double uA = o[BA];
                if (uA < -7) continue;
                double AA = m + (uA + J < XA ? uA + J : XA);
                if (AA < 0 || (v - S) * (v - S) + k > AA * AA) continue;
                double N = (v + u) * 0.70710678118654752440;
                double O_ = (u - v) * 0.70710678118654752440;
                double H = v - R, MA = N - iA; int aA = 0;
                if (MA > H) { H = MA; aA = a; }
                MA = u - W; if (MA > H) { H = MA; aA = 2*a; }
                MA = O_ - b; if (MA > H) { H = MA; aA = 3*a; }
                MA = -v - qA; if (MA > H) { H = MA; aA = 4*a; }
                MA = -N - i; if (MA > H) { H = MA; aA = 5*a; }
                MA = -u - I; if (MA > H) { H = MA; aA = 6*a; }
                MA = -O_ - E; if (MA > H) { H = MA; aA = 7*a; }
                if (H > uA + J || H > XA) continue;
                int x = (aA + (int)F) % L;
                double gA = v*cosL[x] + u*sinL[x] - e[x];
                double TA;
                x = aA ? (aA - (int)F + L) % L : (L - (int)F) % L;
                TA = v*cosL[x] + u*sinL[x] - e[x];
                if (gA > H) {
                    do {
                        TA = H; H = gA;
                        aA = (aA + (int)F) % L;
                        x = (aA + (int)F) % L;
                        gA = v*cosL[x] + u*sinL[x] - e[x];
                    } while (gA > H);
                } else {
                    while (TA > H) {
                        gA = H; H = TA;
                        aA = aA ? ((aA - (int)F + L) % L) : ((L - (int)F) % L);
                        x = aA ? ((aA - (int)F + L) % L) : ((L - (int)F) % L);
                        TA = v*cosL[x] + u*sinL[x] - e[x];
                    }
                }
                double NA = 2*H - TA - gA;
                if (NA > 1e-6 && (H += ((gA - TA)*(gA - TA)) / (8*NA), true)) {
                    if (J) {
                        double Cq = std::max(J - std::abs(H - uA), 0.0) / J;
                        o[BA] = (float)(std::min(H, uA) - (Cq*Cq*J) / 4);
                    } else if (H < uA) o[BA] = (float)H;
                } else if (H < uA) o[BA] = (float)H;
            }
        }
    }

    bool partUsed[9]{};
    void Aq(double o, int ssStep, const Pose& Q, const Skeleton& y) {
        mA(o);
        int J = pA * 0, Jn = FA * pA;
        (void)J;
        for (int i = 0; i < 9; i++) partUsed[i] = false;
        for (const auto& h : segs) {
            auto& I = fld[h.part];
            if (!partUsed[h.part]) { partUsed[h.part] = true; std::fill(I.begin(), I.begin() + Jn, (float)Sq); }
            double E = std::max(h.b, h.a + 1); // JS lA(h.b,h.a+1)
            E = std::max((double)h.b, (double)h.a + 1);
            int Ei = (int)E;
            bool S = h.rim == 1 && h.part != 5;
            for (int U = h.a; U < Ei; U++) {
                int u2 = std::min(U + 1, h.b);
                bA(I, U, u2, ssStep, S && U == Ei - 1 ? 2.5 : 0.0);
            }
        }
        double X = Q.root.y;
        double A = y.up;
        double e = (1 - ss(y.pelvis.y - X, 17, 24)) * (1 - ss(std::fabs(Q.root.roll), 0.2, 0.6));
        if (e > 0.02) {
            struct RI { int i; double up; };
            std::vector<RI> rl;
            for (const auto& h : segs) if (h.rim == 1 && h.part != 5) rl.push_back({h.b, std::max(0.0, pq_[h.b] - X - 5)});
            // JS filter keeps all rim==1 segments except tail; there should be exactly 4 legs (all rim 1).
            if (rl.size() > 4) rl.resize(4);
            for (int I = 0; I < 4; I++) {
                if (I >= (int)rl.size()) break;
                for (int E = I + 1; E < 4; E++) {
                    if (E >= (int)rl.size()) break;
                    bA(fld[0], rl[I].i, rl[E].i, ssStep, 0, 14*(1-e) + 1.2*std::max(rl[I].up, rl[E].up));
                }
                if (I < 2 && A > 0.05) {
                    bA(fld[0], (int)chestAt, rl[I].i, ssStep, 0, 14*(1 - e*A) + 1.2*rl[I].up);
                }
            }
        }
        double a = 0.5 + 4.5 * (1 - e);
        auto hfun = [](double i, double I, double E) {
            double S = E - std::abs(i - I);
            return (i < I ? i : I) - (S > 0 ? (S*S) / E / 4 : 0);
        };
        auto pfun = [&](double i) { return (int)std::lround((2*i*i) / (uq*uq)); };
        for (int i = 1; i <= 4; i++) if (partUsed[i]) Xq(fld[i], pfun(1.1), Zq(i));
        auto& T = fld[6];
        auto& R = fld[7];
        auto& iA = fld[8];
        auto& W = fld[5];
        auto& c = fld[0];
        for (int i = 0; i < Jn; i++) {
            double I = c[i];
            double E = hfun(I, T[i], 4);
            for (int S = 1; S <= 4; S++) {
                double U = hfun(I, fld[S][i], a);
                if (U < E) E = U;
            }
            xA[i] = (float)std::min(E, hfun(T[i], std::min(R[i], iA[i]), spec.earMelt));
        }
        eA.assign(xA.begin(), xA.begin() + Jn);
        Xq(xA, pfun(1.7));
        Proj b = project(y.earL.tip);
        Proj qA = project(y.earR.tip);
        int I = 0;
        for (int i = 0; i < pA; i++) {
            for (int E = 0; E < FA; E++, I++) {
                double S = mq + E * uq, U = qV + i * uq;
                double m = (S - b.x)*(S - b.x) + (U - b.y)*(U - b.y);
                double D = (S - qA.x)*(S - qA.x) + (U - qA.y)*(U - qA.y);
                double u = m < D ? m : D;
                if (u < 144) xA[I] = (float)lerp(eA[I], xA[I], ss(std::sqrt(u), 4, 12));
                xA[I] = (float)hfun(xA[I], W[I], 5);
            }
        }
        Xq(xA, 1);
    }

    void Xq(std::vector<float>& o, int Q, std::array<int,4> box = {-1,-1,-1,-1}) {
        int F = box[0] < 0 ? 0 : box[0], J = box[1] < 0 ? 0 : box[1];
        int G = box[2] < 0 ? FA - 1 : box[2], X = box[3] < 0 ? pA - 1 : box[3];
        std::array<int,4> bb = {F, J, G, X};
        for (; Q > 0; Q--) {
            for (int A = bb[1]; A <= bb[3]; A++) {
                int e = A * FA + bb[0], a = A * FA + bb[2];
                yA[e] = o[e]; yA[a] = o[a];
                for (int c = e + 1; c < a; c++) yA[c] = (o[c-1] + 2*o[c] + o[c+1]) * 0.25f;
            }
            for (int A = bb[1] + 1; A < bb[3]; A++)
                for (int e = A*FA + bb[0], a = A*FA + bb[2]; e <= a; e++)
                    o[e] = (yA[e-FA] + 2*yA[e] + yA[e+FA]) * 0.25f;
        }
    }

    using Poly = std::vector<double>;
    void zq(const std::vector<float>& o, double Q, int y, std::vector<Poly>& out, std::array<int,4> box = {-1,-1,-1,-1}) {
        int J = FA * pA;
        std::fill(tq.begin(), tq.begin() + J * 2, -1);
        int X = box[0] < 0 ? 0 : box[0], A = box[1] < 0 ? 0 : box[1];
        int e = box[2] < 0 ? FA - 1 : box[2], a = box[3] < 0 ? pA - 1 : box[3];
        for (int c = A; c < a; c++) {
            for (int h = c*FA + X, p = c*FA + e; h < p; h++) {
                int T = (o[h] < Q ? 1 : 0) | (o[h+1] < Q ? 2 : 0) | (o[h+FA+1] < Q ? 4 : 0) | (o[h+FA] < Q ? 8 : 0);
                if (T == 0 || T == 15) continue;
                int R = h*2, iA = (h+1)*2 + 1, W = (h+FA)*2, b = h*2 + 1;
                switch (T) {
                    case 1: tq[b] = R; break;
                    case 2: tq[R] = iA; break;
                    case 3: tq[b] = iA; break;
                    case 4: tq[iA] = W; break;
                    case 6: tq[R] = W; break;
                    case 7: tq[b] = W; break;
                    case 8: tq[W] = b; break;
                    case 9: tq[W] = R; break;
                    case 11: tq[W] = iA; break;
                    case 12: tq[iA] = b; break;
                    case 13: tq[iA] = R; break;
                    case 14: tq[R] = b; break;
                    case 5: tq[b] = R; tq[iA] = W; break;
                    case 10: tq[R] = iA; tq[W] = b; break;
                }
            }
        }
        int c0 = A * FA * 2, h0 = std::min(J, (a + 1) * FA) * 2;
        for (int c = c0; c < h0; c++) {
            if (tq[c] < 0) continue;
            Poly p;
            for (int T = c; T >= 0 && tq[T] >= 0; ) {
                int R = T >> 1, iA = T & 1;
                double W = o[R], b = o[iA ? R + FA : R + 1];
                double qA = clamp((Q - W) / (b - W), 0, 1);
                int i = R % FA, I = (R - i) / FA;
                p.push_back(mq + (i + (iA ? 0 : qA)) * uq);
                p.push_back(qV + (I + (iA ? qA : 0)) * uq);
                int E = tq[T]; tq[T] = -1; T = E;
            }
            if (p.size() < 12) continue;
            for (int T = 0; T < y; T++) {
                int R = (int)p.size();
                std::vector<double> iA(R);
                for (int W = 0; W < R; W++)
                    iA[W] = (p[(W - 2 + R) % R] + 2*p[W] + p[(W + 2) % R]) / 4;
                p.swap(iA);
            }
            out.push_back(std::move(p));
        }
    }

    std::array<int,4> Zq(int o) const {
        double Q = 1e9, y = 1e9, F = -1e9, J = -1e9;
        for (int G = 0; G < Z; G++) {
            if (partOf[G] == o || (o >= 7 && partOf[G] == 6)) {
                double X = wq_[G] * 1.5 + 4;
                Q = std::min(Q, kA_[G] - X);
                F = std::max(F, kA_[G] + X);
                y = std::min(y, PA_[G] - X);
                J = std::max(J, PA_[G] + X);
            }
        }
        std::array<int,4> r;
        r[0] = std::max(0, (int)std::floor((Q - mq) / uq));
        r[1] = std::max(0, (int)std::floor((y - qV) / uq));
        r[2] = std::min(FA - 1, (int)std::ceil((F - mq) / uq));
        r[3] = std::min(pA - 1, (int)std::ceil((J - qV) / uq));
        return r;
    }

    static void Nq(DrawSink& o, const std::vector<Poly>& polys) {
        o.beginPath();
        for (const auto& y : polys) {
            int F = (int)y.size();
            if (F < 2) continue;
            o.moveTo((y[F-2] + y[0]) / 2, (y[F-1] + y[1]) / 2);
            for (int J = 0; J < F; J += 2) {
                int G = (J + 2) % F;
                o.quadraticCurveTo(y[J], y[J+1], (y[J] + y[G]) / 2, (y[J+1] + y[G+1]) / 2);
            }
            o.closePath();
        }
    }

    // rim light strokes (dq). `Q` is the draw scale in world units (passed as `G` in YV).
    void dq(DrawSink& o, double Q) {
        double F = std::max(0.85, 1.0 / Q);
        o.setFill(0xFF000000u | spec.colors.rim);
        o.beginPath();
        for (const auto& J : segs) {
            if (!J.rim) continue;
            int G = J.rim;
            int X = 1 << J.part;
            int A = G == 1 ? X : G == 2 ? (X | (1 << 7) | (1 << 8)) : (X | (1 << 6));
            double e = G == 3 ? 5 : G == 2 ? 0.8 : 0.6;
            double a = G == 3 ? 14 : G == 2 ? 5 : 3.6;
            Proj c{0,0,0}; bool hasC = G == 3;
            if (hasC) c = project((J.part == 7 ? sk.earL : sk.earR).tip);
            std::vector<Poly> polys;
            zq(fld[J.part], 0, 3, polys, Zq(J.part));
            for (const auto& h : polys) {
                int p = (int)h.size() / 2;
                std::vector<float> T(p), R(p), iA(p);
                bool W = false;
                for (int I = 0; I < p; I++) {
                    int E = (I - 2 + p) % p, S = (I + 2) % p;
                    double U = h[S*2] - h[E*2], m = h[S*2+1] - h[E*2+1];
                    double D = std::hypot(U, m); if (D == 0) D = 1;
                    R[I] = (float)(m / D); iA[I] = (float)(-U / D);
                    double u = h[I*2], k = h[I*2+1];
                    double f = 0, v = 0;
                    for (int AA = J.a; AA <= J.b; AA++) {
                        double N = u - kA_[AA], O = k - PA_[AA];
                        double H = std::hypot(N, O) - wq_[AA];
                        if (H > 12) continue;
                        double aA = H > 0 ? std::exp(-H / 1.5) : 1;
                        f += aA * (Uq_[AA] + MV_[AA]*N + M_[AA]*O);
                        v += aA;
                    }
                    if (v < 1e-9) continue;
                    f /= v;
                    double BA = hq(u + R[I]*0.6, k + iA[I]*0.6, A);
                    int gi = clamp((int)std::lround((k - qV) / uq), 0, pA - 1) * FA
                           + clamp((int)std::lround((u - mq) / uq), 0, FA - 1);
                    double uA = -xA[gi];
                    if (BA > -1e8 && BA < f + 0.4) {
                        double val = ss(f - BA, e, a) * ss(uA, 0.8, 2.6);
                        if (hasC) val *= 1 - ss(std::hypot(u - c.x, k - c.y), 7, 15);
                        T[I] = (float)val;
                        if (T[I] > 0) W = true;
                    }
                }
                if (!W) continue;
                int b = (int)std::max(1.0, std::round(2.6 / uq));
                auto filt = [&](int mode) {
                    std::vector<float> E(p);
                    for (int S = 0; S < p; S++) {
                        float U = T[S];
                        for (int m = -b; m <= b; m++) {
                            float v = T[(S + m + p) % p];
                            if (mode == 0) U = std::max(U, v);
                            else U = std::min(U, v);
                        }
                        E[S] = U;
                    }
                    T = E;
                };
                filt(0); filt(1); filt(1); filt(0);
                // JS qA(lA) lerp order: T = E after each; min/max as above.
                for (int I = 0; I < 2; I++) {
                    std::vector<float> E(p);
                    for (int S = 0; S < p; S++) {
                        float U = 0;
                        for (int m = -b; m <= b; m++) U += T[(S + m + p) % p];
                        E[S] = U / (2*b + 1);
                    }
                    T = E;
                }
                int i = 0;
                while (i < p && T[i] > 0.04f) i++;
                if (i == p) i = 0;
                for (int I = 0; I < p; ) {
                    if (T[(i + I) % p] <= 0.04f) { I++; continue; }
                    int E = I;
                    double S = 0;
                    float U = 0;
                    for (; E < p && T[(i + E) % p] > 0.04f; ) {
                        int m = (i + E) % p, D = (m + 1) % p;
                        S += std::hypot(h[D*2] - h[m*2], h[D*2+1] - h[m*2+1]);
                        U = std::max(U, T[m]);
                        E++;
                    }
                    if (S > 9 && U > 0.45) {
                        for (int m = I; m < E; m++) {
                            int D = (i + m) % p;
                            if (m == I) o.moveTo(h[D*2], h[D*2+1]);
                            else o.lineTo(h[D*2], h[D*2+1]);
                        }
                        for (int m = E - 1; m >= I; m--) {
                            int D = (i + m) % p;
                            double u = T[D] * F;
                            o.lineTo(h[D*2] - R[D]*u, h[D*2+1] - iA[D]*u);
                        }
                        o.closePath();
                    }
                    I = E;
                }
            }
        }
        o.fill();
    }

    void draw(DrawSink& ctx, Pose Q, double scale);
};

} // namespace cc
