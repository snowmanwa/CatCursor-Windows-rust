// Exact C++ port of CatCursor's canine rig module (dog / pug / dachshund).
// Mirrors Resources/cat.js tA(s,t): ear integration, skull groups and qV paint.
#pragma once
#include <algorithm>
#include <array>
#include <cmath>
#include <vector>
#include "rig_engine.h"
#include "pose_clips.h"

namespace cc {

struct DogEll { double x=0,y=0,z=0, r[3]={1,1,1}; double a=0,b=0; };
inline DogEll DE(double x,double y,double z,double rx,double ry,double rz){ DogEll e; e.x=x;e.y=y;e.z=z;e.r[0]=rx;e.r[1]=ry;e.r[2]=rz; return e; }
struct DogEarCfg { double x=0,y=0,z=0,len=0,flare=0; double thick[5]={1,1,1,1,1}, wide[5]={1,1,1,1,1}; };
struct DogJaw { double hy=0,hz=0,y=0,z=0,r=0,lip=0; };
struct DogConfig {
    double HEAD=1; Vec3 SK;
    double pelvis[2], mid[2], chest[2], neck[2];
    DogEarCfg EAR; DogEll UPPER[3], NOSE, CORNER, LIP; DogJaw JAW;
    double SICKLE=0; bool TIP=true; double LOW=0, LONG=0; int SWIRL=0;
    bool hasMarks=false; double mark[3] = {0,0,0.2};
    double SOCKS=0; bool MASK=false; int kind=0; // 0 dog, 1 pug, 2 dachshund
};

inline DogConfig dogConfigFor(const AnimalSpec& sp) {
    DogConfig c;
    c.kind = sp.colors.fur == 0xD8C2A0 ? 1 : (sp.colors.fur == 0x2D221E ? 2 : 0);
    c.pelvis[0]=sp.pelvisR[0]; c.pelvis[1]=sp.pelvisR[1];
    c.mid[0]=sp.midR[0]; c.mid[1]=sp.midR[1];
    c.chest[0]=sp.chestR[0]; c.chest[1]=sp.chestR[1];
    c.neck[0]=sp.neckR[0]; c.neck[1]=sp.neckR[1];
    auto EY=[](double y,double z,double rx,double ry,double rz){ return DE(0,y,z,rx,ry,rz); };
    if (c.kind == 1) {
        c.HEAD=.95; c.SK={27,20.8,19.6}; c.TIP=false; c.LOW=3; c.SWIRL=2; c.MASK=true;
        c.EAR={20,14.6,-1,14,.45,{2.4,3,3.2,3,2.4},{6,7,6.6,5.4,3.2}};
        c.UPPER[0]=EY(-5.8,9,13.6,9,8.5); c.UPPER[1]=EY(-6.8,11.8,15.4,9.4,8.6); c.UPPER[2]=EY(-7,19.6,11.4,8,6.2);
        c.NOSE=EY(-1.6,24.8,4.4,3,2.4); c.CORNER=EY(-9.6,13,6,1.6,2.6); c.LIP=EY(-9.8,18.8,8.4,2.6,5);
        c.JAW={-9,6,-2,12.4,8.8,6.8};
    } else if (c.kind == 2) {
        c.HEAD=.8; c.SK={22.2,19.4,21.6}; c.TIP=false; c.LOW=10; c.LONG=8; c.hasMarks=true; c.mark[0]=.34;c.mark[1]=.64;c.mark[2]=.18; c.SOCKS=.2;
        c.EAR={17,11.4,-4,31,.12,{2.6,3.4,4,3.8,3},{6,7.6,9,9,6}};
        c.UPPER[0]=EY(-5.8,11,11,8,9); c.UPPER[1]=EY(-6.8,25,8.4,6.6,9); c.UPPER[2]=EY(-7.4,38,6.6,5.2,6);
        c.NOSE=EY(-4.4,42.4,3.9,3.1,2.8); c.CORNER=EY(-8.6,21,4.4,1.6,2.6); c.LIP=EY(-9,36,5.4,2.4,5);
        c.JAW={-8,12,-2,22,5.8,4.3};
    } else {
        c.HEAD=.88; c.SK={25.2,21.3,21}; c.SICKLE=.45; c.TIP=true;
        c.EAR={18.6,12.6,-3,27.5,.16,{2.6,3.5,4.1,3.9,3},{6.6,8.4,9,8.5,5.4}};
        c.UPPER[0]=EY(-6.8,11,13,8.4,9); c.UPPER[1]=EY(-7.2,20.5,10.6,7.6,8); c.UPPER[2]=EY(-7.4,27.8,8.8,6.4,6.4);
        c.NOSE=EY(-3.6,32.2,4.4,3.4,3.1); c.CORNER=EY(-9.2,18,5.4,1.6,2.6); c.LIP=EY(-9.6,27,6.9,2.8,5);
        c.JAW={-8.5,11,-2,14,7.4,5.6};
    }
    return c;
}

inline double dogMouthOpen(const Pose& p) { return std::max(0.0, std::min(1.1, p.mouth.open)); }
inline double dogTongue(const Pose& p, double open) {
    double l = clamp((open - 0.12) / 0.3), q = 1 - clamp(p.fx.meow * 10);
    return l * l * (3 - 2 * l) * q;
}

inline std::vector<HookEar> dogEars(const DogConfig& C, double side, const Pose::Ear& pe, bool hi) {
    const DogEarCfg& r = C.EAR;
    int tq = hi ? 17 : 8, mA = 20;
    double bA[3] = {pe.g[0], pe.g[1], pe.g[2]};
    double Xq = (pe.floor > 50 ? 99 : pe.floor) - 2.6;
    double zq = 1.5 * pe.splay, Nq = 1.1 * pe.pitch;
    double Zq = bA[0] + side * (zq + r.flare);
    double Aq = bA[1] - 0.25;
    double dq = clamp(bA[2], -0.8, 0.4) - Nq;
    { double d = std::hypot(Zq, std::hypot(Aq, dq)) + 1e-9; Zq/=d; Aq/=d; dq/=d; }
    std::vector<std::array<double,3>> Lq;
    Lq.push_back({side * r.x, r.y, r.z});
    double nV = Lq[0][0], SV = Lq[0][1], EV = Lq[0][2];
    for (int AV = 1; AV <= mA; AV++) {
        double oV = ss((double)AV / mA, 0, 0.45);
        double pV = side * 0.5 * (1 - oV) + Zq * oV;
        double Rq = -0.8 * (1 - oV) + Aq * oV;
        double BV = dq * oV;
        double kV = nV * bA[0] + SV * bA[1] + EV * bA[2] - Xq;
        if (kV > -3) {
            double YV = ss(kV, -3, 0);
            double nq = std::max(0.0, pV * bA[0] + Rq * bA[1] + BV * bA[2]) * YV;
            pV += side * 0.35 * YV - nq * bA[0];
            Rq -= nq * bA[1]; BV -= nq * bA[2];
        }
        double VV = r.len / mA / (std::hypot(pV, std::hypot(Rq, BV)) + 1e-9);
        nV += pV * VV; SV += Rq * VV; EV += BV * VV;
        kV = nV * bA[0] + SV * bA[1] + EV * bA[2] - Xq;
        if (kV > 0) { nV -= kV * bA[0]; SV -= kV * bA[1]; EV -= kV * bA[2]; }
        double xV = std::hypot(nV / (C.SK.x + 1.6), std::hypot(SV / (C.SK.y + 1.6), EV / (C.SK.z + 1.6)));
        if (xV < 1) { nV /= xV; SV /= xV; EV /= xV; }
        Lq.push_back({nV, SV, EV});
    }
    for (int AV = 0; AV < 14; AV++) {
        std::array<double,3> pV = Lq[0];
        for (int oV = 1; oV < mA; oV++) {
            auto Rq = Lq[oV]; auto BV = Lq[oV + 1];
            Lq[oV] = {(pV[0] + 2 * Rq[0] + BV[0]) / 4, (pV[1] + 2 * Rq[1] + BV[1]) / 4, (pV[2] + 2 * Rq[2] + BV[2]) / 4};
            pV = Rq;
        }
    }
    std::vector<HookEar> out;
    for (int AV = 0; AV < tq; AV++) {
        double oV = 1 - (double)AV / (tq - 1);
        int pV = std::min(mA - 1, (int)std::floor(oV * mA));
        double Rq = oV * mA - pV;
        auto BV = Lq[pV], kV = Lq[pV + 1], VV = Lq[std::max(0, pV - 1)], xV = Lq[std::min(mA, pV + 2)];
        double YV = xV[0] - VV[0], nq = xV[1] - VV[1], kq = xV[2] - VV[2];
        double Hq = std::hypot(YV, std::hypot(nq, kq)) + 1e-9;
        YV /= Hq; nq /= Hq; kq /= Hq;
        double o = oV * 4; int Q = std::min(3, (int)std::floor(o));
        double w = ss(o - Q, 0, 1);
        auto yf = [&](const double* F) { return F[Q] + (F[Q + 1] - F[Q]) * w; };
        HookEar h;
        h.x = BV[0] + (kV[0] - BV[0]) * Rq;
        h.y = BV[1] + (kV[1] - BV[1]) * Rq;
        h.z = BV[2] + (kV[2] - BV[2]) * Rq;
        h.hw = yf(r.thick); h.hh = 3.6; h.th = yf(r.wide);
        h.a = std::asin(clamp(-kq, -0.96, 0.96)); h.b = std::atan2(YV, -nq);
        out.push_back(h);
    }
    return out;
}

// ---- 2D blob helpers (eq / iq / cq / HA) ----
struct DogBlob { double PX[24], PY[24], H[24]; };
inline std::vector<DogBlob>& dogPaintBlobs();

inline DogBlob dogEq(const Skeleton& sk, const DogEll& l, double q, double V=1) {
    const auto& r = sk.hx; const auto& g = sk.hy; const auto& C = sk.hz;
    Proj w = project(sk.hp(l.x, l.y, l.z));
    double P = std::cos(l.a), EA = std::sin(l.a), Z = std::cos(l.b), IA = std::sin(l.b);
    double zA=0, rq=0, nA=0;
    double rows[3][4] = {{Z,IA,0,l.r[0]}, {-P*IA,P*Z,EA,l.r[1]}, {EA*IA,-EA*Z,P,l.r[2]}};
    for (auto& row : rows) {
        double YA=row[0], vq=row[1], hq=row[2], oq=row[3];
        double XA = r.x*YA + g.x*vq + C.x*hq;
        double Sq = r.y*YA + g.y*vq + C.y*hq;
        double FA = r.z*YA + g.z*vq + C.z*hq;
        double pA = XA * oq * V;
        double mq = (FA * SE - Sq * CE) * oq * V;
        zA += pA*pA; rq += pA*mq; nA += mq*mq;
    }
    DogBlob B;
    for (int i = 0; i < 24; i++) {
        double vq = std::cos(i / 24.0 * TAU), hq = std::sin(i / 24.0 * TAU);
        double oq = zA * vq + rq * hq, XA = rq * vq + nA * hq;
        double Sq = std::sqrt(oq * vq + XA * hq); if (Sq < 1e-6) Sq = 1e-6;
        B.PX[i] = w.x + oq / Sq + q * vq;
        B.PY[i] = w.y + XA / Sq + q * hq;
        B.H[i] = B.PX[i] * vq + B.PY[i] * hq;
    }
    return B;
}
inline DogBlob dogCircle(const Vec3& s, double t) {
    Proj q = project(s); DogBlob B;
    for (int i = 0; i < 24; i++) {
        double c = std::cos(i / 24.0 * TAU), sn = std::sin(i / 24.0 * TAU);
        B.PX[i] = q.x + t * c; B.PY[i] = q.y + t * sn;
        B.H[i] = B.PX[i] * c + B.PY[i] * sn;
    }
    return B;
}
inline void dogCq(DrawSink& s, const DogBlob& q, const DogBlob* Vp = nullptr) {
    const DogBlob& V = Vp ? *Vp : q;
    const DogBlob& r0 = q.H[23] >= V.H[23] ? q : V;
    double g = r0.PX[23], C = r0.PY[23];
    for (int w = 0; w <= 24; w++) {
        int L = w % 24;
        const DogBlob& P = q.H[L] >= V.H[L] ? q : V;
        double EA = P.PX[L], Z = P.PY[L];
        if (w) s.quadraticCurveTo(g, C, (g + EA) / 2, (C + Z) / 2);
        else s.moveTo((g + EA) / 2, (C + Z) / 2);
        g = EA; C = Z;
    }
    s.closePath();
}
inline void dogHA(DrawSink& s, uint32_t col, const std::vector<DogBlob>& blobs) {
    s.setFill(col); s.beginPath();
    for (size_t i = 0; i < blobs.size(); i++) {
        if (i + 1 < blobs.size()) dogCq(s, blobs[i], &blobs[i + 1]); else dogCq(s, blobs[i]);
    }
    s.fill();
}

struct DogPoseScalar { double SE=cc::SE, CE=cc::CE; };

class DogHooks : public AnimalHooks {
public:
    mutable DogConfig C;
    uint32_t col(uint32_t v) const { return 0xFF000000u | v; }

