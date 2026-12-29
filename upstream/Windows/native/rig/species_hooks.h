// Coat-paint adapter families for the calico and golden-shaded cats.
#pragma once
#include "rig_engine.h"
#include "rig_draw.h"
#include <vector>
#include <cmath>
#include <cstdio>
#include <cstdlib>

namespace cc {

struct CalicoHooks final : AnimalHooks {
    const char* family() const override { return "calico"; }
    uint32_t supports() const override { return HK_PAINT; }

    static double irregular(double x, double y, double z, double seed) {
        return .11 * std::sin(5*x + 3*y - 2*z + seed) + .065 * std::sin(9*y + 4*z - 3*x + seed*1.9) +
               .045 * std::cos(13*z + 6*x - 2*y + seed);
    }
    static double lobe(double x, double y, double z, double cx, double cy, double cz, double rx, double ry, double rz, double seed) {
        return 1 - std::pow((x-cx)/rx, 2) - std::pow((y-cy)/ry, 2) - std::pow((z-cz)/rz, 2) + irregular(x, y, z, seed);
    }
    static int headCoat(double x, double y, double z) {
        if (y > 1.06) return x > .05 + .10 * std::sin(y * 3.5) ? 1 : 2;
        if (y < -.42) return 0;
        double ginger = std::max(lobe(x,y,z,.68,.64,.18,1.00,.89,1.46,1), lobe(x,y,z,.91,.15,.54,.64,.53,.78,4));
        double dark = std::max(lobe(x,y,z,-.74,.69,-.10,.76,.88,1.37,6), lobe(x,y,z,-.89,.36,.61,.56,.60,.72,3));
        double blaze = .12 + .11 * std::sin((y + .3) * 2.7) + .06 * std::sin(z * 5);
        if (z > .32 && std::fabs(x - blaze) < .18 + .16 * clamp(1 - y) && y < .76) return 0;
        return ginger > 0 && ginger > dark ? 1 : dark > 0 ? 2 : 0;
    }
    static int bodyCoat(double x, double y, double z) {
        if (y < -.22) return 0;
        double ginger = std::max({lobe(x,y,z,.75,.55,.46,1.22,1.02,.83,2),
                                  lobe(x,y,z,-.65,.33,-.75,.56,.66,.56,7),
                                  lobe(x,y,z,.40,.91,-.91,.73,.68,.49,5)});
        double dark = std::max({lobe(x,y,z,-.68,.70,-.10,1.10,1.16,.94,3),
                                lobe(x,y,z,.85,.51,-.69,.65,.78,.58,4),
                                lobe(x,y,z,-.78,.36,.89,.65,.67,.51,6)});
        return ginger > 0 && ginger > dark ? 1 : dark > 0 ? 2 : 0;
    }

