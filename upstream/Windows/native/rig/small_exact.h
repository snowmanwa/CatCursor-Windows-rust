// Exact ports of the small-animal modules (hamster / rabbit) from Resources/cat.js.
#pragma once
#include "rig_engine.h"
#include "rig_draw.h"
#include <vector>
#include <array>
#include <cmath>
#include <algorithm>

namespace cc {
namespace sm {

inline Vec3 sv(const Vec3& a, double s) { return {a.x * s, a.y * s, a.z * s}; }
inline Vec3 addv(const Vec3& a, const Vec3& b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
inline Vec3 subv(const Vec3& a, const Vec3& b) { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
inline Vec3 crossv(const Vec3& a, const Vec3& b) {
    return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x};
}
inline Vec3 lerpv(const Vec3& a, const Vec3& b, double t) {
    return {a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t};
}
inline double ev(const std::vector<double>& v) { return v.empty() ? 0 : v[0]; }
inline Vec3 vecFrom3(double x, double y, double z) { return {x, y, z}; }

struct Basis {
    Vec3 q{0, 0, 1}, e1{1, 0, 0}, e2{0, 1, 0};
    Proj s{0, 0, 0};
    Proj t[3]{{0, 0, 0}, {0, 0, 0}, {0, 0, 0}};
    double depth = 0;
    std::array<double, 2> at(double x, double y, double z) const {
        return {s.x + t[0].x * x + t[1].x * y + t[2].x * z,
                s.y + t[0].y * x + t[1].y * y + t[2].y * z};
    }
    std::array<double, 2> rim(double ang) const {
        double c = std::cos(ang), sn = std::sin(ang);
        return at(e1.x * c + e2.x * sn, e1.y * c + e2.y * sn, e1.z * c + e2.z * sn);
    }
};

// Ellipsoid projection basis (JS iq): axes are scaled world-space basis vectors.
inline Basis makeBasis(RigEngine& E, const Vec3& center, const Vec3& a0, const Vec3& a1, const Vec3& a2) {
    (void)E;
    const Vec3 d{0, SE, CE};
    Vec3 axes[3] = {a0, a1, a2};
    double c[3];
    for (int i = 0; i < 3; i++) c[i] = dot(axes[i], d) / std::max(1e-12, dot(axes[i], axes[i]));
    Vec3 nv = norm3(c[0] == 0 && c[1] == 0 && c[2] == 0 ? Vec3{0, 0, 1} : Vec3{c[0], c[1], c[2]}, {0, 0, 1});
    Vec3 basis = std::fabs(nv.y) < 0.9 ? Vec3{0, 1, 0} : Vec3{1, 0, 0};
    Vec3 n = norm3(crossv(basis, nv), {1, 0, 0});
    Vec3 Y = crossv(nv, n);
    Basis b;
    b.q = nv; b.e1 = n; b.e2 = Y;
    b.s = project(center);
    b.t[0] = project(axes[0]); b.t[1] = project(axes[1]); b.t[2] = project(axes[2]);
    b.depth = b.s.depth;
    return b;
}

inline void polyPath(DrawSink& o, const std::vector<std::array<double, 2>>& pts, bool close = true) {
    for (size_t i = 0; i < pts.size(); i++) {
        if (i) o.lineTo(pts[i][0], pts[i][1]); else o.moveTo(pts[i][0], pts[i][1]);
    }
    if (close) o.closePath();
}

inline void rimPath(DrawSink& o, const Basis& b, int n = 28) {
    o.beginPath();
    for (int i = 0; i < n; i++) {
        auto p = b.rim((i / (double)n) * TAU);
        if (i) o.lineTo(p[0], p[1]); else o.moveTo(p[0], p[1]);
    }
    o.closePath();
}

// JS small-animal tA/Qq: fill the visible ellipsoid cap cut by plane dot(d,p)=DA.
inline void capFill(DrawSink& o, const Basis& b, Vec3 d, double DA, uint32_t color, double Y = 24) {
    d = norm3(d, {0, 0, 1});
    const Vec3 s = b.q;
    double t = dot(d, s);
    double l = std::sqrt(std::max(0.0, 1 - DA * DA));
    Vec3 q = subv(s, sv(d, t));
    double V = len3(q);
    Vec3 r0 = norm3(q, std::fabs(d.y) < 0.9 ? norm3(Vec3{d.z, 0, -d.x}, {1, 0, 0}) : Vec3{1, 0, 0});
    Vec3 r = r0;
    Vec3 g = crossv(d, r);
    double C = V < 1e-5 ? (t > 0 ? -2 : 2) : (-DA * t) / (l * V);
    if (C >= 1 && t < DA) return;
    std::vector<std::array<double, 2>> w;
    double L = C >= 1 ? 0 : C <= -1 ? PI : std::acos(clamp(C, -1.0, 1.0));
    auto P = [&](double EA) -> Vec3 {
        double Z = l * std::cos(EA), IA = l * std::sin(EA);
        return {d.x * DA + r.x * Z + g.x * IA,
                d.y * DA + r.y * Z + g.y * IA,
                d.z * DA + r.z * Z + g.z * IA};
    };
    o.setFill(color);
    o.beginPath();
    if (L == 0) {
        rimPath(o, b, 40);
    } else {
        int EA = (int)std::max(6.0, std::ceil((Y * L) / PI));
        for (int Z = 0; Z <= EA; Z++) {
            Vec3 v = P(L * ((2.0 * Z) / EA - 1));
            w.push_back(b.at(v.x, v.y, v.z));
        }
        if (L < PI) {
            Vec3 Z = P(L);
            double IA = std::atan2(dot(Z, b.e2), dot(Z, b.e1));
            double zA = std::atan2(dot(d, b.e2), dot(d, b.e1)) - IA;
            double rq = std::atan2(std::sin(zA), std::cos(zA));
            int nA = (int)std::ceil(std::fabs(rq) * 6);
            for (int vA = 1; vA < 2 * nA; vA++) w.push_back(b.rim(IA + (rq * vA) / nA));
        }
        polyPath(o, w);
    }
    o.fill();
}

// Build the 64-point silhouette profile used to clip a belly/face patch.
inline std::vector<Vec3> makeProfile(const std::vector<std::pair<Vec3, double>>& patches, double dirY, double dirZ, int smoothPasses) {
    auto nrm3 = [](double x, double y, double z) {
        double l = std::sqrt(x * x + y * y + z * z);
        return Vec3{x / l, y / l, z / l};
    };
    Vec3 q = nrm3(0, dirY, dirZ);
    Vec3 V{1, 0, 0}, r{0, q.z, -q.y};
    auto gp = [&](double a, double w) -> Vec3 {
        double cw = std::cos(w), sw = std::sin(w);
        double ca = std::cos(a), sa = std::sin(a);
        return {q.x * cw + (V.x * ca + r.x * sa) * sw,
                q.y * cw + (V.y * ca + r.y * sa) * sw,
                q.z * cw + (V.z * ca + r.z * sa) * sw};
    };
    std::vector<double> d(64);
    for (int l = 0; l < 64; l++) {
        double w = 1.6;
        for (; w > 0.1; w -= 0.005) {
            Vec3 p = gp((l / 64.0) * TAU, w);
            bool hit = false;
            for (auto& pt : patches) if (dot(p, pt.first) > pt.second) { hit = true; break; }
            if (hit) break;
        }
        d[l] = w;
    }
    for (int p = 0; p < smoothPasses; p++) {
        auto q0 = d;
        for (int v = 0; v < 64; v++) d[v] = (q0[(v + 63) % 64] + 2 * q0[v] + q0[(v + 1) % 64]) / 4;
    }
    std::vector<Vec3> out(64);
    for (int i = 0; i < 64; i++) out[i] = gp((i / 64.0) * TAU, d[i]);
    return out;
}

inline void profileFill(DrawSink& o, const Basis& b, const std::vector<Vec3>& prof, uint32_t color) {
    int n = (int)prof.size();
    std::vector<double> Yv(n);
    for (int i = 0; i < n; i++) Yv[i] = dot(prof[i], b.q);
    int r = 0;
    while (r < n && Yv[r] > 0) r++;
    if (r < n) {
        int g = 0;
        while (g < n && Yv[(r + g) % n] <= 0) g++;
        if (g == n) return;
    }
    std::vector<std::array<double, 2>> t;
    auto interp = [&](int g, int C) -> double {
        double w = Yv[g] / (Yv[g] - Yv[C]);
        Vec3 L = lerpv(prof[g], prof[C], w);
        return std::atan2(dot(L, b.e2), dot(L, b.e1));
    };
    double first = 0, second = 0;
    bool hasFirst = false, hasSecond = false;
    auto arcRim = [&](double g, double C) {
        double w = std::fmod(C - g, TAU);
        if (w < 0) w += TAU;
        if (w > PI * 1.5) w -= TAU;
        int L = (int)std::ceil(std::fabs(w) * 6);
        for (int P = 1; P < L; P++) t.push_back(b.rim(g + (w * P) / L));
    };
    for (int g = 0; g < n; g++) {
        int C = (r + g) % n, w = (C + 1) % n;
        if (Yv[C] > 0) t.push_back(b.at(prof[C].x, prof[C].y, prof[C].z));
        if ((Yv[C] > 0) != (Yv[w] > 0)) {
            double L = interp(C, w);
            if (Yv[w] > 0) {
                if (hasFirst) arcRim(first, L); else { second = L; hasSecond = true; }
            } else { first = L; hasFirst = true; }
            t.push_back(b.rim(L));
        }
    }
    if (hasFirst && hasSecond) arcRim(first, second);
    o.setFill(color);
    o.beginPath();
    polyPath(o, t);
    o.fill();
}

// Capsule between two circles (JS HA).
inline void capsulePath(DrawSink& o, double x1, double y1, double r1, double x2, double y2, double r2) {
    double dx = x2 - x1, dy = y2 - y1;
    double d = std::hypot(dx, dy);
    double ang = std::atan2(dy, dx);
    double s = std::acos(clamp((r1 - r2) / std::max(d, 0.001), -1.0, 1.0));
    if (d <= std::fabs(r1 - r2)) {
        double tx = r1 > r2 ? x1 : x2, ty = r1 > r2 ? y1 : y2, R = r1 > r2 ? r1 : r2;
        o.moveTo(tx + R, ty);
        o.arc(tx, ty, R, 0, TAU);
        return;
    }
    o.arc(x1, y1, r1, ang + s, ang - s + TAU);
    o.arc(x2, y2, r2, ang - s, ang + s);
    o.closePath();
}
inline void capsulePath(DrawSink& o, Proj a, double r1, Proj b, double r2) {
    capsulePath(o, a.x, a.y, r1, b.x, b.y, r2);
}

// Draw a head-space ellipsoid silhouette path (JS facade lump()).
inline void headLumpPath(DrawSink& o, const Skeleton& sk, double cx, double cy, double cz,
                         double rx, double ry, double rz) {
    Proj a = project(sk.hp(cx, cy, cz));
    Proj c[3] = {project(sk.hx), project(sk.hy), project(sk.hz)};
    double h[3] = {rx, ry, rz};
    for (int p = 0; p < 40; p++) {
        double T = (p / 40.0) * TAU;
        double R = std::cos(T), iA = std::sin(T);
        double qA = 0; double ii[3];
        for (int E = 0; E < 3; E++) {
            double S = (c[E].x * R + c[E].y * iA) * h[E];
            ii[E] = S; qA += S * S;
        }
        if (std::fabs(qA) < 1e-12) qA = 1;
        double W = 0, b = 0;
        for (int E = 0; E < 3; E++) {
            W += (c[E].x * h[E] * ii[E]) / qA;
            b += (c[E].y * h[E] * ii[E]) / qA;
        }
        if (p) o.lineTo(a.x + W, a.y + b); else o.moveTo(a.x + W, a.y + b);
    }
    o.closePath();
}

struct DecalPoint { double u = 0, v = 0, f = 0; bool ok = false; };
struct Decal {
    Vec3 h{0, 0, 0};
    Vec3 iA{0, 0, 0};
    Vec3 W{0, 0, 0};
    double J[3] = {1, 1, 1};
    double head = 1;
    RigEngine* E = nullptr;
    double F = 0.4;
    DecalPoint operator()(double b, double qA) const {
        const Skeleton& sk = E->sk;
        DecalPoint out;
        double i = h.x + iA.x * b + W.x * qA;
        double I = h.y + iA.y * b + W.y * qA;
        double Ev = h.z + iA.z * b + W.z * qA;
        double den = (i / J[0]) * (i / J[0]) + (I / J[1]) * (I / J[1]) + (Ev / J[2]) * (Ev / J[2]);
        double S = 1.0 / std::sqrt(std::max(den, 1e-12));
        i *= S; I *= S; Ev *= S;
        double U = i / (J[0] * J[0]);
        double m = I / (J[1] * J[1]);
        double D = Ev / (J[2] * J[2]);
        double u = std::sqrt(U * U + m * m + D * D);
        double k = sk.hx.y * U + sk.hy.y * m + sk.hz.y * D;
        double f2 = sk.hx.z * U + sk.hy.z * m + sk.hz.z * D;
        Vec3 v = sk.hp(i, I, Ev);
        double BA = (k * SE + f2 * CE) / std::max(u, 1e-12) / head;
        double uA = v.x;
        double AA = v.z * SE - v.y * CE;
        double N = v.z * CE + v.y * SE;
        out.u = uA; out.v = AA; out.f = BA;
        out.ok = BA > 0.06 && E->hq(uA, AA, 1 << 6) < N + F; // SKULL part index 6
        return out;
    }
};

inline Decal makeDecal(RigEngine& E, double Q, double y, double F = 0.4) {
    const Skeleton& sk = E.sk;
    Decal d;
    d.E = &E;
    d.J[0] = E.spec.skull.x; d.J[1] = E.spec.skull.y; d.J[2] = E.spec.skull.z;
    d.head = E.spec.headScale;
    d.F = F;
    double A = std::sin(Q) * std::cos(y);
    double evv = std::sin(y);
    double a = std::cos(Q) * std::cos(y);
    double den = (A / d.J[0]) * (A / d.J[0]) + (evv / d.J[1]) * (evv / d.J[1]) + (a / d.J[2]) * (a / d.J[2]);
    double c = 1.0 / std::sqrt(std::max(den, 1e-12));
    double hh = A * c, p = evv * c, T = a * c;
    Vec3 R0{hh / (d.J[0] * d.J[0]), p / (d.J[1] * d.J[1]), T / (d.J[2] * d.J[2])};
    Vec3 R = norm3(R0, {0, 0, 1});
    Vec3 iA = norm3(Vec3{R.z, 0, -R.x}, {1, 0, 0});
    Vec3 W = crossv(R, iA);
    d.h = {hh, p, T};
    d.iA = iA;
    d.W = W;
    return d;
}

// A small helper for leg-style fur/paw draws with per-leg factors.
struct SmallLeg {
    double depth = 0, overBody = 0, overHead = 0;
};

// ---- shared helpers for the rabbit module ----
inline Vec3 addScaled(const Vec3& a, const Vec3& b, double s) {
    return {a.x + b.x * s, a.y + b.y * s, a.z + b.z * s};
}

// Rabbit lq() head/cheek lump silhouette (40 points), with winding fix.
inline std::vector<std::array<double, 2>> rabbitCheekPoints(const Skeleton& sk,
        double cx, double cy, double cz, const double r[3], double DA) {
    Proj V3[3] = {project(sk.hx), project(sk.hy), project(sk.hz)};
    Proj s0 = project(sk.hp(0, cy * DA, cz * DA));
    double tx = V3[0].x * cx * DA, ly = V3[0].y * cx * DA;
    std::vector<std::array<double, 2>> w;
    for (int L = 0; L < 40; L++) {
        double P = (L / 40.0) * TAU;
        double cc = std::cos(P), sn = std::sin(P);
        double IA[3];
        for (int j = 0; j < 3; j++) IA[j] = (V3[j].x * cc + V3[j].y * sn) * r[j] * DA;
        double zA = std::sqrt(IA[0] * IA[0] + IA[1] * IA[1] + IA[2] * IA[2]);
        if (zA == 0) zA = 1;
        double rq = tx * cc + ly * sn > 0 ? 1 : -1;
        double nA = s0.x + rq * tx, vA = s0.y + rq * ly;
        for (int j = 0; j < 3; j++) {
            nA += (V3[j].x * r[j] * DA * IA[j]) / zA;
            vA += (V3[j].y * r[j] * DA * IA[j]) / zA;
        }
        w.push_back({nA, vA});
    }
    double area = 0;
    for (size_t i = 0; i < w.size(); i++) {
        const auto& p = w[i];
        const auto& q = w[(i + 1) % w.size()];
        area += p[0] * q[1] - q[0] * p[1];
    }
    if (area < 0) std::reverse(w.begin(), w.end());
    return w;
}

// Rabbit _q() ear chain (base -> tip): 0..t points.
inline std::vector<HookEar> rabbitEarChain(int side, const Pose::Ear& ear, double fold, int t) {
    std::vector<HookEar> out;
    double qx = side * 8.5, qy = 12.0, qz = -3.0;
    double V = 35.0 / t;
    for (int g = 0; g <= t; g++) {
        double C = g / (double)t;
        double w = -(clamp(ear.pitch, -0.6, 2.4) * lerp(0.8, 1.06, C) + (0.12 + fold) * C * C);
        double L = -(0.2 + clamp(ear.splay, -0.7, 2.2) - 0.16 * C) * side;
        double P = 0.62 + 0.38 * std::sin(std::min(1.0, C / 0.62) * PI / 2.0)
                 - 0.5 * std::pow(clamp((C - 0.62) / 0.38), 2.0);
        HookEar e;
        e.x = qx; e.y = qy; e.z = qz;
        e.a = w; e.b = L;
        e.hw = 6.6 * P; e.hh = 2.6 + 0.6 * P; e.th = 4.0 * P;
        out.push_back(e);
        double cw = std::cos(w), sw = std::sin(w);
        qx += -std::sin(L) * cw * V;
        qy += std::cos(L) * cw * V;
        qz += sw * V;
    }
    return out;
}

inline const std::vector<Vec3>& rabbitProfile() {
    static std::vector<Vec3> prof = [] {
        auto nrm3 = [](double x, double y, double z) {
            double l = std::sqrt(x * x + y * y + z * z);
            return Vec3{x / l, y / l, z / l};
        };
        std::vector<std::pair<Vec3, double>> patches = {
            {nrm3(0.3, -0.52, 0.85), 0.86},
            {nrm3(-0.3, -0.52, 0.85), 0.86},
        };
        return makeProfile(patches, -0.55, 0.9, 6);
    }();
    return prof;
}

} // namespace sm

// ============================ HAMSTER ============================
struct HamsterExactHooks final : AnimalHooks {
    const char* family() const override { return "hamster"; }
    uint32_t supports() const override { return HK_FACE | HK_EARS | HK_SKULL | HK_PAINT | HK_POSE; }