    const char* family() const override { return "canine"; }
    uint32_t supports() const override { return HK_EARS|HK_SKULL|HK_PAINT|HK_POSE; }
    void sync(const AnimalSpec& sp) const { C = dogConfigFor(sp); }

    void pose(Pose& p, const AnimalSpec& sp) const override {
        sync(sp);
        double low = C.LOW, lng = C.LONG;
        if (low > 0 || lng > 0) {
            double xA = clamp((p.pelvis.y - 12) / 10.0, 0, 1);
            double eA = xA * xA * (3 - 2 * xA);
            p.pelvis.y -= low * eA; p.chest.y -= low * eA; p.head.y -= low * eA;
            p.pelvis.z -= lng * eA; p.chest.z += lng * eA; p.head.z += lng * eA;
        }
        // JS IV(p): rotate [0,-1,0] by root then head as (x,y,z) = (t,l,q)
        double dir[3] = {0, -1, 0};
        auto rot = [&](double v[3], double yaw, double pitch, double roll) {
            double t = v[0], l = v[1], q = v[2], C, w, V;
            C = std::cos(yaw); w = std::sin(yaw);
            V = t * C - q * w; q = t * w + q * C; t = V;
            C = std::cos(pitch); w = std::sin(pitch);
            V = l * C + q * w; q = -l * w + q * C; l = V;
            C = std::cos(roll); w = std::sin(roll);
            V = t * C + l * w; l = -t * w + l * C; t = V;
            v[0] = t; v[1] = l; v[2] = q;
        };
        rot(dir, p.root.yaw, p.root.pitch, p.root.roll);
        rot(dir, p.head.yaw, p.head.pitch, p.head.roll);
        double sq = std::sqrt(p.root.squash == 0 ? 1.0 : p.root.squash);
        auto Zq = [&](double mV, double AV, double oV) {
            return (mV / sq * std::sin(p.root.roll) + (AV * sq - p.root.pivotY) * std::cos(p.root.roll))
                   * std::cos(p.root.pitch) - oV / sq * std::sin(p.root.pitch) + p.root.pivotY;
        };
        double SV = std::max(0.0, 8 - std::min(Zq(p.pelvis.x,p.pelvis.y,p.pelvis.z), Zq(p.chest.x,p.chest.y,p.chest.z)));
        double hp = sp.headPull;
        double mx = lerp(p.chest.x,p.head.x,hp), my = lerp(p.chest.y,p.head.y,hp), mz = lerp(p.chest.z,p.head.z,hp);
        double EV = std::max(Zq(mx,my,mz) + SV,
            std::hypot(dir[0]*C.SK.x, std::hypot(dir[1]*C.SK.y, dir[2]*C.SK.z)) * C.HEAD) / C.HEAD;
        p.earL.g[0]=dir[0]; p.earL.g[1]=dir[1]; p.earL.g[2]=dir[2]; p.earL.floor=EV;
        p.earR.g[0]=dir[0]; p.earR.g[1]=dir[1]; p.earR.g[2]=dir[2]; p.earR.floor=EV;
        double mA = std::max(0.0, std::min(1.0, (p.tail.lift - 0.2) / 0.5));
        p.tail.curlUp += C.SICKLE * mA;
    }

