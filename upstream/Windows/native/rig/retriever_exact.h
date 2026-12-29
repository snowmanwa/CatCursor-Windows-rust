// Exact port of the upstream golden retriever canine module
// (Resources/animals.js: nV/ZV/QV/vq/hV + golden traits). Flat coat only.
#pragma once
#include "rig_engine.h"
#include "rig_draw.h"
#include "small_exact.h"
#include <array>
#include <cmath>
#include <vector>
#include <algorithm>

namespace cc {
namespace rt {

inline Vec3 V3(double x, double y, double z) { return {x, y, z}; }
inline Vec3 addS(const Vec3& a, const Vec3& b, double s) { return {a.x + b.x * s, a.y + b.y * s, a.z + b.z * s}; }
inline Vec3 mulS(const Vec3& a, double s) { return {a.x * s, a.y * s, a.z * s}; }
inline Vec3 lerp3(const Vec3& a, const Vec3& b, double t) { return {a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t}; }
inline Vec3 bez3(const Vec3& a, const Vec3& b, const Vec3& c, double t) {
    double e = 1 - t;
    return {a.x * e * e + b.x * 2 * e * t + c.x * t * t,
            a.y * e * e + b.y * 2 * e * t + c.y * t * t,
            a.z * e * e + b.z * 2 * e * t + c.z * t * t};
}

struct UEll { double x, y, z; double r[3]; };
inline UEll EV(double x, double y, double z, double rx, double ry, double rz) { return {x, y, z, {rx, ry, rz}}; }

// ---- upstream golden config ----
constexpr double HEAD = 0.93;
constexpr double SK[3] = {26.4, 21.6, 21.2};
constexpr double BODY_M[4][2] = {{15, 19.2}, {14.8, 19.2}, {16.8, 18.6}, {14, 15.6}};
constexpr double BODY_FRONT[2] = {7.4, 6.4};
constexpr double BODY_BACK[2][2] = {{8.6, 12.0}, {7.2, 9.5}};
constexpr double PAW_R = 6.0;
constexpr double BODY_FOOT = 5.0;
const UEll UPPER[3] = {
    {0, -6.4, 11, {15, 9.6, 9}},
    {0, -7.2, 21, {13, 9.4, 8.6}},
    {0, -7.6, 30, {11.2, 8.2, 7}},
};
const UEll NOSE_E = {0, -2.8, 35.6, {5.4, 4, 3.1}};
const UEll CORNER_E = {0, -9.6, 18, {7.4, 1.6, 2.6}};
const UEll LIP_E = {0, -10.4, 29, {9.2, 2.8, 5}};
constexpr double JAW_HY = -9, JAW_HZ = 10, JAW_Y = -2, JAW_Z = 17, JAW_R = 9.2, JAW_LIP = 7.2;
constexpr double EAR_X = 21.4, EAR_Y = 10.4, EAR_Z = -3.4, EAR_LEN = 25, EAR_FLARE = 0.1;
constexpr double EAR_THICK[5] = {2.6, 3.4, 3.8, 3.6, 3};
constexpr double EAR_WIDE[5] = {6.4, 9.6, 10.4, 8.8, 5.2};
constexpr double PLUME_LEN = 22, PLUME_POW = 3.4;
constexpr double FRINGE_FROM = 2, FRINGE_HANG = 14, FRINGE_R = 8;
constexpr double MANE_OUT = 13;
constexpr double TAIL_LEN = 25, TAIL_R0 = 6, TAIL_R1 = 7.6, TAIL_N = 12;

// Two circle tables used by the golden module (GA = 24).
inline const std::array<double, 24>& ctab() {
    static const std::array<double, 24> v = [] {
        std::array<double, 24> a{};
        for (int i = 0; i < 24; i++) a[i] = std::cos((i / 24.0) * TAU);
        return a;
    }();
    return v;
}
inline const std::array<double, 24>& stab() {
    static const std::array<double, 24> v = [] {
        std::array<double, 24> a{};
        for (int i = 0; i < 24; i++) a[i] = std::sin((i / 24.0) * TAU);
        return a;
    }();
    return v;
}

struct UPoint { Vec3 p; double r; };

inline UEll jawMove(double K) {
    double t = 0.95 * K, c = std::cos(t), s = std::sin(t);
    double y = JAW_HY + JAW_Y * c - JAW_Z * s;
    double z = JAW_HZ + JAW_Y * s + JAW_Z * c;
    return EV(0, y, z, JAW_R, 3.5, 5);
}
inline std::array<UEll, 2> yq(double K) { return {UPPER[1], jawMove(K)}; }
inline std::array<UEll, 4> dq(double K) {
    UEll j = jawMove(K);
    return {CORNER_E, LIP_E, EV(0, j.y + 2.7, j.z + 0.2, JAW_LIP, 1.8, 3.8), CORNER_E};
}
inline std::array<UEll, 3> tongueP(double K, double tA) {
    UEll j = jawMove(K);
    return {EV(0, j.y + 2.2, j.z - 3, 4.4, 2, 4),
            EV(0, j.y + 1.4 - 0.6 * tA, j.z + 3.4, 4.5, 1.9, 2.6),
            EV(0, j.y - 1 - 5.6 * tA, j.z + 3.6 + 1.5 * tA, 4.1, 2.6, 1.7)};
}

// ---- web paint primitives ----
struct UShape {
    std::array<double, 24> PX{}, PY{}, H{};
};

inline UShape xq(const Vec3& p, double r) {
    Proj g = project(p);
    UShape s;
    const auto& va = ctab(); const auto& pq = stab();
    for (int i = 0; i < 24; i++) {
        s.PX[i] = g.x + r * va[i];
        s.PY[i] = g.y + r * pq[i];
        s.H[i] = s.PX[i] * va[i] + s.PY[i] * pq[i];
    }
    return s;
}

// Qq: projected oriented ellipsoid blob outline (head-space center).
inline UShape shapeOval(const Skeleton& sk, double cx, double cy, double cz,
                        double hw, double hh, double th, double a = 0, double b = 0,
                        double off = 0, double M = 1) {
    Vec3 k = sk.hx, F = sk.hy, L = sk.hz;
    Proj gA = project(sk.hp(cx, cy, cz));
    double P[3] = {hw, hh, th};
    double mA = std::cos(a), AA = std::sin(a), Iq = std::cos(b), Jq = std::sin(b);
    double rows[3][4] = {
        {Iq, Jq, 0, P[0]},
        {-mA * Jq, mA * Iq, AA, P[1]},
        {AA * Jq, -AA * Iq, mA, P[2]},
    };
    double tV = 0, $q = 0, Hq = 0;
    for (int r = 0; r < 3; r++) {
        double pA = rows[r][0], lV = rows[r][1], jq = rows[r][2], gq = rows[r][3];
        double aq = k.x * pA + F.x * lV + L.x * jq;
        double _ = k.y * pA + F.y * lV + L.y * jq;
        double _A = k.z * pA + F.z * lV + L.z * jq;
        double xA = aq * gq * M;
        double vq = (_A * SE - _ * CE) * gq * M;
        tV += xA * xA; $q += xA * vq; Hq += vq * vq;
    }
    UShape s;
    const auto& va = ctab(); const auto& pq = stab();
    for (int i = 0; i < 24; i++) {
        double lV = va[i], jq = pq[i];
        double gq = tV * lV + $q * jq;
        double aq = $q * lV + Hq * jq;
        double d = std::sqrt(std::max(0.0, gq * lV + aq * jq));
        if (d == 0) d = 1e-6;
        s.PX[i] = gA.x + gq / d + off * lV;
        s.PY[i] = gA.y + aq / d + off * jq;
        s.H[i] = s.PX[i] * lV + s.PY[i] * jq;
    }
    return s;
}

// kq: ellipsoid blob whose normal faces direction i.
inline UShape kqShape(const Vec3& o, const Vec3& i, double r) {
    Proj M = project(o);
    double k = i.x, F = i.z * SE - i.y * CE, L = 1 - k * k, gA = -k * F, P = 1 - F * F;
    UShape s;
    const auto& va = ctab(); const auto& pq = stab();
    for (int j = 0; j < 24; j++) {
        double tv = va[j], qv = pq[j];
        double Hq = L * tv + gA * qv, Pq = gA * tv + P * qv;
        double Sq = std::sqrt(std::max(1e-4, Hq * tv + Pq * qv));
        s.PX[j] = M.x + (r * Hq) / Sq;
        s.PY[j] = M.y + (r * Pq) / Sq;
        s.H[j] = s.PX[j] * tv + s.PY[j] * pq[j];
    }
    return s;
}

// BV: smooth union outline for a list of blobs, then fill a whole zA batch.
inline void blobPath(DrawSink& o, const std::vector<UShape>& a, double off = 0) {
    if (a.empty()) return;
    const auto& va = ctab(); const auto& pq = stab();
    int n = (int)a.size();
    int loops = std::max(1, n - 1);
    for (int g = 0; g < loops; g++) {
        const UShape& M = a[g];
        const UShape& k = a[std::min(g + 1, n - 1)];
        const UShape& F = M.H[23] >= k.H[23] ? M : k;
        double L = F.PX[23] + off * va[23];
        double gA = F.PY[23] + off * pq[23];
        for (int P = 0; P <= 24; P++) {
            int mA = P % 24;
            const UShape& AA = M.H[mA] >= k.H[mA] ? M : k;
            double Iq = AA.PX[mA] + off * va[mA];
            double Jq = AA.PY[mA] + off * pq[mA];
            if (P) o.quadraticCurveTo(L, gA, (L + Iq) * 0.5, (gA + Jq) * 0.5);
            else o.moveTo((L + Iq) * 0.5, (gA + Jq) * 0.5);
            L = Iq; gA = Jq;
        }
        o.closePath();
    }
}
inline void zA(DrawSink& o, uint32_t color, const std::vector<std::vector<UShape>>& groups) {
    bool any = false;
    for (auto& g : groups) if (!g.empty()) any = true;
    if (!any) return;
    o.setFill(0xFF000000u | color);
    o.beginPath();
    for (auto& g : groups) blobPath(o, g);
    o.fill();
}
inline std::vector<UShape> ellsToShapes(const Skeleton& sk, const UEll* e, int n, double off) {
    std::vector<UShape> out;
    for (int i = 0; i < n; i++) out.push_back(shapeOval(sk, e[i].x, e[i].y, e[i].z, e[i].r[0], e[i].r[1], e[i].r[2], 0, 0, off));
    return out;
}
inline UShape headEllShape(const Skeleton& sk, double off, double M) {
    return shapeOval(sk, 0, 0, 0, SK[0], SK[1], SK[2], 0, 0, off, M);
}

// ---- golden pose helper (module bq/Bq) ----
inline double bqOpen(const Pose& P) {
    double v = P.mouth.open;
    return std::max(0.0, std::min(1.1, v));
}
inline double BqFactor(const Pose& P, double t) {
    double n = std::max(0.0, std::min(1.0, (t - 0.12) / 0.3));
    double g = 1 - std::max(0.0, std::min(1.0, P.fx.meow * 10));
    return n * n * (3 - 2 * n) * g;
}

// ---- golden lumps ----
inline std::vector<UPoint> plumeLumps(const Skeleton& sk, const Pose& P) {
    int l = 12;
    const Vec3& Lq = sk.tail[l - 1], &rq = sk.tail[l], &fA = sk.tail[l - 2];
    double yA = P.root.y;
    double Yq = rq.x - Lq.x, Rq = rq.y - Lq.y, Vq = rq.z - Lq.z;
    Vec3 jA = rq;
    double OA = Yq - (Lq.x - fA.x), q = Rq - (Lq.y - fA.y), B = Vq - (Lq.z - fA.z);
    double Z = TAIL_R1, b = 4, aA = PLUME_LEN / b;
    std::vector<UPoint> mq;
    for (int RA = 0; RA <= 4; RA++) {
        double FA = RA / 4.0;
        double oq = std::max(0.9, Z * (1 - std::pow(FA, PLUME_POW)));
        if (RA) {
            double cq = std::hypot(Yq, Rq, Vq); if (!cq) cq = 1;
            jA = {jA.x + (Yq / cq) * aA,
                  std::max(yA + oq, jA.y + (Rq / cq) * aA),
                  jA.z + (Vq / cq) * aA};
            Yq += OA * 1.2; Rq += q * 1.2; Vq += B * 1.2;
        }
        mq.push_back({jA, oq});
    }
    return mq;
}
inline std::vector<UPoint> fringeLumps(const Skeleton& sk, const Pose& P, const std::vector<UPoint>& plume) {
    std::vector<Vec3> Lq;
    for (int i = (int)FRINGE_FROM; i <= 12; i++) Lq.push_back(sk.tail[i]);
    for (size_t i = 1; i < plume.size(); i++) Lq.push_back(plume[i].p);
    int rq = (int)Lq.size() - 1;
    double fA = P.root.y;
    std::vector<UPoint> yA;
    for (int mq = 0; mq <= rq; mq++) {
        const Vec3& Yq = Lq[std::max(0, mq - 1)];
        const Vec3& Rq = Lq[std::min(rq, mq + 1)];
        double Vq = Rq.x - Yq.x, jA = Rq.y - Yq.y, OA = Rq.z - Yq.z;
        double q = std::hypot(Vq, jA, OA); if (!q) q = 1;
        double B = mq / (double)rq;
        double z = -jA / q;
        double Z = FRINGE_R * std::pow(std::sin(PI * std::min(1.0, 0.02 + 0.9 * B)), 0.8);
        double b = FRINGE_HANG * std::pow(std::sin(PI * std::pow(B, 0.8)), 0.9);
        double px = Lq[mq].x - ((z * -Vq) / q) * b;
        double py = std::max(fA + Z, Lq[mq].y - (1 - (jA * jA) / q / q) * b);
        double pz = Lq[mq].z - ((z * -OA) / q) * b;
        yA.push_back({{px, py, pz}, Z});
    }
    return yA;
}
inline std::vector<std::vector<UPoint>> maneLumps(const Skeleton& sk, const Pose& P) {
    double l = sk.up;
    Vec3 Lq = norm3(sk.dir({0, 0, 1}));
    Vec3 rq = norm3(sk.dir({1, 0, 0}));
    Vec3 fA = lerp3(sk.chest, sk.head, 0.34);
    double yA = P.root.y;
    double mq = 1.0; // pose.lie is undefined upstream
    auto Yq = [&](const Vec3& jA, double OA, double q, double B) {
        Vec3 z = addS(addS(jA, Lq, OA), rq, q);
        return V3(z.x, z.y + B, z.z);
    };
    double Rq = MANE_OUT;
    auto Vq = [&](const Vec3& j, double OA) -> UPoint {
        return {V3(j.x, std::max(yA + OA, j.y), j.z), OA};
    };
    std::vector<UPoint> g0 = {
        Vq(Yq(fA, Rq * 0.35, -9.5, -1), 9.5),
        Vq(Yq(fA, Rq * 0.8, 0, -4), 11),
        Vq(Yq(fA, Rq * 0.35, 9.5, -1), 9.5),
    };
    std::vector<UPoint> g1 = {
        Vq(Yq(fA, Rq * 0.8, 0, -4), 11),
        Vq(Yq(sk.chest, Rq + 1, 0, -3 + 3 * l), 9),
        Vq(Yq(sk.chest, Rq + 1 - 2 * l, 0, -13), 3.6 * mq + 0.4),
    };
    return {g0, g1};
}
inline std::vector<std::vector<UPoint>> legTufts(const Skeleton& sk, const Pose& P) {
    double l = 1 - ss(sk.up, 0.05, 0.4);
    Vec3 Lq = sk.dir({0, 0, 1});
    double rq = P.root.y;
    if (l < 0.05) return {};
    std::vector<std::vector<UPoint>> out;
    const LegNode* legs[2] = {&sk.legBL, &sk.legBR};
    const double yv[3] = {0.15, 0.5, 0.8};
    const double mqv[3] = {5, 8, 8.4};
    const double Yq[3] = {7.4, 5.4, 2.6};
    for (auto* fA : legs) {
        std::vector<UPoint> g;
        for (int i = 0; i < 3; i++) {
            Vec3 Rq = addS(lerp3(fA->hip, fA->paw, yv[i]), Lq, -mqv[i] * l);
            g.push_back({V3(Rq.x, std::max(rq + Yq[i], Rq.y), Rq.z), Yq[i] * l});
        }
        out.push_back(g);
    }
    return out;
}

// ---- ears (module vq) ----
inline std::vector<HookEar> retrieverEars(int side, const Pose::Ear& e, bool hi) {
    int Lq = hi ? 17 : 8, rq = 20;
    double g[3] = {e.g[0], e.g[1], e.g[2]};
    double yA = e.floor - 2.6;
    double mq = 1.5 * e.splay, Yq = 1.1 * e.pitch;
    double Rq = g[0] + side * (mq + EAR_FLARE);
    double Vq = g[1] - 0.25;
    double jA = clamp(g[2], -0.8, 0.4) - Yq;
    {
        double b = std::hypot(Rq, Vq, jA); if (!b) b = 1;
        Rq /= b; Vq /= b; jA /= b;
    }
    std::vector<Vec3> OA;
    OA.push_back({side * EAR_X, EAR_Y, EAR_Z});
    double q = OA[0].x, B = OA[0].y, z = OA[0].z;
    for (int b = 1; b <= rq; b++) {
        double aA = ss(b / (double)rq, 0, 0.45);
        double RA = side * 0.5 * (1 - aA) + Rq * aA;
        double FA = -0.8 * (1 - aA) + Vq * aA;
        double oq = jA * aA;
        double cq = q * g[0] + B * g[1] + z * g[2] - yA;
        if (cq > -3) {
            double ee = ss(cq, -3, 0);
            double r = std::max(0.0, RA * g[0] + FA * g[1] + oq * g[2]) * ee;
            RA += side * 0.35 * ee - r * g[0];
            FA -= r * g[1];
            oq -= r * g[2];
        }
        double oV = EAR_LEN / rq / (std::hypot(RA, FA, oq) > 0 ? std::hypot(RA, FA, oq) : 1.0);
        q += RA * oV; B += FA * oV; z += oq * oV;
        cq = q * g[0] + B * g[1] + z * g[2] - yA;
        if (cq > 0) { q -= cq * g[0]; B -= cq * g[1]; z -= cq * g[2]; }
        double Xq = std::hypot(q / (SK[0] + 1.6), B / (SK[1] + 1.6), z / (SK[2] + 1.6));
        if (Xq < 1) { q /= Xq; B /= Xq; z /= Xq; }
        OA.push_back({q, B, z});
    }
    for (int b = 0; b < 14; b++) {
        Vec3 RA = OA[0];
        for (int aA = 1; aA < rq; aA++) {
            Vec3 FA = OA[aA], oq = OA[aA + 1];
            OA[aA] = {(RA.x + 2 * FA.x + oq.x) / 4, (RA.y + 2 * FA.y + oq.y) / 4, (RA.z + 2 * FA.z + oq.z) / 4};
            RA = FA;
        }
    }
    std::vector<HookEar> Z;
    for (int b = 0; b < Lq; b++) {
        double aA = 1 - b / (double)(Lq - 1);
        int RA = std::min(rq - 1, (int)std::floor(aA * rq));
        double FA = aA * rq - RA;
        Vec3 oq = OA[RA], cq = OA[RA + 1], oV = OA[std::max(0, RA - 1)], Xq = OA[std::min(rq, RA + 2)];
        double e = Xq.x - oV.x, r = Xq.y - oV.y, V = Xq.z - oV.z;
        double a = std::hypot(e, r, V); if (!a) a = 1;
        e /= a; r /= a; V /= a;
        double E = aA * 4;
        int I = std::min(3, (int)std::floor(E));
        double mixT = ss(E - I, 0, 1);
        auto R = [&](const double* T) { return T[I] + (T[I + 1] - T[I]) * mixT; };
        HookEar h;
        h.x = oq.x + (cq.x - oq.x) * FA;
        h.y = oq.y + (cq.y - oq.y) * FA;
        h.z = oq.z + (cq.z - oq.z) * FA;
        h.hw = R(EAR_THICK);
        h.hh = 3.6;
        h.th = R(EAR_WIDE);
        h.a = std::asin(clamp(-V, -0.96, 0.96));
        h.b = std::atan2(e, -r);
        Z.push_back(h);
    }
    return Z;
}

// ---- pose hV ----
inline Vec3 headForward(const Pose& K) {
    double i = 0, n = -1, g = 0;
    auto k = [&](double yaw, double pitch, double roll) {
        double L = std::cos(yaw), gA = std::sin(yaw);
        double M = i * L - g * gA; g = i * gA + g * L; i = M;
        L = std::cos(pitch); gA = std::sin(pitch);
        M = n * L + g * gA; g = -n * gA + g * L; n = M;
        L = std::cos(roll); gA = std::sin(roll);
        M = i * L + n * gA; n = -i * gA + n * L; i = M;
    };
    k(K.root.yaw, K.root.pitch, K.root.roll);
    k(K.head.yaw, K.head.pitch, K.head.roll);
    return {i, n, g};
}

struct RetrieverExactHooks : AnimalHooks {
    const char* family() const override { return "canine_upstream"; }
    uint32_t supports() const override { return HK_EARS | HK_SKULL | HK_PAINT | HK_POSE | HK_LUMPS; }