    static constexpr double cx = 15, cy = -8.5, cz = 6;
    static constexpr double bodyR = 18.5; // eq.bodyR? see config bodyR=18
    // eq constants from JS hamster module
    static constexpr double EQ_HEAD = 0.92;
    static constexpr double EQ_BODY_R = 18;
    static constexpr double EQ_CX = 15, EQ_CY = -8.5, EQ_CZ = 6;
    static constexpr double EQ_EAR_X = 19, EQ_EAR_Y = 16, EQ_EAR_R = 7.2;
    static constexpr double EQ_BZ = 0.55, EQ_HY = 0.62, EQ_HZ = 0.6, EQ_HZ0 = 4, EQ_BY = 10.5;
    static constexpr double EQ_TL = -40;

    struct EarGeom { double x, y, z, a, b, r; };
    static EarGeom earGeom(double M, const Pose::Ear& e) {
        double hA = -clamp(e.pitch, -0.5, 1.7) * 0.8;
        double d = -0.52 - 0.5 * clamp(e.splay, -0.6, 1.0);
        double DA = EQ_EAR_R;
        double n = EQ_EAR_X - 4, Y = EQ_EAR_Y - 5, s = -2;
        double t = DA * 0.95 * std::cos(hA);
        double l = DA * 0.95 * std::sin(hA);
        return {M * (n - t * std::sin(d)), Y + t * std::cos(d), s + l, hA, M * d, DA};
    }

