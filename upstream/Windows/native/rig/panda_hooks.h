// Panda ("熊喵喵") and maodie ("耄耋") family: raster coat painter + decal face + ears/lumps.
#pragma once
#include "rig_engine.h"
#include "rig_draw.h"
#include <vector>
#include <array>
#include <cmath>

namespace cc {

struct PandaHooks final : AnimalHooks {
    bool panda;
    explicit PandaHooks(bool p) : panda(p) {}
    const char* family() const override { return panda ? "panda" : "maodie"; }
    uint32_t supports() const override { return panda ? (HK_FACE|HK_EARS|HK_SKULL|HK_PAINT) : (HK_FACE|HK_EARS|HK_PAINT); }

    static constexpr uint32_t ink = 0xFF202127, milk = 0xFFFFFCF6, ginger = 0xFFF2B463, cream = 0xFFFFF1D8;
    static constexpr uint32_t stem = 0xFF51802C, peel = 0xFF255F39, edge = 0xFFD4E97C, melon = 0xFF92BC49;
    static constexpr uint32_t silver = 0xFF918C96, fog = 0xFFE0DEE3;

    bool ears(int side, const Pose::Ear& e, bool, const AnimalSpec&, std::vector<HookEar>& out) const override {
        out.clear();
        if (panda) {
            out.push_back({side * (23 + 2 * e.splay), 18.2, -6 + 5 * e.pitch, 0.0, 0.0, 9.5, 10.3, 8.0});
            out.push_back({(double)side * 17, 13.0, -4.0, 0.0, 0.0, 6.0, 6.0, 6.0});
        } else {
            double fold = e.fold;
            out.push_back({side * (24 - 3 * fold), 11 - 5 * fold, -9, 0.0, -side * .8, 5.0, 4.0, 5.0});
            out.push_back({(double)side * 18, 10.0, -5.0, 0.0, 0.0, 7.0, 5.0, 6.0});
        }
        return true;
    }
    bool skull(const Pose&, const AnimalSpec&, std::vector<std::vector<HookSkullLump>>& out) const override {
        if (!panda) return false;
        out = {{ {0, 25, 0, 2.1, 3, 2.1}, {1.8, 29, 0, 2.0, 3.0, 2.0}, {4.4, 31, 0, 2.6, 1.55, 1.75} }};
        return true;
    }

