// Standard coat extras shared by the built-in cat pipeline: stripes (`nV`).
#pragma once
#include <functional>
#include <vector>
#include "rig_engine.h"

namespace cc {

struct StripeSurfel {
    double k = 0;
    Vec3 p, n, t;
    Proj q{0, 0, 0};
    int no = 0;
};

// Port of the generic `band()` used by standard stripes. It appends closed
// ribbon subpaths to the current sink path; the caller fills once.
inline void drawBandPath(DrawSink& o, const std::function<StripeSurfel(double)>& fn,
                         double width, int samples, double depthBias, double taper,
                         const std::function<double(double,double,int)>& depthAt) {
    std::vector<StripeSurfel> X;
    bool A = false;
    auto eval = [&](double p) {
        StripeSurfel s = fn(p);
        s.k = p;
        s.q = project(s.p);
        double facing = s.n.y * SE + s.n.z * CE;
        if (facing < -0.12) s.no = 1;
        else if (depthAt(s.q.x, s.q.y, 0) > s.q.depth + depthBias) s.no = 2;
        else s.no = 0;
        return s;
    };
    struct Hit { StripeSurfel p; bool cut; };
    auto solve = [&](StripeSurfel R, StripeSurfel T) {
        double rk = R.k, tk = T.k;
        for (int W = 0; W < 4; W++) {
            StripeSurfel b = eval((rk + tk) / 2);
            if (b.no) { T = b; tk = b.k; }
            else { R = b; rk = b.k; }
        }
        return Hit{R, T.no == 2};
    };
    auto flush = [&](bool endCut) {
        int T = (int)X.size();
        if (T < 2) { X.clear(); return; }
        std::vector<double> R(T, 0);
        for (int qA = 1; qA < T; qA++)
            R[qA] = R[qA - 1] + std::hypot(X[qA].q.x - X[qA - 1].q.x, X[qA].q.y - X[qA - 1].q.y);
        double iA = R[T - 1];
        double W = ss(iA, width * 1.4, width * 4);
        double b = width * 4;
        if (W > 0.05) {
            std::vector<Proj> qA, ii;
            for (int S = 0; S < T; S++) {
                double U = width * W * (taper ? std::pow(std::max(0.0, 1 - X[S].k * X[S].k), 0.6) : 1.0);
                if (taper && A) U *= std::sqrt(std::min(1.0, R[S] / b));
                if (taper && endCut && S > 0) U *= std::sqrt(std::min(1.0, (iA - R[S]) / b));
                qA.push_back(project(X[S].p + X[S].t * U));
                ii.push_back(project(X[S].p - X[S].t * U));
            }
            auto side = [&](const std::vector<Proj>& E) {
                for (int S = 1; S < T; S++)
                    o.quadraticCurveTo(E[S - 1].x, E[S - 1].y,
                                       (E[S - 1].x + E[S].x) / 2, (E[S - 1].y + E[S].y) / 2);
                o.lineTo(E[T - 1].x, E[T - 1].y);
            };
            o.moveTo(qA[0].x, qA[0].y);
            side(qA);
            std::reverse(ii.begin(), ii.end());
            o.lineTo(ii[0].x, ii[0].y);
            side(ii);
            o.closePath();
        }
        X.clear();
    };
    bool h = false;
    StripeSurfel hS;
    for (int p = 0; p <= samples; p++) {
        StripeSurfel T = eval((double(p) / samples) * 2 - 1);
        if (T.no) {
            if (h && !hS.no) {
                Hit R = solve(hS, T);
                if (R.p.k != hS.k) X.push_back(R.p);
                flush(R.cut);
            }
        } else {
            if (h && hS.no) {
                Hit R = solve(T, hS);
                A = R.cut;
                if (R.p.k != T.k) X.push_back(R.p);
            } else if (!h) A = false;
            X.push_back(T);
        }
        h = true; hS = T;
    }
    flush(false);
}



// Port of the standard coat stripe pass (`nV`) from Resources/cat.js.
inline void drawStripes(RigEngine& E, DrawSink& o, const Pose& P, bool hi) {
    const AnimalSpec& sp = E.spec;
    const Skeleton& sk = E.sk;
    if (!sp.colors.hasStripe) return;
    int X = hi ? 28 : 16;
    auto depthAt = [&](double x, double y, int mask) { return E.hq(x, y, mask); };
    auto A = [&](Vec3 m, Vec3 D, Vec3 u, double k, double f) {
        Vec3 v = norm3(u - D * dot(u, D), {0, 1, 0});
        Vec3 BA = cross(D, v);
        return [=](double uA) {
            double AA = uA * f;
            Vec3 N = v * std::cos(AA) + BA * std::sin(AA);
            StripeSurfel s;
            s.p = m + N * k; s.n = N; s.t = D;
            return s;
        };
    };
    auto tangent = [](Vec3 m, Vec3 D, Vec3 u, double k) {
        Vec3 a = qbez(m, D, u, clamp(1.0, 0.0, k + 0.05));
        Vec3 b = qbez(m, D, u, clamp(0.0, k - 0.05, 1.0));
        return norm3(a - b, {1, 0, 0});
    };
    double a = sk.up;
    double c = clamp(std::pow(28.0 / std::max(sk.sl, 8.0), 0.25), 0.93, 1.13);
    double h = lerp(14.8, 19.0, a) * c, p = lerp(14.4, 19.0, a) * c, T = lerp(14.6, 16.4, a) * c;
    o.setFill(0xFF000000u | sp.colors.stripe);
    o.beginPath();
    struct BodyStripe { double m, w, ang; };
    const BodyStripe bs[] = {{-0.02, 1.5, 1.9}, {0.24, 1.95, 2.1}, {0.49, 1.5, 2.1}, {0.74, 1.95, 2.1}, {0.98, 1.45, 1.9}};
    for (const auto& s : bs) {
        Vec3 k = qbez(sk.pelvis, sk.mid, sk.chest, s.m);
        double f = (1 - s.m) * (1 - s.m) * h + 2 * s.m * (1 - s.m) * p + s.m * s.m * T;
        drawBandPath(o, A(k, tangent(sk.pelvis, sk.mid, sk.chest, clamp(s.m, 0.0, 1.0)), sk.back, f, s.w), s.ang, X, 4, 1, depthAt);
    }
    const LegNode* legs[4] = {&sk.legFL, &sk.legFR, &sk.legBL, &sk.legBR};
    for (const LegNode* D : legs) {
        Vec3 u = mix3(D->hip, D->front ? sk.chest : sk.pelvis, 0.22);
        Vec3 k = sk.F.dir({(double)D->side, 0, 0.35});
        Vec3 f = D->knee * 1.7 - (D->hip + D->paw) * 0.35;
        double v = D->front ? 7.4 : lerp(8.6, 12.0, a);
        double BA = D->front ? 6.4 : lerp(7.2, 9.5, a);
        if (!sp.colors.socks) for (double uA : {0.56, 0.86}) {
            Vec3 ctr = qbez(u, f, D->paw, uA);
            Vec3 tg = tangent(u, f, D->paw, uA);
            double rad = (1 - uA) * (1 - uA) * v + 2 * uA * (1 - uA) * BA + uA * uA * 5.1;
            drawBandPath(o, A(ctr, tg, k, rad, 1.35), 1.35, 10, 2.5, 1, depthAt);
        }
    }
    const Vec3* R = sk.tail;
    double iA = sp.tailN;
    for (double m : {2.5, 4.7, 6.9, 9.1}) {
        int D = (int)std::floor(m);
        Vec3 u = mix3(R[D], R[D + 1], m - D);
        Vec3 k = norm3(R[D + 1] - R[D], {1, 0, 0});
        Vec3 f = {0, SE, CE};
        drawBandPath(o, A(u, k, f, sk.tr(m), 1.75), 1.25, 10, 2.0, 0, depthAt);
    }
    o.fill();
    {
        auto vis = [&](Proj u, double k) { return E.hq(u.x, u.y, 1 << 5) < k + 1; };
        Proj D = project(R[(int)sp.tailN]);
        if (vis(D, D.depth)) {
            o.beginPath();
            for (double u : {10.9, 11.4, 12.0}) {
                int k = (int)clamp(iA - 1, 0.0, std::floor(u));
                Proj f = project(mix3(R[k], R[k + 1], u - k));
                o.moveTo(f.x + 3.2, f.y);
                o.arc(f.x, f.y, sk.tr(u) + 0.9, 0, TAU);
            }
            o.fill();
        }
    }
    // Head markings on the skull ellipsoid.
    Vec3 Wv = sp.skull;
    Vec3 q0 = sk.hx, q1 = sk.hy, q2 = sk.hz;
    Vec3 ii[3] = {norm3(q0, {1, 0, 0}), norm3(q1, {0, 1, 0}), norm3(q2, {0, 0, 1})};
    struct HSample { Vec3 p, n; };
    auto I = [&](double m, double D) {
        double u = Wv.x * std::sin(m);
        double k = Wv.y * std::cos(m) * std::sin(D);
        double f = Wv.z * std::cos(m) * std::cos(D);
        double v = u / (Wv.x * Wv.x), BA = k / (Wv.y * Wv.y), uA = f / (Wv.z * Wv.z);
        HSample s;
        s.p = sk.hp(u, k, f);
        s.n = norm3(ii[0] * v + ii[1] * BA + ii[2] * uA, {0, 0, 1});
        return s;
    };
    auto Efn = [&](double m, double D, double u, double k, double f, int v) {
        return [=](double BA) {
            double uA = (BA + 1) / 2;
            HSample AA = I(lerp(m, u, uA), lerp(D, k, uA));
            HSample N = I(lerp(m, u, uA + 0.03), lerp(D, k, uA + 0.03));
            StripeSurfel s;
            s.p = AA.p; s.n = AA.n; s.t = norm3(cross(N.p - AA.p, AA.n), {1, 0, 0});
            return s;
        };
    };
    double S = 1 - clamp(P.spinner.alpha, 0.0, 1.0);
    o.beginPath();
    for (double m : {1.0, -1.0}) {
        drawBandPath(o, Efn(m * 0.98, 0.02, m * 1.5, -0.25, 1.25, 8), 1.25, 8, 1.2, 1, depthAt);
        drawBandPath(o, Efn(m * 0.94, -0.42, m * 1.42, -0.95, 1.2, 8), 1.2, 8, 1.2, 1, depthAt);
        drawBandPath(o, Efn(m * 0.36, 1.85, m * 0.42, 2.75, 1.5, 10), 1.5, 10, 1.2, 1, depthAt);
    }
    drawBandPath(o, Efn(0, 1.75, 0, 2.95, 1.7, 12), 1.7, 12, 1.2, 1, depthAt);
    o.fill();
    if (S > 0.01) {
        double U = o.st.alpha;
        o.st.alpha = U * S;
        o.beginPath();
        drawBandPath(o, Efn(0, 0.62, 0, 1.6, 1.7, 12), 1.7, 12, 1.2, 1, depthAt);
        for (double m : {1.0, -1.0}) drawBandPath(o, Efn(m * 0.27, 0.68, m * 0.3, 1.5, 1.5, 12), 1.5, 12, 1.2, 1, depthAt);
        o.fill();
        o.st.alpha = U;
    }
}

} // namespace cc