    void pose(Pose& M, const AnimalSpec&) const override {
        const double fA = DEG;
        auto Iq = [](double a, double b, double x) { return ss(x, a, b); };
        auto DV = [](const Pose& p) { return p; };
        (void)DV;
        double hAy = M.pelvis.y, dY = M.chest.y;
        double hAz = M.pelvis.z, dz = M.chest.z;
        double hAx = M.pelvis.x, dx = M.chest.x;
        (void)hAx; (void)dx;
        double DAx = M.head.x, DAy = M.head.y, DAz = M.head.z;
        double n = DAx - M.chest.x, Y = DAy - M.chest.y, s = DAz - M.chest.z, t = dY - hAy;
        M.pelvis.y = EQ_BY + 1 + 0.36 * hAy;
        M.chest.y = M.pelvis.y - 1 + 0.62 * t;
        M.pelvis.z *= EQ_BZ;
        M.chest.z *= EQ_BZ;
        M.head.x = M.chest.x + 0.75 * n;
        M.head.y = M.chest.y + EQ_HY * Y;
        M.head.z = M.chest.z + EQ_HZ * s + EQ_HZ0;
        const auto& l = M.legFL; const auto& q = M.legFR;
        double V = Iq(0, 34, std::min(l.y, q.y)) * Iq(28, 38, std::min(l.z, q.z));
        M.chest.y += 11 * V; M.chest.z += 4 * V;
        M.head.y += 11 * V; M.head.z += 3 * V;
        if (M.legBL.y > 0) M.legBL.y *= 0.5;
        if (M.legBR.y > 0) M.legBR.y *= 0.5;
        double r = M.eyes.open;
        M.eyes.open = r < 0.42 ? 0.1 * r : lerp(0.042, std::max(r, 0.6), Iq(0.42, 0.5, r));
        M.hamCheek = clamp(std::max(M.tail.wave, M.spinner.alpha * (0.72 + 0.28 * std::sin(M.spinner.phase))), 0.0, 1.0);
        M.hamNose = std::sin(M.tail.phase);
        double ground = clamp(M.tail.ground, 0.0, 1.0);
        M.tail.lift = lerp(180.0, lerp(EQ_TL, 35.0, ss(t, 4.0, 16.0)), ground) * fA;
        M.tail.curlUp = 0.6;
        M.tail.side = 0.4 * clamp(M.tail.side, -0.6, 0.6);
        M.tail.curlSide = 0;
        M.tail.wave = 0;
        M.tail.phase = 0;
    }