    bool paint(RigEngine& E, DrawSink& o, const Pose&, bool) const override {
        constexpr int S = 4, W = 220 * S, H = 210 * S, X = 110 * S, Y = 135 * S;
        static thread_local std::vector<float> depths, depthsInit;
        static thread_local std::vector<uint8_t> parts;
        static thread_local std::vector<uint32_t> pixels, outPix;
        if ((int)depths.size() != W * H) { depths.resize(W * H); parts.resize(W * H); pixels.resize(W * H); outPix.resize(W * H); }
        std::fill(depths.begin(), depths.end(), -1e6f);
        std::fill(parts.begin(), parts.end(), (uint8_t)0);
        std::fill(pixels.begin(), pixels.end(), 0u);
        int x0 = W, y0 = H, x1 = 0, y1 = 0;
        for (int J = 0; J < E.Z; J++) {
            double cx = E.kA_[J], cy = E.PA_[J], depth = E.Uq_[J];
            double xx = E.Bq_[J], yy = E.xq_[J], a = E.lV_[J], b = E.RV_[J], c = E.eV_[J];
            double dx = E.MV_[J], dy = E.M_[J], dd = E.min_[J];
            int part = E.partOf[J];
            double rx = std::sqrt(std::max(0.0, xx)), ry = std::sqrt(std::max(0.0, yy));
            int left = std::max(0, (int)std::floor(X + S * (cx - rx - 1)));
            int right = std::min(W, (int)std::ceil(X + S * (cx + rx + 1)));
            int top = std::max(0, (int)std::floor(Y + S * (cy - ry - 1)));
            int bottom = std::min(H, (int)std::ceil(Y + S * (cy + ry + 1)));
            if (left >= right || top >= bottom) continue;
            x0 = std::min(x0, left); x1 = std::max(x1, right); y0 = std::min(y0, top); y1 = std::max(y1, bottom);
            for (int j = top; j < bottom; j++) {
                double v = (j + .5 - Y) / S - cy, D = depth + dy * v, k = 1 - c * v * v, l = 2 * b * v;
                for (int i = left; i < right; i++) {
                    double u = (i + .5 - X) / S - cx, m = k - u * (u * a + l);
                    if (m < 0) continue;
                    double z = D + dx * u + std::sqrt(m * dd);
                    int idx = j * W + i;
                    if (z > depths[idx]) { depths[idx] = (float)z; parts[idx] = (uint8_t)part; }
                }
            }
        }
        const Skeleton& sk = E.sk;
        Vec3 hx = sk.hx, hy = sk.hy, hz = sk.hz;
        double det = dot(hx, cross(hy, hz));
        auto inv = [&](Vec3 a, Vec3 b) {
            Vec3 v = cross(a, b);
            return std::array<double,3>{v.x / det, (v.z * SE - v.y * CE) / det, (v.z * CE + v.y * SE) / det};
        };
        auto ax = inv(hy, hz), ay = inv(hz, hx), az = inv(hx, hy);
        Proj head = project(sk.head);
        Vec3 spine = norm3(sk.chest - sk.pelvis, {0, 0, 1});
        Proj shoulder = project(qbez(sk.pelvis, sk.mid, sk.chest, .65));
        Proj base[5], up[5];
        const LegNode* legs[4] = {&sk.legFL, &sk.legFR, &sk.legBL, &sk.legBR};
        for (int k = 0; k < 4; k++) {
            base[k + 1] = project(legs[k]->paw);
            up[k + 1] = project(norm3(legs[k]->knee - legs[k]->paw, {0, -1, 0}));
        }
        Proj fore = project(spine), back = project(sk.back);
        for (int j = y0; j < y1; j++) for (int i = x0; i < x1; i++) {
            int n = j * W + i;
            float d = depths[n];
            int pt = parts[n];
            if (d < -1e5f) { pixels[n] = 0; continue; }
            double u = (i + .5 - X) / S, v = (j + .5 - Y) / S;
            uint32_t color = panda ? milk : ginger;
            if (pt == 6) {
                double a = u - head.x, b = v - head.y, c = d - head.depth;
                double Hx = std::fabs(ax[0] * a + ax[1] * b + ax[2] * c);
                double Hy = ay[0] * a + ay[1] * b + ay[2] * c;
                double Hz = az[0] * a + az[1] * b + az[2] * c;
                if (panda) {
                    double brim = Hy - (2.6 + .39 * Hz - .005 * Hx * Hx);
                    double phi = std::atan2(Hx, Hz);
                    double wave = std::cos(12 * phi + .23 * std::sin(Hy * 1.8) + .24 * std::sin(Hy * .69));
                    if (brim > 0) color = Hy > 25.4 ? stem : brim < .9 ? peel : brim < 2.7 ? edge : wave > .24 ? peel : melon;
                    else if (Hz > 6) {
                        if ((Hy > 2 && Hx < 1.5 + .18 * Hy) || (Hy > 5 && std::fabs(Hx - 4.5 - .18 * Hy) < 1.5)) color = silver;
                        else if (Hy > 0 || (Hy > -8 && Hx > 16)) color = fog;
                    }
                } else {
                    if (Hz > 0 && (Hy < -8 - .025 * Hx * Hx || std::pow((Hx - 7) / 8.9, 2) + std::pow((Hy + 5) / 6.4, 2) < 1)) color = cream;
                    if (Hz > 12 && std::pow((Hx - 7.4) / 3.35, 2) + std::pow((Hy + 3.7) / 2.4, 2) < 1) color = ginger;
                }
            } else if (pt >= 7) color = panda ? ink : ginger;
            else if (pt == 0) {
                double a = u - shoulder.x, b = v - shoulder.y, c = d - shoulder.depth;
                double f = a * fore.x + b * fore.y + c * fore.depth;
                double h = a * back.x + b * back.y + c * back.depth;
                if (panda ? f > 2 : h < -13 + std::min(12.0, std::max(0.0, f - 1) * .76)) color = panda ? ink : cream;
            } else if (pt == 5) color = panda ? ink : ginger;
            else if (panda) color = ink;
            else if (pt >= 1 && pt <= 4) {
                const Proj& bs = base[pt]; const Proj& uu = up[pt];
                if ((u - bs.x) * uu.x + (v - bs.y) * uu.y + (d - bs.depth) * uu.depth < 1.9) color = cream;
            }
            pixels[n] = color;
        }
        for (int step = 1; step <= 6; step++) {
            for (int j = y0 + 1; j < y1 - 1; j++) for (int i = x0 + 1; i < x1 - 1; i++) {
                int n = j * W + i;
                if (pixels[n]) continue;
                float threshold = (float)(-1000 - step);
                int k = depths[n - W] > threshold ? n - W : depths[n + W] > threshold ? n + W :
                        depths[n - 1] > threshold ? n - 1 : depths[n + 1] > threshold ? n + 1 : -1;
                if (k >= 0) { pixels[n] = pixels[k]; depths[n] = threshold; }
            }
        }
        // RGBA pixel order in `pixels` is already 0xAARRGGBB, matching drawImageRGBA.
                // The engine already clips hooks->paint to the base fur silhouette; an inner clip would
        // intersect the same antialiased mask a second time and darken/thin its edge coverage.
        o.drawImageRGBA(pixels, W, H, -110, -135, 220, 210);
        return true;
    }