    bool ears(int side, const Pose::Ear& pe, bool hi, const AnimalSpec& sp, std::vector<HookEar>& out) const override {
        sync(sp);
        out = dogEars(C, side, pe, hi);
        return true;
    }

    bool skull(const Pose& p, const AnimalSpec& sp, std::vector<std::vector<HookSkullLump>>& out) const override {
        sync(sp);
        auto mk = [](const DogEll& e) { HookSkullLump l; l.x=e.x; l.y=e.y; l.z=e.z; l.rx=e.r[0]; l.ry=e.r[1]; l.rz=e.r[2]; return l; };
        double bA = dogMouthOpen(p);
        auto vq = [&](double j) {
            double xA=0.95*j, eA=std::cos(xA), yA=std::sin(xA);
            double tq=C.JAW.hy, mA=C.JAW.hz, y=C.JAW.y, z=C.JAW.z;
            DogEll e = DE(0, tq + y*eA - z*yA, mA + y*yA + z*eA, C.JAW.r, 3.5, 5);
            return e;
        };
        auto oq = [&](double j) {
            DogEll x = vq(j);
            return DogEll{0, x.y + 2.7, x.z + 0.2, C.JAW.lip, 1.8, 3.8, 0, 0};
        };
        auto hq = [&](double j, double xA) {
            DogEll eA = vq(j);
            return std::vector<DogEll>{
                DE(0, eA.y + 2.2, eA.z - 3, 4.4, 2, 4),
                DE(0, eA.y + 1.4 - 0.6 * xA, eA.z + 3.4, 4.5, 1.9, 2.6),
                DE(0, eA.y - 1 - 5.6 * xA, eA.z + 3.6 + 1.5 * xA, 4.1, 2.6, 1.7)
            };
        };
        std::vector<std::vector<HookSkullLump>> base;
        base.push_back({mk(C.UPPER[0]), mk(C.UPPER[1]), mk(C.UPPER[2])});
        base.push_back({mk(C.UPPER[2]), mk(C.NOSE)});
        if (bA > 0.02) {
            std::vector<HookSkullLump> jaw = {mk(C.UPPER[1]), mk(vq(bA))};
            base.push_back(jaw);
            auto o = oq(bA);
            base.push_back({mk(C.CORNER), mk(C.LIP), mk(o), mk(C.CORNER)});
            double tq = dogTongue(p, bA);
            if (tq > 0.02) {
                auto hs = hq(bA, tq);
                std::vector<HookSkullLump> tongue;
                for (size_t i=1;i<hs.size();i++) tongue.push_back(mk(hs[i]));
                base.push_back(tongue);
            }
        }
        out = base;
        return true;
    }