    bool skull(const Pose& Q, const AnimalSpec&, std::vector<std::vector<HookSkullLump>>& out) const override {
        double c = Q.hamCheek;
        double rx = EQ_CX + 2.5 * c, ry = EQ_CY, rz = EQ_CZ;
        double r0 = 12 + 3.4 * c, r1 = 10 + 2.6 * c, r2 = 11 + 2 * c;
        out.clear();
        out.push_back({ HookSkullLump{rx, ry, rz, r0, r1, r2},
                        HookSkullLump{-rx, ry, rz, r0, r1, r2} });
        return true;
    }

    bool ears(int side, const Pose::Ear& e, bool, const AnimalSpec&, std::vector<HookEar>& out) const override {
        EarGeom h = earGeom(side, e);
        out.clear();
        for (int i = 0; i < 3; i++) {
            double n = 1 - i * 0.18;
            HookEar p;
            p.x = h.x * n + side * (EQ_EAR_X - 6) * (1 - n);
            p.y = h.y * n + (EQ_EAR_Y - 7) * (1 - n);
            p.z = h.z * n - 2 * (1 - n);
            p.hw = p.hh = p.th = h.r;
            p.a = h.a; p.b = h.b;
            out.push_back(p);
        }
        return true;
    }

    bool paint(RigEngine& E, DrawSink& o, const Pose& P, bool) const override {
        using namespace sm;
        const AnimalSpec& sp = E.spec;
        const Skeleton& sk = E.sk;
        uint32_t fur = 0xFF000000u | sp.colors.fur;
        uint32_t pink = 0xFF000000u | sp.colors.pink;
        uint32_t cream = 0xFF000000u | sp.colors.cream;
        Vec3 t[3] = {sk.hx, sk.hy, sk.hz};
        double skullR[3] = {sp.skull.x, sp.skull.y, sp.skull.z};
        double headDepth = project(sk.head).depth;
        Vec3 V = norm3(subv(sk.chest, sk.pelvis), {0, 1, 0});
        Vec3 r = sk.back;
        Vec3 g = crossv(r, V);
        double C = len3(subv(sk.chest, sk.pelvis)) / 2;
        double w = EQ_BODY_R + 1.5;
        double L = sk.up;
        Basis Pn = makeBasis(E, lerpv(sk.pelvis, sk.chest, 0.5), sv(g, w), sv(r, w), sv(V, C + w));

        struct LegDraw {
            double depth, overBody, overHead;
            std::function<void(double)> furDraw, pawDraw;
        };
        std::vector<LegDraw> EA;
        const LegNode* legs[4] = {&sk.legFL, &sk.legFR, &sk.legBL, &sk.legBR};
        for (int li = 0; li < 4; li++) {
            const LegNode& WA = *legs[li];
            Vec3 c1 = WA.front ? lerpv(WA.hip, sk.chest, 0.22) : WA.knee;
            Proj jq = project(c1);
            Proj YA = project(WA.paw);
            Vec3 vq = WA.dir;
            Vec3 hq = norm3(crossv(Vec3{0, 1, 0}, vq), {1, 0, 0});
            Basis oq = makeBasis(E, WA.foot, sv(hq, 5.4), sv(crossv(vq, hq), 4.8), sv(vq, 7.2));
            double Sq = WA.front ? ss(WA.paw.y - P.root.y, 12, 26) : 1.0;
            double FA = ss(oq.depth - Pn.depth, -7, -1);
            double pA = std::min(FA, ss(oq.depth - headDepth, 3, 9));
            LegDraw ld;
            ld.depth = oq.depth; ld.overBody = FA; ld.overHead = pA;
            bool isFront = WA.front;
            ld.furDraw = [&o, isFront, Sq, fur, jq, YA](double uq) {
                if (uq <= 0 || Sq <= 0) return;
                o.setFill(fur);
                o.beginPath();
                if (isFront) capsulePath(o, jq, 5 * Sq * uq, YA, 4.6 * Sq * uq);
                else capsulePath(o, jq, 8.2 * uq, YA, 5 * uq);
                o.fill();
            };
            // Capture foot basis by value for the paw closure.
            Basis oqCopy = oq;
            Proj XACopy = project(WA.foot);
            ld.pawDraw = [&o, oqCopy, XACopy, pink](double uq) {
                if (uq <= 0) return;
                o.setFill(pink);
                o.beginPath();
                std::vector<std::array<double, 2>> pts;
                for (int j = 0; j < 20; j++) {
                    auto xA = oqCopy.rim((j / 20.0) * TAU);
                    pts.push_back({XACopy.x + (xA[0] - XACopy.x) * uq, XACopy.y + (xA[1] - XACopy.y) * uq});
                }
                polyPath(o, pts);
                o.fill();
            };
            EA.push_back(std::move(ld));
        }
        std::sort(EA.begin(), EA.end(), [](const LegDraw& a, const LegDraw& b) { return a.depth < b.depth; });
        auto Z = [&](const std::function<double(const LegDraw&)>& vA) {
            for (auto& ld : EA) ld.furDraw(vA(ld));
            for (auto& ld : EA) ld.pawDraw(vA(ld));
        };

        // cheek lump & outline
        double cheek = P.hamCheek;
        struct Cheek { double x, y, z, r[3]; };
        Cheek IA{EQ_CX + 2.5 * cheek, EQ_CY, EQ_CZ,
                 {12 + 3.4 * cheek, 10 + 2.6 * cheek, 11 + 2 * cheek}};
        Basis zA = makeBasis(E, sk.head, sv(t[0], skullR[0] * 1.14), sv(t[1], skullR[1] * 1.06), sv(t[2], skullR[2] * 1.05));
        auto cheekPath = [&](double DA) {
            auto& h0 = sk;
            Proj Yp[3] = {project(h0.hx), project(h0.hy), project(h0.hz)};
            Proj s0 = project(h0.hp(0, IA.y * DA, IA.z * DA));
            double tx = Yp[0].x * IA.x * DA, ly = Yp[0].y * IA.x * DA;
            std::vector<std::array<double, 2>> qpts;
            for (int Vn = 0; Vn < 40; Vn++) {
                double rr = (Vn / 40.0) * TAU;
                double cc = std::cos(rr), sn = std::sin(rr);
                double ww[3];
                for (int zx = 0; zx < 3; zx++) ww[zx] = (Yp[zx].x * cc + Yp[zx].y * sn) * IA.r[zx] * DA;
                double LL = std::sqrt(ww[0] * ww[0] + ww[1] * ww[1] + ww[2] * ww[2]);
                if (LL == 0) LL = 1;
                double Pn2 = tx * cc + ly * sn > 0 ? 1 : -1;
                double EAx = s0.x + Pn2 * tx, Zy = s0.y + Pn2 * ly;
                for (int zx = 0; zx < 3; zx++) {
                    EAx += (Yp[zx].x * IA.r[zx] * DA * ww[zx]) / LL;
                    Zy += (Yp[zx].y * IA.r[zx] * DA * ww[zx]) / LL;
                }
                qpts.push_back({EAx, Zy});
            }
            polyPath(o, qpts);
        };
        auto rq = [&](double vA) {
            if (vA <= 0) return;
            o.save();
            o.beginPath();
            headLumpPath(o, sk, 0, 0, 0, skullR[0] * vA, skullR[1] * vA, skullR[2] * vA);
            cheekPath(vA);
            o.setFill(fur);
            o.fill();
            o.clip();
            profileFill(o, zA, hamsterProfile(), cream);
            o.restore();
        };
        double nA = ss(headDepth - Pn.depth, -8, 0);
        Z([](const LegDraw& ld) { return ld.overBody < 1 ? 1.0 : 0.0; });
        if (nA < 1) rq(1);
        o.setFill(fur);
        o.beginPath();
        rimPath(o, Pn, 28);
        o.fill();
        Vec3 creamN{0, -1, lerp(0.35, 0.1, L)};
        capFill(o, Pn, creamN, lerp(0.56, 0.42, L), cream);
        Z([](const LegDraw& ld) { return ld.overHead < 1 ? ld.overBody : 0.0; });
        if (nA > 0) rq(nA);

        for (double side : {1.0, -1.0}) {
            const Pose::Ear& ep = side > 0 ? P.earL : P.earR;
            EarGeom WA = earGeom(side, ep);
            double ca = std::cos(WA.a), sa = std::sin(WA.a);
            double cb = std::cos(WA.b), sb = std::sin(WA.b);
            auto oq = [&](double pA, double mq2, double qV) -> Vec3 {
                double uq = mq2 * ca - qV * sa;
                double yV = mq2 * sa + qV * ca;
                double j = pA * cb - uq * sb;
                double xA = pA * sb + uq * cb;
                return {t[0].x * j + t[1].x * xA + t[2].x * yV,
                        t[0].y * j + t[1].y * xA + t[2].y * yV,
                        t[0].z * j + t[1].z * xA + t[2].z * yV};
            };
            Basis XA = makeBasis(E, sk.hp(WA.x, WA.y, WA.z), oq(WA.r, 0, 0), oq(0, WA.r, 0), oq(0, 0, WA.r));
            const EarNode& en = side > 0 ? sk.earL : sk.earR;
            Proj Sq = project(en.tip);
            double FA = ss(Sq.depth + WA.r - E.hq(Sq.x, Sq.y, (1 << 7) | (1 << 8) | (1 << 6)), 2, 7)
                      * ss(XA.depth - headDepth, -16, -9);
            if (FA > 0) capFill(o, XA, Vec3{side * 0.6, 0.05, 1}, lerp(1.0, 0.72, FA), pink, 16);
        }
        Z([](const LegDraw& ld) { return std::pow(ld.overHead, 4); });
        Z([](const LegDraw& ld) { return ld.overHead; });
        return true;
    }