    bool paint(RigEngine& E, DrawSink& o, const Pose&, bool hi) const override {
        const Skeleton& sk = E.sk;
        auto proj = [](const Vec3& p) { return project(p); };
        Vec3 hd = sk.head, hx = sk.hx, hy = sk.hy, hz = sk.hz;
        double invX = 1.0 / dot(hx, hx), invY = 1.0 / dot(hy, hy), invZ = 1.0 / dot(hz, hz);
        const Vec3& skl = E.spec.skull;
        Vec3 right = norm3(sk.F.dir({1,0,0}), {1,0,0});
        Vec3 up = norm3(sk.F.dir({0,1,0}), {0,1,0});
        Vec3 forward = norm3(sk.chest - sk.pelvis, {0,0,1});
        Vec3 center = (sk.chest + sk.pelvis) * 0.5;
        struct TSeg { Vec3 p, d; double r, inv; };
        std::vector<TSeg> tail;
        for (int i = 0; i < 12; i++) {
            tail.push_back({sk.tail[i], sk.tail[i+1] - sk.tail[i], sk.tr(i), 0});
            tail.back().inv = 1.0 / std::max(.001, dot(tail.back().d, tail.back().d));
        }
        int nTail = (int)tail.size();
        auto color = [&](Vec3 p) {
            Vec3 h = p - hd;
            double x = dot(h, hx) * invX / skl.x, y = dot(h, hy) * invY / skl.y, z = dot(h, hz) * invZ / skl.z;
            if (x*x + y*y + z*z < 1.15 || (y > .72 && y < 2.65 && std::fabs(x) < 1.35 && std::fabs(z) < 1.05))
                return headCoat(x, y, z);
            for (int i = nTail - 1; i >= 1; i--) {
                const TSeg& s = tail[i];
                Vec3 v = p - s.p;
                double t = clamp(dot(v, s.d) * s.inv);
                Vec3 w = v - s.d * t;
                if (dot(w, w) > (s.r + .8) * (s.r + .8)) continue;
                double along = (i + t) / nTail;
                if (along > .85) return 2;
                return std::sin(along * 17 + 1.2 + w.x * .28 + w.y * .15 + w.z * .23) > -.18 ? 2 : 1;
            }
            Vec3 b = p - center;
            double bx = dot(b, right) / 16, by = dot(b, up) / 15, bz = dot(b, forward) / 24;
            if (std::fabs(bx) > 1.35 || std::fabs(bz) > 1.35) return 0;
            return bodyCoat(bx, by, bz);
        };
        std::vector<Vec3> centers = {sk.pelvis, sk.chest, sk.head, sk.earL.tip, sk.earR.tip};
        for (int i = 0; i <= 12; i++) centers.push_back(sk.tail[i]);
        for (const LegNode* l : {&sk.legFL, &sk.legFR, &sk.legBL, &sk.legBR}) centers.push_back(l->paw);
        double x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
        for (const Vec3& p : centers) {
            Proj v = proj(p);
            x0 = std::min(x0, v.x); x1 = std::max(x1, v.x); y0 = std::min(y0, v.y); y1 = std::max(y1, v.y);
        }
        x0 -= 22; y0 -= 20; x1 += 22; y1 += 20;
        double step = hi ? .65 : 1.05;
        int width = (int)std::ceil((x1 - x0) / step), height = (int)std::ceil((y1 - y0) / step);
        if (width <= 0 || height <= 0 || (size_t)width * height > 4000000) { o.restore(); return true; }
        std::vector<uint32_t> pixels((size_t)width * height, 0);
        std::vector<uint8_t> validity((size_t)width * height, 0);
        const uint32_t pig[3] = {0, 0xFFDD883D, 0xFF282523};
        for (int j = 0; j < height; j++) {
            double sy = y0 + (j + .5) * step;
            for (int i = 0; i < width; i++) {
                double sx = x0 + (i + .5) * step;
                double depth = E.hq(sx, sy, 0);
                if (depth <= -1e8) continue;
                validity[(size_t)j * width + i] = 1;
                int tone = color({sx, depth * SE - sy * CE, sy * SE + depth * CE});
                if (tone) pixels[(size_t)j * width + i] = pig[tone];
            }
        }
        for (int j = 1; j < height - 1; j++) for (int i = 1; i < width - 1; i++) {
            size_t at = (size_t)j * width + i;
            if (validity[at]) continue;
            int best = -1;
            const int d[8] = {-1, 1, -width, width, -width-1, -width+1, width-1, width+1};
            for (int k = 0; k < 8; k++) {
                long nb = (long)at + d[k];
                if (nb >= 0 && validity[nb] && pixels[nb] == 0xFF000000u + (pixels[nb] & 0xFFFFFF)) {
                    // validity && alpha byte == 255
                }
                if (nb >= 0 && validity[nb] && (pixels[nb] >> 24) == 255) { best = (int)nb; break; }
            }
            if (best >= 0) pixels[at] = pixels[best];
        }
        o.drawImageRGBA(pixels, width, height, x0, y0, width * step, height * step);
        return true;
    }
};

struct GoldenHooks final : AnimalHooks {
    const char* family() const override { return "golden_shaded"; }
    uint32_t supports() const override { return HK_PAINT; }