    bool face(RigEngine& E, DrawSink& o, const Pose& P, double, bool) const override {
        const double alpha = o.st.alpha;
        o.st.cap = 1; o.st.join = 1;
        o.st.alpha = alpha;
        double reaction = P.reaction;
        uint32_t outline = panda ? 0xFF251F29u : 0xFF542418u;
        auto loop = [&](auto fn, int n = 36) {
            std::vector<std::array<double,2>> pts;
            for (int i = 0; i < n; i++) { double a = TAU * i / n; pts.push_back(fn(a)); }
            return pts;
        };
        auto fill = [&](const FaceSampler& at, const std::vector<std::array<double,2>>& pts, uint32_t color) {
            fillMapped(o, E, at, pts, color);
        };
        auto line = [&](const FaceSampler& at, const std::vector<std::array<double,2>>& pts, uint32_t color, double w) {
            std::vector<Surfel> ss;
            for (const auto& p : pts) ss.push_back(at(p[0], p[1]));
            o.setStroke(color); o.st.alpha = alpha;
            drawDecalStroke(E, o, ss, false, w, .75);
        };
        auto oval = [&](const FaceSampler& at, double x, double y, double w, double h, uint32_t color) {
            fill(at, loop([&](double t) { return std::array<double,2>{x + w * std::cos(t), y + h * std::sin(t)}; }), color);
        };
        for (double side : {-1.0, 1.0}) {
            FaceSampler eye = makeSampler(E, side * (panda ? .48 : .51), panda ? .045 : .14, .65);
            double op = clamp(P.eyes.open, 0, 1);
            double width = panda ? 7.7 + reaction : 6.4;
            double slope = panda ? .13 : .26;
            double height = op * (panda ? 6.8 + reaction : 5.25 - 3.5 * reaction);
            if (P.eyes.dizzy > .5) {
                std::vector<std::array<double,2>> pts;
                for (int i = 0; i < 30; i++) {
                    double a = i * .45 + P.eyes.phase;
                    pts.push_back({side * std::cos(a) * i * .23, std::sin(a) * i * .23});
                }
                line(eye, pts, outline, 2.3);
            } else if (op < .18 || P.eyes.happy > .5) {
                line(eye, {{-6, -.3}, {-3, 1}, {0, 1.5}, {3, 1}, {6, -.3}}, outline, 2);
            } else {
                auto almond = [&](double w, double h) {
                    return loop([&](double t) {
                        double u = std::cos(t), v = std::sin(t);
                        return std::array<double,2>{side * w * u, height * v * h * (1 - .34 * u * u) + slope * u * w};
                    });
                };
                fill(eye, almond(width + 1.25, 1.13), outline);
                fill(eye, almond(width, 1), panda ? 0xFFA0ADB0u : 0xFFE6B258u);
                fill(eye, almond(width * .82, .98), panda ? 0xFF10101Au : 0xFF291815u);
                if (height > 3) oval(eye, -1.65, height * .44, 1.35, 1.35, 0xFFFFFEFEu);
                if (panda) oval(eye, 2.6, -height * .43, .78, .76, 0xFFB9C7DAu);
            }
            FaceSampler cheek = makeSampler(E, side * .62, -.215, .8);
            for (double k : {-1.0, 1.0}) {
                line(cheek, {{side * (-2), k * 1.8}, {side * 2, k * 2}, {side * 7, k * 2.5 + 1.1}},
                     panda ? 0xFF9D9698u : 0xFFCA7B3Du, 1.35);
            }
        }
        FaceSampler at = makeSampler(E, 0, panda ? -.24 : -.105, .8);
        if (reaction > .04) {
            FaceSampler jaw = makeSampler(E, 0, panda ? -.46 : -.415, .9);
            double wide = (panda ? 7 : 14.8) * std::sqrt(reaction);
            double h = (panda ? 5.2 : 10.8) * reaction;
            double gap = panda ? -1 : 3.6 - 6.6 * reaction;
            auto mouth = loop([&](double t) {
                double u = std::cos(t), v = std::sin(t);
                return std::array<double,2>{wide * u * (1 + .23 * v), gap + h * (v * (v > 0 ? .78 : 1) - .12 * u * u)};
            });
            fill(jaw, mouth, panda ? 0xFF442129u : 0xFF491320u);
            if (reaction > .3) {
                oval(jaw, 0, gap - h * .59, wide * .57, h * .34, 0xFFF18693u);
                if (!panda) for (double sign : {-1.0, 1.0}) {
                    double x = sign * wide;
                    fill(jaw, {{x * .76, gap + h * .56}, {x * .36, gap + h * .70}, {x * .51, gap - h * .17}}, 0xFFFFFFF7u);
                    fill(jaw, {{x * .52, gap - h * .75}, {x * .35, gap - h * .87}, {x * .42, gap - h * .45}}, 0xFFFFF6DFu);
                }
            }
        } else {
            for (double s : {-1.0, 1.0}) line(at, {{0, -1}, {0, -3}, {s * 2, -4}, {s * 5, -4.6}}, outline, 1.35);
        }
        std::vector<std::array<double,2>> nose = {{-4.7, 1.5}, {-3.4, 2.6}, {3.4, 2.6}, {4.7, 1.5}, {1, -2.45}, {0, -2.8}, {-1, -2.45}};
        fill(at, nose, outline);
        std::vector<std::array<double,2>> nose2;
        for (auto& p : nose) nose2.push_back({p[0] * .7, p[1] * .62 + .18});
        fill(at, nose2, panda ? 0xFFDD9596u : 0xFFFB9185u);
        o.st.alpha = alpha;
        return true;
    }
};

inline const PandaHooks& pandaHooks() { static PandaHooks h(true); return h; }
inline const PandaHooks& maodieHooks() { static PandaHooks h(false); return h; }

} // namespace cc