    static const std::vector<Vec3>& hamsterProfile() {
        static std::vector<Vec3> exact = [] {
            auto norm3 = [](double x, double y, double z) {
                double l = std::sqrt(x * x + y * y + z * z);
                return Vec3{x / l, y / l, z / l};
            };
            Vec3 q = norm3(0, -0.62, 1);
            Vec3 V{1, 0, 0}, r{0, q.z, -q.y};
            auto gp = [&](double a, double w) -> Vec3 {
                double cw = std::cos(w), sw = std::sin(w);
                double ca = std::cos(a), sa = std::sin(a);
                return {q.x * cw + (V.x * ca + r.x * sa) * sw,
                        q.y * cw + (V.y * ca + r.y * sa) * sw,
                        q.z * cw + (V.z * ca + r.z * sa) * sw};
            };
            struct Patch { Vec3 n; double d; };
            std::vector<Patch> patches = {
                {norm3(0.62, -0.5, 0.62), 0.79},
                {norm3(-0.62, -0.5, 0.62), 0.79},
                {norm3(0, -0.6, 1), 0.82},
            };
            std::vector<double> d(64);
            for (int l = 0; l < 64; l++) {
                double w = 1.6;
                for (; w > 0.1; w -= 0.005) {
                    Vec3 p = gp((l / 64.0) * TAU, w);
                    bool hit = false;
                    for (auto& pt : patches) if (dot(p, pt.n) > pt.d) { hit = true; break; }
                    if (hit) break;
                }
                d[l] = w;
            }
            for (int pass = 0; pass < 5; pass++) {
                auto q0 = d;
                for (int v = 0; v < 64; v++) d[v] = (q0[(v + 63) % 64] + 2 * q0[v] + q0[(v + 1) % 64]) / 4;
            }
            std::vector<Vec3> out(64);
            for (int i = 0; i < 64; i++) out[i] = gp((i / 64.0) * TAU, d[i]);
            return out;
        }();
        return exact;
    }