    void pose(Pose& K, const AnimalSpec& sp) const override {
        Vec3 l = headForward(K);
        const Pose::Root& fA = K.root;
        double yA = fA.squash == 0 ? 1 : fA.squash;
        double mq = fA.pivotY;
        double Yq = 1 / std::sqrt(yA);
        auto Rq = [&](double Z, double b, double aA) {
            return (Z * Yq * std::sin(fA.roll) + (b * yA - mq) * std::cos(fA.roll)) * std::cos(fA.pitch)
                   - aA * Yq * std::sin(fA.pitch) + mq;
        };
        double q = sp.headPull;
        double B = std::max(0.0, 8 - std::min(Rq(K.pelvis.x, K.pelvis.y, K.pelvis.z), Rq(K.chest.x, K.chest.y, K.chest.z)));
        double z = std::max(Rq(K.chest.x + (K.head.x - K.chest.x) * q,
                               K.chest.y + (K.head.y - K.chest.y) * q,
                               K.chest.z + (K.head.z - K.chest.z) * q) + B,
                            std::hypot(l.x * SK[0], l.y * SK[1], l.z * SK[2]) * sp.headScale) / sp.headScale;
        for (auto* e : {&K.earL, &K.earR}) {
            e->g[0] = l.x; e->g[1] = l.y; e->g[2] = l.z; e->floor = z;
        }
        // SICKLE is 0 for golden: tail.curlUp unchanged.
        (void)Yq;
    }