    static uint32_t withAlpha(uint32_t rgb, uint32_t a) { return (a << 24) | (rgb & 0xFFFFFFu); }
    void wash(DrawSink& o, Proj p, double radius, uint32_t rgb, double opacity) const {
        o.st.alpha = clamp(opacity);
        std::vector<DrawSink::GradStop> stops = {
            {0.0, withAlpha(rgb, 255)},
            {1.0, withAlpha(rgb, 0)}
        };
        o.fillRectRadial(p.x - radius, p.y - radius, radius * 2, radius * 2,
                         p.x, p.y, radius * .25, radius, stops);
    }
    bool paint(RigEngine& E, DrawSink& o, const Pose&, bool hi) const override {
        (void)hi;
        const AnimalSpec& sp = E.spec;
        const Skeleton& sk = E.sk;
        double alpha = o.st.alpha;
        uint32_t cback = sp.colors.back, cfur = sp.colors.fur, ccream = sp.colors.cream, ctip = sp.colors.tip;
        auto shade = [&](Vec3 point, double size, double radius, uint32_t col, double strength) {
            Proj p = project(point);
            double gap = p.depth + size - E.hq(p.x, p.y, 0);
            double visible = ss(gap, -6, 0);
            if (visible > 0) wash(o, p, radius, col, alpha * visible * strength);
        };
        Vec3 back = sk.back;
        Proj axis = project(back), mid = project(sk.spine);
        double length2 = axis.x * axis.x + axis.y * axis.y;
        if (length2 < .001) {
            o.st.fill = 0xFF000000u | (axis.depth > 0 ? cback : ccream);
            o.st.alpha = alpha;
            o.fillRect(-150, -150, 300, 300);
        } else {
            double start = (20 - 20 * axis.depth) / length2;
            double end = (-20 - 20 * axis.depth) / length2;
            o.st.alpha = alpha;
            o.fillRectLinear(-150, -150, 300, 300,
                             mid.x + axis.x * start, mid.y + axis.y * start,
                             mid.x + axis.x * end, mid.y + axis.y * end,
                             {{0, 0xFF000000u | cback}, {.52, 0xFF000000u | cfur}, {1, 0xFF000000u | ccream}});
        }
        shade(qbez(sk.pelvis, sk.mid, sk.chest, .8) + back * (-18), 5, 29, ccream, 1);
        for (const LegNode* l : {&sk.legFL, &sk.legFR, &sk.legBL, &sk.legBR}) shade(l->foot, 7, 15, ccream, .75);
        int endT = (int)std::lround(sp.tailN);
        shade(sk.tail[std::max(0, endT - 3)], 7, 19, cback, 1);
        shade(sk.tail[std::min(12, endT)], 6, 16, ctip, 1);
        double front = ss(project(sk.hz).depth, -.25, .5);
        shade(sk.head, 25, 37, cfur, 1);
        shade(sk.hp(0, -16, 16), 6, 24, ccream, front);
        o.st.alpha = alpha;
        for (double side : {-1.0, 0.0, 1.0}) {
            FaceSampler at = makeSampler(E, side * .51, .94);
            std::vector<std::array<double,2>> pts;
            for (int i = 0; i < 18; i++) {
                double a = i * TAU / 18;
                Surfel p = at(std::cos(a) * 1.9, std::sin(a) * (side != 0 ? 5.8 : 7.3));
                if (p.ok) pts.push_back({p.u, p.v});
            }
            if (pts.size() >= 3) {
                o.setFill(0x709F724Du);
                o.beginPath();
                for (size_t k = 0; k < pts.size(); k++) {
                    if (k) o.lineTo(pts[k][0], pts[k][1]); else o.moveTo(pts[k][0], pts[k][1]);
                }
                o.closePath(); o.fill();
            }
        }
        return true;
    }
};

inline const CalicoHooks& calicoHooks() { static CalicoHooks h; return h; }
inline const GoldenHooks& goldenHooks() { static GoldenHooks h; return h; }

} // namespace cc