    bool face(RigEngine& E, DrawSink& o, const Pose& P, double, bool) const override {
        using namespace sm;
        const AnimalSpec& sp = E.spec;
        double alpha0 = o.st.alpha;
        double Y = clamp(P.mouth.open, 0, 1.15);
        double globe = alpha0;
        Decal dec = makeDecal(E, 0, -0.2, 0.4);
        double q = ss(dec(0, 0).f, 0.05, 0.22);

        if (q <= 0) return true;
        o.st.alpha = globe * q;
        auto Vdraw = [&](const std::vector<std::array<double, 2>>& r, uint32_t color) {
            std::vector<std::array<double, 2>> C;
            for (auto& w : r) { auto p = dec(w[0], w[1]); if (p.ok) C.push_back({p.u, p.v}); }
            if (C.size() < 3) return;
            o.setFill(color);
            o.beginPath();
            polyPath(o, C);
            o.fill();
        };
        if (Y > 0.03) {
            double r = lerp(2.0, 6.0, std::sqrt(std::min(1.0, Y)));
            double g = 10.5 * Y, Cc = -3.2;
            std::vector<std::array<double, 2>> mo;
            for (int L = 0; L < 24; L++) {
                double EA = (L / 24.0) * TAU, Z = std::sin(EA);
                mo.push_back({std::cos(EA) * r * (Z > 0 ? 1 : 1 - 0.12 * Z * Z), Cc + Z * (Z > 0 ? 1.6 : g)});
            }
            Vdraw(mo, 0xFF000000u | sp.colors.mouth);
            double w = 3.4 * std::min(1.0, Y * 1.5);
            Vdraw({{-2.3, Cc + 1.4}, {2.3, Cc + 1.4}, {2.0, Cc - w}, {-2.0, Cc - w}}, 0xFFFFFFFF);
        }
        double t = P.hamNose;
        std::vector<std::array<double, 2>> no;
        for (int i = 0; i < 16; i++) {
            double Cc = (i / 16.0) * TAU;
            double w = std::sin(Cc);
            no.push_back({std::cos(Cc) * (2.7 + 0.25 * t) * (w < 0 ? 1 + 0.45 * w : 1.0),
                          0.7 * t + w * (w > 0 ? 1.5 : 2.1)});
        }
        Vdraw(no, 0xFF000000u | sp.colors.nose);
        o.st.alpha = alpha0;
        return true;
    }
};

// ============================ RABBIT ============================
struct RabbitExactHooks final : AnimalHooks {
    const char* family() const override { return "rabbit"; }
    uint32_t supports() const override {
        return HK_FACE | HK_EARS | HK_SKULL | HK_LUMPS | HK_PAINT | HK_POSE;
    }
    mutable double lastFold = 0.0; // JS module-global iV (fold from skull hook)

