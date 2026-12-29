// Procedural C++ port of Resources/yarn.js's draw routine. The ball is a
// vector shape evaluated per frame, so the desktop package no longer ships 64
// baked PNG frames for it.
#pragma once
#include <array>
#include <cmath>
#include <vector>
#include "rig_engine.h"

namespace cc {

inline void drawYarn(DrawSink& ctx, int frame, int count = 32, bool flipped = false) {
    constexpr double ELEV = 22.0 * PI / 180.0;
    const double VA = std::sin(ELEV), Z = std::cos(ELEV);
    const double R = 17.0;
    const double cx = 0.0, cy = -R * Z;

    static const std::vector<std::vector<std::array<double, 3>>> stripes = [] {
        std::vector<std::vector<std::array<double, 3>>> out;
        for (int E = 0; E < 3; E++) for (int S : {1, -1}) for (int U = -2; U <= 2; U++) {
            int m = (E + 1) % 3;
            double D = U * 0.27, u = std::sqrt(1.0 - D * D);
            std::vector<std::array<double, 3>> line;
            for (int f = -9; f <= 9; f++) {
                double v = f / 9.0 * 0.86;
                std::array<double, 3> b{0, 0, 0};
                b[m] = D;
                b[E] = S * u * std::cos(v);
                b[3 - E - m] = u * std::sin(v);
                if (std::fabs(b[E]) >= std::max(std::fabs(b[m]), std::fabs(b[3 - E - m])) - 0.03)
                    line.push_back(b);
            }
            if (line.size() > 1) out.push_back(std::move(line));
        }
        return out;
    }();

    ctx.save();
    if (flipped) ctx.scale(-1.0, 1.0);
    ctx.st.cap = 1;
    ctx.st.join = 1;

    // Soft contact shadow under the disc (6 almost-transparent ellipses).
    ctx.setFill(DrawSink::rgba(0, 0, 0, 0.03));
    for (int D = 0; D < 6; D++) {
        double rx = R * (1.22 - D * 0.12);
        ctx.save();
        ctx.translate(R * 0.5, R * 0.1);
        ctx.scale(1.0, VA);
        ctx.beginPath();
        ctx.arc(0.0, 0.0, rx, 0.0, TAU);
        ctx.fill();
        ctx.restore();
    }

    // Loose tail, drawn as one round-capped stroke pass behind the ball.
    double pts[16][2];
    pts[0][0] = 0.0; pts[0][1] = -2.0;
    for (int i = 0; i < 15; i++) {
        pts[i + 1][0] = i * 3.4;
        pts[i + 1][1] = 7.0 * std::sin(i * 0.62 + TAU * frame / count) * VA - 1.5;
    }
    auto tailPath = [&] {
        ctx.beginPath();
        ctx.moveTo(pts[0][0], pts[0][1]);
        for (int m = 1; m < 15; m++)
            ctx.quadraticCurveTo(pts[m][0], pts[m][1],
                                 (pts[m][0] + pts[m + 1][0]) * 0.5,
                                 (pts[m][1] + pts[m + 1][1]) * 0.5);
        ctx.lineTo(pts[15][0], pts[15][1]);
    };

    // Outer sticker rim around the tail and disc.
    tailPath();
    ctx.st.lw = R * 0.135 + 5.0;
    ctx.setStroke(0xFFF6F6F3);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(cx, cy, R + 3.4, 0.0, TAU);
    ctx.setFill(0xFFF6F6F3);
    ctx.fill();

    // Inner yarn-colored tail and disc.
    tailPath();
    ctx.st.lw = R * 0.135;
    ctx.setStroke(0xFFE9B53A);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(cx, cy, R, 0.0, TAU);
    ctx.setFill(0xFFE9B53A);
    ctx.fill();
    ctx.clip();

    // Surface winding lines, rotated with the rolling ball.
    // Each baked frame advanced the rolling rotation by one step before it was
    // captured, so frame 0 already carries one 1/32-turn of rotation.
    double phase = TAU * (frame + 1) / std::max(1, count);
    double co = std::cos(phase), si = std::sin(phase);
    const double M0[9] = {0.8, 0.36, 0.48, -0.6, 0.48, 0.64, 0.0, -0.8, 0.6};
    double D[9] = {
        co * M0[0] + si * M0[3], co * M0[1] + si * M0[4], co * M0[2] + si * M0[5],
        -si * M0[0] + co * M0[3], -si * M0[1] + co * M0[4], -si * M0[2] + co * M0[5],
        M0[6], M0[7], M0[8]
    };
    ctx.setStroke(0xFFB98717);
    ctx.st.lw = std::max(1.3, R * 0.085);
    ctx.beginPath();
    for (const auto& line : stripes) {
        bool pen = false;
        for (const auto& p : line) {
            double v = D[0] * p[0] + D[1] * p[1] + D[2] * p[2];
            double b = D[3] * p[0] + D[4] * p[1] + D[5] * p[2];
            double u = D[6] * p[0] + D[7] * p[1] + D[8] * p[2];
            if (u * Z + b * VA < 0.0) { pen = false; continue; }
            double x = cx + v * R;
            double y = cy + (u * VA - b * Z) * R;
            if (pen) ctx.lineTo(x, y);
            else ctx.moveTo(x, y);
            pen = true;
        }
    }
    ctx.stroke();
    ctx.restore();
}

} // namespace cc
