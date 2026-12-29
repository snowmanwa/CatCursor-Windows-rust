#pragma once
// Pointer-clearance placement for the Windows overlay sprite.
//  * the sprite silhouette (alpha >= 16 pixels) stays at least `radius` px away
//    from the pointer hotspot (Euclidean distance), and
//  * the silhouette top stays at or below `minTop` (screen-space horizontal line).
// The silhouette outline is scanned once when a sprite is decoded; `place`
// only reads the precomputed outline, so the animation loop does no pixel work.
#include <algorithm>
#include <cmath>
#include <cstddef>
#include <vector>

namespace placement {

struct ClearPoint {
    float x, y;  // silhouette boundary pixel centre relative to the sprite anchor
};

struct Silhouette {
    float top = 0.f;  // silhouette top edge relative to the anchor
    std::vector<ClearPoint> edge;

    bool empty() const { return edge.empty(); }

    // Build the outline from a decoded premultiplied BGRA bitmap of the sprite
    // placed at (ox, oy) relative to the anchor.
    void scan(const unsigned char* pixels, int width, int height, int ox, int oy) {
        edge.clear();
        top = 1e9f;
        auto opaque = [&](int x, int y) { return pixels[(size_t(y) * width + x) * 4 + 3] >= 16; };
        for (int y = 0; y < height; ++y) for (int x = 0; x < width; ++x) {
            if (!opaque(x, y)) continue;
            if (float(oy + y) < top) top = float(oy + y);
            if (x == 0 || y == 0 || x == width - 1 || y == height - 1 ||
                !opaque(x - 1, y) || !opaque(x + 1, y) || !opaque(x, y - 1) || !opaque(x, y + 1))
                edge.push_back({float(ox + x) + .5f, float(oy + y) + .5f});
        }
    }
};

// Returns a constraint-satisfying anchor unchanged (idempotent), so it is safe
// to call again on the displayed position.
inline void place(double pointerX, double pointerY, double& ax, double& ay,
                  const Silhouette& s, double radius, double minTop) {
    double dx = ax - pointerX, dy = ay - pointerY;
    double len = std::hypot(dx, dy);
    double ux = 0, uy = 1;
    if (len > 1e-6) {
        ux = dx / len;
        uy = dy / len;
    }
    double lam = len;
    const double r2 = radius * radius;
    for (const auto& q : s.edge) {
        double qx = q.x, qy = q.y;
        double b = ux * qx + uy * qy;
        double perp2 = qx * qx + qy * qy - b * b;
        if (perp2 >= r2) continue;
        double root = -b + std::sqrt(r2 - perp2);
        if (root > lam) lam = root;
    }
    ax = pointerX + ux * lam;
    ay = pointerY + uy * lam;

    // Keep the sprite below the screen-top strip. If moving straight down is not
    // enough to clear the circle, slide sideways on the side the sprite is on.
    if (ay + s.top < minTop) {
        ay = minTop - s.top;
        double sy = ay - pointerY;
        double side = ax - pointerX >= 0 ? 1.0 : -1.0;
        double need = std::fabs(ax - pointerX);
        for (const auto& q : s.edge) {
            double qx = q.x, qy = q.y;
            double yy = sy + qy;
            double rem = r2 - yy * yy;
            if (rem <= 0) continue;
            double r = std::sqrt(rem);
            double req = side > 0 ? -qx + r : qx + r;
            if (req > need) need = req;
        }
        ax = pointerX + side * need;
    }
}

}  // namespace placement