    void pose(Pose& M, const AnimalSpec&) const override {
        auto Iq = [](double a, double b, double x) { return ss(x, a, b); };
        const double ox = M.head.x - M.chest.x;
        const double oy = M.head.y - M.chest.y;
        const double oz = M.head.z - M.chest.z;
        const double g = M.chest.y - M.pelvis.y;
        M.pelvis.y = 3.5 + 0.74 * M.pelvis.y;
        M.chest.y = M.pelvis.y - 2 + 0.86 * g;
        M.pelvis.z *= 0.72;
        M.chest.z *= 0.74;
        M.head.x = M.chest.x + 0.85 * ox;
        M.head.y = M.chest.y + 0.76 * oy;
        M.head.z = M.chest.z + 0.66 * oz + 2.5;
        const auto& C = M.legFL; const auto& w = M.legFR;
        double L = Iq(8, 34, std::min(C.y, w.y)) * Iq(28, 38, std::min(C.z, w.z));
        M.chest.y += 7 * L; M.chest.z += 5 * L;
        M.head.y += 7 * L; M.head.z += 4 * L;
        double P = M.eyes.open;
        M.eyes.open = P < 0.42 ? 0.1 * P : lerp(0.042, std::max(P, 0.6), Iq(0.42, 0.5, P));
        M.rabTip = clamp(M.tail.wave, -1.6, 2.2);
        M.rabNose = std::sin(M.tail.phase);
        double EA = clamp(std::atan2(M.chest.y - M.pelvis.y,
                                     std::max(4.0, std::hypot(M.chest.x - M.pelvis.x, M.chest.z - M.pelvis.z))),
                          -0.6, 0.5) * (1 - Iq(8, 18, g));
        M.tail.lift = lerp(180.0, lerp(-42 - 22 * EA, 12.0, Iq(8, 18, g)), clamp(M.tail.ground)) * DEG;
        M.tail.curlUp = 0; M.tail.side = 0; M.tail.curlSide = 0;
        M.tail.wave = 0; M.tail.phase = 0; M.tail.ground = 0;
    }

    bool skull(const Pose& Q, const AnimalSpec&, std::vector<std::vector<HookSkullLump>>& out) const override {
        lastFold = Q.rabTip;
        out.clear();
        out.push_back({ HookSkullLump{12, -8, 8, 9, 8.5, 9.5},
                        HookSkullLump{-12, -8, 8, 9, 8.5, 9.5} });
        return true;
    }

    bool ears(int side, const Pose::Ear& e, bool hi, const AnimalSpec&, std::vector<HookEar>& out) const override {
        out = sm::rabbitEarChain(side, e, lastFold, hi ? 12 : 7);
        std::reverse(out.begin(), out.end()); // JS Tq(...).reverse(): tip first
        return true;
    }

    bool lumps(const Skeleton& sk, const Pose&, const AnimalSpec&,
               std::vector<std::vector<HookLump>>& out) const override {
        out.clear();
        const LegNode* legs[2] = {&sk.legBL, &sk.legBR};
        for (const LegNode* L : legs) {
            Vec3 p1 = L->foot + L->dir * (-1.0);
            Vec3 p2 = L->foot + L->dir * 7.0;
            out.push_back({ HookLump{p1.x, p1.y, p1.z, 4.4, false},
                            HookLump{p2.x, p2.y, p2.z, 3.9, false} });
        }
        return true;
    }