    bool ears(int side, const Pose::Ear& e, bool hi, const AnimalSpec&, std::vector<HookEar>& out) const override {
        out = retrieverEars(side, e, hi);
        return true;
    }

    bool skull(const Pose& P, const AnimalSpec&, std::vector<std::vector<HookSkullLump>>& out) const override {
        auto toL = [](const UEll& e) { HookSkullLump l; l.x = e.x; l.y = e.y; l.z = e.z; l.rx = e.r[0]; l.ry = e.r[1]; l.rz = e.r[2]; return l; };
        std::vector<HookSkullLump> g0;
        for (int i = 0; i < 3; i++) g0.push_back(toL(UPPER[i]));
        out.push_back(g0);
        out.push_back({toL(UPPER[2]), toL(NOSE_E)});
        double tA = bqOpen(P);
        if (tA > 0.02) {
            auto y = yq(tA);
            out.push_back({toL(y[0]), toL(y[1])});
            auto d = dq(tA);
            std::vector<HookSkullLump> gd;
            for (auto& e : d) gd.push_back(toL(e));
            out.push_back(gd);
            double Lq = BqFactor(P, tA);
            if (Lq > 0.02) {
                auto t = tongueP(tA, Lq);
                out.push_back({toL(t[1]), toL(t[2])});
            }
        }
        return true;
    }