    bool paint(RigEngine& E, DrawSink& o, const Pose& P, bool hi) const override {
        const AnimalSpec& sp = E.spec;
        sync(sp);
        const Skeleton& sk = E.sk;
        auto colFur = col(sp.colors.fur), colTan = col(sp.colors.tan), colEar = col(sp.colors.ear);
        auto colMouth = col(sp.colors.mouth), colTongue = col(sp.colors.tongue), colNose = col(sp.colors.nose), colRim = col(sp.colors.rim);
        double bA = dogMouthOpen(P);
        Vec3 Xq{0, SE, CE};
        double zq = sk.up;
        auto maskExcept = [](std::initializer_list<int> parts) { int m = 511; for (int p : parts) m &= ~(1 << p); return m; };
        auto Aq = [&](const DogEll& l, double q = 0.5, double V = 1) { return dogEq(sk, l, q, V); };
        auto legAt = [&](int n) -> const LegNode& {
            return n==1?sk.legFL:n==2?sk.legFR:n==3?sk.legBL:sk.legBR;
        };
        auto dq = [&](int part) -> std::vector<DogBlob> {
            if (part == 5) {
                std::vector<DogBlob> out;
                for (int i=0;i<=sp.tailN;i++) {
                    double r = lerp(sp.tailR0, sp.tailR1, std::pow((double)i / sp.tailN, 0.9));
                    out.push_back(dogCircle(sk.tail[i], r));
                }
                return out;
            }
            if (part == 0) {
                std::vector<DogBlob> out;
                for (double G : {0.0, .25, .5, .75, 1.0}) {
                    double X=(1-G)*(1-G), A=2*G*(1-G), e=G*G;
                    auto a = [&](int c) { return lerp(C.pelvis[c], C.mid[c], 0); };
                    (void)a;
                    // interpolate along spine; radii follow body configs blended by up
                    Vec3 sd = sk.spine;
                    (void)sd;
                    Vec3 spn = qbez(sk.pelvis, sk.mid, sk.chest, G);
                    double pa = lerp(C.pelvis[0], C.pelvis[1], zq);
                    double ma = lerp(C.mid[0], C.mid[1], zq);
                    double ca = lerp(C.chest[0], C.chest[1], zq);
                    out.push_back(dogCircle(spn, (X*pa + A*ma + e*ca) * 0.96));
                }
                return out;
            }
            const LegNode& kq = legAt(part);
            Vec3 Hq = mix3(kq.hip, kq.front ? sk.chest : sk.pelvis, 0.22);
            double oo[3];
            oo[0] = kq.knee.x*1.7 - (kq.hip.x + kq.paw.x)*0.35;
            oo[1] = kq.knee.y*1.7 - (kq.hip.y + kq.paw.y)*0.35;
            oo[2] = kq.knee.z*1.7 - (kq.hip.z + kq.paw.z)*0.35;
            Vec3 Q = {oo[0], oo[1], oo[2]};
            double F = kq.front ? sp.frontR[0] : lerp(sp.backR[0][0], sp.backR[0][1], zq);
            double J = kq.front ? sp.frontR[1] : lerp(sp.backR[1][0], sp.backR[1][1], zq);
            std::vector<DogBlob> out;
            for (double G : {0.0, .25, .5, .75, 1.0}) {
                Vec3 pt = qbez(Hq, Q, kq.paw, G);
                double rad = (1-G)*(1-G)*F + 2*G*(1-G)*J + G*G*sp.pawR;
                out.push_back(dogCircle(pt, rad));
            }
            out.push_back(dogCircle(kq.foot, 5));
            return out;
        };
        auto Lq = [&](const std::vector<Proj>& nq, std::initializer_list<int> kq) {
            int Hq = maskExcept(kq);
            std::vector<int> oo(kq);
            std::vector<int> Q;
            for (const auto& y : nq) {
                if (!oo.empty() && E.hq(y.x, y.y, Hq) > y.depth + 1) {
                    for (int F : oo) {
                        if (E.hq(y.x, y.y, maskExcept({F})) > y.depth + 1) {
                            Q.push_back(F);
                            oo.erase(std::remove(oo.begin(), oo.end(), F), oo.end());
                        }
                    }
                }
            }
            if (!Q.empty()) {
                std::vector<DogBlob> all;
                for (int F : Q) { auto b = dq(F); all.insert(all.end(), b.begin(), b.end()); }
                dogHA(o, colFur, all);
            }
        };
        auto SV = [&](double nq) {
            double kq = lerp(0.74, 1, ss(-nq, -0.12, 0.38 - 0.12));
            if (nq < 0.12) dogHA(o, colFur, {Aq(DE(0,0,0,C.SK.x,C.SK.y,C.SK.z), 0, kq)});
        };
        bool IA = C.TIP;
        auto EV = [&]() {
            if (!IA) return;
            int kq = (int)sp.tailN;
            Proj Hq = project(sk.tail[kq]);
            if (E.hq(Hq.x, Hq.y, 1 << 5) > Hq.depth + 14) return;
            std::vector<Vec3> oo; std::vector<DogBlob> bl;
            int idx = 0;
            for (double Q : {0.72,0.8,0.88,0.94,1.0}) {
                int y = std::min(kq - 1, (int)std::floor(Q * kq));
                Vec3 pt = mix3(sk.tail[y], sk.tail[y+1], Q * kq - y);
                oo.push_back(pt);
                bl.push_back(dogCircle(pt, 4.6 + 0.4 * (++idx) / 5));
            }
            dogHA(o, colTan, bl);
            std::vector<Proj> pr; for (auto& v : oo) pr.push_back(project(v));
            Lq(pr, {0,1,2,3,4});
            bool hit = false;
            for (auto& v : oo) { Proj y = project(v); if (E.hq(y.x, y.y, 511 & ~(1 << 6)) > y.depth) { hit = true; break; } }
            if (hit) dogHA(o, colFur, {Aq(DE(0,0,0,C.SK.x,C.SK.y,C.SK.z), 1.2)});
        };
        double mV = sk.tail[(int)sp.tailN].z * CE + sk.tail[(int)sp.tailN].y * SE > sk.head.z * CE + sk.head.y * SE;
        if (!mV) EV();
        bool nA = C.SWIRL > 0;
        // SWIRL drawn after ears? In JS: mV||EV(), nA&&!mV&&FA(...)
        // FA defined below
        auto FA = [&](bool front) {
            std::vector<Proj> zq2;
            Vec3 Nq = norm3(cross(sk.tail[1] - sk.tail[0], sk.tail[4] - sk.tail[3]), {0,0,1});
            double Zq2 = 1.5 * ss(std::fabs(Nq.y * SE + Nq.z * CE), 0.2, 0.5);
            if (Zq2 < 0.1) return;
            int Xq2 = (int)sp.tailN;
            for (int Aq2 = C.SWIRL; Aq2 < Xq2; Aq2++) {
                Vec3 dq_ = sk.tail[Aq2] - sk.tail[Aq2-1];
                Vec3 Lq_ = sk.tail[Aq2+1] - sk.tail[Aq2];
                Vec3 nV_ = Lq_ - dq_;
                double SV_ = std::hypot(nV_.x, std::hypot(nV_.y, nV_.z)) + 1e-9;
                double EV_ = lerp(sp.tailR0, sp.tailR1, std::pow((double)Aq2 / Xq2, 0.9)) * lerp(0.4, 0.95, (double)Aq2 / Xq2);
                zq2.push_back(project({sk.tail[Aq2].x + nV_.x/SV_*EV_, sk.tail[Aq2].y + nV_.y/SV_*EV_, sk.tail[Aq2].z + nV_.z/SV_*EV_}));
            }
            if (zq2.empty()) return;
            o.setStroke(colRim); o.st.lw = Zq2; o.st.cap = 1; o.st.join = 1;
            o.beginPath(); o.moveTo(zq2[0].x, zq2[0].y);
            for (size_t i=1;i+1<zq2.size();i++)
                o.quadraticCurveTo(zq2[i].x, zq2[i].y, (zq2[i].x+zq2[i+1].x)/2, (zq2[i].y+zq2[i+1].y)/2);
            o.stroke();
            for (auto& q : zq2) q.depth += 8;
            Lq(zq2, {0,1,2,3,4});
            if (!front) {
                bool hit=false;
                for (auto& q : zq2) if (E.hq(q.x,q.y,1<<6)>q.depth){hit=true;break;}
                if (hit) dogHA(o, colFur, {Aq(DE(0,0,0,C.SK.x,C.SK.y,C.SK.z), 1.2)});
            }
        };
        if (nA && !mV) FA(false);

        struct EarProj { std::vector<HookEar> L; double f; };
        std::vector<EarProj> AV;
        for (int side : {1,-1}) {
            auto kq = dogEars(C, side, side > 0 ? P.earL : P.earR, hi);
            int oo = ((int)kq.size() >> 1) + 1;
            double Q=0,y=0,F=0;
            for (int G=0;G<oo;G++) {
                Q += kq[G].x / C.SK.x; y += kq[G].y / C.SK.y; F += kq[G].z / C.SK.z;
            }
            Vec3 Vv{sk.hx.x*Q + sk.hy.x*y + sk.hz.x*F,
                    sk.hx.y*Q + sk.hy.y*y + sk.hz.y*F,
                    sk.hx.z*Q + sk.hy.z*y + sk.hz.z*F};
            double J = dot(Vv, Xq) / C.HEAD / (std::hypot(Q, std::hypot(y, F)) + 1e-9);
            AV.push_back({kq, J});
        }
        std::sort(AV.begin(), AV.end(), [](const EarProj& a, const EarProj& b){ return a.f < b.f; });

        auto oV = [&](const EarProj& nq) {
            if (sp.colors.ear == 0) return;
            std::vector<DogBlob> bl;
            for (auto& kq : nq.L) {
                DogEll e; e.x=kq.x;e.y=kq.y;e.z=kq.z; e.r[0]=kq.hw; e.r[1]=kq.hh; e.r[2]=kq.th; e.a=kq.a; e.b=kq.b;
                bl.push_back(Aq(e, 0.6));
            }
            dogHA(o, colEar, bl);
        };
        auto pV = [&](const EarProj& nq) {
            if (sp.colors.ear == 0) return;
            std::vector<Proj> kq;
            Vec3 Hq = sk.hz;
            for (size_t Q=0;Q<nq.L.size();Q++) {
                if (Q % 2 == 0) {
                    for (double y : {-0.75, 0.0, 0.75}) {
                        auto& pp = nq.L[Q];
                        Proj F = project(sk.hp(pp.x, pp.y, pp.z) + Hq * (pp.th * y));
                        F.depth += 2; kq.push_back(F);
                    }
                }
            }
            Lq(kq, {0,1,2,3,4,5});
        };
        double Rq = dot(sk.hz, Xq) / C.HEAD;
        auto vq = [&](double j) -> DogEll {
            double xA=0.95*j, eA=std::cos(xA), yA=std::sin(xA);
            return DE(0, C.JAW.hy + C.JAW.y*eA - C.JAW.z*yA, C.JAW.hz + C.JAW.y*yA + C.JAW.z*eA, C.JAW.r, 3.5, 5);
        };
        auto oq = [&](double j) {
            DogEll x = vq(j);
            return std::array<DogEll,4>{C.CORNER, C.LIP,
                DE(0, x.y + 2.7, x.z + 0.2, C.JAW.lip, 1.8, 3.8), C.CORNER};
        };
        auto hq = [&](double j, double xA) {
            DogEll eA = vq(j);
            return std::array<DogEll,3>{DE(0,eA.y+2.2,eA.z-3,4.4,2,4), DE(0,eA.y+1.4-0.6*xA,eA.z+3.4,4.5,1.9,2.6), DE(0,eA.y-1-5.6*xA,eA.z+3.6+1.5*xA,4.1,2.6,1.7)};
        };
        bool hasBV = bA > 0.02;
        DogEll BV{};
        double kV = 0;
        if (hasBV) { BV = vq(bA); kV = dogTongue(P, bA); }
        auto VV = [&]() {
            struct Layer { uint32_t color; std::vector<DogEll> es; };
            std::vector<Layer> nq;
            if (hasBV) {
                nq.push_back({colTan, {C.UPPER[1], BV}});
                auto oj = oq(bA);
                nq.push_back({colMouth, {oj.begin(), oj.end()}});
                if (kV > 0.02) { auto hs = hq(bA, kV); nq.push_back({colTongue, {hs.begin(), hs.end()}}); }
            }
            nq.push_back({colTan, {C.UPPER[1], C.UPPER[2]}});
            nq.push_back({colNose, {C.NOSE}});
            if (Rq < -0.1) {
                Layer kq = nq.back(); nq.pop_back();
                if (nq.size() > 2 && nq[2].color == colTongue) { Layer t = nq[2]; nq.erase(nq.begin()+2); nq.insert(nq.begin(), t); }
                nq.insert(nq.begin(), kq);
            }
            if (C.SOCKS > 0) {
                std::vector<DogBlob> bl;
                for (size_t i=1;i<3;i++) bl.push_back(Aq(C.UPPER[i], 2.2));
                if (hasBV) { bl.push_back(Aq(C.UPPER[1], 2.2)); bl.push_back(Aq(BV, 2.2)); }
                dogHA(o, colFur, bl);
            }
            for (auto& L : nq) {
                std::vector<DogBlob> bl;
                for (auto& e : L.es) bl.push_back(Aq(e, L.color == colTan ? 0.7 : 0.2));
                dogHA(o, L.color, bl);
            }
        };
        auto xV = [&]() {
            std::vector<Proj> pr;
            for (int i=1;i<3;i++) { auto& e=C.UPPER[i]; Proj p=project(sk.hp(e.x,e.y,e.z)); p.depth += e.r[2]*0.6; pr.push_back(p); }
            { auto& e=C.NOSE; Proj p=project(sk.hp(e.x,e.y,e.z)); p.depth += e.r[2]*0.6; pr.push_back(p); }
            Lq(pr, {0,1,2,3,4,5});
        };
        auto YV = [&]() {
            if (!C.MASK || !(Rq < 0.3)) return;
            dogHA(o, colFur, {Aq(DE(0,0,0,C.SK.x,C.SK.y,C.SK.z), 0, lerp(0.05,1,ss(-Rq,-0.3,0.12)))});
        };
        if (Rq < 0) { VV(); if (C.MASK) YV(); else SV(Rq); }
        for (auto& nq : AV) {
            if (nq.f < 0.12) { oV(nq); pV(nq); SV(nq.f); }
        }
        if (C.SOCKS > 0) {
            struct LF { int i; Proj q; double w; };
            std::vector<LF> ls;
            auto hdot = [&](const Vec3& a, const Vec3& b) { Vec3 d=a-b; return (d.y*SE + d.z*CE) / (std::hypot(d.x,std::hypot(d.y,d.z))+1e-9); };
            double bA2 = hdot(sk.chest, sk.pelvis);
            double Xq2 = hdot(sk.legFL.hip, sk.legFR.hip);
            for (int i=0;i<4;i++) {
                const LegNode& Aq2 = legAt(i+1);
                double dq2 = std::max(0.0, i < 2 ? -bA2 : bA2) + std::max(0.0, i % 2 ? Xq2 : -Xq2);
                double Lq2 = 1 - ss(dq2, 0.68, 0.86);
                Proj nV2 = project(Aq2.paw); nV2.depth += 12;
                ls.push_back({i, nV2, Lq2});
            }
            std::sort(ls.begin(), ls.end(), [](const LF& a, const LF& b){ return a.q.depth < b.q.depth; });
            for (auto& lf : ls) {
                if (lf.w < 0.05) continue;
                const LegNode& Aq2 = legAt(lf.i+1);
                auto foot = [&](double EV2) {
                    return std::vector<DogBlob>{
                        dogCircle(mix3(Aq2.paw, Aq2.knee, 0.2), 6.6*lf.w + EV2),
                        dogCircle(Aq2.paw, 7.2*lf.w + EV2),
                        dogCircle(Aq2.foot, 7.0*lf.w + EV2)
                    };
                };
                dogHA(o, colFur, foot(1.3 * lf.w));
                dogHA(o, colTan, foot(0));
                std::vector<int> parts; for (int k : {0,1,2,3,4}) if (k != lf.i + 1) parts.push_back(k);
                // call Lq with runtime list
                int Hq3 = 511; for (int k : parts) Hq3 &= ~(1 << k);
                std::vector<int> oo = parts; std::vector<int> Q;
                if (!oo.empty() && E.hq(lf.q.x, lf.q.y, Hq3) > lf.q.depth + 1) {
                    for (int F : oo) if (E.hq(lf.q.x, lf.q.y, 511 & ~(1 << F)) > lf.q.depth + 1) { Q.push_back(F); oo.erase(std::remove(oo.begin(), oo.end(), F), oo.end()); }
                }
                if (!Q.empty()) { std::vector<DogBlob> all; for (int F : Q) { auto b = dq(F); all.insert(all.end(), b.begin(), b.end()); } dogHA(o, colFur, all); }
            }
        }
        if (C.hasMarks) {
            // Sq: 3D projected ellipse mark
            Vec3 hxyz;
            auto Nqf = [&](const Vec3& a, double d) { return Vec3{a.x*d, a.y*d, a.z*d}; };
            double Aq2 = C.mark[0], dq2 = C.mark[1], Lq2 = C.mark[2];
            std::vector<int> sides = {1, -1};
            std::vector<Proj> Zq2;
            o.setFill(colTan); o.beginPath();
            Vec3 w = {0, SE, CE};
            for (int nV2 : sides) {
                Vec3 qv = Nqf(sk.hx, C.SK.x), Vv = Nqf(sk.hy, C.SK.y), rv = Nqf(sk.hz, C.SK.z);
                Vec3 gdir = {nV2 * std::sin(Aq2) * std::cos(dq2), std::sin(dq2), std::cos(Aq2) * std::cos(dq2)};
                Vec3 L = {dot(qv,w)/dot(qv,qv), dot(Vv,w)/dot(Vv,Vv), dot(rv,w)/dot(rv,rv)};
                double Pn = std::hypot(L.x,std::hypot(L.y,L.z)); if(Pn<1e-9) continue;
                Vec3 EA = {L.x/Pn,L.y/Pn,L.z/Pn};
                double Zn = std::hypot(gdir.x,std::hypot(gdir.y,gdir.z)) + 1e-9;
                Vec3 IA = {gdir.x/Zn,gdir.y/Zn,gdir.z/Zn};
                Vec3 zA = std::fabs(IA.y) < 0.9 ? Vec3{0,1,0} : Vec3{1,0,0};
                auto cr = [](const Vec3& a, const Vec3& b){ return Vec3{a.y*b.z-a.z*b.y, a.z*b.x-a.x*b.z, a.x*b.y-a.y*b.x}; };
                Vec3 nA2 = norm3(cr(IA,zA), {1,0,0});
                Vec3 vA2 = cr(IA,nA2);
                double WA = std::cos(Lq2), jq = std::sin(Lq2);
                bool vq2 = IA.x*EA.x + IA.y*EA.y + IA.z*EA.z > 0;
                std::vector<Proj> YA;
                for (int i=0;i<28;i++) {
                    double ang = (i/28.0)*TAU;
                    double XA = std::sin(ang)*jq, Sq = std::cos(ang)*jq;
                    Vec3 FA = {IA.x*WA + nA2.x*Sq + vA2.x*XA, IA.y*WA + nA2.y*Sq + vA2.y*XA, IA.z*WA + nA2.z*Sq + vA2.z*XA};
                    double pA2 = FA.x*EA.x + FA.y*EA.y + FA.z*EA.z;
                    if (pA2 > 0) vq2 = true;
                    else {
                        FA = {FA.x-pA2*EA.x, FA.y-pA2*EA.y, FA.z-pA2*EA.z};
                        double mq=std::hypot(FA.x,std::hypot(FA.y,FA.z)) + 1e-9;
                        FA = {FA.x/mq*1.05, FA.y/mq*1.05, FA.z/mq*1.05};
                    }
                    Vec3 pt = {sk.head.x + qv.x*FA.x + Vv.x*FA.y + rv.x*FA.z,
                               sk.head.y + qv.y*FA.x + Vv.y*FA.y + rv.y*FA.z,
                               sk.head.z + qv.z*FA.x + Vv.z*FA.y + rv.z*FA.z};
                    YA.push_back(project(pt));
                }
                if (!vq2) continue;
                Proj hq2 = YA[27];
                o.moveTo((hq2.x+YA[0].x)/2, (hq2.y+YA[0].y)/2);
                for (int i=0;i<28;i++) {
                    Proj Sq = YA[(i+1)%28];
                    o.quadraticCurveTo(YA[i].x, YA[i].y, (YA[i].x+Sq.x)/2, (YA[i].y+Sq.y)/2);
                }
                o.closePath();
                for (int i=0;i<28;i+=4) { Proj p = YA[i]; p.depth += 1.5; Zq2.push_back(p); }
            }
            o.fill();
            Lq(Zq2, {0,1,2,3,4,5});
        }
        if (Rq >= 0) { VV(); YV(); }
        xV();
        for (auto& nq : AV) {
            if (nq.f >= 0.12) {
                if (sp.colors.ear == sp.colors.tan) {
                    std::vector<DogBlob> bl;
                    for (auto& kq : nq.L) {
                        DogEll e; e.x=kq.x;e.y=kq.y;e.z=kq.z; e.r[0]=kq.hw; e.r[1]=kq.hh; e.r[2]=kq.th; e.a=kq.a; e.b=kq.b;
                        bl.push_back(Aq(e, 2.4));
                    }
                    dogHA(o, colFur, bl);
                }
                oV(nq); pV(nq);
            }
        }
        if (mV) EV();
        if (nA && mV) FA(true);
        return true;
    }
};

} // namespace cc