    bool paint(RigEngine& E, DrawSink& o, const Pose& P, bool) const override {
        using namespace sm;
        const AnimalSpec& sp = E.spec;
        const Skeleton& sk = E.sk;
        uint32_t fur = 0xFF000000u | sp.colors.fur;
        uint32_t pink = 0xFF000000u | sp.colors.pink;
        uint32_t light = 0xFF000000u | sp.colors.light;
        const Vec3& Cx = sk.hx; const Vec3& Cy = sk.hy; const Vec3& Cz = sk.hz;
        double w[3] = {sp.skull.x, sp.skull.y, sp.skull.z};
        double L = project(sk.head).depth;
        double Pup = sk.up;
        Vec3 EA = norm3(subv(sk.chest, sk.pelvis), {0, 1, 0});
        Vec3 Zb = sk.back;
        Vec3 IA = crossv(Zb, EA);
        double zA = len3(subv(sk.chest, sk.pelvis)) / 2;
        double rq = 17.5;
        Basis nA = makeBasis(E, lerpv(sk.pelvis, sk.chest, 0.55),
                             sv(IA, rq), sv(Zb, rq), sv(EA, zA + rq));
        double vA = 1 - ss(P.rabTip, 0.75, 1.15);
        double WA = vA * std::max(ss(Pup, 0.5, 0.9), ss(dot(nA.q, Vec3{0, -1, 0.35}), 0.3, 0.6));
        if (WA > 0) capFill(o, nA, Vec3{0, -1, 0.35}, lerp(1.0, 0.5, WA), light);

        struct LegDraw {
            double over, top;
            bool front;
            Proj XA, Sq, FA;
        };
        std::vector<LegDraw> jq;
        const LegNode* legs[4] = {&sk.legFL, &sk.legFR, &sk.legBL, &sk.legBR};
        for (int li = 0; li < 4; li++) {
            const LegNode& oq = *legs[li];
            Proj XA = project(oq.front ? lerpv(oq.hip, sk.chest, 0.22) : oq.knee);
            Proj Sq = project(oq.paw);
            Proj FA = project(oq.foot);
            double pA = oq.front ? std::max(ss(oq.paw.y - P.root.y, 12, 24), 1 - ss(Pup, 0.35, 0.55)) : 1.0;
            double mq = vA * pA * ss(FA.depth - nA.depth, -16, -8);
            jq.push_back({mq, std::min(mq, ss(FA.depth - L, 6, 12)), oq.front, XA, Sq, FA});
        }
        auto drawLeg = [&](const LegDraw& ld, double qV) {
            if (qV <= 0) return;
            o.setFill(fur);
            o.beginPath();
            if (ld.front) capsulePath(o, ld.XA, 5.2 * qV, ld.Sq, 4.8 * qV);
            else capsulePath(o, ld.XA, 9.5 * qV, ld.Sq, 5.0 * qV);
            o.fill();
            o.beginPath();
            capsulePath(o, ld.Sq, 4.8 * qV, ld.FA, 5.0 * qV);
            o.fill();
        };
        for (const auto& ld : jq) drawLeg(ld, ld.over);

        double YA = ss(L - nA.depth, -8, 0);
        if (YA > 0) {
            Basis hq = makeBasis(E, sk.head, sv(Cx, w[0] * 1.08), sv(Cy, w[1] * 1.06), sv(Cz, w[2] * 1.05));
            o.save();
            o.beginPath();
            headLumpPath(o, sk, 0, 0, 0, w[0] * YA, w[1] * YA, w[2] * YA);
            double fq[3] = {9, 8.5, 9.5};
            auto pts = rabbitCheekPoints(sk, 12, -8, 8, fq, YA);
            polyPath(o, pts);
            o.setFill(fur);
            o.fill();
            o.clip();
            profileFill(o, hq, rabbitProfile(), light);
            o.restore();
        }

        struct EarPaint {
            double depth, face;
            struct FP { Proj p; double r; };
            std::vector<FP> F;
            std::vector<std::pair<Proj, Proj>> Pt;
        };
        std::vector<EarPaint> vq;
        for (double side : {1.0, -1.0}) {
            const Pose::Ear& ep = side > 0 ? P.earL : P.earR;
            auto XA = rabbitEarChain((int)side, ep, P.rabTip, 12);
            EarPaint hq;
            hq.face = 0;
            auto yA = [&](double Nq, double Zq, double Aq) -> Vec3 {
                return {Cx.x * Nq + Cy.x * Zq + Cz.x * Aq,
                        Cx.y * Nq + Cy.y * Zq + Cz.y * Aq,
                        Cx.z * Nq + Cy.z * Zq + Cz.z * Aq};
            };
            for (int qV = 0; qV < (int)XA.size(); qV++) {
                const HookEar& mq = XA[qV];
                double uq = std::cos(mq.a), yV = std::sin(mq.a);
                double j = std::cos(mq.b), xA = std::sin(mq.b);
                Vec3 eA = sk.hp(mq.x, mq.y, mq.z);
                Vec3 tq = yA(j, xA, 0);
                Vec3 mA = yA(xA * yV, -j * yV, uq);
                double bA = 0.5 * side;
                Vec3 Xq = norm3(addScaled(sv(mA, std::cos(bA)), tq, std::sin(bA)));
                double zq = Xq.y * SE + Xq.z * CE;
                hq.F.push_back({project(eA), mq.hw * 0.84});
                if (qV > 1 && qV < 12) {
                    double Nq = std::pow(std::sin(PI * clamp((qV - 1) / 11.4)), 0.7) * 0.56 * ss(zq, 0.02, 0.4);
                    hq.face = std::max(hq.face, Nq);
                    Vec3 Zq = addScaled(addScaled(eA, mA, mq.th * std::cos(bA)), tq, mq.hw * std::sin(bA) * 0.7);
                    Vec3 Aq = sv(tq, std::cos(bA));
                    Vec3 dq = sv(mA, -std::sin(bA));
                    Vec3 Lq = addv(Aq, dq);
                    hq.Pt.push_back({project(addScaled(Zq, Lq, mq.hw * Nq)),
                                     project(addScaled(Zq, Lq, -mq.hw * Nq))});
                }
            }
            hq.depth = hq.F[8].p.depth;
            vq.push_back(std::move(hq));
        }
        std::sort(vq.begin(), vq.end(), [](const EarPaint& a, const EarPaint& b) { return a.depth < b.depth; });
        for (size_t oq = 0; oq < vq.size(); oq++) {
            const EarPaint& hq = vq[oq];
            if (oq && vq[0].face >= 0.05) {
                o.setFill(fur);
                for (int pA = 3; pA < 12; pA++) {
                    double r1 = hq.F[pA].r * ss(hq.F[pA].p.depth - L, -12, -4);
                    double r2 = hq.F[pA + 1].r * ss(hq.F[pA + 1].p.depth - L, -12, -4);
                    if (r1 > 0 && r2 > 0) {
                        o.beginPath();
                        capsulePath(o, hq.F[pA].p, r1, hq.F[pA + 1].p, r2);
                        o.fill();
                    }
                }
            }
            if (hq.face < 0.05 || hq.Pt.empty()) continue;
            std::vector<Proj> XA;
            for (auto& pr : hq.Pt) XA.push_back(pr.first);
            for (int i = (int)hq.Pt.size() - 1; i >= 0; i--) XA.push_back(hq.Pt[i].second);
            size_t Sq = XA.size();
            o.setFill(pink);
            o.beginPath();
            o.moveTo((XA[Sq - 1].x + XA[0].x) / 2, (XA[Sq - 1].y + XA[0].y) / 2);
            for (size_t pA = 0; pA < Sq; pA++) {
                const Proj& FA = XA[pA];
                const Proj& mq = XA[(pA + 1) % Sq];
                o.quadraticCurveTo(FA.x, FA.y, (FA.x + mq.x) / 2, (FA.y + mq.y) / 2);
            }
            o.closePath();
            o.fill();
        }
        for (const auto& ld : jq) drawLeg(ld, ld.top);

        {
            Proj oq = project(sk.tail[12]);
            double XA = ss(oq.depth + 11 - E.hq(oq.x, oq.y, 1 << 5), 0, 5)
                      * ss(oq.depth - project(sk.pelvis).depth, -17.5, -14);
            if (XA > 0) {
                o.setFill(light);
                o.beginPath();
                o.arc(oq.x, oq.y, 5 * XA, 0, TAU);
                o.fill();
            }
        }
        return true;
    }

    bool face(RigEngine& E, DrawSink& o, const Pose& P, double, bool) const override {
        using namespace sm;
        const AnimalSpec& sp = E.spec;
        double alpha0 = o.st.alpha;
        double q = P.rabNose;
        Decal dec = makeDecal(E, 0, -0.17, 0.4);
        double r = ss(dec(0, 0).f, 0.05, 0.22);
        if (r <= 0) return true;
        o.st.alpha = alpha0 * r;
        std::vector<std::array<double, 2>> g;
        for (int w = 0; w < 16; w++) {
            double L = (w / 16.0) * TAU;
            double Pp = std::sin(L);
            auto d = dec(std::cos(L) * (2.8 + 0.3 * q) * (Pp < 0 ? 1 + 0.6 * Pp : 1),
                         0.6 * q + Pp * (Pp > 0 ? 1.4 : 2.3));
            if (d.ok) g.push_back({d.u, d.v});
        }
        if (g.size() > 2) {
            o.setFill(0xFF000000u | sp.colors.nose);
            o.beginPath();
            polyPath(o, g);
            o.fill();
        }
        o.st.alpha = alpha0;
        return true;
    }
};

} // namespace cc