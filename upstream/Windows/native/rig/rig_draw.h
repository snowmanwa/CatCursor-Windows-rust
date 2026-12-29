// Drawing layer for RigEngine: face, decals, effects, main render pass.
#pragma once
#include <functional>
#include "standard_paint.h"

namespace cc {

inline double normPhase(double v) { double r = std::fmod(v, 1.0); if (r < 0) r += 1.0; return r; }
inline double jsSign(double v) { return v > 0 ? 1 : (v < 0 ? -1 : 0); }

struct Surfel { double u=0, v=0, f=0; bool ok=false; };
struct Glyph { char ch; double w; std::vector<std::vector<std::pair<double,double>>> strokes; };

inline void drawDecalStroke(RigEngine& E, DrawSink& o, const std::vector<Surfel>& Q, bool closed, double width, double minW) {
    int G = (int)Q.size();
    double X = 0; int A = 0;
    for (const auto& e : Q) if (e.ok) { X += e.f; A++; }
    if (A < 2) return;
    o.st.lw = std::max(minW, width * (0.45 + 0.55 * clamp((X / A) * 1.15, 0, 1)));
    o.beginPath();
    if (closed && A == G) {
        for (int a = 0; a < G; a++) {
            if (a) o.lineTo(Q[a].u, Q[a].v); else o.moveTo(Q[a].u, Q[a].v);
        }
        o.closePath();
    } else {
        int e = 0;
        if (closed) while (Q[e].ok) e++;
        bool a = false;
        for (int c = 0; c < G; c++) {
            const Surfel& h = Q[(e + c) % G];
            if (h.ok) { if (a) o.lineTo(h.u, h.v); else o.moveTo(h.u, h.v); a = true; }
            else a = false;
        }
    }
    o.stroke();
    (void)E;
}

// SV(): builds a skull-surface sampler.
inline double gFaceN = 0;
struct FaceSampler {
    RigEngine* E = nullptr;
    double h=0, p=0, T=0;
    Vec3 iA, W;
    double margin = 0.3;
    Surfel operator()(double b, double qA) const {
        const Vec3& J = E->spec.skull;
        double i = h + iA.x*b + W.x*qA;
        double I = p + iA.y*b + W.y*qA;
        double Ev = T + iA.z*b + W.z*qA;
        double S = 1.0 / std::sqrt(std::max((i/J.x)*(i/J.x) + (I/J.y)*(I/J.y) + (Ev/J.z)*(Ev/J.z), 1e-12));
        i *= S; I *= S; Ev *= S;
        double U = i/(J.x*J.x), m = I/(J.y*J.y), D = Ev/(J.z*J.z);
        double u = std::hypot(U, m, D);
        const Skeleton& sk = E->sk;
        double k = sk.hx.y*U + sk.hy.y*m + sk.hz.y*D;
        double f = sk.hx.z*U + sk.hy.z*m + sk.hz.z*D;
        Vec3 v = sk.hp(i, I, Ev);
        double BA = (k*SE + f*CE) / u / E->spec.headScale;
        double uA = v.x;
        double AA = v.z*SE - v.y*CE;
        double N = v.z*CE + v.y*SE; gFaceN = N;
        Surfel r;
        r.u = uA; r.v = AA; r.f = BA;
        r.ok = BA > 0.06 && E->hq(uA, AA, 1 << 6) < N + margin;
        return r;
    }
};

inline FaceSampler makeSampler(RigEngine& E, double Q, double y, double F = 0.3) {
    const Vec3& J = E.spec.skull;
    double A = std::sin(Q) * std::cos(y);
    double e = std::sin(y);
    double a = std::cos(Q) * std::cos(y);
    double c = 1.0 / std::sqrt(std::max((A/J.x)*(A/J.x) + (e/J.y)*(e/J.y) + (a/J.z)*(a/J.z), 1e-12));
    FaceSampler s;
    s.E = &E;
    s.h = A*c; s.p = e*c; s.T = a*c;
    s.margin = F;
    Vec3 R = norm3({s.h/(J.x*J.x), s.p/(J.y*J.y), s.T/(J.z*J.z)});
    Vec3 iA = norm3({R.z, 0, -R.x}, {1,0,0});
    s.iA = iA;
    s.W = cross(R, iA);
    return s;
}

inline void fillMapped(DrawSink& o, RigEngine& E, const FaceSampler& iA, const std::vector<std::array<double,2>>& pts, uint32_t color) {
    std::vector<Surfel> u;
    for (const auto& k : pts) { Surfel s = iA(k[0], k[1]); if (s.ok) u.push_back(s); }
    if (u.size() < 3) return;
    o.setFill(color);
    o.beginPath();
    for (size_t f = 0; f < u.size(); f++) {
        if (f) o.lineTo(u[f].u, u[f].v); else o.moveTo(u[f].u, u[f].v);
    }
    o.closePath();
    o.fill();
}

inline void drawFace(RigEngine& E, DrawSink& o, const Pose& P, double F, bool hi) {
    const AnimalSpec& sp = E.spec;
    o.st.cap = 1; o.st.join = 1;
    double e = o.st.alpha;
    if (E.hooks) E.hooks->faceUnder(E, o, P, F, hi);
    double a = clamp(P.eyes.open, 0, 1.25);
    double c = clamp(P.eyes.happy, 0, 1);
    double h = clamp(P.eyes.dizzy, 0, 1);
    double minW = 0.95 / F;
    if (sp.eyes) for (double side : {1.0, -1.0}) {
        FaceSampler W = makeSampler(E, side * sp.eyeAz + clamp(P.eyes.lookX, -1, 1) * 0.09,
                                     sp.eyeEl + clamp(P.eyes.lookY, -1, 1) * 0.09);
        double b = ss(W(0, 0).f, 0.08, 0.26);
        if (b <= 0) continue;
        o.st.alpha = e * b;
        std::vector<Surfel> qA;
        double i = std::max(c, 1 - ss(a, 0.3, 0.55));
        bool useLid = h > 0.5 || i > 0.5;
        if (h > 0.5) {
            int k = hi ? 44 : 30;
            double f = P.eyes.phase * side;
            double v = sp.eyeR + 0.5;
            for (int BA = 0; BA <= k; BA++) {
                double uA = BA / (double)k;
                double AA = uA * TAU * 2.15 + f;
                double N = v * (0.06 + 0.94 * uA);
                qA.push_back(W(std::cos(AA) * N * side, std::sin(AA) * N));
            }
            o.setStroke(0xFF000000u | sp.colors.lid);
            drawDecalStroke(E, o, qA, false, sp.eyeW * 0.92, minW);
            continue;
        }
        double I = sp.eyeR * lerp(1.0, 0.75, h * 2);
        int En = hi ? 40 : 26;
        double S = std::min(a, 1.0);
        double U = S > 0.12 ? lerp(0.3, 1.0, (S - 0.12) / 0.88) : lerp(-0.5, 0.3, S / 0.12);
        double m = lerp(-0.5, -1.0, std::min(1.0, S / 0.3));
        double D = 0.16 * ss(S, 0, 0.3) * (1 - ss(S, 0.45, 0.95)) * (1 - c) * side;
        if (a > 1) { U = a; m = -a; }
        U = lerp(U, 0.62, c);
        m = lerp(m, 0.62, c);
        double u = lerp(lerp(1.2, 0.0, S), -2.0, c);
        for (int k = 0; k < En; k++) {
            double f = (k / (double)En) * TAU;
            double v = std::sin(f);
            qA.push_back(W(std::cos(f) * I * lerp(1.0, 1.04, std::min(c, 1 - S)),
                           u + I * ((v > 0 ? U * v : -m * v) - (v > 0 ? D * std::cos(f) * v : 0))));
        }
        o.setStroke(0xFF000000u | (useLid ? sp.colors.lid : sp.colors.eye));
        if (sp.colors.hasPupil && i <= 0.5) {
            std::vector<Surfel> ok;
            for (const auto& s : qA) if (s.ok) ok.push_back(s);
            if (ok.size() > 5) {
                o.setFill(0xFF000000u | sp.colors.pupil);
                o.beginPath();
                for (size_t k = 0; k < ok.size(); k++) {
                    if (k) o.lineTo(ok[k].u, ok[k].v); else o.moveTo(ok[k].u, ok[k].v);
                }
                o.closePath(); o.fill();
            }
        }
        drawDecalStroke(E, o, qA, true, sp.eyeW * lerp(1.0, 1.12, c), minW);
    }
    o.st.alpha = e;
    if (E.hooks) E.hooks->face(E, o, P, F, hi);
    // mouth
    double p = clamp(P.mouth.open, 0, 1.15);
    if (sp.mouth && p > 0.03) {
        FaceSampler iA = makeSampler(E, 0, -0.3, 0.6);
        double W = ss(iA(0, 0).f, 0.06, 0.24);
        double b = lerp(2.8, 8.0, std::sqrt(std::min(1.0, p)));
        double qA = 12.5 * p;
        const double I = 3.2;
        auto Efn = [&](double m, double D) -> std::array<double,2> {
            double u = std::sin(m);
            return { std::cos(m) * b * D * (u < 0 ? 1 - 0.1*u*u : 1.0),
                     I - 1.6*p + u * (u > 0 ? 2.2*p : qA) * D };
        };
        int S = hi ? 36 : 22;
        std::vector<std::array<double,2>> U(S);
        for (int k = 0; k < S; k++) U[k] = Efn((k / (double)S) * TAU, 1.0);
        if (W > 0) {
            o.st.alpha = e * W;
            fillMapped(o, E, iA, U, 0xFF000000u | sp.colors.mouth);
            std::vector<std::array<double,2>> tongue(S);
            for (int k = 0; k < S; k++) {
                double m = (k / (double)S) * TAU;
                double D = std::sin(m);
                double u = I - 1.6*p - qA * 0.72 + D * qA * (D > 0 ? 0.26 : 0.2);
                tongue[k] = { std::cos(m) * b * 0.62, u };
            }
            fillMapped(o, E, iA, tongue, 0xFFF2878C);
            if (p > 0.35) {
                for (double m : {1.0, -1.0}) {
                    std::vector<std::array<double,2>> tri = {
                        {m * b * 0.74, I - 0.5*p}, {m * b * 0.34, I + 0.3*p}, {m * b * 0.52, I - 4.2*p}
                    };
                    fillMapped(o, E, iA, tri, 0xFFFFFFFF);
                }
            }
            o.st.alpha = e;
        }
    }
    // spinner (loading cat)
    const auto& T = P.spinner;
    double R = clamp(T.alpha, 0, 1) * ss(E.sk.hz.y * SE + E.sk.hz.z * CE, -0.5, -0.15);
    if (R > 0.01) {
        FaceSampler iA = makeSampler(E, 0, sp.spinEl, 5);
        double W = sp.spinR;
        double b = (sp.spokeL - sp.spokeW) / 2;
        double qA = sp.spokeW / 2;
        double i = normPhase(T.phase);
        for (int I = 0; I < 8; I++) {
            double En = (I / 8.0) * TAU;
            double S = std::sin(En), U = std::cos(En);
            auto m = [&](double BA, double uA) -> Surfel { return iA(-(S*BA) - U*uA, U*BA - S*uA); };
            Surfel D = m(W, 0);
            double u = D.ok ? ss(D.f, 0.16, 0.42) : 0;
            if (u < 0.02) continue;
            double k = normPhase(i - I / 8.0);
            double f = ss(k, 0.12, 0.98);
            double v[3];
            for (int j = 0; j < 3; j++) v[j] = std::round(lerp(sp.colors.spin0 >> (16-8*j) & 255,
                                                               sp.colors.spin1 >> (16-8*j) & 255, f));
            o.setFill(DrawSink::rgba(v[0], v[1], v[2], R * u));
            o.beginPath();
            for (int BA = 0; BA < 14; BA++) {
                double uA = BA < 7 ? 1 : -1;
                double AA = ((BA % 7) / 6.0) * PI - PI / 2 + (uA < 0 ? PI : 0);
                Surfel N = m(W + uA*b + std::cos(AA)*qA, std::sin(AA)*qA);
                if (BA) o.lineTo(N.u, N.v); else o.moveTo(N.u, N.v);
            }
            o.closePath(); o.fill();
        }
    }
}

inline void drawAV(DrawSink& o, const std::function<void()>& path, bool hasFill, uint32_t fill,
                   bool hasStroke2, uint32_t stroke2, double lw2, uint32_t sticker) {
    o.st.join = 1; o.st.cap = 1;
    o.setStroke(sticker);
    o.st.lw = (hasStroke2 ? lw2 : 0.0) + 2.6;
    path(); o.stroke();
    if (hasFill) { o.setFill(fill); path(); o.fill(); }
    if (hasStroke2) { o.setStroke(stroke2); o.st.lw = lw2; path(); o.stroke(); }
}

inline void drawInkLine(DrawSink& o, const std::vector<std::array<double,2>>& Q, const std::function<double(double)>& width) {
    int F = (int)Q.size();
    std::vector<std::array<double,2>> J, G;
    for (int A = 0; A < F; A++) {
        auto e = Q[std::max(0, A - 1)], a = Q[std::min(F - 1, A + 1)];
        double c = std::hypot(a[0] - e[0], a[1] - e[1]); if (c == 0) c = 1;
        double h = width(A / (double)(F - 1)) / 2.0;
        double p = (-(a[1] - e[1]) / c) * h;
        double T = ((a[0] - e[0]) / c) * h;
        J.push_back({Q[A][0] + p, Q[A][1] + T});
        G.push_back({Q[A][0] - p, Q[A][1] - T});
    }
    std::reverse(G.begin(), G.end());
    o.beginPath();
    int idx = 0;
    for (const auto& X : J) { if (idx++) o.lineTo(X[0], X[1]); else o.moveTo(X[0], X[1]); }
    for (const auto& X : G) o.lineTo(X[0], X[1]);
    o.closePath(); o.fill();
    for (int i = 0; i < 2; i++) {
        int X = i == 0 ? 0 : F - 1;
        o.beginPath();
        o.arc(Q[X][0], Q[X][1], width(i == 0 ? 0.0 : 1.0) / 2.0, 0, TAU);
        o.fill();
    }
}

// Letter glyphs for the MEOW word
inline const std::vector<Glyph>& glyphs() {
    static std::vector<Glyph> g;
    if (g.empty()) {
        using Path = std::vector<std::pair<double,double>>;
        auto add = [&](char ch, double w, std::vector<Path> st) {
            Glyph gl; gl.ch = ch; gl.w = w; gl.strokes = std::move(st); g.push_back(std::move(gl));
        };
        add('M', 10.6, { Path{{0.2,10.3},{0.9,0.1},{4.7,6.6},{8.5,-0.3},{9.5,10}} });
        add('E', 6.6, { Path{{6.3,0.2},{0.5,0},{0,9.8},{6.6,10.1}}, Path{{-0.3,5.1},{5.3,4.6}} });
        add('O', 9.4, { Path{{5.4,-0.2},{1.5,0.9},{-0.1,5.2},{1.8,9.4},{5.2,10.1},{8.8,8},{9.3,4},{7.3,0.6},{4,0.1}} });
        add('W', 12.0, { Path{{0,-0.2},{2.8,10.1},{6,2.6},{8.9,9.8},{12.1,-0.6}} });
        add('!', 1.2, { Path{{0.9,-0.9},{0.4,6.3}}, Path{{0.1,9.7},{0.4,10}} });
        add('F', 6.4, { Path{{6.4,0},{0.4,0.2},{0.1,10.3}}, Path{{-0.2,5.2},{5,4.7}} });
        add('A', 8.6, { Path{{-0.2,10.2},{4.4,-0.3},{8.7,9.9}}, Path{{1.9,6.7},{6.9,6.3}} });
        add('R', 7.0, { Path{{0.3,10.3},{0.2,0.1}}, Path{{-0.3,0.3},{4.4,-0.2},{6.4,2.4},{4.2,5.1},{0.4,5.5}}, Path{{2.9,5.4},{7.1,10.2}} });
        add('S', 7.0, { Path{{6.9,1.6},{5.4,0.1},{2.6,-0.1},{0.5,1.7},{1.1,3.9},{3.6,5.0},{6.1,6.3},{6.6,8.3},{4.7,10.0},{2.0,10.0},{-0.2,8.3}} });
        add('Q', 10.2, { Path{{5.4,-0.2},{2.3,0.4},{0.3,2.8},{0.0,6.0},{1.5,9.0},{4.4,10.2},{7.4,9.0},{9.1,6.2},{9.0,3.0},{7.1,0.6},{4.2,-0.1}},
                         Path{{5.4,6.9},{9.8,10.9}} });
        add('U', 8.4, { Path{{0.1,-0.2},{0.0,4.2},{0.5,7.6},{1.9,9.6},{4.1,10.2},{6.3,9.6},{7.8,7.5},{8.2,4.0},{8.3,-0.4}} });
        add('K', 7.4, { Path{{0.4,-0.3},{0.2,10.2}}, Path{{7.0,-0.2},{0.6,5.6}}, Path{{2.5,4.2},{7.6,10.2}} });
        add('T', 8.0, { Path{{-0.2,0.2},{8.2,-0.1}}, Path{{4.2,-0.3},{4.0,10.3}} });
        add('H', 8.2, { Path{{0.3,10.3},{0.2,-0.2}}, Path{{8.1,10.2},{8.0,-0.3}}, Path{{0.3,5.1},{8.1,4.7}} });
        add('P', 7.0, { Path{{0.4,10.4},{0.2,0.2}}, Path{{0.1,0.1},{4.4,-0.2},{6.5,1.6},{6.6,4.0},{4.4,5.8},{0.4,5.6}} });
    }
    return g;
}
inline const Glyph& glyphFor(char ch) {
    for (const auto& g : glyphs()) if (g.ch == ch) return g;
    return glyphs()[0];
}
// Hamster/rabbit modules override default letters only when absent; the shared
// A differs (dog 8.6 vs hamster 8.8).
inline const Glyph& glyphForWord(char ch, const std::string& word) {
    if (ch == 'A' && word.find("SQUEAK") != std::string::npos) {
        static const Glyph hamA = [] {
            Glyph gl; gl.ch = 'A'; gl.w = 8.8;
            gl.strokes = { {{-0.2,10.2},{4.3,-0.4},{8.9,10.0}}, {{1.7,6.8},{7.2,6.5}} };
            return gl;
        }();
        return hamA;
    }
    return glyphFor(ch);
}
inline double Rq(double o) {
    double Q = std::sin(o * 127.1 + 3.7) * 43758.5453;
    return (Q - std::floor(Q)) * 2 - 1;
}
inline const std::pair<double,double> pV[5] = {{-7,0.7},{4,-0.8},{-3,0.5},{6,-0.3},{9,-0.9}};

inline void drawMeow(RigEngine& E, DrawSink& o, const Skeleton& A, const Pose::Fx& G, double alpha) {
    double loud = clamp(G.loud, 0, 1);
    double Xm = clamp(G.meow, 0, 1);
    std::string word = E.spec.word;
    if (loud > 0.5) word += "!";
    const double e = 3.1;
    const double boil = G.boil * 31;
    const double c = lerp(0.72, 1.0, loud) * lerp(0.35, 1.0, Xm);
    double h = -e;
    for (char ch : word) h += glyphForWord(ch, word).w + e;
    double p = (h / 2 + 10.5) * c;
    double T = 13.6 * c;
    Proj R = project(A.head);
    double iA = clamp((A.hz.x / E.spec.headScale) * 1.5, -1, 1);
    double W = R.x + iA * 24;
    double b = R.y - 53.5 - 4 * loud - E.spec.bubble;
    const uint32_t ink = 0xFF000000u | E.spec.colors.ink;
    const uint32_t sticker = 0xFF000000u | E.spec.colors.sticker;
    auto qA = [&](double D, double u, double k, double f, double v, double BA, double uA) -> std::array<double,2> {
        double AA = std::cos(v), N = std::sin(v);
        double O = 1 + uA * (std::sin(2*v + BA)*0.5 + std::sin(3*v + BA*1.7)*0.35 + std::sin(5*v + BA*2.3)*0.18);
        double H = k > 9*c ? 0.86 : 1.0;
        return { D + jsSign(AA) * std::pow(std::fabs(AA), H) * k * O,
                 u + jsSign(N) * std::pow(std::fabs(N), H) * f * O };
    };
    auto bubble = [&](double D, double u, double k, double f, double v, double BA, double uA, double AA) {
        auto N = [&](double MA) { return qA(D, u, k, f, MA, v, BA); };
        int O = k > 9*c ? 64 : 24;
        const double H = -2.2;
        o.setFill(0xFFFFFFFF);
        o.beginPath();
        for (int MA = 0; MA < O; MA++) {
            auto x = N(H + (MA / (double)O) * TAU);
            if (MA) o.lineTo(x[0], x[1]); else o.moveTo(x[0], x[1]);
        }
        o.closePath(); o.fill();
        if (k < 9*c) {
            o.setStroke(0xFFFFFFFF);
            o.st.lw = AA + 3 * c;
            o.stroke();
        }
        std::vector<std::array<double,2>> aA;
        for (int MA = 0; MA <= O; MA++) {
            double x = MA / (double)O;
            double gA = H + x * (TAU + uA);
            auto TA = N(gA);
            double NA = 1 + BA * 1.5 * (ss(x, 0.8, 1) - ss(1 - x, 0.86, 1) * 0.5);
            aA.push_back({D + (TA[0] - D) * NA, u + (TA[1] - u) * NA});
        }
        o.setFill(ink);
        drawInkLine(o, aA, [&](double MA) {
            return AA * (0.8 + 0.3 * std::sin(MA*9 + v) * std::sin(MA*4 + 1)) * (0.45 + 0.55 * ss(std::min(MA, 1 - MA), 0, 0.09));
        });
    };
    o.st.alpha = alpha * ss(Xm, 0.05, 0.4);
    o.st.join = 1; o.st.cap = 1;
    const double I = R.x + iA * 5;
    const double En = W + clamp((I - W) * 0.55, -p * 0.62, p * 0.62);
    const double S = T * std::sqrt(std::max(0.0, 1 - std::pow((En - W) / p, 2))) + 1.2 * c;
    const double U = clamp(I - En, -8.0, 8.0) * c;
    bubble(En + U * 0.35, b + S + 4.6*c, 3.9*c, 3*c, 1.3 + boil, 0.1, 0.4, 1.7*c);
    bubble(En + U, b + S + 11.2*c, 2.2*c, 1.8*c, 4.1 + boil, 0.1, 0.4, 1.4*c);
    bubble(W, b, p, T, 0.6 + boil * 0.4, 0.045, 0.3, 3*c);
    o.setStroke(ink);
    double m = W - (h / 2) * c;
    for (size_t u = 0; u < word.size(); u++) {
        const Glyph& gl = glyphForWord(word[u], word);
        double k = gl.w;
        auto v = pV[u % 5];
        double BA = ((v.first + 1.6 * Rq((double)u + boil)) * PI) / 180.0;
        double uA = std::cos(BA), AA = std::sin(BA);
        for (size_t O = 0; O < gl.strokes.size(); O++) {
            const auto& st = gl.strokes[O];
            std::vector<std::array<double,2>> H;
            for (size_t x = 0; x < st.size(); x++) {
                double gA = u * 40 + O * 9 + x + boil;
                double TA = (st[x].first - k / 2 + Rq(gA) * 0.32) * c;
                double NA = (st[x].second - 5 + Rq(gA + 0.5) * 0.32) * c;
                H.push_back({ m + (k/2)*c + TA*uA - NA*AA, b + v.second*c + TA*AA + NA*uA });
            }
            o.st.lw = (2.45 + 0.35 * Rq(u * 3 + O)) * c;
            o.beginPath();
            o.moveTo(H[0][0], H[0][1]);
            for (size_t aA = 1; aA < H.size(); aA++) {
                auto MA = H[aA - 1];
                auto x = H[aA];
                if (gl.ch == 'O') {
                    if (aA + 1 < H.size()) {
                        auto gA = H[aA + 1];
                        o.quadraticCurveTo(x[0], x[1], (x[0] + gA[0]) / 2, (x[1] + gA[1]) / 2);
                    } else o.lineTo(x[0], x[1]);
                } else {
                    double gA = 0.045 * Rq(u * 7 + O * 3 + aA);
                    o.quadraticCurveTo((MA[0] + x[0])/2 - (x[1] - MA[1]) * gA,
                                       (MA[1] + x[1])/2 + (x[0] - MA[0]) * gA, x[0], x[1]);
                }
            }
            o.stroke();
        }
        m += (k + e) * c;
    }
}

inline void drawFx(RigEngine& E, DrawSink& o, const Pose& P, bool frontLayer, double scale) {
    const Pose::Fx& G = P.fx;
    bool any = G.zzz > 0.01 || G.hearts > 0.01 || G.stars > 0.01 || G.impactL > 0.01 ||
               G.impactR > 0.01 || G.purr > 0.01 || G.meow > 0.01;
    if (!any) return;
    bool a = frontLayer, c = !frontLayer;
    const Skeleton& A = E.sk;
    double e = normPhase(G.phase);
    Proj h = project(A.head);
    double p = o.st.alpha;
    const uint32_t ink = 0xFF000000u | E.spec.colors.ink;
    const uint32_t sticker = 0xFF000000u | E.spec.colors.sticker;
    const uint32_t amber = 0xFF000000u | 0xEAB73C;
    const uint32_t grey = 0xFF000000u | 0x8D8D8D;
    o.save();
    if (G.stars > 0.01) {
        double qA = 24 * (0.7 + 0.3 * G.stars);
        double i = A.head.y + 40;
        struct Star { Vec3 pos; Proj q; int idx; };
        std::vector<Star> I;
        for (int En = 0; En < 5; En++) {
            double S = (En / 5.0 + e) * TAU;
            Vec3 pos = {A.head.x + std::cos(S)*qA, i + 1.5*std::sin(S*2), A.head.z + std::sin(S)*qA};
            I.push_back({pos, project(pos), En});
        }
        std::stable_sort(I.begin(), I.end(), [](const Star& x, const Star& y) { return x.pos.z < y.pos.z; });
        for (const auto& st : I) {
            if (st.pos.z < A.head.z ? !c : !a) continue;
            Proj U = st.q;
            double m = 4.1 * (0.85 + (0.15 * (st.pos.z - A.head.z)) / qA) * lerp(0.4, 1.0, G.stars);
            o.st.alpha = p * clamp(G.stars * 1.5, 0, 1);
            drawAV(o, [&]() {
                o.beginPath();
                for (int D = 0; D < 10; D++) {
                    double u = -PI/2 + (D * PI) / 5;
                    double k = (D & 1) ? m * 0.52 : m;
                    if (D) o.lineTo(U.x + std::cos(u)*k, U.y + std::sin(u)*k);
                    else o.moveTo(U.x + std::cos(u)*k, U.y + std::sin(u)*k);
                }
                o.closePath();
            }, true, amber, false, 0, 0, sticker);
        }
    }
    if (a && G.zzz > 0.01) {
        for (int b = 0; b < 3; b++) {
            double qA = normPhase(e + b / 3.0);
            double i = ss(qA, 0, 0.18) * (1 - ss(qA, 0.72, 1)) * G.zzz;
            if (i < 0.02) continue;
            double I = lerp(2.4, 5.4, qA);
            double En = h.x + 17 + qA * 17 + std::sin(qA * 7) * 2.2;
            double S = h.y - 20 - qA * 30;
            double U = -0.14 + 0.1 * std::sin(qA * 6);
            o.st.alpha = p * i;
            o.save(); o.translate(En, S); o.rotate(U);
            double lw = lerp(1.5, 2.2, qA);
            drawAV(o, [&]() {
                o.beginPath();
                o.moveTo(-I*0.8, -I); o.lineTo(I*0.8, -I); o.lineTo(-I*0.8, I); o.lineTo(I*0.8, I);
            }, false, 0, true, 0xFF3A3A3A, lw, sticker);
            o.restore();
        }
    }
    if (a && G.hearts > 0.01) {
        for (int b = 0; b < 3; b++) {
            double qA = normPhase(e + b / 3.0);
            double i = ss(qA, 0, 0.15) * (1 - ss(qA, 0.7, 1)) * G.hearts;
            if (i < 0.02) continue;
            double I = b == 1 ? -1 : 1;
            double En = lerp(2.6, 4.8, ss(qA, 0, 0.5));
            double S = h.x + I * (22 + 9*qA + 2.5*std::sin(qA*9 + b));
            double U = h.y - 14 - qA * 32;
            o.st.alpha = p * i;
            o.save(); o.translate(S, U); o.rotate(0.16 * std::sin(qA*8 + b)); o.scale(En, En);
            auto path = [&]() {
                o.beginPath();
                o.moveTo(0, 1);
                o.bezierCurveTo(-1.5, -0.05, -1.15, -1.15, -0.5, -1.05);
                o.bezierCurveTo(-0.2, -1, 0, -0.75, 0, -0.5);
                o.bezierCurveTo(0, -0.75, 0.2, -1, 0.5, -1.05);
                o.bezierCurveTo(1.15, -1.15, 1.5, -0.05, 0, 1);
                o.closePath();
            };
            o.st.join = 1; o.st.cap = 1;
            o.setStroke(sticker); o.st.lw = 2.6 / En;
            path(); o.stroke();
            o.setFill(amber); path(); o.fill();
            o.restore();
        }
    }
    if (a && G.meow > 0.01) drawMeow(E, o, A, G, p);
    if (c && G.purr > 0.01) {
        Proj b = project(mix3(A.chest, A.head, 0.15));
        double qAa = A.pelvis.x, ii = A.chest.x;
        double I = std::min({qAa - 17, ii - 18, h.x - 24});
        double En = std::max({qAa + 17, ii + 18, h.x + 24});
        o.st.cap = 1;
        for (double S : {-1.0, 1.0}) {
            for (int U = 0; U < 3; U++) {
                double m = std::fmod(e * 2 + U / 3.0, 1.0);
                double D = 29 + m * 11;
                double u = ss(m, 0, 0.25) * (1 - ss(m, 0.55, 1)) * G.purr;
                if (u < 0.02) continue;
                o.st.alpha = p * u;
                o.setStroke(grey);
                o.st.lw = 1.5;
                const double k = 0.3;
                o.beginPath();
                o.arc(S > 0 ? En - 24 : I + 24, b.y, D, S > 0 ? -k : PI - k, S > 0 ? k : PI + k);
                o.stroke();
            }
        }
    }
    {
        Vec3 T = A.F.dir({0, 0, 1});
        double R = G.impactL, iA = G.impactR;
        bool W = R > 0.01 && iA > 0.01;
        bool layerOk = T.z > 0.1 ? a : c;
        if (layerOk) {
            struct Imp { double b; Vec3 pos; };
            std::vector<Imp> list;
            if (W) list.push_back({std::max(R, iA), mix3(A.legFL.foot, A.legFR.foot, 0.5)});
            else { list.push_back({R, A.legFL.foot}); list.push_back({iA, A.legFR.foot}); }
            for (const auto& imp : list) {
                if (imp.b < 0.01) continue;
                Vec3 i = imp.pos;
                double I = P.root.y;
                double En = (W ? 17 : 11) + (1 - imp.b) * 7;
                double S = (3 + 5 * imp.b) * (W ? 1.15 : 1.0);
                double U = std::atan2(T.x, T.z);
                o.st.alpha = p * clamp(imp.b * 1.8, 0, 1);
                o.st.cap = 1;
                for (int m = 0; m < 2; m++) {
                    o.beginPath();
                    for (int D = -2; D <= 2; D++) {
                        double u = U + D * 0.62;
                        double k = (D & 1) ? 0.6 : 1.0;
                        double f = std::sin(u), v = std::cos(u);
                        o.moveTo(i.x + f * En, (i.z + v * En) * SE - I * CE);
                        o.lineTo(i.x + f * (En + S * k), (i.z + v * (En + S * k)) * SE - I * CE);
                    }
                    o.setStroke(m ? 0xFF2B2B2B : sticker);
                    o.st.lw = m ? 2.0 : 4.4;
                    o.stroke();
                }
            }
        }
    }
    o.restore();
}

inline void RigEngine::draw(DrawSink& ctx, Pose Q, double scale) {
    if (hooks) hooks->pose(Q, spec);
    double G = scale;
    bool X = G > 3;
    int A = X ? 1 : 2;
    sk = solveSkeleton(Q, spec, hooks);
    YA(sk, Q, false);
    ctx.save();
    double dx = 0, dy = 0, J = 1.0;
    (void)dx; (void)dy; (void)J;
    prepShadow(Q);
    drawShadow(ctx);
    drawFx(*this, ctx, Q, false, G);
    if (X) YA(sk, Q, true);
    vq(A);
    Aq(G, A, Q, sk);
    // outline sticker
    ctx.setFill(0xFF000000u | spec.colors.sticker);
    {
        std::vector<Poly> polys;
        zq(xA, spec.outline, 6, polys);
        Nq(ctx, polys);
    }
    ctx.fill();
    // fur
    ctx.setFill(0xFF000000u | spec.colors.fur);
    {
        std::vector<Poly> polys;
        zq(xA, 0, 1, polys);
        Nq(ctx, polys);
    }
    ctx.fill();
    if (hooks) {
        // JS Eq.paint is clipped to the base fur silhouette (same path as the fill above).
        ctx.save();
        ctx.clip();
        hooks->paint(*this, ctx, Q, X);
        ctx.restore();
    }
    if (spec.colors.hasStripe) {
        // JS nV() runs inside save()/clip() against the base fur silhouette.
        ctx.save();
        {
            std::vector<Poly> polys;
            zq(xA, 0, 1, polys);
            Nq(ctx, polys);
        }
        ctx.clip();
        drawStripes(*this, ctx, Q, X);
        ctx.restore();
    }
    drawFace(*this, ctx, Q, G, X);
    dq(ctx, G);
    drawFx(*this, ctx, Q, true, G);
    ctx.restore();
}

} // namespace cc