    bool lumps(const Skeleton& sk, const Pose& P, const AnimalSpec&, std::vector<std::vector<HookLump>>& out) const override {
        auto toH = [](const std::vector<UPoint>& g) {
            std::vector<HookLump> r;
            for (auto& p : g) { HookLump l; l.px = p.p.x; l.py = p.p.y; l.pz = p.p.z; l.r = p.r; l.free = true; r.push_back(l); }
            return r;
        };
        auto plume = plumeLumps(sk, P);
        auto fringe = fringeLumps(sk, P, plume);
        out.push_back(toH(plume));
        out.push_back(toH(fringe));
        for (auto& g : maneLumps(sk, P)) out.push_back(toH(g));
        for (auto& g : legTufts(sk, P)) out.push_back(toH(g));
        return true;
    }

    bool paint(RigEngine& E, DrawSink& o, const Pose& P, bool hi) const override;
};

inline bool RetrieverExactHooks::paint(RigEngine& E, DrawSink& o, const Pose& P, bool hi) const {
    const Skeleton& sk = E.sk;
    const AnimalSpec& sp = E.spec;
    uint32_t fur = sp.colors.fur, rim = sp.colors.rim, earC = sp.colors.ear, tan = sp.colors.tan;
    uint32_t mouthC = sp.colors.mouth, noseC = sp.colors.nose, tongueC = sp.colors.tongue;
    double mq = bqOpen(P);
    Vec3 Yq{0, SE, CE};
    auto maskFor = [](std::initializer_list<int> parts) {
        int m = 511;
        for (int p : parts) m &= ~(1 << p);
        return m;
    };
    auto spinePt = [&](double t) { return bez3(sk.pelvis, sk.mid, sk.chest, t); };
    auto plume = plumeLumps(sk, P);
    auto fringe = fringeLumps(sk, P, plume);
    Vec3 oV = !plume.empty() ? plume[2].p : sk.tail[12];
    bool Xq = oV.z * CE + oV.y * SE > sk.head.z * CE + sk.head.y * SE;

    // ---- shape builder q(part, y) ----
    auto qPart = [&](int part, double y) -> std::vector<UShape> {
        std::vector<UShape> out;
        if (part == 5) { // TAIL
            for (int v = 0; v <= 12; v++) {
                double r = TAIL_R0 + (TAIL_R1 - TAIL_R0) * std::pow(v / TAIL_N, 0.9) + y;
                out.push_back(xq(sk.tail[v], r));
            }
            for (size_t i = 1; i < plume.size(); i++) out.push_back(xq(plume[i].p, plume[i].r + y));
            for (int i = (int)fringe.size() - 1; i >= 0; i--) out.push_back(xq(fringe[i].p, fringe[i].r + y));
            return out;
        }
        if (part == 0) { // BODY
            for (int i = 0; i < 5; i++) {
                double f = i * 0.25, e = 1 - f;
                double v = e * e, S = 2 * f * e, d = f * f;
                auto rr = [&](int c) { return BODY_M[c][0] + (BODY_M[c][1] - BODY_M[c][0]) * sk.up; };
                double r = (v * rr(0) + S * rr(1) + d * rr(2)) * 1.04 + y;
                out.push_back(xq(spinePt(f), r));
            }
            return out;
        }
        const LegNode* p = nullptr;
        if (part == 1) p = &sk.legFL; else if (part == 2) p = &sk.legFR;
        else if (part == 3) p = &sk.legBL; else if (part == 4) p = &sk.legBR;
        if (!p) return out;
        Vec3 D = lerp3(p->hip, p->front ? sk.chest : sk.pelvis, 0.22);
        double Jx = p->knee.x * 1.7 - (p->hip.x + p->paw.x) * 0.35;
        double Jy = p->knee.y * 1.7 - (p->hip.y + p->paw.y) * 0.35;
        double Jz = p->knee.z * 1.7 - (p->hip.z + p->paw.z) * 0.35;
        Vec3 j{Jx, Jy, Jz};
        double Y = p->front ? BODY_FRONT[0] : (BODY_BACK[0][0] + (BODY_BACK[0][1] - BODY_BACK[0][0]) * sk.up);
        double N = p->front ? BODY_FRONT[1] : (BODY_BACK[1][0] + (BODY_BACK[1][1] - BODY_BACK[1][0]) * sk.up);
        for (int i = 0; i < 5; i++) {
            double f = i * 0.25, e = 1 - f;
            double r = e * e * Y + 2 * f * e * N + f * f * PAW_R + y;
            out.push_back(xq(bez3(D, j, p->paw, f), r));
        }
        out.push_back(xq(p->foot, BODY_FOOT + y));
        return out;
    };

    struct PtD { double x, y, depth; };
    struct BC { double x, y, depth, r; };
    auto probe = [](const std::vector<BC>& cs, double x, double y) {
        double best = -1e9;
        for (auto& c : cs) {
            double Y = c.r * c.r - (x - c.x) * (x - c.x) - (y - c.y) * (y - c.y);
            if (Y > 0) best = std::max(best, c.depth + std::sqrt(Y));
        }
        return best;
    };
    std::vector<BC> bodyProbe, tailProbe;
    for (int i = 0; i < 5; i++) {
        double f = i * 0.25, e = 1 - f;
        auto rr = [&](int c) { return BODY_M[c][0] + (BODY_M[c][1] - BODY_M[c][0]) * sk.up; };
        double r = (e * e * rr(0) + 2 * f * e * rr(1) + f * f * rr(2)) * 1.04;
        Proj pr = project(spinePt(f));
        bodyProbe.push_back({pr.x, pr.y, pr.depth, r});
    }
    for (auto& l : plume) { Proj pr = project(l.p); tailProbe.push_back({pr.x, pr.y, pr.depth, l.r}); }
    for (auto& l : fringe) { Proj pr = project(l.p); tailProbe.push_back({pr.x, pr.y, pr.depth, l.r}); }

    auto depthB = [&](const PtD& pt, const std::vector<int>& y) {
        double p = -1e9;
        std::vector<int> D;
        for (int v : y) if (v != 0) D.push_back(v);
        if (D.size() < y.size()) p = probe(bodyProbe, pt.x, pt.y);
        bool hasTail = false;
        for (int v : y) if (v == 5) hasTail = true;
        if (hasTail) p = std::max(p, probe(tailProbe, pt.x, pt.y));
        if (!D.empty()) {
            int m = 511;
            for (int v : D) m &= ~(1 << v);
            p = std::max(p, E.hq(pt.x, pt.y, m));
        }
        return p;
    };
    auto aA = [&](const std::vector<PtD>& C, const std::vector<int>& y, double pp) {
        std::vector<int> D = y, J;
        for (const PtD& j : C) {
            if (D.empty()) continue;
            if (depthB(j, y) > j.depth + 1) {
                for (int W : std::vector<int>(D)) {
                    if (depthB(j, std::vector<int>{W}) > j.depth + 1) {
                        J.push_back(W);
                        D.erase(std::remove(D.begin(), D.end(), W), D.end());
                    }
                }
            }
        }
        if (!J.empty()) {
            std::vector<std::vector<UShape>> groups;
            for (int part : J) groups.push_back(qPart(part, pp));
            zA(o, fur, groups);
        }
    };
    const std::vector<int> RA = {0, 1, 2, 3, 4, 5};
    auto FA = [&](double C) {
        double y = 0.74 + (1 - 0.74) * ss(-C, -0.12, 0.26);
        if (C < 0.12) zA(o, fur, {{headEllShape(sk, 0, y)}});
    };

    auto cq = [&]() {
        if (!fringe.empty()) {
            std::vector<UShape> Jsh;
            for (auto& Y : fringe) Jsh.push_back(xq(Y.p, Y.r - 0.4));
            auto allTail = qPart(5, 0);
            std::vector<UShape> jsh(allTail.begin(), allTail.end() - (long)fringe.size());
            if (Xq) {
                std::vector<UShape> outer;
                for (auto& Y : fringe) outer.push_back(xq(Y.p, Y.r + 2));
                zA(o, fur, {jsh, outer});
            }
            zA(o, tan, {Jsh});
            zA(o, fur, {jsh});
            std::vector<PtD> W;
            for (size_t i = 0; i < fringe.size(); i++) if (i % 3 == 1) {
                Proj pr = project(fringe[i].p); pr.depth += fringe[i].r * 0.5;
                W.push_back({pr.x, pr.y, pr.depth});
            }
            aA(W, {0, 1, 2, 3, 4}, 0.0);
            if (!Xq) {
                bool hit = false;
                for (auto& w : W) if (E.hq(w.x, w.y, maskFor({6})) > w.depth) hit = true;
                if (hit) zA(o, fur, {{headEllShape(sk, 1.2, 1)}});
            }
        }
        // TIP is 0 for golden: the upstream TIP-less branch returns after optional oq().
    };

    auto oqRim = [&]() {
        struct PE { Proj q; double r; };
        std::vector<PE> p;
        int Y = 12;
        const double yr[2] = {8, 10};
        for (double idx : yr) {
            Proj q = project(sk.tail[(int)idx]);
            p.push_back({q, TAIL_R1 * 0.9 + 0.3});
        }
        for (auto& l : plume) { Proj q = project(l.p); p.push_back({q, l.r + 0.3}); }
        Vec3 nv = norm3({plume[2].p.x - sk.tail[Y - 3].x, plume[2].p.y - sk.tail[Y - 3].y, plume[2].p.z - sk.tail[Y - 3].z});
        double D = 1.3 * ss(dot(nv, Yq), 0.3, 0.6);
        if (D < 0.1) return;
        const int Jn = 40;
        struct RimP { double x, y, on; };
        std::vector<RimP> j;
        for (int Y2 = 0; Y2 < Jn; Y2++) {
            double N = std::cos((Y2 / (double)Jn) * TAU), f = std::sin((Y2 / (double)Jn) * TAU);
            double S = -1e9; int v = 0;
            for (size_t H = 0; H < p.size(); H++) {
                double BA = p[H].q.x * N + p[H].q.y * f + p[H].r;
                if (BA > S) { S = BA; v = (int)H; }
            }
            const PE& d = p[v];
            double $ = d.q.x + d.r * N, c = d.q.y + d.r * f;
            // JS: b({x:$+3.4N,y:c+3.4f}, [BODY,1,2,3,4]) >? compare GG < d.q.depth + 2
            double qx = $ + 3.4 * N, qy = c + 3.4 * f;
            double GG = depthB(PtD{qx, qy, 0}, {0, 1, 2, 3, 4});
            j.push_back({$, c, (v > 1 && GG > -1e8 && GG < d.q.depth + 2) ? 1.0 : 0.0});
        }
        std::vector<double> W(Jn);
        for (int Y2 = 0; Y2 < Jn; Y2++) {
            double sum = 0;
            for (int v = -2; v <= 2; v++) sum += j[(Y2 + v + Jn) % Jn].on;
            W[Y2] = j[Y2].on * D * sum / 5.0;
        }
        o.st.stroke = 0xFF000000u | rim;
        o.st.cap = 1;
        for (int Y2 = 0; Y2 < Jn; Y2++) {
            int f = (Y2 + 1) % Jn;
            double S = (W[Y2] + W[f]) / 2;
            if (!j[Y2].on || !j[f].on || S < 0.1) continue;
            o.st.lw = S;
            o.beginPath(); o.moveTo(j[Y2].x, j[Y2].y); o.lineTo(j[f].x, j[f].y); o.stroke();
        }
    };

    struct ColorGroup { uint32_t color; std::vector<UShape> shapes; };
    double a = dot(sk.hz, Yq) / sp.headScale;
    auto drawR = [&]() {
        std::vector<ColorGroup> C;
        auto shapesOf = [&](const UEll* e, int n, double off) { return ellsToShapes(sk, e, n, off); };
        bool open = mq > 0.02;
        if (open) {
            auto E = yq(mq);
            C.push_back({tan, shapesOf(E.data(), 2, 0.7)});
            auto dd = dq(mq);
            C.push_back({mouthC, shapesOf(dd.data(), 4, 0.2)});
            double I = BqFactor(P, mq);
            if (I > 0.02) {
                auto tt = tongueP(mq, I);
                C.push_back({tongueC, shapesOf(tt.data(), 3, 0.2)});
            }
        }
        C.push_back({tan, shapesOf(&UPPER[1], 2, 0.7)});
        C.push_back({noseC, shapesOf(&NOSE_E, 1, 0.2)});
        if (a < -0.1) {
            ColorGroup ng = C.back(); C.pop_back();
            std::vector<ColorGroup> p;
            if (C.size() > 2 && C[2].color == tongueC) { p.push_back(C[2]); C.erase(C.begin() + 2); }
            C.insert(C.begin(), ng);
            C.insert(C.begin() + 1, p.begin(), p.end());
        }
        // fur underlay (PLUME present): upper muzzle ellipsoids at +2.2 screen offset
        auto u = shapesOf(&UPPER[1], 2, 2.2);
        zA(o, fur, {u});
        for (auto& g : C) zA(o, g.color, {g.shapes});
    };

    auto T = [&]() {
        std::vector<PtD> y;
        const UEll* list[3] = {&UPPER[1], &UPPER[2], &NOSE_E};
        for (auto* C : list) {
            Proj pr = project(sk.hp(C->x, C->y, C->z));
            pr.depth += C->r[2] * 0.6;
            y.push_back({pr.x, pr.y, pr.depth});
        }
        aA(y, RA, 0.0);
    };

    // ---- ears ordering ----
    struct EarItem { std::vector<HookEar> L; double f; };
    std::vector<EarItem> ears;
    for (int side : {1, -1}) {
        auto y = retrieverEars(side, side > 0 ? P.earL : P.earR, hi);
        double J = 0, j = 0, W = 0;
        int D = ((int)y.size() >> 1) + 1;
        for (int N = 0; N < D; N++) { J += y[N].x / SK[0]; j += y[N].y / SK[1]; W += y[N].z / SK[2]; }
        Vec3 dirv = addS(addS(mulS(sk.hx, J), sk.hy, j), sk.hz, W);
        double Y = dot(dirv, Yq) / sp.headScale / (std::hypot(J, j, W) > 0 ? std::hypot(J, j, W) : 1.0);
        ears.push_back({y, Y});
    }
    std::sort(ears.begin(), ears.end(), [](const EarItem& A, const EarItem& B) { return A.f < B.f; });
    auto earShapes = [&](const EarItem& C, double off) {
        std::vector<UShape> s;
        for (auto& y : C.L) s.push_back(shapeOval(sk, y.x, y.y, y.z, y.hw, y.hh, y.th, y.a, y.b, off));
        return s;
    };
    auto rEar = [&](const EarItem& C) { zA(o, earC, {earShapes(C, 0.6)}); };
    auto vEar = [&](const EarItem& C) {
        std::vector<PtD> y;
        for (size_t J = 0; J < C.L.size(); J++) {
            if (J % 2) continue;
            const HookEar& D = C.L[J];
            for (double jj : {-0.75, 0.0, 0.75}) {
                Vec3 wpt = addS(sk.hp(D.x, D.y, D.z), sk.hz, D.th * jj);
                Proj pr = project(wpt);
                y.push_back({pr.x, pr.y, pr.depth + 2});
            }
        }
        aA(y, RA, 0.0);
    };

    // ---- execute ZV non-fine order ----
    if (!Xq) cq();

    // MANE block
    if (dot(sk.dir({0, 0, 1}), Yq) > -0.3) {
        auto mg = maneLumps(sk, P)[1];
        std::vector<PtD> y;
        std::vector<UShape> shapes;
        for (auto& g : mg) {
            Proj pr = project(g.p); pr.depth += g.r * 0.6;
            y.push_back({pr.x, pr.y, pr.depth});
            shapes.push_back(xq(g.p, g.r * 0.86));
        }
        zA(o, tan, {shapes});
        aA(y, {3, 4, 5}, 0.0);
        bool hit = false;
        for (auto& pt : y) if (E.hq(pt.x, pt.y, maskFor({6})) > pt.depth) hit = true;
        if (hit) zA(o, fur, {{headEllShape(sk, 1.2, 1)}});
    }

    if (a < 0) { drawR(); FA(a); }
    for (auto& C : ears) if (C.f < 0.12) { rEar(C); vEar(C); FA(C.f); }
    if (a >= 0) { drawR(); }
    T();
    for (auto& C : ears) if (C.f >= 0.12) { rEar(C); vEar(C); }
    if (Xq) { cq(); if (!plume.empty()) oqRim(); }
    return true;
}

} // namespace rt
} // namespace cc