// Native C++ port of the CatCursor animation pose rig (standard cat / black cat).
// Mirrors Resources/cat.js: CatPose + CatClips + CatRig's built-in clips.
// No JavaScript engine is embedded: poses are computed directly in C++.
#pragma once
#include <algorithm>
#include <array>
#include <cmath>
#include <cstring>
#include <string>
#include <vector>

namespace cc {

constexpr double PI = 3.14159265358979323846;
constexpr double TAU = 6.28318530717958647692;
constexpr double DEG = PI / 180.0;

inline double clamp(double v, double a = 0.0, double b = 1.0) { return v < a ? a : (v > b ? b : v); }
inline double lerp(double a, double b, double t) { return a + (b - a) * t; }
inline double lerpTo(double target, double cur, double r) { return target + (cur - target) * r; }
inline double frac(double v) { return v - std::floor(v); }
inline double wrapAngle(double a) { return std::atan2(std::sin(a), std::cos(a)); }
// CatClips cycle-based trig helpers: z(q)=sin(2*pi*q), rA(q)=cos(2*pi*q)
inline double sn(double q) { return std::sin(TAU * q); }
inline double cs(double q) { return std::cos(TAU * q); }
// smoothstep with arbitrary edges, matching CatClips QA(a,b,x) / engine HA(x,a,b)
inline double ss(double v, double a, double b) {
    double t = clamp((v - a) / (b - a), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}
inline double bump(double q, double at, double w) {
    double g = std::fabs(q - at) / w;
    return g >= 1.0 ? 0.0 : (1.0 + std::cos(g * PI)) / 2.0;
}
// CatClips JA(q, start, end, edge): window
inline double win(double q, double a, double b, double edge) {
    return ss(q, a, a + edge) * (1.0 - ss(q, b - edge, b));
}

struct Pose {
    struct Root { double x=0, y=0, z=0, yaw=0, pitch=0, roll=0, pivotY=0, squash=1; } root;
    struct Body { double x=0, y=0, z=0, roll=0; } pelvis, chest;
    struct Head { double x=0, y=0, z=0, yaw=0, pitch=0, roll=0; } head;
    struct Ear { double pitch=0, splay=0, fold=0; double g[3]={0,-1,0}; double floor=99; } earL, earR;
    struct Leg { double x=0, y=0, z=0, curl=0; } legFL, legFR, legBL, legBR;
    struct Tail { double lift=0, side=0, curlUp=0, curlSide=0, wave=0, phase=0, ground=1; } tail;
    struct Eyes { double open=1, lookX=0, lookY=0, happy=0, dizzy=0, phase=0; } eyes;
    struct Mouth { double open=0; } mouth;
    struct Spinner { double alpha=0, phase=0; } spinner;
    struct Shadow { double alpha=1, scale=1; } shadow;
    struct Fx { double zzz=0, hearts=0, stars=0, impactL=0, impactR=0, purr=0, meow=0, loud=1, boil=0, phase=0; } fx;
    // Species pose channels consumed by the panda/maodie/hamster/rabbit hooks.
    double reaction=0, hamCheek=0, hamNose=0, rabTip=0, rabNose=0;
};

inline Pose restPose() {
    Pose p;
    p.pelvis = {0, 25, -15, 0};
    p.chest = {0, 27, 13, 0};
    p.head = {0, 50, 22, 0, 0, 0};
    p.legFL = {10, 0, 17, 0};
    p.legFR = {-10, 0, 17, 0};
    p.legBL = {10, 0, -17, 0};
    p.legBR = {-10, 0, -17, 0};
    p.tail = {35 * DEG, 0, 40 * DEG, 0, 0, 0, 1};
    return p;
}

// Flattened pose layout used by the keyframe sequence interpolator.
constexpr int NP = 70;
enum PoseIdx {
    P_ROOT_X=0, P_ROOT_Y, P_ROOT_Z, P_ROOT_YAW, P_ROOT_PITCH, P_ROOT_ROLL, P_ROOT_PIVOTY, P_ROOT_SQUASH,
    P_PELVIS_X, P_PELVIS_Y, P_PELVIS_Z, P_PELVIS_ROLL,
    P_CHEST_X, P_CHEST_Y, P_CHEST_Z, P_CHEST_ROLL,
    P_HEAD_X, P_HEAD_Y, P_HEAD_Z, P_HEAD_YAW, P_HEAD_PITCH, P_HEAD_ROLL,
    P_EARL_PITCH, P_EARL_SPLAY, P_EARR_PITCH, P_EARR_SPLAY,
    P_LEGFL_X, P_LEGFL_Y, P_LEGFL_Z, P_LEGFL_CURL,
    P_LEGFR_X, P_LEGFR_Y, P_LEGFR_Z, P_LEGFR_CURL,
    P_LEGBL_X, P_LEGBL_Y, P_LEGBL_Z, P_LEGBL_CURL,
    P_LEGBR_X, P_LEGBR_Y, P_LEGBR_Z, P_LEGBR_CURL,
    P_TAIL_LIFT, P_TAIL_SIDE, P_TAIL_CURLUP, P_TAIL_CURLSIDE, P_TAIL_WAVE, P_TAIL_PHASE, P_TAIL_GROUND,
    P_EYES_OPEN, P_EYES_LOOKX, P_EYES_LOOKY, P_EYES_HAPPY, P_EYES_DIZZY, P_EYES_PHASE,
    P_MOUTH_OPEN,
    P_SPINNER_ALPHA, P_SPINNER_PHASE,
    P_SHADOW_ALPHA, P_SHADOW_SCALE,
    P_FX_ZZZ, P_FX_HEARTS, P_FX_STARS, P_FX_IMPACTL, P_FX_IMPACTR, P_FX_PURR, P_FX_MEOW, P_FX_LOUD, P_FX_BOIL, P_FX_PHASE
};
static_assert(P_FX_PHASE == NP - 1, "pose layout size");

inline void poseToArray(const Pose& p, double* a) {
    a[0]=p.root.x; a[1]=p.root.y; a[2]=p.root.z; a[3]=p.root.yaw; a[4]=p.root.pitch; a[5]=p.root.roll; a[6]=p.root.pivotY; a[7]=p.root.squash;
    a[8]=p.pelvis.x; a[9]=p.pelvis.y; a[10]=p.pelvis.z; a[11]=p.pelvis.roll;
    a[12]=p.chest.x; a[13]=p.chest.y; a[14]=p.chest.z; a[15]=p.chest.roll;
    a[16]=p.head.x; a[17]=p.head.y; a[18]=p.head.z; a[19]=p.head.yaw; a[20]=p.head.pitch; a[21]=p.head.roll;
    a[22]=p.earL.pitch; a[23]=p.earL.splay; a[24]=p.earR.pitch; a[25]=p.earR.splay;
    a[26]=p.legFL.x; a[27]=p.legFL.y; a[28]=p.legFL.z; a[29]=p.legFL.curl;
    a[30]=p.legFR.x; a[31]=p.legFR.y; a[32]=p.legFR.z; a[33]=p.legFR.curl;
    a[34]=p.legBL.x; a[35]=p.legBL.y; a[36]=p.legBL.z; a[37]=p.legBL.curl;
    a[38]=p.legBR.x; a[39]=p.legBR.y; a[40]=p.legBR.z; a[41]=p.legBR.curl;
    a[42]=p.tail.lift; a[43]=p.tail.side; a[44]=p.tail.curlUp; a[45]=p.tail.curlSide; a[46]=p.tail.wave; a[47]=p.tail.phase; a[48]=p.tail.ground;
    a[49]=p.eyes.open; a[50]=p.eyes.lookX; a[51]=p.eyes.lookY; a[52]=p.eyes.happy; a[53]=p.eyes.dizzy; a[54]=p.eyes.phase;
    a[55]=p.mouth.open;
    a[56]=p.spinner.alpha; a[57]=p.spinner.phase;
    a[58]=p.shadow.alpha; a[59]=p.shadow.scale;
    a[60]=p.fx.zzz; a[61]=p.fx.hearts; a[62]=p.fx.stars; a[63]=p.fx.impactL; a[64]=p.fx.impactR; a[65]=p.fx.purr; a[66]=p.fx.meow; a[67]=p.fx.loud; a[68]=p.fx.boil; a[69]=p.fx.phase;
}
inline void arrayToPose(const double* a, Pose& p) {
    p.root.x=a[0]; p.root.y=a[1]; p.root.z=a[2]; p.root.yaw=a[3]; p.root.pitch=a[4]; p.root.roll=a[5]; p.root.pivotY=a[6]; p.root.squash=a[7];
    p.pelvis.x=a[8]; p.pelvis.y=a[9]; p.pelvis.z=a[10]; p.pelvis.roll=a[11];
    p.chest.x=a[12]; p.chest.y=a[13]; p.chest.z=a[14]; p.chest.roll=a[15];
    p.head.x=a[16]; p.head.y=a[17]; p.head.z=a[18]; p.head.yaw=a[19]; p.head.pitch=a[20]; p.head.roll=a[21];
    p.earL.pitch=a[22]; p.earL.splay=a[23]; p.earR.pitch=a[24]; p.earR.splay=a[25];
    p.legFL.x=a[26]; p.legFL.y=a[27]; p.legFL.z=a[28]; p.legFL.curl=a[29];
    p.legFR.x=a[30]; p.legFR.y=a[31]; p.legFR.z=a[32]; p.legFR.curl=a[33];
    p.legBL.x=a[34]; p.legBL.y=a[35]; p.legBL.z=a[36]; p.legBL.curl=a[37];
    p.legBR.x=a[38]; p.legBR.y=a[39]; p.legBR.z=a[40]; p.legBR.curl=a[41];
    p.tail.lift=a[42]; p.tail.side=a[43]; p.tail.curlUp=a[44]; p.tail.curlSide=a[45]; p.tail.wave=a[46]; p.tail.phase=a[47]; p.tail.ground=a[48];
    p.eyes.open=a[49]; p.eyes.lookX=a[50]; p.eyes.lookY=a[51]; p.eyes.happy=a[52]; p.eyes.dizzy=a[53]; p.eyes.phase=a[54];
    p.mouth.open=a[55];
    p.spinner.alpha=a[56]; p.spinner.phase=a[57];
    p.shadow.alpha=a[58]; p.shadow.scale=a[59];
    p.fx.zzz=a[60]; p.fx.hearts=a[61]; p.fx.stars=a[62]; p.fx.impactL=a[63]; p.fx.impactR=a[64]; p.fx.purr=a[65]; p.fx.meow=a[66]; p.fx.loud=a[67]; p.fx.boil=a[68]; p.fx.phase=a[69];
}

inline int poseGroup(int i) {
    if (i <= 7) return 0;
    if (i <= 11) return 1;
    if (i <= 15) return 2;
    if (i <= 21) return 3;
    if (i <= 23) return 4;
    if (i <= 25) return 5;
    if (i <= 29) return 6;
    if (i <= 33) return 7;
    if (i <= 37) return 8;
    if (i <= 41) return 9;
    if (i <= 48) return 10;
    if (i <= 54) return 11;
    if (i <= 55) return 12;
    if (i <= 57) return 13;
    if (i <= 59) return 14;
    return 15;
}

struct Seq {
    std::vector<double> keys;
    std::vector<bool> hit;
    std::vector<std::array<double, NP>> vals;
    std::vector<std::array<double, NP>> slope, mi, mo;
    std::array<double, 16> over{};

    void add(double t, const Pose& p, bool isHit = false) {
        std::array<double, NP> a{}; poseToArray(p, a.data());
        keys.push_back(t); hit.push_back(isHit); vals.push_back(a);
    }
    void setOver(int group, double v) { over[group] = v; }

    Seq& build() {
        int r = (int)keys.size(), segs = r - 1;
        slope.assign(segs, {});
        for (int n = 0; n < segs; n++) {
            double dt = keys[n + 1] - keys[n];
            for (int f = 0; f < NP; f++) slope[n][f] = (vals[n + 1][f] - vals[n][f]) / dt;
        }
        mi.assign(r, {}); mo.assign(r, {});
        for (int n = 1; n < r - 1; n++) {
            for (int f = 0; f < NP; f++) {
                if (hit[n]) { mi[n][f] = 2.0 * slope[n - 1][f]; mo[n][f] = 0.0; continue; }
                double s0 = slope[n - 1][f], s1 = slope[n][f];
                if (s0 * s1 > 0.0) {
                    double vA = keys[n] - keys[n - 1], wA = keys[n + 1] - keys[n];
                    double jq = 2.0 * wA + vA, yA = wA + 2.0 * vA;
                    double m = (jq + yA) / (jq / s0 + yA / s1);
                    mi[n][f] = mo[n][f] = m;
                }
            }
        }
        return *this;
    }

    Pose eval(double P) const {
        int r = (int)keys.size();
        std::array<double, NP> out{};
        for (int f = 0; f < NP; f++) {
            double A = over[poseGroup(f)];
            double t = P;
            if (A != 0.0) t = clamp(P - A * ss(t, 0.0, 3.0 * A) * (1.0 - ss(t, 1.0 - 3.0 * A, 1.0)), 0.0, 1.0);
            t = clamp(t, 0.0, 1.0);
            int z = 0;
            while (z < r - 2 && t >= keys[z + 1]) z++;
            double dt = keys[z + 1] - keys[z];
            double u = clamp((t - keys[z]) / dt, 0.0, 1.0);
            double u2 = u * u, u3 = u2 * u;
            out[f] = (2*u3 - 3*u2 + 1) * vals[z][f]
                   + (u3 - 2*u2 + u) * dt * mo[z][f]
                   + (3*u2 - 2*u3) * vals[z + 1][f]
                   + (u3 - u2) * dt * mi[z + 1][f];
        }
        Pose p{}; arrayToPose(out.data(), p);
        return p;
    }
};

// ---- clip helpers ----
struct FootCycle { double z, y, curl, swing; };
inline FootCycle footCycle(double q, double stride, double duty, double lift) {
    q = frac(q);
    double C = (stride * duty) / 2.0;
    if (q < duty) return {C - stride * q, 0, 0, 0};
    double w = (q - duty) / (1.0 - duty);
    double L = 1.0 - duty, P = -stride * L;
    double ea = w * w, z = ea * w;
    double IAz = (2*z - 3*ea + 1) * -C + (z - 2*ea + w) * P + (3*ea - 2*z) * C + (z - ea) * P;
    double zA = lift * std::pow(std::sin(PI * std::pow(w, 0.85)), 1.25);
    return {IAz, zA, std::pow(std::sin(PI * std::pow(w, 0.7)), 2.0), std::sin(PI * w)};
}

inline Pose baseLocomotionPose() {
    Pose p = restPose();
    p.pelvis.y = 28; p.pelvis.z = -16.5;
    p.chest.y = 29.5; p.chest.z = 14;
    p.head.y = 53; p.head.z = 23;
    return p;
}
inline Pose idleBasePose() {
    Pose p = baseLocomotionPose();
    p.tail.lift = 50 * DEG; p.tail.curlUp = 55 * DEG; p.tail.side = 0; p.tail.curlSide = 0;
    return p;
}

inline Pose idlePose(double q) {
    Pose V = idleBasePose();
    double r = 0.5 - 0.5 * cs(2 * q);
    V.chest.y += 0.9 * r;
    V.pelvis.y += 0.5 * r;
    V.head.y += 1.4 * (0.5 - 0.5 * cs(2 * q - 0.08));
    V.head.x += 0.9 * sn(q);
    V.head.yaw += 6 * DEG * bump(q, 0.62, 0.2);
    V.head.roll += 4 * DEG * bump(q, 0.62, 0.22);
    V.pelvis.x += 0.7 * sn(q);
    V.chest.x += 0.7 * sn(q);
    V.tail.side += 14 * DEG * sn(q);
    V.tail.curlSide += 30 * DEG * sn(q - 0.14);
    V.tail.curlUp += 8 * DEG * sn(2 * q - 0.2);
    V.eyes.open = 1 - bump(q, 0.3, 0.035);
    double g = bump(q, 0.545, 0.022) + 0.7 * bump(q, 0.6, 0.022);
    V.earL.splay += 24 * DEG * g;
    V.earL.pitch += 14 * DEG * g;
    return V;
}

inline Pose walkPose(double q) {
    Pose V = baseLocomotionPose();
    const double stride = 40, duty = 0.62;
    struct LegRef { Pose::Leg* leg; double off; bool front; bool left; };
    LegRef legs[4] = {
        {&V.legBL, 0.0, false, true},
        {&V.legFL, 0.25, true, true},
        {&V.legBR, 0.5, false, false},
        {&V.legFR, 0.75, true, false},
    };
    for (auto& lr : legs) {
        FootCycle g = footCycle(q - lr.off, stride, duty, lr.front ? 10.5 : 9.0);
        double sgn = lr.left ? 1.0 : -1.0;
        Pose::Leg& w = *lr.leg;
        w.z += g.z; w.y = g.y; w.curl = 0.8 * g.curl; w.x = sgn * (8.6 - 1.4 * g.swing);
    }
    V.pelvis.y = 27.4 + 1.3 * cs(2 * q - 0.62);
    V.chest.y = 29 + 1.3 * cs(2 * q - 0.62 - 0.5);
    V.pelvis.x = 1.6 * cs(q - 0.31);
    V.chest.x = 1.4 * cs(q - 0.56);
    V.pelvis.roll = 6 * DEG * cs(q - 0.31);
    V.chest.roll = 5 * DEG * cs(q - 0.56);
    V.head.y = 52 + 1.2 * cs(2 * q - 1.28);
    V.head.z = 24.5 + 0.8 * cs(2 * q - 0.3);
    V.head.x = 1.0 * cs(q - 0.62);
    V.head.pitch = 3 * DEG + 2.2 * DEG * cs(2 * q - 0.2);
    V.head.roll = -2 * DEG * cs(q - 0.6);
    V.earL.pitch = V.earR.pitch = 5 * DEG + 3 * DEG * cs(2 * q - 0.45);
    V.tail.lift = 48 * DEG + 4 * DEG * cs(2 * q - 0.8);
    V.tail.curlUp = 62 * DEG + 9 * DEG * cs(2 * q - 1.05);
    V.tail.side = 12 * DEG * cs(q - 0.45);
    V.tail.curlSide = 30 * DEG * cs(q - 0.68);
    return V;
}

inline Pose runPose(double q) {
    Pose V = idleBasePose();
    const double stride = 100, duty = 0.27;
    struct LegRef { Pose::Leg* leg; double off; bool front; bool left; };
    LegRef legs[4] = {
        {&V.legBL, 0.0, false, true},
        {&V.legBR, 0.07, false, false},
        {&V.legFR, 0.43, true, false},
        {&V.legFL, 0.51, true, true},
    };
    for (auto& lr : legs) {
        FootCycle P = footCycle(q - lr.off, stride, duty, lr.front ? 13 : 12);
        double L = lr.left ? 1.0 : -1.0;
        Pose::Leg& EA = *lr.leg;
        EA.z = (lr.front ? 22 : -16) + P.z;
        EA.y = P.y; EA.curl = 0.9 * P.curl;
        EA.x = L * (lr.front ? 7.5 : 9.0);
    }
    double r = cs(q - 0.36);
    double g = 0.5 + 0.5 * cs(2 * q - 0.74);
    V.pelvis.y = 26 + 4 * g + 4.5 * cs(q - 0.86);
    V.chest.y = 27 + 4 * g + 4 * cs(q - 0.3);
    V.pelvis.z = -16 - 4.5 * r;
    V.chest.z = 14 + 5 * r;
    V.head.y = 47 + 4 * g + 2.6 * cs(q - 0.36);
    V.head.z = 27 + 5 * r;
    V.head.pitch = 7 * DEG - 6 * DEG * cs(q - 0.42);
    V.earL.pitch = V.earR.pitch = 18 * DEG + 7 * DEG * cs(q - 0.62);
    V.earL.splay = V.earR.splay = 6 * DEG;
    V.tail.lift = 20 * DEG + 13 * DEG * cs(q - 0.16);
    V.tail.curlUp = 12 * DEG + 28 * DEG * cs(q - 0.42);
    V.tail.side = 5 * DEG * sn(q);
    V.tail.curlSide = 10 * DEG * sn(q - 0.15);
    V.tail.wave = 0.1;
    V.tail.phase = -TAU * q;
    V.shadow.scale = 1 - 0.1 * g;
    V.shadow.alpha = 1 - 0.15 * g;
    return V;
}

inline Pose sitBasePose() {
    Pose p = restPose();
    p.pelvis.y = 14; p.pelvis.z = -6;
    p.chest.y = 33; p.chest.z = 3.5;
    p.head.y = 62.5; p.head.z = 12; p.head.yaw = 0.47; p.head.roll = 0.15; p.head.pitch = -0.04;
    p.legFL.x = 7.5; p.legFL.z = 18;
    p.legFR.x = -7.5; p.legFR.z = 18;
    p.legBL.x = 16; p.legBL.z = 8;
    p.legBR.x = -16; p.legBR.z = 8;
    p.tail.lift = 0; p.tail.side = 2.35; p.tail.curlUp = 0; p.tail.curlSide = -2.1;
    return p;
}

inline Pose sitPose(double q) {
    Pose V = sitBasePose();
    double r = 0.5 - 0.5 * cs(2 * q);
    V.chest.y += 0.9 * r;
    V.head.y += 1.3 * (0.5 - 0.5 * cs(2 * q - 0.08));
    V.head.x += 0.5 * sn(q);
    V.head.roll += 3 * DEG * sn(q);
    V.tail.curlSide += 16 * DEG * sn(q - 0.1);
    V.tail.side += 4 * DEG * sn(q);
    V.tail.curlUp += 14 * DEG * bump(q, 0.55, 0.13);
    V.eyes.open = 1 - bump(q, 0.4, 0.035);
    double g = bump(q, 0.7, 0.025);
    V.earR.splay += 22 * DEG * g;
    V.earR.pitch += 12 * DEG * g;
    return V;
}

inline Pose loadingPose(double q) {
    Pose V = sitBasePose();
    double r = 0.5 - 0.5 * cs(2 * q);
    V.chest.y += 0.8 * r;
    V.head.y += 1.3 * (0.5 - 0.5 * cs(2 * q - 0.08));
    double g = win(q, 0.12, 0.46, 0.09);
    double C = win(q, 0.58, 0.92, 0.09);
    V.head.roll += 9 * DEG * g - 8 * DEG * C;
    V.head.x += 1.6 * g - 1.4 * C;
    V.earL.splay += 5 * DEG * g;
    V.earR.splay += 5 * DEG * C;
    V.eyes.lookX = 0;
    V.eyes.open = 1 - bump(q, 0.53, 0.03);
    V.tail.curlSide += 16 * DEG * sn(q - 0.1);
    V.tail.side += 4 * DEG * sn(q);
    V.spinner.alpha = 1;
    V.spinner.phase = frac(0.75 + 4 * q);
    return V;
}

inline Pose sleepBasePose() {
    Pose p = restPose();
    p.pelvis.x = 6; p.pelvis.y = 12; p.pelvis.z = -15;
    p.chest.x = -2; p.chest.y = 12; p.chest.z = 5;
    p.head.x = 4; p.head.y = 14; p.head.z = 22; p.head.yaw = 52 * DEG; p.head.pitch = 10 * DEG; p.head.roll = 14 * DEG;
    p.earL.pitch = 8 * DEG; p.earL.splay = 6 * DEG;
    p.earR.pitch = 8 * DEG; p.earR.splay = 4 * DEG;
    p.legFL.x = 13; p.legFL.z = 9; p.legFL.curl = 1;
    p.legFR.x = -4; p.legFR.z = 16; p.legFR.curl = 1;
    p.legBL.x = 17; p.legBL.z = 1; p.legBL.curl = 0.6;
    p.legBR.x = -9; p.legBR.z = -10; p.legBR.curl = 0.6;
    p.tail.lift = -10 * DEG; p.tail.side = 84 * DEG; p.tail.curlUp = 0; p.tail.curlSide = 140 * DEG;
    p.eyes.open = 0;
    p.shadow.scale = 1.05;
    return p;
}

inline Pose sleepPose(double q) {
    Pose V = sleepBasePose();
    double r = 0.5 - 0.5 * cs(q);
    V.root.squash = 1 + 0.035 * r;
    V.chest.y += 1.3 * r;
    V.pelvis.y += 1.0 * r;
    V.head.y += 0.7 * (0.5 - 0.5 * cs(q - 0.08));
    V.tail.curlSide += 5 * DEG * r;
    double g = bump(q, 0.72, 0.03) + 0.6 * bump(q, 0.79, 0.03);
    V.earL.splay += 14 * DEG * g;
    V.fx.zzz = 1;
    V.fx.phase = q;
    return V;
}

inline Seq buildSleepSeq() {
    Pose tV = sleepPose(0);
    Pose sitB = sitBasePose();
    Pose q0 = sitB; q0.eyes.open = 1; q0.head.pitch = 3 * DEG;
    Pose V = sitB;
    V.pelvis.y = 11; V.pelvis.z = -12;
    V.chest.y = 12; V.chest.z = 6;
    V.head.y = 32; V.head.z = 16; V.head.pitch = 6 * DEG; V.head.yaw = 8 * DEG;
    V.legFL.x = 8; V.legFL.z = 24;
    V.legFR.x = -8; V.legFR.z = 24;
    V.legBL.x = 13; V.legBL.z = -5;
    V.legBR.x = -12; V.legBR.z = -6;
    V.tail.side = 112 * DEG; V.tail.curlSide = 0;
    V.eyes.open = 0.78;
    Pose r = sleepBasePose();
    r.pelvis.y = 13;
    r.head.y = 22; r.head.x = 5; r.head.z = 21; r.head.yaw = 36 * DEG; r.head.roll = 5 * DEG; r.head.pitch = 2 * DEG;
    r.chest.y = 13;
    r.legFL.z = 19; r.legFL.curl = 0.6;
    r.legFR.z = 19; r.legFR.curl = 0.6;
    r.tail.curlSide = 100 * DEG;
    r.eyes.open = 0.08;
    Pose g = tV;
    g.root.squash = 0.95; g.head.y = 13.2; g.fx.zzz = 0;
    Pose q36 = q0; q36.head.y = 61;
    Seq s;
    s.add(0.0, idlePose(0));
    s.add(0.26, q0);
    s.add(0.36, q36);
    s.add(0.58, V);
    s.add(0.78, r);
    s.add(0.9, g);
    s.add(1.0, tV);
    s.setOver(10, 0.05); s.setOver(4, 0.03); s.setOver(5, 0.03); s.setOver(3, 0.02);
    s.build();
    return s;
}

inline void wakeTurnPose(Pose& q, double V, double r, double g, double C) {
    if (V <= r || V >= g) return;
    double w = (V - r) / (g - r);
    double L = std::pow(std::sin(PI * w), 1.2);
    double P = sn(C * w);
    double EA = sn(C * w - 0.16);
    q.head.roll += 15 * DEG * L * P;
    q.head.yaw += 13 * DEG * L * P;
    q.earL.splay += 20 * DEG * L * (0.6 - EA);
    q.earR.splay += 20 * DEG * L * (0.6 + EA);
    q.chest.roll += 4 * DEG * L * sn(C * w - 0.1);
    q.tail.curlSide -= 14 * DEG * L * sn(C * w - 0.3);
    q.eyes.open *= 1 - 0.95 * ss(w, 0, 0.2) * (1 - ss(w, 0.8, 1));
}

inline const Seq& sleepSeq() {
    static const Seq s = buildSleepSeq();
    return s;
}

inline Pose lieDownPose(double q) {
    Pose V = sleepSeq().eval(q);
    V.eyes.open *= 1 - bump(q, 0.33, 0.045);
    V.legBL.y += 3.5 * bump(q, 0.12, 0.07);
    V.legBR.y += 3.5 * bump(q, 0.19, 0.07);
    V.legFL.y += 3 * bump(q, 0.43, 0.05);
    V.legFR.y += 3 * bump(q, 0.5, 0.05);
    V.fx.zzz = ss(q, 0.92, 1.0);
    V.fx.phase = 0;
    return V;
}

inline Seq buildWakeSeq() {
    Pose sleep0 = sleepPose(0);
    Pose wA = sleepBasePose();
    Pose Fq = idlePose(0);
    Pose a = wA;
    a.head.y = 24; a.head.x = 8; a.head.yaw = 26 * DEG; a.head.roll = 4 * DEG; a.head.pitch = 0;
    a.eyes.open = 0.55; a.fx.zzz = 0;
    Pose b = Fq;
    b.pelvis.y = 21; b.pelvis.z = -14;
    b.chest.y = 19; b.chest.z = 7;
    b.head.y = 40; b.head.z = 18; b.head.pitch = 4 * DEG;
    b.legFL.z = 20; b.legFR.z = 20;
    b.tail.lift = 30 * DEG; b.tail.side = 20 * DEG; b.tail.curlSide = 30 * DEG;
    b.eyes.open = 0.6;
    Pose c = Fq;
    c.pelvis.y = 32; c.pelvis.z = -18;
    c.chest.y = 13; c.chest.z = 7;
    c.head.y = 27; c.head.z = 21; c.head.pitch = -8 * DEG;
    c.legFL.x = 11; c.legFL.z = 38;
    c.legFR.x = -11; c.legFR.z = 38;
    c.legBL.x = 11; c.legBL.z = -18;
    c.legBR.x = -11; c.legBR.z = -18;
    c.earL.pitch = 13 * DEG; c.earL.splay = 10 * DEG;
    c.earR.pitch = 13 * DEG; c.earR.splay = 10 * DEG;
    c.tail.lift = 88 * DEG; c.tail.curlUp = 55 * DEG;
    c.eyes.open = 0;
    Pose d = c;
    d.pelvis.y = 33.5; d.pelvis.z = -19;
    d.chest.y = 11.5;
    d.head.y = 25; d.head.pitch = -14 * DEG;
    d.legFL.z = 40; d.legFR.z = 40;
    d.tail.lift = 96 * DEG; d.tail.curlUp = 40 * DEG;
    Pose e = Fq;
    e.pelvis.y = 27;
    e.chest.y = 31; e.chest.z = 15;
    e.head.y = 55; e.head.z = 24; e.head.pitch = -3 * DEG;
    e.eyes.open = 0.35;
    Pose a2 = a; a2.head.y = 24.6;
    Pose f9 = Fq;
    Seq s;
    s.add(0.0, sleep0);
    s.add(0.13, a);
    s.add(0.2, a2);
    s.add(0.34, b);
    s.add(0.46, c);
    s.add(0.6, d);
    s.add(0.74, e);
    s.add(0.9, f9);
    s.add(1.0, Fq);
    s.setOver(10, 0.035); s.setOver(4, 0.025); s.setOver(5, 0.025);
    s.build();
    return s;
}
inline Pose wakePose(double q) {
    static const Seq wV = buildWakeSeq();
    Pose V = wV.eval(q);
    V.fx.zzz = 1 - ss(q, 0, 0.09);
    V.fx.phase = 0;
    V.legFL.y += 4 * bump(q, 0.27, 0.05) + 3 * bump(q, 0.4, 0.05) + 5 * bump(q, 0.66, 0.05);
    V.legFR.y += 4 * bump(q, 0.31, 0.05) + 3 * bump(q, 0.43, 0.05) + 5 * bump(q, 0.7, 0.05);
    double r = win(q, 0.44, 0.62, 0.05) * std::sin(q * 230);
    V.tail.curlSide += 8 * DEG * r;
    wakeTurnPose(V, q, 0.76, 0.93, 3.5);
    V.eyes.open *= 1 - bump(q, 0.17, 0.03);
    return V;
}

inline Pose mirrorPose(Pose p) {
    std::swap(p.earL, p.earR);
    std::swap(p.legFL, p.legFR);
    std::swap(p.legBL, p.legBR);
    auto neg = [](double& v) { if (v != 0.0) v = -v; };
    neg(p.root.x); neg(p.root.yaw); neg(p.root.roll);
    neg(p.pelvis.x); neg(p.pelvis.roll);
    neg(p.chest.x); neg(p.chest.roll);
    neg(p.head.x); neg(p.head.yaw); neg(p.head.roll);
    neg(p.legFL.x); neg(p.legFR.x); neg(p.legBL.x); neg(p.legBR.x);
    neg(p.tail.side); neg(p.tail.curlSide);
    neg(p.eyes.lookX);
    std::swap(p.fx.impactL, p.fx.impactR);
    return p;
}

struct PawPoseSet {
    const Pose base0 = idlePose(0);
    const Pose base1 = mirrorPose(idlePose(0));
    Seq false0, true0, false1, true1;
    static Seq buildSeq(const Pose& base, bool flag) {
        Pose r = base;
        if (flag) {
            r.root.yaw = 24 * DEG;
            r.pelvis.x = 0; r.pelvis.y = 21; r.pelvis.z = -13;
            r.chest.x = -4; r.chest.y = 36; r.chest.z = 7; r.chest.roll = 10 * DEG;
            r.head.x = -9; r.head.y = 57; r.head.z = 14; r.head.yaw = 2 * DEG; r.head.pitch = 2 * DEG; r.head.roll = -16 * DEG;
            r.legFL.x = 38; r.legFL.y = 55; r.legFL.z = 10; r.legFL.curl = 0.1;
        } else {
            r.root.yaw = 0;
            r.pelvis.x = 0; r.pelvis.y = 21; r.pelvis.z = -15;
            r.chest.x = -4; r.chest.y = 36; r.chest.z = 2; r.chest.roll = 10 * DEG;
            r.head.x = -9; r.head.y = 57; r.head.z = 6; r.head.yaw = 4 * DEG; r.head.pitch = 2 * DEG; r.head.roll = -14 * DEG;
            r.legFL.x = 27; r.legFL.y = 47; r.legFL.z = 26; r.legFL.curl = 0.15;
        }
        r.legFR.z = 16;
        r.earL.pitch = 10 * DEG;
        r.earR.pitch = 10 * DEG;
        r.tail.side = -10 * DEG;
        r.tail.curlSide = -24 * DEG;

        Pose g = base;
        g.pelvis.x = 0; g.pelvis.y = 26.5; g.pelvis.z = -12;
        g.chest.x = 2; g.chest.y = 20.5; g.chest.z = 18; g.chest.roll = 7 * DEG;
        g.head.x = 0; g.head.y = 39; g.head.z = 25; g.head.yaw = 6 * DEG; g.head.pitch = 14 * DEG; g.head.roll = 5 * DEG;
        g.legFL.x = 5; g.legFL.y = 0; g.legFL.z = 40; g.legFL.curl = 0;
        g.legFR.z = 16;
        g.earL.pitch = 24 * DEG; g.earL.splay = 6 * DEG;
        g.earR.pitch = 24 * DEG; g.earR.splay = 6 * DEG;
        g.tail.lift = 60 * DEG; g.tail.side = 4 * DEG; g.tail.curlSide = 4 * DEG;

        Pose C = g; C.chest.y = 19.8; C.head.y = 38; C.legFL.z = 40.6;

        Pose w = base;
        w.chest.y = 28; w.chest.z = 14.5;
        w.head.y = 50; w.head.z = 23.5; w.head.pitch = 4 * DEG;
        w.legFL.x = 9; w.legFL.y = 7; w.legFL.z = 25; w.legFL.curl = 0.5;

        Seq s;
        s.add(0.0, base);
        s.add(0.24, r);
        s.add(0.4, g, true);
        s.add(0.55, C);
        s.add(0.76, w);
        s.add(1.0, base);
        s.setOver(10, 0.07); s.setOver(4, 0.03); s.setOver(5, 0.03);
        s.build();
        return s;
    }
    PawPoseSet() : false0(buildSeq(base0, false)), true0(buildSeq(base0, true)),
                   false1(buildSeq(base1, false)), true1(buildSeq(base1, true)) {}
    static Pose lerpPose(const Pose& a, const Pose& b, double t) {
        double A[NP], B[NP], O[NP];
        poseToArray(a, A); poseToArray(b, B);
        auto isAngle = [](int f) {
            return f == P_ROOT_YAW || f == P_ROOT_PITCH || f == P_ROOT_ROLL || f == P_HEAD_YAW || f == P_TAIL_PHASE;
        };
        for (int f = 0; f < NP; f++) {
            O[f] = isAngle(f) ? A[f] + wrapAngle(B[f] - A[f]) * t : A[f] + (B[f] - A[f]) * t;
        }
        Pose p; arrayToPose(O, p); return p;
    }
    Pose eval(bool mirroredBase, double t, double mix) const {
        if (!mirroredBase) return lerpPose(false0.eval(t), true0.eval(t), mix);
        return lerpPose(false1.eval(t), true1.eval(t), mix);
    }
};
inline const PawPoseSet& pawSet() { static const PawPoseSet s; return s; }

inline Pose pawSidePose(double q, double yaw, double r) {
    // Base clip functions kA(q, yaw) / PA(q, yaw): the wrapper passes the direction
    // yaw as the second argument, so the blend factor depends on yaw, not on t.
    double V = r > 0 ? 1.0 : -1.0;
    double mix = std::max(ss(-V * std::sin(yaw), -0.6, 0.6), ss(-std::cos(yaw), -0.1, 0.6));
    const PawPoseSet& ps = pawSet();
    Pose g = ps.eval(r <= 0, q, mix);
    double C = std::cos(g.root.yaw), w = std::sin(g.root.yaw);
    for (Pose::Leg* L : {&g.legFR, &g.legBL, &g.legBR}) {
        double EA = L->x, Z = L->z;
        L->x = EA * C - Z * w;
        L->z = Z * C + EA * w;
    }
    const double hitT = 0.4;
    g.fx.impactL = q < hitT ? 0 : std::pow(clamp(1 - (q - hitT) / 0.36), 1.4);
    if (q >= hitT) g.fx.phase = q < 1 ? clamp((q - hitT) / 0.36) : 0;
    return r > 0 ? g : mirrorPose(g);
}
inline Pose pawLeftPose(double q, double yaw) { return pawSidePose(q, yaw, 1); }
inline Pose pawRightPose(double q, double yaw) { return pawSidePose(q, yaw, -1); }

inline void turnLegsPose(Pose& q, double V, double r, double g, double C, double w, const std::array<double,4>& L) {
    // L order: legFL, legBR, legFR, legBL
    Pose::Leg* legs[4] = {&q.legFL, &q.legBR, &q.legFR, &q.legBL};
    for (int k = 0; k < 4; k++) {
        double EA = frac(V / r - L[k]);
        Pose::Leg& Z = *legs[k];
        double IA, zA = 0, rq = 0;
        if (EA < g) {
            IA = r * (g / 2 - EA);
        } else {
            double WA = (EA - g) / (1 - g);
            IA = r * g * (ss(WA, 0, 1) - 0.5);
            zA = std::sin(PI * WA);
            rq = zA * zA;
        }
        IA *= w;
        double nx = Z.x, nz = Z.z;
        Z.x = nx * std::cos(IA) + nz * std::sin(IA);
        Z.z = nz * std::cos(IA) - nx * std::sin(IA);
        Z.y += C * w * zA;
        Z.curl = std::max(Z.curl, 0.9 * w * rq);
    }
}

inline Seq buildPawBothSeq() {
    auto mk = [](Pose L, const Pose::Leg& P) {
        L.legFL = P;
        L.legFR = P; L.legFR.x = -P.x;
        return L;
    };
    Pose Fq = idlePose(0);
    Pose Vbase = Fq;
    Vbase.pelvis.y = 22; Vbase.pelvis.z = -15;
    Vbase.chest.y = 25; Vbase.chest.z = 9;
    Vbase.head.x = 0; Vbase.head.y = 46; Vbase.head.z = 19; Vbase.head.pitch = 6 * DEG;
    Vbase.earL.pitch = 8 * DEG; Vbase.earR.pitch = 8 * DEG;
    Pose V = mk(Vbase, {11, 4, 19, 0.5});

    Pose rbase = Fq;
    rbase.pelvis.x = 0; rbase.pelvis.y = 21; rbase.pelvis.z = -13;
    rbase.chest.x = 0; rbase.chest.y = 43; rbase.chest.z = 0;
    rbase.head.x = 0; rbase.head.y = 65; rbase.head.z = 6; rbase.head.yaw = 0; rbase.head.pitch = -4 * DEG; rbase.head.roll = 0;
    rbase.earL.pitch = 10 * DEG; rbase.earL.splay = 8 * DEG;
    rbase.earR.pitch = 10 * DEG; rbase.earR.splay = 8 * DEG;
    rbase.tail.lift = 25 * DEG; rbase.tail.curlUp = 50 * DEG; rbase.tail.side = 0; rbase.tail.curlSide = 0;
    rbase.eyes.open = 1.12;
    Pose r = mk(rbase, {39, 58, 9, 0.1});

    Pose gbase = Fq;
    gbase.pelvis.x = 0; gbase.pelvis.y = 28; gbase.pelvis.z = -11;
    gbase.chest.x = 0; gbase.chest.y = 19.5; gbase.chest.z = 18;
    gbase.head.x = 0; gbase.head.y = 37; gbase.head.z = 26; gbase.head.yaw = 0; gbase.head.pitch = 16 * DEG; gbase.head.roll = 0;
    gbase.earL.pitch = 28 * DEG; gbase.earL.splay = 10 * DEG;
    gbase.earR.pitch = 28 * DEG; gbase.earR.splay = 10 * DEG;
    gbase.tail.lift = 72 * DEG; gbase.tail.side = 0; gbase.tail.curlSide = 0;
    Pose g = mk(gbase, {7.5, 0, 40, 0});
    Pose C = g; C.chest.y = 18.6; C.head.y = 35.5;

    Pose wbase = Fq;
    wbase.chest.y = 28; wbase.chest.z = 14.5;
    wbase.head.x = 0; wbase.head.y = 50; wbase.head.z = 23.5; wbase.head.pitch = 4 * DEG;
    Pose w = mk(wbase, {9.5, 6, 25, 0.5});

    Seq s;
    s.add(0.0, Fq);
    s.add(0.07, V);
    s.add(0.27, r);
    s.add(0.4, g, true);
    s.add(0.56, C);
    s.add(0.78, w);
    s.add(1.0, Fq);
    s.setOver(10, 0.07); s.setOver(4, 0.03); s.setOver(5, 0.03);
    s.build();
    return s;
}
inline Pose pawBothPose(double q, double yaw) {
    static const Seq seq = buildPawBothSeq();
    Pose r = seq.eval(q);
    double g = -38 * DEG * std::sin(yaw) * ss(q, 0.04, 0.24) * (1 - ss(q, 0.28, 0.4));
    r.root.yaw += g;
    for (Pose::Leg* w : {&r.legBL, &r.legBR}) {
        double L = w->x, P = w->z;
        w->x = L * std::cos(g) - P * std::sin(g);
        w->z = P * std::cos(g) + L * std::sin(g);
    }
    const double hitT = 0.4;
    double v = q < hitT ? 0 : std::pow(clamp(1 - (q - hitT) / 0.36), 1.4);
    r.fx.impactL = r.fx.impactR = v;
    if (q >= hitT) r.fx.phase = q < 1 ? clamp((q - hitT) / 0.36) : 0;
    return r;
}

inline Seq buildPurrBase() {
    Pose Fq = idlePose(0);
    Pose q1 = Fq;
    q1.chest.y = 27; q1.head.y = 49; q1.head.pitch = 6 * DEG; q1.pelvis.y = 26; q1.tail.lift = 60 * DEG;
    Pose V = Fq;
    V.chest.y = 32; V.chest.z = 14; V.pelvis.y = 29.5; V.head.y = 57; V.head.z = 22; V.head.pitch = -7 * DEG; V.tail.lift = 90 * DEG; V.tail.curlUp = 6 * DEG;
    Pose q93 = Fq; q93.chest.y = 28.5; q93.head.y = 51;
    Seq s;
    s.add(0.0, Fq);
    s.add(0.07, q1);
    s.add(0.17, V);
    s.add(0.84, V);
    s.add(0.93, q93);
    s.add(1.0, Fq);
    s.setOver(10, 0.03); s.setOver(4, 0.02); s.setOver(5, 0.02);
    s.build();
    return s;
}
inline Pose purr360Pose(double q) {
    static const Seq Bq = buildPurrBase();
    Pose V = Bq.eval(q);
    double r = win(q, 0.07, 0.95, 0.1);
    double g = clamp((q - 0.09) / 0.8);
    double C = 0.16;
    double w = (TAU * (g < C ? (g * g) / (2 * C) : (g > 1 - C ? 1 - C - ((1 - g) * (1 - g)) / (2 * C) : g - C / 2))) / (1 - C);
    V.root.yaw = q >= 0.89 ? TAU : w;
    const double L = 6;
    double P = (V.root.yaw / TAU) * L;
    turnLegsPose(V, V.root.yaw, TAU / L, 0.56, 12, win(q, 0.08, 0.92, 0.07), {0, 0.04, 0.5, 0.54});
    double EA = 0.5 - 0.5 * cs(2 * P - 0.05);
    V.chest.y += 1.9 * r * EA;
    V.pelvis.y += 1.6 * r * (0.5 - 0.5 * cs(2 * P - 0.12));
    V.head.y += 2 * r * (0.5 - 0.5 * cs(2 * P - 0.16));
    V.head.roll += 7 * DEG * r * sn(P - 0.1);
    V.head.yaw += 14 * DEG * r;
    V.chest.roll += 4 * DEG * r * sn(P);
    V.pelvis.roll -= 4 * DEG * r * sn(P);
    V.tail.wave += 0.1 * r;
    V.tail.phase = -TAU * 9 * q;
    V.tail.curlSide += 9 * DEG * r * std::sin(TAU * 17 * q) - 10 * DEG * r * win(q, 0.1, 0.9, 0.15);
    V.eyes.happy = ss(q, 0.09, 0.14) * (1 - ss(q, 0.9, 0.95));
    V.fx.purr = r;
    V.fx.hearts = win(q, 0.16, 0.97, 0.1);
    V.fx.phase = q < 1 ? frac(q * 2) : 0;
    return V;
}

inline Seq buildSpinSeq() {
    Pose Fq = idlePose(0);
    Pose q = Fq;
    q.legFL = {14, 0, 19, 0}; q.legFR = {-14, 0, 19, 0};
    q.legBL = {14, 0, -19, 0}; q.legBR = {-14, 0, -19, 0};
    Pose V = Fq;
    V.root.yaw = -26 * DEG;
    V.chest.y = 22; V.pelvis.y = 21;
    V.head.y = 42; V.head.yaw = -14 * DEG;
    V.tail.side = 20 * DEG; V.tail.curlSide = 40 * DEG;
    V.earL.pitch = 8 * DEG; V.earR.pitch = 8 * DEG;

    Pose r = q;
    r.chest.y = 26; r.pelvis.y = 24;
    r.head.y = 48; r.head.pitch = -2 * DEG;
    r.earL.pitch = 8 * DEG; r.earL.splay = 14 * DEG;
    r.earR.pitch = 8 * DEG; r.earR.splay = 14 * DEG;
    r.tail.lift = 30 * DEG; r.tail.curlUp = 10 * DEG; r.tail.side = -25 * DEG; r.tail.curlSide = -95 * DEG;
    r.eyes.dizzy = 0.7;

    Pose g = q;
    g.root.roll = -10 * DEG;
    g.chest.x = 6; g.chest.y = 24;
    g.pelvis.x = 3; g.pelvis.y = 22;
    g.head.x = 12; g.head.y = 44; g.head.roll = -18 * DEG; g.head.pitch = 4 * DEG;
    g.tail.lift = 45 * DEG; g.tail.side = 25 * DEG; g.tail.curlSide = 60 * DEG;
    g.eyes.dizzy = 1;
    g.legFR = {-14, 9, 21, 0.3};
    g.legBR.y = 4;

    Pose C = q;
    C.root.roll = 13 * DEG; C.root.yaw = -10 * DEG;
    C.chest.x = -6; C.chest.y = 25;
    C.pelvis.x = -4; C.pelvis.y = 22;
    C.head.x = -14; C.head.y = 45; C.head.roll = 20 * DEG; C.head.pitch = -6 * DEG;
    C.tail.lift = 60 * DEG; C.tail.side = -20 * DEG; C.tail.curlSide = -50 * DEG;
    C.eyes.dizzy = 1;
    C.legFL = {18, 17, 22, 0.2};
    C.legBL.y = 9; C.legBL.x = 17;

    Pose w = Fq;
    w.root.roll = 90 * DEG; w.root.yaw = -30 * DEG; w.root.x = 24; w.root.z = 6; w.root.y = 7;
    w.chest.y = 25; w.chest.z = 11; w.pelvis.y = 25;
    w.head.x = -2; w.head.y = 38; w.head.z = 27; w.head.yaw = 8 * DEG; w.head.pitch = 40 * DEG;
    w.legFL = {12, -6, 18, 0};
    w.legFR = {-6, -8, 23, 0};
    w.legBL = {12, -6, -18, 0};
    w.legBR = {-6, -8, -23, 0};
    w.tail.lift = 25 * DEG; w.tail.side = -10 * DEG; w.tail.curlUp = 25 * DEG; w.tail.curlSide = 0;
    w.eyes.dizzy = 1;

    Pose L = w;
    L.root.roll = 150 * DEG; L.root.yaw = -35 * DEG; L.root.x = 12; L.root.z = 9; L.root.y = 9;
    L.head.y = 34; L.head.yaw = -25 * DEG; L.head.pitch = 62 * DEG;
    L.legFL = {24, -13, 13, 0};
    L.legFR = {-24, -9, 12, 0}; L.legFR.z = 12;
    L.legBL = {26, -8, -22, 0};
    L.legBR = {-18, -13, -22, 0};
    L.tail.side = 0; L.tail.curlUp = -20 * DEG; L.tail.curlSide = -55 * DEG;

    Pose P = L;
    P.root.roll = 162 * DEG; P.root.y = 13;
    P.head.pitch = 50 * DEG;
    P.legFL = {28, -14, 18, 0};
    P.legBL = {30, -8, -28, 0};
    P.legFR = {-23, -10, 12, 0};
    P.legBR = {-21, -14, -22, 0};
    P.tail.curlUp = 20 * DEG;

    Pose EA = Fq;
    EA.root.roll = 34 * DEG; EA.root.yaw = -14 * DEG; EA.root.x = 8; EA.root.y = 3;
    EA.chest.y = 18; EA.pelvis.y = 17;
    EA.head.x = 5; EA.head.y = 37; EA.head.z = 21; EA.head.pitch = 14 * DEG; EA.head.roll = -16 * DEG;
    EA.eyes.dizzy = 0.5;
    EA.legFL.x = 15; EA.legFL.z = 20;
    EA.legFR.x = -6; EA.legFR.z = 17;
    EA.legBL.x = 14;
    EA.legBR.x = -7;

    Pose Z = q;
    Z.chest.y = 25; Z.pelvis.y = 23.5; Z.head.y = 46; Z.head.pitch = 5 * DEG;

    Seq s;
    s.add(0.0, Fq);
    s.add(0.05, V);
    s.add(0.13, r);
    s.add(0.34, r);
    s.add(0.43, g);
    s.add(0.51, C);
    s.add(0.57, w, true);
    s.add(0.61, P);
    s.add(0.65, L);
    s.add(0.82, L);
    s.add(0.885, EA);
    s.add(0.925, Z);
    s.add(1.0, Fq);
    s.setOver(10, 0.02); s.setOver(4, 0.012); s.setOver(5, 0.012);
    s.build();
    return s;
}
inline double spinRA(double q) {
    static const std::array<double, 201> prefix = [] {
        std::array<double, 201> r{};
        for (int g = 0; g < 200; g++) {
            double x = (g + 0.5) / 200.0;
            double V = std::min(1.0, x / 0.14) * std::pow(1.0 - x, 0.75);
            r[g + 1] = r[g] + V;
        }
        return r;
    }();
    double C = clamp((q - 0.05) / (0.4 - 0.05)) * 200.0;
    double w = std::min(199.0, std::floor(C));
    int wi = (int)w;
    double v = prefix[wi] + (prefix[wi + 1] - prefix[wi]) * (C - w);
    return (3 * TAU * v) / prefix[200];
}
inline Pose spinFallPose(double q) {
    static const Seq seq = buildSpinSeq();
    static const std::array<double, 4> wq = {0.0, 0.04, 0.5, 0.54};
    Pose q1 = seq.eval(q);
    {
        double Vx = q1.root.x, Vz = q1.root.z;
        double c = std::cos(q1.root.roll), s = std::sin(q1.root.roll);
        q1.root.x = q1.root.z = 0;
        for (Pose::Body* b : {&q1.pelvis, &q1.chest}) { b->x += Vx * c; b->y -= Vx * s; b->z += Vz; }
        q1.head.x += Vx * c; q1.head.y -= Vx * s; q1.head.z += Vz;
        for (Pose::Leg* l : {&q1.legFL, &q1.legFR, &q1.legBL, &q1.legBR}) { l->x += Vx * c; l->y -= Vx * s; l->z += Vz; }
    }
    Pose& V = q1;
    double r = clamp((q - 0.05) / (0.4 - 0.05));
    double g = spinRA(q);
    double C = win(q, 0.07, 0.43, 0.05);
    V.root.yaw += g;
    turnLegsPose(V, g, TAU * 0.42, 0.5, 12, C, wq);
    V.root.x += 3.5 * C * std::sin(g);
    V.root.z += 3.5 * C * std::cos(g);
    V.root.roll += 6 * DEG * C * sn(r * 3);
    V.head.roll += 9 * DEG * C * sn(r * 3 - 0.12);
    double w = win(q, 0.64, 0.85, 0.05);
    double L = (q - 0.64) / 0.115;
    V.legFL.z += 3.5 * w * sn(L);
    V.legBL.z += 3 * w * sn(L - 0.3);
    V.legFR.z += 2 * w * sn(L - 0.5);
    V.legBR.y += 2 * w * sn(L - 0.2);
    V.head.roll += 7 * DEG * w * sn(L * 0.5);
    V.tail.curlUp += 40 * DEG * bump(q, 0.745, 0.05);
    V.eyes.dizzy = ss(q, 0.12, 0.2) * (1 - ss(q, 0.885, 0.9));
    wakeTurnPose(V, q, 0.885, 0.985, 3.0);
    V.eyes.phase = q < 0.92 ? 3 * q * TAU : 0;
    V.fx.stars = ss(q, 0.52, 0.6) * (1 - ss(q, 0.85, 0.9));
    V.fx.phase = q < 0.95 ? frac(q * 3) : 0;
    return V;
}

inline Pose stretchPose(double q, double V) {
    double r = clamp(V / 34.0);
    double g = 0.5 - 0.5 * cs(2 * q);
    double C = 0.5 - 0.5 * cs(q);
    Pose w = idlePose(0);
    w.pelvis.x = 0; w.pelvis.y = 32 - 2 * r; w.pelvis.z = -20 - 1.5 * C;
    w.chest.x = 0; w.chest.y = 15.5 + 8 * r + 0.6 * g; w.chest.z = 11 - C;
    w.head.x = 0; w.head.y = 32 + 27 * r + 0.8 * g; w.head.z = 21 - 9 * r - C;
    w.head.yaw = 0; w.head.roll = 3 * DEG * sn(q); w.head.pitch = (4 - 2 * r) * DEG;
    w.earL.pitch = 14 * DEG; w.earL.splay = 8 * DEG;
    w.earR.pitch = 14 * DEG; w.earR.splay = 8 * DEG;
    w.tail.lift = 74 * DEG; w.tail.curlUp = 34 * DEG;
    w.tail.side = 12 * DEG * sn(q);
    w.tail.curlSide = 34 * DEG * sn(q - 0.14);
    for (int L : {1, -1}) {
        Pose::Leg& P = L > 0 ? w.legFL : w.legFR;
        Pose::Leg& EA = L > 0 ? w.legBL : w.legBR;
        P.x = L * (6.5 - r); P.y = V; P.z = 40; P.curl = 0;
        EA.z = -22;
    }
    w.eyes.open = 1 - bump(q, 0.5, 0.05);
    return w;
}

inline Pose meowPose(double q) {
    Pose p = idlePose(0);
    double V = ss(q, 0.03, 0.17) * (1 - ss(q, 0.72, 0.95)) - 0.16 * bump(q, 0.03, 0.05);
    double C = V * 1.0; // .6+.4*1
    double w = clamp(V, 0, 1);
    double L = std::max(0.0, V);
    double g = q * 1.1;
    p.pelvis.y += -1.5 * C;
    p.chest.y += 3 * C; p.chest.z += 1.5 * C;
    p.head.y += 6 * C; p.head.z += 3 * C; p.head.pitch += -19 * DEG * C;
    p.earL.pitch += 20 * DEG * C; p.earL.splay += 16 * DEG * C;
    p.earR.pitch += 20 * DEG * C; p.earR.splay += 16 * DEG * C;
    p.tail.lift += 16 * DEG * C; p.tail.curlUp += -22 * DEG * C;
    p.mouth.open = std::max(p.mouth.open, w * (0.62 + 0.38) * (1 + 0.07 * std::sin(g * 41)));
    p.head.x += 0.5 * L * std::sin(g * 67);
    p.head.roll += 1.6 * DEG * L * std::sin(g * 53);
    p.eyes.happy = std::max(p.eyes.happy, ss(V, 0.3, 0.7));
    p.fx.meow = std::max(p.fx.meow, w);
    p.fx.loud = 1;
    p.fx.boil = (int)std::floor(g * 7) % 3;
    return p;
}

inline Pose rollPose(double q) {
    Pose V = restPose();
    V.root.pivotY = 22;
    V.pelvis.y = 18; V.pelvis.z = -10;
    V.chest.y = 26; V.chest.z = 0;
    V.head.y = 21; V.head.z = 14; V.head.pitch = 32 * DEG;
    V.legFL = {7, 3, 6, 1};
    V.legFR = {-7, 3, 6, 1};
    V.legBL = {9, 2, -2, 1};
    V.legBR = {-9, 2, -2, 1};
    V.tail.lift = -115 * DEG; V.tail.curlUp = -120 * DEG; V.tail.ground = 0;
    double r = TAU * q;
    V.root.pitch = r;
    double g = std::pow(0.5 + 0.5 * std::cos(r - 130 * DEG), 1.5);
    V.earL.pitch = V.earR.pitch = (10 + 85 * g) * DEG;
    V.root.y = 2 * g;
    V.shadow.scale = 1 - 0.06 * g;
    return V;
}

struct ClipInfo { const char* key; const char* label; double duration; bool loop; int frames; int dirs; int count; };
inline const ClipInfo* clipTable() {
    static const ClipInfo t[] = {
        {"idle", "Idle", 4, true, 32, 16, 6},
        {"walk", "Walk", 0.72, true, 16, 16, 24},
        {"run", "Run", 0.44, true, 12, 16, 20},
        {"sit", "Sit", 4, true, 32, 1, 18},
        {"loading", "Loading", 3.2, true, 32, 1, 18},
        {"lieDown", "Lie down", 2.1, false, 32, 1, 40},
        {"sleep", "Sleep", 3.6, true, 32, 1, 36},
        {"wake", "Wake up", 2.8, false, 42, 1, 26},
        {"pawLeft", "Left paw", 0.42, false, 16, 8, 15},
        {"pawRight", "Right paw", 0.42, false, 16, 8, 15},
        {"pawBoth", "Both paws", 0.52, false, 20, 8, 18},
        {"spinFall", "Spin and fall", 3.6, false, 48, 1, 74},
        {"purr360", "Purr and turn", 2.6, false, 40, 1, 56},
        {"stretch", "Stretch", 2.8, true, 24, 16, 8},
        {"meow", "Meow", 1.1, false, 28, 1, 28},
        {"roll", "Roll", 0.64, true, 24, 1, 26},
    };
    return t;
}
inline const ClipInfo* findClip(const std::string& key) {
    for (int i = 0; i < 16; i++) if (key == clipTable()[i].key) return &clipTable()[i];
    return nullptr;
}

// CatRig stylePose from Windows/native/skins.cjs (panda / maodie body language).
inline void applyStylePose(const char* coat, const std::string& key, double t, Pose& p) {
    if (!coat) return;
    bool panda = std::strcmp(coat, "panda") == 0;
    if (!panda && std::strcmp(coat, "maodie") != 0) return;
    bool swipe = key.rfind("paw", 0) == 0, sit = key == "sit";
    auto pulse = [&](double a, double b, double c, double d) { return ss(t, a, b) * (1 - ss(t, c, d)); };
    double reaction = swipe ? pulse(.02, .25, .63, .97) : (sit && !panda ? pulse(.04, .115, .20, .294) : 0);
    double awake = std::min(1.0, p.eyes.open * 1.7);
    p.reaction = reaction;
    if (panda) {
        p.tail.side += .76; p.tail.lift *= .28; p.tail.curlUp *= .4;
        if (sit) {
            p.root.yaw += .53;
            for (double side : {1.0, -1.0}) {
                Pose::Leg& leg = side == 1 ? p.legFL : p.legFR;
                leg.x = side * 11; leg.y = 14 + 2 * std::sin(t * 12 + side); leg.z = 21; leg.curl = .4;
            }
            p.head.roll += .07 * std::sin(t * 12);
        }
    } else {
        p.earL.fold = p.earR.fold = reaction;
        if (key == "idle") p.eyes.open *= .82;
        if (key == "idle" || swipe || key == "walk" || key == "run") {
            double side = std::pow(std::max(0.0, std::cos(p.root.yaw)), 5.0);
            p.tail.side += 1.92 * side; p.tail.lift = p.tail.lift * (1 - side) - .63 * side;
            p.tail.curlUp *= 1 - .2 * side;
        }
        if (sit) p.head.roll *= .24;
    }
    if (key == "idle" || key == "sit" || key == "walk" || key == "run" || key == "stretch" || swipe) {
        double yaw = p.head.yaw + p.root.yaw;
        double turn = swipe ? .46 + reaction * .42 : ((key == "idle" || sit) ? .82 : .31);
        p.head.yaw -= std::sin(yaw) * turn;
        p.head.pitch -= awake * (swipe ? .28 : ((key == "idle" || sit) ? .32 : .16));
        if (swipe || sit) {
            p.head.pitch += (panda ? -.40 : -.585 - p.head.pitch) * reaction;
            p.head.roll += reaction * (panda ? .26 : -.035);
            p.head.y += reaction * (panda ? 3 : 6);
        }
    }
}

// ---------------- exact canine clip curves (Resources/cat.js own.dog + Y traits) ----------------
inline void dogTailGA(Pose& s, double t, double l, double q) {
    s.tail.side += q * sn(l * t);
    s.tail.curlSide += q * 1.1 * (sn(l * t - 0.16) + sn(0.16));
}
inline void dogEarPA(Pose& s, double a, double b, double p = 0) {
    s.earL.splay += a; s.earR.splay += b; s.earL.pitch += p; s.earR.pitch += p;
}
inline void dogMouthKA(Pose& s, double t, double l, double q) {
    s.mouth.open = std::max(s.mouth.open, t * (0.5 + 0.1 * sn(q * l)));
}
inline void dogTurnPq(Pose& s, double t, double l, double q, double V) {
    if (t <= l || t >= q) return;
    double r = (t - l) / (q - l);
    double g = std::pow(std::sin(PI * r), 1.2);
    double C = sn(V * r), w = sn(V * r - 0.17);
    s.head.roll += 17 * DEG * g * C; s.head.yaw += 14 * DEG * g * C;
    s.chest.roll += 6 * DEG * g * sn(V * r - 0.1);
    s.pelvis.roll += 5 * DEG * g * sn(V * r - 0.22);
    dogEarPA(s, g * (0.55 - 0.5 * w), g * (0.55 + 0.5 * w));
    s.tail.side -= 0.3 * g * sn(V * r - 0.3);
    s.eyes.open *= 1 - 0.95 * ss(r, 0, 0.2) * (1 - ss(r, 0.8, 1));
}
inline double dogScreamEnvelope(double q) {
    return ss(q, 0.03, 0.17) * (1 - ss(q, 0.72, 0.95)) - 0.16 * bump(q, 0.03, 0.05);
}
inline void dogScreamApply(Pose& q, double V, double amp, double g) {
    double C = V * (0.6 + 0.4 * amp), w = std::fabs(V), L = std::max(0.0, V) * amp;
    q.pelvis.y += -1.5 * C; q.chest.y += 3 * C; q.chest.z += 1.5 * C;
    q.head.y += 6 * C; q.head.z += 3 * C; q.head.pitch += -19 * DEG * C;
    q.earL.pitch += 20 * DEG * C; q.earL.splay += 16 * DEG * C;
    q.earR.pitch += 20 * DEG * C; q.earR.splay += 16 * DEG * C;
    q.tail.lift += 16 * DEG * C; q.tail.curlUp += -22 * DEG * C;
    q.mouth.open = std::max(q.mouth.open, w * (0.62 + 0.38 * amp) * (1 + 0.07 * std::sin(g * 41)));
    q.head.x += 0.5 * L * std::sin(g * 67);
    q.head.roll += 1.6 * DEG * L * std::sin(g * 53);
    q.eyes.happy = std::max(q.eyes.happy, ss(V, 0.3, 0.7));
    q.fx.meow = std::max(q.fx.meow, w); q.fx.loud = amp;
    q.fx.boil = std::fmod(std::floor(g * 7), 3.0);
}
inline Pose dogSleepBase() {
    Pose w = idlePose(0);
    w.pelvis = {0, 11.5, -15, 0}; w.chest = {0, 12, 6, 0};
    w.head = {3, 21.8, 21, 20*DEG, 9*DEG, 7*DEG};
    w.earL.pitch = w.earL.splay = 0; w.earR.pitch = w.earR.splay = 0;
    w.legFL = {13,0,45,0}; w.legFR = {-9,0,43,0}; w.legBL = {21,0,-9,0}; w.legBR = {-20,0,-10,0};
    w.tail = {-8*DEG, 66*DEG, 0, 62*DEG, 0, 0, 1};
    w.eyes.open = 0; w.shadow.scale = 1.05;
    return w;
}
inline Pose dogBq(double s) {
    Pose t = dogSleepBase();
    double l = 0.5 - 0.5 * cs(s);
    t.root.squash = 1 + 0.035 * l; t.chest.y += 1.4 * l; t.pelvis.y += l;
    t.head.y += 0.6 * (0.5 - 0.5 * cs(s - 0.08));
    double q = bump(s, 0.7, 0.03) + 0.7 * bump(s, 0.77, 0.03);
    t.earL.splay += 0.25 * q; t.tail.curlSide += 16 * DEG * q;
    t.fx.zzz = 1; t.fx.phase = s;
    return t;
}
inline Seq dogWakeSeq() {
    Pose ZA = idlePose(0), $q = dogBq(0), sit0 = sitPose(0);
    Pose s = sit0; s.head.pitch = 3 * DEG;
    Pose t = ZA; t.pelvis.y=21; t.pelvis.z=-14; t.chest.y=21; t.chest.z=11;
    t.head.y=38; t.head.z=21; t.head.yaw=16*DEG; t.head.pitch=17*DEG;
    t.tail.lift=34*DEG; t.tail.curlUp=40*DEG;
    Pose l = $q; l.pelvis.y=13; l.chest.y=13.5; l.chest.z=6;
    l.head.x=1; l.head.y=33; l.head.z=23; l.head.yaw=12*DEG; l.head.pitch=4*DEG; l.head.roll=2*DEG;
    l.eyes.open=0.6; l.fx.zzz=0;
    Pose q = $q; q.root.squash=0.95; q.head.y=20.5; q.fx.zzz=0;
    Pose l81 = l; l81.head.y = 32;
    Seq sq;
    sq.add(0.0, ZA); sq.add(0.15, s); sq.add(0.19, s); sq.add(0.29, t); sq.add(0.6, t);
    sq.add(0.75, l); sq.add(0.81, l81); sq.add(0.92, q); sq.add(1.0, $q);
    sq.setOver(10, 0.03); sq.setOver(4, 0.02); sq.setOver(5, 0.02); sq.setOver(3, 0.015);
    sq.build();
    return sq;
}
inline Pose dogWakeSeqPose(double s) {
    static const Seq sq = dogWakeSeq();
    return sq.eval(s);
}
// Resources/cat.js own.dog.wake (rV): sleep -> sit up -> idle.
inline Seq dogWakeUpSeq() {
    Pose ZA = idlePose(0), $q = dogBq(0);
    Pose s = $q;
    s.head.y = 30; s.head.z = 25; s.head.yaw = 10 * DEG; s.head.pitch = 2 * DEG; s.head.roll = 8 * DEG;
    s.eyes.open = 0.6; s.fx.zzz = 0;
    Pose t = ZA;
    t.pelvis.y = 22; t.pelvis.z = -15;
    t.chest.y = 17; t.chest.z = 7;
    t.head.y = 37; t.head.z = 20; t.head.pitch = 4 * DEG;
    t.legFL.z = 24; t.legFR.z = 24;
    t.eyes.open = 0.7;
    Pose l = ZA;
    l.pelvis.y = 32; l.pelvis.z = -18;
    l.chest.y = 13; l.chest.z = 7;
    l.head.y = 30; l.head.z = 20; l.head.pitch = -8 * DEG;
    l.legFL.x = 11; l.legFL.z = 38;
    l.legFR.x = -11; l.legFR.z = 38;
    l.legBL.x = 11; l.legBL.z = -18;
    l.legBR.x = -11; l.legBR.z = -18;
    l.tail.lift = 70 * DEG;
    l.eyes.open = 0;
    Pose q = l;
    q.pelvis.y = 33.5; q.pelvis.z = -19;
    q.chest.y = 11.5;
    q.head.y = 28.5; q.head.pitch = -15 * DEG;
    q.legFL.z = 40; q.legFR.z = 40;
    q.mouth.open = 0.75;
    Pose V = ZA;
    V.chest.y = 30.5; V.chest.z = 15;
    V.head.y = 54; V.head.z = 24;
    V.eyes.open = 0.8;
    Pose s2 = s; s2.head.y = 31; s2.head.roll = -4 * DEG;
    Seq sq;
    sq.add(0.0, $q); sq.add(0.13, s); sq.add(0.2, s2);
    sq.add(0.34, t); sq.add(0.46, l); sq.add(0.59, q); sq.add(0.72, V);
    sq.add(0.92, ZA); sq.add(1.0, ZA);
    sq.setOver(10, 0.03); sq.setOver(4, 0.02); sq.setOver(5, 0.02);
    sq.build();
    return sq;
}
inline Pose dogWakeUpSeqPose(double s) {
    static const Seq sq = dogWakeUpSeq();
    return sq.eval(s);
}
inline Pose dogWake(double s) {
    Pose t = dogWakeUpSeqPose(s);
    t.fx.zzz = 1 - ss(s, 0, 0.09); t.fx.phase = 0;
    t.legFL.y += 4*bump(s,0.27,0.05) + 3*bump(s,0.4,0.05) + 5*bump(s,0.66,0.05);
    t.legFR.y += 4*bump(s,0.31,0.05) + 3*bump(s,0.43,0.05) + 5*bump(s,0.7,0.05);
    t.eyes.open *= 1 - bump(s, 0.17, 0.03);
    dogTurnPq(t, s, 0.71, 0.9, 4);
    t.tail.side += 0.45*win(s,0.46,0.7,0.06)*sn(s*20) + 0.4*win(s,0.88,1,0.05)*sn(s*20);
    return t;
}
inline Pose dogLieDown(double s) {
    static const Seq sq = dogWakeSeq();
    Pose t = sq.eval(s);
    double l = ss(s, 0.22, 0.68) * 0.45 + clamp((s - 0.22) / 0.46) * 0.55;
    double q = TAU * l, V = win(s, 0.21, 0.69, 0.08);
    t.root.yaw = q;
    turnLegsPose(t, q, TAU / 4, 0.56, 8, V, {0, 0.04, 0.5, 0.54});
    double r = (q / TAU) * 4;
    t.chest.y += 1.2 * V * cs(2 * r);
    t.pelvis.y += 1.1 * V * cs(2 * r - 0.2);
    t.head.y += 1.5 * V * cs(2 * r - 0.15);
    t.pelvis.roll += 4 * DEG * V * sn(r);
    dogEarPA(t, 0.12 * V * (1 + cs(2 * r - 0.3)), 0.12 * V * (1 + cs(2 * r - 0.3)));
    double bb = 0.35 * bump(s, 0.91, 0.06);
    dogEarPA(t, bb, bb);
    t.tail.side += 0.3 * win(s, 0.02, 0.26, 0.06) * sn(s * 14);
    t.fx.zzz = ss(s, 0.93, 1); t.fx.phase = 0;
    return t;
}
inline Pose dogStretch(double s) {
    double V = clamp(24.0 / 34.0); // golden stretches with frame count 24
    Pose q = stretchPose(s, 24);
    q.head.y += 3.5 - 2 * V;
    q.head.pitch -= 9 * DEG;
    q.head.roll += 5 * DEG * sn(s);
    q.pelvis.y += 1.2 * (0.5 - 0.5 * cs(4 * s));
    q.earL.pitch = q.earR.pitch = 0.04;
    q.earL.splay = q.earR.splay = 0.08 + 0.06 * cs(4 * s - 0.2);
    q.tail.side = 0; q.tail.curlSide = 0;
    dogTailGA(q, s, 8, 34 * DEG);
    q.pelvis.x += 1.5 * sn(8 * s - 0.1);
    dogMouthKA(q, 1, s, 8);
    return q;
}
inline Pose dogScream(Pose s, double t, double amp, double qph) {
    double r = qph / 0.36;
    double g = std::pow(0.5 - 0.5 * cs(r - 0.02), 0.7);
    double C = clamp(t);
    double w = s.mouth.open, L = s.eyes.happy;
    s.mouth.open = 0;
    dogScreamApply(s, t * (0.3 + 0.7 * g), amp, qph);
    s.mouth.open = lerp(w, C * (0.3 + 0.75 * g) * (0.7 + 0.3 * amp), ss(C, 0, 0.3));
    s.fx.meow = std::max(s.fx.meow, C);
    s.eyes.happy = std::max(L, ss(C, 0.3, 0.7));
    double P = C * (0.55 + 0.45 * amp);
    s.head.pitch -= 5 * DEG * P * g; s.head.z += 2.5 * P * g;
    s.chest.y += 1.5 * P * g; s.pelvis.y -= P * g;
    s.earL.pitch = s.earR.pitch = lerp((s.earL.pitch + s.earR.pitch) / 2, 0.15, C);
    s.earL.splay = s.earR.splay = lerp((s.earL.splay + s.earR.splay) / 2,
        0.1 + 0.6 * std::pow(0.5 - 0.5 * cs(r - 0.2), 0.7), C);
    return s;
}
inline Pose dogIdleClip(double s, const Pose& base) {
    Pose q = base;
    dogTailGA(q, s, 9, 24 * DEG);
    q.head.roll += 12 * DEG * win(s, 0.4, 0.8, 0.09);
    q.head.y -= win(s, 0.4, 0.8, 0.09);
    q.pelvis.x += 0.8 * sn(9 * s);
    return q;
}
inline Pose dogOwnClip(const std::string& key, double s, const Pose& base, const Pose& idle0) {
    Pose q = base;
    if (key == "idle") return dogIdleClip(s, base);
    if (key == "walk") {
        dogTailGA(q, s, 2, 26 * DEG);
        double V = 0.5 + 0.5 * cs(2 * s - 0.55);
        q.earL.pitch = q.earR.pitch = 0.05;
        dogEarPA(q, 0.05 + 0.2 * V, 0.05 + 0.2 * V);
        q.pelvis.roll += 2 * DEG * sn(2 * s);
        return q;
    }
    if (key == "run") {
        double V = 0.5 + 0.5 * cs(s - 0.72);
        q.earL.pitch = q.earR.pitch = 0.75 - 0.35 * V;
        q.earL.splay = q.earR.splay = 0.15 + 0.75 * V;
        q.tail.lift += 12 * DEG; q.tail.curlUp += 10 * DEG;
        dogMouthKA(q, 1, s, 1);
        return q;
    }
    if (key == "sit") {
        double V = win(s, 0.05, 0.93, 0.05);
        q.earR.splay = q.earR.pitch = 0;
        q.tail.curlSide = -100 * DEG; q.tail.side = 128 * DEG; q.tail.curlUp = 0;
        dogTailGA(q, s, 10, 17 * DEG);
        q.chest.y += 0.5 * V * (0.5 - 0.5 * cs(16 * s));
        dogMouthKA(q, V, s, 16);
        q.head.pitch -= 4 * DEG * V;
        return q;
    }
    if (key == "loading") {
        double V = win(s, 0.1, 0.48, 0.08), r = win(s, 0.56, 0.94, 0.08);
        q.head.roll += 3 * DEG * V - 17 * DEG * r;
        q.head.pitch += 7 * DEG; q.head.x += 1.5 * V - 2 * r; q.head.yaw -= 8 * DEG * r;
        q.earL.splay = q.earR.splay = 0;
        double b = 0.14 * (bump(s, 0.19, 0.07) + bump(s, 0.65, 0.07));
        dogEarPA(q, b, b);
        q.tail.curlSide = -100 * DEG; q.tail.side = 128 * DEG;
        dogTailGA(q, s, 5, 13 * DEG);
        return q;
    }
    if (key == "lieDown") return dogLieDown(s);
    if (key == "sleep") return dogBq(s);
    if (key == "wake") return dogWake(s);
    if (key == "purr360") {
        double V = win(s, 0.05, 0.97, 0.09), r = 0.5 + 0.5 * cs(12 * s - 0.2);
        q.fx.purr = 0; q.tail.wave = 0; q.tail.curlSide = 0;
        q.tail.lift = lerp(q.tail.lift, 62 * DEG, V);
        q.tail.curlUp = lerp(q.tail.curlUp, 45 * DEG, V);
        q.tail.side = 0;
        double g = V * sn(12 * s);
        q.tail.side += 42 * DEG * g;
        q.tail.curlSide += 50 * DEG * V * sn(12 * s - 0.15) + idle0.tail.curlSide * (1 - V);
        q.pelvis.x += 2.6 * g; q.pelvis.roll -= 6 * DEG * g; q.chest.x -= 1.2 * g;
        dogEarPA(q, 0.1 * V + 0.4 * V * r, 0.1 * V + 0.4 * V * r);
        dogMouthKA(q, win(s, 0.1, 0.92, 0.07), s, 9);
        return q;
    }
    if (key == "spinFall") {
        double V = win(s, 0.07, 0.46, 0.06);
        dogEarPA(q, 0.75 * V, 0.75 * V);
        q.earL.pitch *= 1 - V; q.earR.pitch *= 1 - V;
        dogMouthKA(q, win(s, 0.6, 0.87, 0.04), s, 14);
        return q;
    }
    if (key == "stretch") return dogStretch(s);
    if (key == "meow") return dogScream(idle0, dogScreamEnvelope(s), 1, s * 1.1);
    if (key == "roll") {
        double V = std::pow(0.5 + 0.5 * std::cos(TAU * s - 130 * DEG), 1.5);
        q.root.y = 2 * V; q.shadow.scale = 1 - 0.06 * V;
        q.earL.pitch = q.earR.pitch = 2;
        q.earL.splay = q.earR.splay = -0.1;
        return q;
    }
    return q;
}
inline void dogWrapper(const std::string& coat, const std::string& key, double t, Pose& s) {
    bool pug = coat == "pug", dach = coat == "dachshund";
    if (pug) {
        static const struct { const char* k; double f, a; double w0, w1; int hasW; } DA[] = {
            {"idle",9,0.34,0,0,0},{"walk",2,0.3,0,0,0},{"run",2,0.2,0,0,0},
            {"sit",10,0.36,0,0,0},{"loading",5,0.26,0,0,0},{"stretch",8,0.5,0,0,0},
            {"purr360",12,0.6,0.05,0.97,1},{"wake",20,0.4,0.46,1,1},{"lieDown",14,0.3,0.02,0.26,1}
        };
        double r = 0, g = 0, C = 0;
        for (auto& d : DA) if (key == d.k) {
            r = d.a * (d.hasW ? win(t, d.w0, d.w1, 0.06) : 1);
            g = sn(d.f * t) * r;
            C = (sn(d.f * t - 0.12) - (d.hasW ? 0 : sn(-0.12))) * r;
        }
        s.tail.lift = 0.05; s.tail.curlUp = 5.5; s.tail.side = g;
        s.tail.curlSide = 0.12 + 0.5 * C; s.tail.wave = 0; s.tail.phase = 0; s.tail.ground = 0;
        if (key == "sit" || key == "loading") { s.tail.lift = 0; s.tail.curlUp = 4.4; }
        if (key == "roll") { s.tail.lift = 1.4; s.tail.curlUp = 6; }
        if (key == "sit") s.head.roll += 17*DEG*win(t,0.2,0.44,0.05) - 15*DEG*win(t,0.58,0.8,0.05);
        if (key == "walk" || key == "run") {
            double q = sn(t - 0.1) * (key == "walk" ? 1 : 0.5);
            s.pelvis.roll += 6 * DEG * q; s.pelvis.x += 1.6 * q; s.chest.roll += 4 * DEG * q;
        }
    } else if (dach) {
        if (key == "idle") {
            double q = win(t, 0.28, 0.92, 0.25);
            s.head.roll -= 12 * DEG * q; s.head.y -= 7 * q; s.head.z += 2 * q;
            s.head.pitch += DEG * q * (17 + 4 * sn(9 * t));
            s.head.yaw += 14 * DEG * q * sn(4 * t);
        }
        if (key == "roll") {
            s.pelvis.y += 10; s.chest.y += 10; s.head.y += 10;
            s.pelvis.z += 8; s.chest.z -= 8; s.head.z -= 8; s.head.z -= 4; s.head.pitch += 0.25;
        }
    }
    }

inline void applyDogStylePose(const char* coat, const std::string& clip, double t, Pose& p) {
    if (!coat) return;
    std::string c(coat);
    if (c != "dog" && c != "pug" && c != "dachshund") return;
    Pose idle0 = idlePose(0);
    bool isPugDach = c == "pug" || c == "dachshund";
    if (clip == "meow") {
        Pose base = idle0;
        if (isPugDach) {
            base = dogOwnClip("idle", 0, idle0, idle0);
            dogWrapper(c, "idle", 0, base);
        }
        p = dogScream(base, dogScreamEnvelope(t), 1, t * 1.1);
        return;
    }
    if (clip == "stretch") {
        p = dogStretch(t);
        if (isPugDach) dogWrapper(c, "stretch", t, p);
        return;
    }
    p = dogOwnClip(clip, t, p, idle0);
    dogWrapper(c, clip, t, p);
}

// ---- upstream golden retriever trait (animals.js moves("golden")) ----
inline void goldenRetrieverTrait(Pose& D, const std::string& K, double Aq) {
    auto YV = [&](double MV, double EV) {
        double bq = EV * sn(MV * Aq);
        D.pelvis.x += bq; D.pelvis.roll -= 0.045 * bq; D.chest.x -= 0.4 * bq;
    };
    if (K != "roll") { D.tail.lift = D.tail.lift * 0.28 - 0.16; D.tail.curlUp *= 0.3; D.tail.curlSide *= 0.7; }
    if (K == "idle") YV(9, 1.8);
    if (K == "walk") YV(2, 0.9);
    if (K == "sit") {
        double MV = win(Aq, 0.05, 0.93, 0.05);
        D.mouth.open = std::max(D.mouth.open, MV * (0.92 + 0.08 * sn(8 * Aq)));
        D.head.pitch -= 5 * DEG * MV;
        D.eyes.happy = win(Aq, 0.5, 0.86, 0.04);
        D.pelvis.x += 0.9 * sn(10 * Aq);
    }
}
inline void applyRetrieverStylePose(const std::string& clip, double t, Pose& p) {
    Pose idle0 = idlePose(0);
    if (clip == "meow") {
        Pose base = dogOwnClip("idle", 0, idle0, idle0);
        goldenRetrieverTrait(base, "idle", 0);
        p = dogScream(base, dogScreamEnvelope(t), 1, t * 1.1);
        return;
    }
    if (clip == "stretch") {
        p = dogStretch(t);
        goldenRetrieverTrait(p, "stretch", t);
        return;
    }
    p = dogOwnClip(clip, t, p, idle0);
    goldenRetrieverTrait(p, clip, t);
}

// ---- exact hamster own clips (Resources/cat.js own.hamster) ----
inline Pose poseSubArr(const Pose& a, const Pose& b) {
    std::array<double, NP> x{}, y{}, z{};
    poseToArray(a, x.data()); poseToArray(b, y.data());
    for (int i = 0; i < NP; i++) z[i] = x[i] - y[i];
    Pose p; arrayToPose(z.data(), p); return p;
}
inline void poseAddScaled(Pose& m, const Pose& d, double k) {
    if (k == 0) return;
    std::array<double, NP> x{}, y{};
    poseToArray(m, x.data()); poseToArray(d, y.data());
    for (int i = 0; i < NP; i++) x[i] += y[i] * k;
    arrayToPose(x.data(), m);
}
inline Pose hamsterZA(Pose m) {
    m.pelvis.y += 2; m.chest.y += 6; m.head.y += 5; m.head.roll -= 0.05;
    m.legFL.x = 5.4; m.legFL.y = 21; m.legFL.z = 20.5; m.legFL.curl = 0.4;
    m.legFR.x = -5.4; m.legFR.y = 21; m.legFR.z = 20.5; m.legFR.curl = 0.4;
    return m;
}
inline Pose hamsterPA(Pose m) {
    m.pelvis.x = 2; m.pelvis.y = 22; m.pelvis.z = -7;
    m.chest.x = 0; m.chest.y = 19; m.chest.z = 3;
    m.head.x = 3; m.head.y = 8; m.head.z = 7;
    m.head.yaw = 38 * DEG; m.head.pitch = 20 * DEG; m.head.roll = 8 * DEG;
    m.legFL.x = 12; m.legFL.z = 6; m.legFL.curl = 0;
    m.legFR.x = -5; m.legFR.z = 9; m.legFR.curl = 0;
    m.tail.ground = 0;
    m.legBL.x = 11; m.legBL.z = 2;
    m.legBR.x = -9; m.legBR.z = -6;
    return m;
}
inline Pose hamsterC(Pose m, double t, double a, double b, double f) {
    m.tail.phase = 1.5 * win(t, a, b, (b - a) * 0.25) * std::sin(TAU * (f * (t - a)) / (b - a));
    return m;
}
inline Pose hamsterIdleClip(double t, const Pose& base) {
    Pose d = hamsterC(base, t, 0.08, 0.26, 5);
    if (t > 0.6) d = hamsterC(d, t, 0.76, 0.96, 6);
    d.tail.wave = 0.75 * win(t, 0.36, 0.72, 0.08) * (0.85 + 0.15 * cs(8 * t));
    return d;
}
inline Pose hamsterSitClip(double t, const Pose& base) {
    Pose d = hamsterC(hamsterZA(base), t, 0.06, 0.34, 9);
    if (t > 0.5) d = hamsterC(d, t, 0.62, 0.94, 10);
    double DA = win(t, 0.62, 0.94, 0.08) * sn(5 * t);
    double n = win(t, 0.08, 0.36, 0.08);
    d.legFL.y += 1.5 * DA; d.legFR.y -= 1.5 * DA;
    d.head.y += 1.5 * n; d.head.pitch -= 7 * DEG * n;
    return d;
}
inline Pose hamsterLoadingClip(double t, const Pose& base) {
    Pose d = hamsterZA(base);
    double DA = sn(4 * t);
    d.legFL.y += 0.8 * DA; d.legFR.y += 0.8 * DA; d.head.y += 0.5 * DA;
    return hamsterC(d, t, 0.0, 1.0, 16);
}
inline Pose hamsterSleepClip(double t, const Pose& base) {
    Pose d = hamsterPA(base);
    double DA = 0.5 - 0.5 * cs(t);
    d.pelvis.y += 3 * DA; d.chest.y += 3 * DA; d.head.y += 1.2 * DA;
    return d;
}
inline Pose hamsterLieDeltaPose() {
    Pose s = sitPose(0);
    return poseSubArr(hamsterZA(s), s);
}
inline Pose hamsterSleepDeltaPose() {
    Pose s = sleepPose(0);
    return poseSubArr(hamsterPA(s), s);
}
inline Pose hamsterLieDownClip(double t, const Pose& base) {
    Pose d = base;
    poseAddScaled(d, hamsterLieDeltaPose(), ss(t, 0.05, 0.24) * (1 - ss(t, 0.36, 0.56)));
    poseAddScaled(d, hamsterSleepDeltaPose(), ss(t, 0.56, 0.9));
    return d;
}
inline Pose hamsterWakeClip(double t, const Pose& base) {
    Pose d = base;
    poseAddScaled(d, hamsterSleepDeltaPose(), 1 - ss(t, 0.06, 0.32));
    return d;
}
inline Pose hamsterWalkClip(double t, const Pose& base) {
    Pose d = base;
    d.pelvis.x += 1.2 * cs(t - 0.31);
    d.pelvis.y += 1.6 * cs(4 * t);
    d.chest.y += 1.6 * cs(4 * t - 0.3);
    d.head.y -= 1.5;
    return d;
}
inline Pose hamsterRunClip(double t, const Pose& base) {
    Pose d = base;
    d.pelvis.y = lerpTo(27.0, d.pelvis.y, 0.35); d.pelvis.z = lerpTo(-16.5, d.pelvis.z, 0.35);
    d.chest.y = lerpTo(26.0, d.chest.y, 0.35); d.chest.z = lerpTo(15.0, d.chest.z, 0.35);
    d.head.y = lerpTo(46.0, d.head.y, 0.35); d.head.z = lerpTo(29.0, d.head.z, 0.35);
    double n = 1.6 * cs(4 * t);
    d.pelvis.y += n; d.chest.y += n; d.head.y += 0.6 * n;
    d.earL.pitch += 0.2; d.earR.pitch += 0.2;
    return d;
}
inline const Seq& hamsterTurnSeq() {
    static Seq seq = [] {
        Pose M = idlePose(0);
        Pose sit0 = sitPose(0);
        sit0.head.x = 0; sit0.head.z = 13; sit0.head.yaw = 0; sit0.head.roll = 0; sit0.head.pitch = 6 * DEG;
        sit0.legBL.x = 13; sit0.legBL.z = 8;
        sit0.legBR.x = -13; sit0.legBR.z = 8;
        sit0.tail = M.tail;
        Pose A = hamsterZA(sit0);
        Pose B = M;
        B.pelvis.y = 20; B.chest.y = 24; B.head.y = 44;
        Seq s;
        s.add(0, M); s.add(0.06, B); s.add(0.2, A); s.add(0.84, A); s.add(1, M);
        return s.build();
    }();
    return seq;
}
inline Pose hamsterPurrClip(double t, double yaw, const Pose& base) {
    Pose d = hamsterTurnSeq().eval(t);
    Pose DA = base;
    double n = -0.9 * wrapAngle(yaw);
    double Y = win(t, 0.2, 0.86, 0.08);
    double s = (6 * (t - 0.2)) / 0.66;
    d.root.yaw = n * ss(t, 0.06, 0.2) * (1 - ss(t, 0.86, 0.98));
    double tw = (bump(t, 0.13, 0.07) + bump(t, 0.92, 0.06)) * std::min(1.0, 0.35 + std::fabs(n));
    d.root.y = 9 * tw; d.shadow.scale = 1 - 0.1 * tw;
    for (double l : {1.0, -1.0}) {
        Pose::Leg& q = l > 0 ? d.legFL : d.legFR;
        double V = sn(s + (l > 0 ? 0 : 0.08));
        q.x += l * (7.5 - 1.5 * V) * Y;
        q.y += (10 + 6 * V) * Y;
        q.z += (8 + 2 * V) * Y;
        q.curl = lerpTo(q.curl, 0.3, Y);
    }
    d.head.pitch += (7 + 6 * sn(s - 0.1)) * DEG * Y;
    d.head.roll = 5 * DEG * Y * sn(s / 2);
    d.head.y -= 1.5 * Y * sn(s);
    d.eyes.happy = DA.eyes.happy;
    d.fx = DA.fx;
    return d;
}
inline Pose hamsterRollBase() {
    Pose d = rollPose(0);
    d.root.pivotY = 20.5; d.root.pitch = 0; d.root.y = 0;
    d.pelvis.y = 26; d.pelvis.z = -2;
    d.chest.y = 26; d.chest.z = 2;
    d.head.y = 20; d.head.z = 3; d.head.pitch = 20 * DEG;
    d.earL.pitch = 1.5; d.earL.splay = 0; d.earR.pitch = 1.5; d.earR.splay = 0;
    d.shadow.scale = 1;
    d.legFL.x = 7.5; d.legFL.y = 10; d.legFL.z = 11;
    d.legFR.x = -7.5; d.legFR.y = 10; d.legFR.z = 11;
    d.legBL.x = 10; d.legBL.y = 8; d.legBL.z = -3;
    d.legBR.x = -10; d.legBR.y = 8; d.legBR.z = -3;
    return d;
}
inline Pose hamsterRollClip(double t) {
    Pose d = hamsterRollBase();
    d.root.pitch = TAU * t;
    return d;
}
inline Pose hamsterSpinFallClip(double t, const Pose& base) {
    Pose d = base;
    double DA = ss(t, 0.5, 0.57) * (1 - ss(t, 0.86, 0.91));
    d.root.pivotY = 20.5 * ss(t, 0.0, 0.05) * (1 - ss(t, 0.95, 1.0));
    d.root.y *= 1 - DA;
    d.tail.ground = 1 - DA;
    for (Pose::Leg* L : {&d.legFL, &d.legFR, &d.legBL, &d.legBR}) {
        L->y = L->y < 0 ? 0.45 * L->y : L->y;
        L->x *= 1 - 0.35 * DA; L->z *= 1 - 0.2 * DA;
    }
    return d;
}
// ---- exact rabbit own clips (Resources/cat.js own.rabbit) ----
inline void rabbitXq(Pose& m) {
    m.pelvis.y += 1; m.chest.y += 1; m.head.y += 1; m.head.roll -= 0.06;
}
inline void rabbitPq(Pose& p, double t, double mult) {
    p.tail.wave = 0; p.tail.phase = TAU * mult * t;
}
inline void rabbitEarPq(Pose& p, double pitch, double splay = 0) {
    p.earL.pitch += pitch; p.earR.pitch += pitch;
    p.earL.splay += splay; p.earR.splay += splay;
}
struct RabbitFoot { double z, y, curl; };
inline RabbitFoot rabbitFootCycle(double n, double Y, double s) {
    const double wq = 40.0;
    n = frac(n);
    double t = (wq * Y) / 2;
    if (n < Y) return {t - wq * n, 0.0, 0.0};
    double l = 1 - Y;
    double q = (n - Y) / l;
    double V = -wq * l;
    double r = q * q, g = r * q;
    return {(2 * g - 3 * r + 1) * -t + (g - 2 * r + q) * V + (3 * r - 2 * g) * t + (g - r) * V,
            s * std::pow(std::sin(PI * std::pow(q, 0.85)), 1.25),
            std::pow(std::sin(PI * std::pow(q, 0.7)), 2)};
}
inline Pose rabbitIdleClip(double t, const Pose& base) {
    Pose d = base;
    rabbitPq(d, t, 14);
    double l = win(t, 0.66, 0.92, 0.06);
    d.earR.splay += 0.3 * l; d.earR.pitch += 0.2 * l;
    rabbitEarPq(d, 0.04 * (1 - cs(t)));
    return d;
}
inline Pose rabbitWalkClip(double t, const Pose& base) {
    Pose d = base;
    rabbitPq(d, t, 2);
    struct LD { double off, duty; bool front, left; int idx; };
    const LD defs[4] = {
        {0.0, 0.44, false, true, 2}, {0.02, 0.44, false, false, 3},
        {0.52, 0.40, true, true, 0}, {0.60, 0.40, true, false, 1},
    };
    for (const auto& fd : defs) {
        RabbitFoot r = rabbitFootCycle(t - fd.off, fd.duty, fd.front ? 9.0 : 10.0);
        Pose::Leg* g = fd.idx == 0 ? &d.legFL : fd.idx == 1 ? &d.legFR : fd.idx == 2 ? &d.legBL : &d.legBR;
        g->x = (fd.left ? 1 : -1) * 8.6;
        g->z = (fd.front ? 17 : -17) + r.z;
        g->y = r.y;
        g->curl = 0.6 * r.curl;
    }
    double q = cs(t - 0.46);
    d.pelvis.x = 0; d.pelvis.y = 27.5 + 5.5 * cs(t - 0.72); d.pelvis.z = -15.5 - 3 * q; d.pelvis.roll = 0;
    d.chest.x = 0; d.chest.y = 28.5 + 5 * cs(t - 0.28); d.chest.z = 13.5 + 3 * q; d.chest.roll = 0;
    d.head.x = 0; d.head.y = 53 + 5.5 * cs(t - 0.33); d.head.z = 24 + 3 * q;
    d.head.yaw = 0; d.head.roll = 0; d.head.pitch = 3 * DEG - 7 * DEG * cs(t - 0.24);
    rabbitEarPq(d, 0.3 + 0.26 * cs(t - 0.4) - d.earL.pitch);
    d.earL.splay = d.earR.splay = -0.16;
    d.tail.wave = 0.15 + 0.4 * cs(t - 0.52);
    d.shadow.scale = 1 - 0.05 * (0.5 + 0.5 * q);
    return d;
}
inline Pose rabbitRunClip(double t, const Pose& base) {
    Pose d = base;
    rabbitPq(d, t, 2);
    double l = cs(t - 0.36);
    double q = 0.5 + 0.5 * cs(2 * t - 0.74);
    d.pelvis.y = 25 + 5 * q + 6 * cs(t - 0.74);
    d.chest.y = 26 + 5 * q + 6 * cs(t - 0.22);
    d.pelvis.z = -16 - 5 * l;
    d.chest.z = 14 + 6 * l;
    d.head.y = 47 + 5 * q + 6 * cs(t - 0.27);
    d.head.z = 27 + 5 * l;
    d.head.pitch = 5 * DEG - 9 * DEG * cs(t - 0.2);
    d.earL.pitch = d.earR.pitch = 0.95 + 0.25 * cs(t - 0.36);
    d.earL.splay = d.earR.splay = 0.02;
    d.tail.wave = 0.25 + 0.35 * cs(t - 0.5);
    return d;
}
inline Pose rabbitSitClip(double t, const Pose& base) {
    Pose d = base;
    rabbitXq(d);
    rabbitPq(d, t, 14);
    double l = win(t, 0.14, 0.36, 0.05);
    double q = win(t, 0.58, 0.86, 0.05);
    d.earL.splay += 0.45 * l; d.earL.pitch += 0.25 * l;
    d.earR.splay += 0.45 * q; d.earR.pitch += 0.3 * q;
    d.head.yaw += 5 * DEG * (l - q);
    return d;
}
inline Pose rabbitLoadingClip(double t, const Pose& base) {
    Pose d = base;
    rabbitXq(d);
    rabbitPq(d, t, 12);
    for (double l : {1.0, -1.0}) {
        Pose::Ear& q = l > 0 ? d.earL : d.earR;
        double V = 2 * t + (l > 0 ? 0.0 : 0.5);
        q.pitch += 0.38 - 0.38 * cs(V);
        q.splay += 0.1 - 0.1 * cs(V - 0.08);
    }
    d.tail.wave = 0;
    return d;
}
inline Pose rabbitSleepClip(double t, const Pose& base) {
    Pose d = base;
    double l = 0.5 - 0.5 * cs(t);
    double q = bump(t, 0.72, 0.03) + 0.6 * bump(t, 0.79, 0.03);
    // RA(t): overwrite rest/sleep layout
    d.pelvis.x = 1; d.pelvis.y = 20; d.pelvis.z = -11;
    d.chest.x = 0; d.chest.y = 14.5; d.chest.z = 7;
    d.head.x = 1; d.head.y = 26; d.head.z = 17;
    d.head.yaw = 14 * DEG; d.head.pitch = 7 * DEG; d.head.roll = 4 * DEG;
    d.legFL.x = 7; d.legFL.z = 14; d.legFL.curl = 0.4;
    d.legFR.x = -6; d.legFR.z = 15; d.legFR.curl = 0.4;
    d.legBL.x = 11; d.legBL.z = -1; d.legBL.curl = 0;
    d.legBR.x = -11; d.legBR.z = -1; d.legBR.curl = 0;
    d.earL.pitch = 1.42; d.earL.splay = -0.1;
    d.earR.pitch = 1.42; d.earR.splay = -0.1;
    d.tail.wave = 0.45; d.tail.phase = 0;
    d.pelvis.y += 2 * l; d.chest.y += 2 * l;
    d.head.y += 1.6 * (0.5 - 0.5 * cs(t - 0.08));
    d.earL.pitch -= 0.25 * q;
    return d;
}
inline const Pose& rabbitSleepDelta() {
    static const Pose rv = [] {
        Pose b = sleepPose(0);
        return poseSubArr(rabbitSleepClip(0, b), b);
    }();
    return rv;
}
inline const Pose& rabbitSitDelta() {
    static const Pose lv = [] {
        Pose b = sitPose(0);
        Pose s = b;
        rabbitXq(s);
        return poseSubArr(s, b);
    }();
    return lv;
}
inline Pose rabbitLieDownClip(double t, const Pose& base) {
    Pose d = base;
    poseAddScaled(d, rabbitSitDelta(), ss(t, 0.05, 0.24) * (1 - ss(t, 0.36, 0.56)));
    poseAddScaled(d, rabbitSleepDelta(), ss(t, 0.5, 0.88));
    d.tail.phase = TAU * 6 * std::min(1.0, t / 0.8);
    d.tail.wave = 0.45 * ss(t, 0.5, 0.88);
    return d;
}
inline Pose rabbitWakeClip(double t, const Pose& base) {
    Pose d = base;
    poseAddScaled(d, rabbitSleepDelta(), 1 - ss(t, 0.04, 0.3));
    d.tail.phase = TAU * 9 * t;
    d.tail.wave = 0.45 * (1 - ss(t, 0.04, 0.3)) + 0.3 * win(t, 0.4, 0.68, 0.1);
    rabbitEarPq(d, 0.6 * win(t, 0.4, 0.68, 0.1));
    return d;
}
inline Pose rabbitPawClip(double t, const Pose& base) {
    Pose d = base;
    d.tail.wave = 0; d.tail.phase = TAU * 2 * t;
    double l = 0.35 * bump(t, 0.3, 0.14) - 0.3 * bump(t, 0.47, 0.1);
    rabbitEarPq(d, l);
    d.tail.wave = 0.9 * l;
    return d;
}
inline const Seq& rabbitStretchSeq() {
    static const Seq seq = [] {
        Pose n = idlePose(0);
        Pose Y = n;
        Y.pelvis.y = 19; Y.chest.y = 20; Y.head.y = 41; Y.head.pitch = 5 * DEG;
        Pose s = n;
        s.pelvis.y = 31; s.pelvis.z = -19;
        s.chest.y = 33; s.chest.z = 17;
        s.head.y = 58; s.head.z = 26; s.head.pitch = -10 * DEG;
        s.legFL.y = 7; s.legFL.z = 24; s.legFL.curl = 0.5;
        s.legFR.y = 7; s.legFR.z = 24; s.legFR.curl = 0.5;
        s.legBL.y = 3; s.legBL.z = -27;
        s.legBR.y = 3; s.legBR.z = -27;
        Pose td = sitPose(0);
        rabbitXq(td);
        td.head.x = 0; td.head.yaw = 0.1; td.head.roll = 0;
        td.legBL.x = 11; td.legBL.z = -10;
        td.legBR.x = -11; td.legBR.z = -10;
        td.legFL.x = 8.6; td.legFL.z = 17;
        td.legFR.x = -8.6; td.legFR.z = 17;
        td.pelvis.y = 17; td.pelvis.z = -11;
        Seq sq;
        sq.add(0.0, n); sq.add(0.09, Y); sq.add(0.2, s); sq.add(0.36, Y);
        sq.add(0.42, Y); sq.add(0.53, s); sq.add(0.69, Y);
        sq.add(0.77, td); sq.add(0.88, td); sq.add(1.0, n);
        sq.build();
        return sq;
    }();
    return seq;
}
inline Pose rabbitPurrClip(double t, const Pose& base) {
    Pose d = rabbitStretchSeq().eval(t);
    double V = 0, r = 0, g = 0;
    for (double w : {0.12, 0.45}) {
        double L = clamp((t - w) / 0.23);
        V += 4 * L * (1 - L);
        r += PI * ss(L, 0, 1);
        g += (w < 0.3 ? 1 : -1) * std::sin(TAU * L) * (L > 0 && L < 1 ? 1 : 0) * std::sin(PI * L);
    }
    d.root.yaw = r;
    d.root.y = 27 * V;
    d.shadow.scale = 1 - 0.3 * V;
    d.shadow.alpha = 1 - 0.45 * V;
    d.pelvis.roll = 0.5 * g;
    d.chest.roll = -0.3 * g;
    d.root.roll = 0.26 * g;
    d.head.roll += 0.35 * g;
    d.legBL.x += 7 * g;
    d.legBR.x += 7 * g;
    auto Cfn = [](double w) {
        double L = 0;
        for (double P : {0.12, 0.45})
            L += 0.55 * bump(w, P + 0.05, 0.07)
               - 0.35 * bump(w, P + 0.18, 0.07)
               + 0.45 * bump(w, P + 0.27, 0.05);
        return L;
    };
    rabbitEarPq(d, Cfn(t) + 0.12 * win(t, 0.74, 0.95, 0.06), 0.25 * V);
    d.tail.wave = 1.2 * Cfn(t - 0.02) * win(t, 0.02, 0.98, 0.04);
    d.tail.phase = TAU * 8 * t;
    d.eyes.happy = base.eyes.happy;
    d.fx = base.fx;
    return d;
}
inline Pose rabbitSpinFallClip(double t, const Pose& base) {
    Pose d = base;
    double l = ss(t, 0.5, 0.57) * (1 - ss(t, 0.86, 0.91));
    double q = win(t, 0.07, 0.46, 0.08);
    double V = 0.3 * sn((t - 0.64) / 0.115) * win(t, 0.62, 0.86, 0.05);
    d.root.pivotY = 20 * ss(t, 0, 0.05) * (1 - ss(t, 0.95, 1));
    d.root.y *= 1 - l;
    for (Pose::Leg* g : {&d.legFL, &d.legFR, &d.legBL, &d.legBR}) {
        g->y = g->y < 0 ? 0.6 * g->y : g->y;
        g->x *= 1 - 0.3 * l;
        g->z *= 1 - 0.15 * l;
    }
    rabbitEarPq(d, 0.35 * q + 0.5 * l + V, q + 0.25 * l);
    d.tail.wave = 0.2 * q + V;
    d.tail.phase = 0;
    d.tail.ground = 1;
    return d;
}
inline Pose rabbitRollBase() {
    Pose d = rollPose(0);
    d.root.pivotY = 21; d.root.pitch = 0; d.root.y = 0;
    d.pelvis.y = 23.5; d.pelvis.z = -4;
    d.chest.y = 25.5; d.chest.z = 3;
    d.head.y = 24; d.head.z = 5; d.head.pitch = 22 * DEG;
    d.earL.pitch = 1.95; d.earL.splay = -0.05;
    d.earR.pitch = 1.95; d.earR.splay = -0.05;
    d.shadow.scale = 1;
    d.tail.wave = 1.3; d.tail.phase = 0; d.tail.ground = 0;
    d.legFL.x = 7; d.legFL.y = 9; d.legFL.z = 10;
    d.legFR.x = -7; d.legFR.y = 9; d.legFR.z = 10;
    d.legBL.x = 9; d.legBL.y = 8; d.legBL.z = 0;
    d.legBR.x = -9; d.legBR.y = 8; d.legBR.z = 0;
    return d;
}
inline Pose rabbitRollClip(double t) {
    Pose d = rabbitRollBase();
    d.root.pitch = TAU * t;
    return d;
}
inline void rabbitMeowMouth(double n, double& V, double& r) {
    V = 0; r = 0;
    int t = (int)std::lround((n - 0.12) / 0.36);
    for (int l = std::max(0, t - 1); l <= t + 1; l++) {
        if (l % 3 == 2) continue;
        double q = n - 0.12 - 0.36 * l;
        if (q > -0.12 && q < 0) {
            if (q < -0.05) V += ss(q, -0.12, -0.05);
            else V += 1 - std::pow((q + 0.05) / 0.05, 2);
        }
        if (q >= 0 && q < 0.24)
            r += ss(q, 0, 0.03) * std::pow(1 - q / 0.24, 2) * std::cos(q * 26);
    }
}
inline void rabbitScreamApply(Pose& q, double Y, double amp, double time) {
    double l = clamp(Y);
    double qq = ss(Y, 0, 0.1) * (0.6 + 0.4 * amp);
    double V, r;
    rabbitMeowMouth(time, V, r);
    q.pelvis.y += (-2.5 * l + 7 * V - 3.5 * r) * qq;
    q.pelvis.roll += 0.14 * V * qq;
    q.chest.y += (2.5 * l - 1.6 * r) * qq;
    q.head.y += (3.5 * l - 2.4 * r) * qq;
    q.head.pitch -= 5 * DEG * l * qq;
    q.legBL.y += 22 * V * qq;
    q.legBL.z -= 5 * V * qq;
    q.legBL.x += 3 * V * qq;
    for (Pose::Ear* g : {&q.earL, &q.earR}) {
        g->pitch = lerp(g->pitch, 0.02 + 0.16 * r * amp, l);
        g->splay = lerp(g->splay, -0.06 + 0.05 * r, l);
    }
    q.tail.wave = lerp(q.tail.wave, 0.35 * r * amp, l);
    q.eyes.open = std::max(q.eyes.open, lerp(q.eyes.open, 1.12, l));
    q.fx.meow = std::max(q.fx.meow, l);
    q.fx.loud = amp;
    q.fx.boil = (double)((int)std::floor(time * 7) % 3);
}
inline Pose rabbitMeowClip(double t) {
    Pose d = idlePose(0);
    double env = ss(t, 0.03, 0.17) * (1 - ss(t, 0.72, 0.95)) - 0.16 * bump(t, 0.03, 0.05);
    rabbitScreamApply(d, env, 1.0, t * 1.1);
    d.tail.phase = TAU * 3 * t;
    return d;
}
inline Pose rabbitStretchClip(double t, const Pose& base) {
    Pose d = base;
    d.pelvis.y -= 3 - 2.4 * clamp(24.0 / 32.0);
    rabbitEarPq(d, 1.05 - 0.4 * clamp(24.0 / 34.0) + 0.05 * sn(t));
    d.tail.wave = 0.15;
    d.tail.phase = TAU * 10 * t;
    return d;
}
inline void applyRabbitStylePose(const std::string& clip, double t, Pose& p) {
    if (clip == "idle") p = rabbitIdleClip(t, p);
    else if (clip == "walk") p = rabbitWalkClip(t, p);
    else if (clip == "run") p = rabbitRunClip(t, p);
    else if (clip == "sit") p = rabbitSitClip(t, p);
    else if (clip == "loading") p = rabbitLoadingClip(t, p);
    else if (clip == "lieDown") p = rabbitLieDownClip(t, p);
    else if (clip == "sleep") p = rabbitSleepClip(t, p);
    else if (clip == "wake") p = rabbitWakeClip(t, p);
    else if (clip == "pawLeft" || clip == "pawRight" || clip == "pawBoth") p = rabbitPawClip(t, p);
    else if (clip == "purr360") p = rabbitPurrClip(t, p);
    else if (clip == "roll") p = rabbitRollClip(t);
    else if (clip == "spinFall") p = rabbitSpinFallClip(t, p);
    else if (clip == "meow") p = rabbitMeowClip(t);
    else if (clip == "stretch") p = rabbitStretchClip(t, p);
}
inline void applyHamsterStylePose(const std::string& clip, double t, double yaw, Pose& p) {
    if (clip == "idle") p = hamsterIdleClip(t, p);
    else if (clip == "walk") p = hamsterWalkClip(t, p);
    else if (clip == "run") p = hamsterRunClip(t, p);
    else if (clip == "sit") p = hamsterSitClip(t, p);
    else if (clip == "loading") p = hamsterLoadingClip(t, p);
    else if (clip == "lieDown") p = hamsterLieDownClip(t, p);
    else if (clip == "sleep") p = hamsterSleepClip(t, p);
    else if (clip == "wake") p = hamsterWakeClip(t, p);
    else if (clip == "purr360") p = hamsterPurrClip(t, yaw, p);
    else if (clip == "roll") p = hamsterRollClip(t);
    else if (clip == "spinFall") p = hamsterSpinFallClip(t, p);
}inline Pose makePose(const std::string& clip, double t, double yaw, const char* styleCoat = nullptr) {
    Pose p;
    if (clip == "idle") p = idlePose(t);
    else if (clip == "walk") p = walkPose(t);
    else if (clip == "run") p = runPose(t);
    else if (clip == "sit") p = sitPose(t);
    else if (clip == "loading") p = loadingPose(t);
    else if (clip == "lieDown") p = lieDownPose(t);
    else if (clip == "sleep") p = sleepPose(t);
    else if (clip == "wake") p = wakePose(t);
    else if (clip == "pawLeft") p = pawLeftPose(t, yaw);
    else if (clip == "pawRight") p = pawRightPose(t, yaw);
    else if (clip == "pawBoth") p = pawBothPose(t, yaw);
    else if (clip == "spinFall") p = spinFallPose(t);
    else if (clip == "purr360") p = purr360Pose(t);
    else if (clip == "stretch") p = stretchPose(t, 24);
    else if (clip == "meow") p = meowPose(t);
    else if (clip == "roll") p = rollPose(t);
    else p = idlePose(0);
    if (styleCoat && !std::strcmp(styleCoat, "hamster"))
        applyHamsterStylePose(clip, t, yaw, p);
    if (styleCoat && !std::strcmp(styleCoat, "rabbit"))
        applyRabbitStylePose(clip, t, p);
    if (styleCoat && (!std::strcmp(styleCoat, "dog") || !std::strcmp(styleCoat, "pug") || !std::strcmp(styleCoat, "dachshund")))
        applyDogStylePose(styleCoat, clip, t, p);
    if (styleCoat && !std::strcmp(styleCoat, "retriever"))
        applyRetrieverStylePose(clip, t, p);
    p.root.yaw += yaw;
    if (clip == "sleep") p.fx.phase = t;
    applyStylePose(styleCoat, clip, t, p);
    return p;
}

inline Pose makeFramePose(const std::string& clip, int f, int n, double yaw, const char* styleCoat = nullptr) {
    const ClipInfo* c = findClip(clip);
    if (!c) return makePose("idle", 0, yaw, styleCoat);
    double t = (double)f / (double)(c->loop ? n : n - 1);
    return makePose(clip, t, yaw, styleCoat);
}

} // namespace cc


