#pragma once
// Port of the pointer-shake gesture detector in Resources/cat.js (class Wq):
// hand-drawn "strokes" are direction reversals in the pointer path; a chain of
// 3+ gentle strokes maps to purr360 and 4 fast strokes in one second maps to
// spinFall. Coordinates are logical pixels and time is milliseconds.
#include <algorithm>
#include <cmath>
#include <vector>

class ShakeDetector {
public:
    enum class Kind { None, Soft, Hard };
    struct Stroke {
        double len, dur, path, ux, uy, t0, t, mx, my;
    };
    struct Result {
        Kind kind=Kind::None;
        int n=0;
        double x=0, y=0, len=0;
    };
private:
    struct Point { double x=0, y=0, t=0; };
    struct Active {
        double px=0, py=0, pt=0, ex=0, ey=0, et=0, path=0, pathE=0;
    };
    std::vector<Stroke> strokes;
    bool hasLast=false;
    Point last;
    bool hasActive=false;
    Active active;
    static double dist(double ax,double ay,double bx,double by){return std::hypot(ax-bx,ay-by);}
public:
    void reset(){strokes.clear();hasLast=false;hasActive=false;}
    bool add(double x,double y,double t){
        if(!hasLast){
            last={x,y,t};hasLast=true;
            active={x,y,t,x,y,t,0,0};hasActive=true;
            return false;
        }
        double move=dist(x,y,last.x,last.y);
        if(move<2.5){
            if(dist(active.ex,active.ey,active.px,active.py)<4)active.pt=t;
            return false;
        }
        last={x,y,t};
        active.path+=move;
        double dx=active.ex-active.px,dy=active.ey-active.py;
        double len=std::hypot(dx,dy);
        if(len<4){
            active.ex=x;active.ey=y;active.et=t;active.pathE=active.path;
            return false;
        }
        double along=((x-active.ex)*dx+(y-active.ey)*dy)/len;
        if(along>=0){
            active.ex=x;active.ey=y;active.et=t;active.pathE=active.path;
            return false;
        }
        if(-along<std::max(5.,.1*len))return false;
        strokes.push_back({len,std::max(.004,(active.et-active.pt)/1e3),active.pathE,
            dx/len,dy/len,active.pt,active.et,(active.ex+active.px)/2,(active.ey+active.py)/2});
        if(strokes.size()>24)strokes.erase(strokes.begin());
        double remain=dist(x,y,active.ex,active.ey);
        active={active.ex,active.ey,active.et,x,y,t,remain,remain};
        return true;
    }
    Result read(double t) const {
        constexpr double straight=1.27;
        std::vector<const Stroke*> chain;
        for(auto it=strokes.rbegin();it!=strokes.rend();++it){
            const Stroke& s=*it;
            const Stroke* newer=chain.empty()?nullptr:chain.back();
            if(s.len<7||s.dur>.6||s.path/s.len>straight+(s.len<32?4.5:1.5)/s.len)break;
            if(newer&&(s.ux*newer->ux+s.uy*newer->uy>-.78||newer->t0-s.t>60))break;
            chain.push_back(&s);
        }
        Result out;out.n=int(chain.size());
        if(chain.empty()||t-chain.front()->t>=420)return out; // 420 ms window after the newest stroke end
        // Upstream gates on t - chain[0].t < 420 where chain[0] is the newest stroke.
        out.x=(chain[0]->mx+(chain.size()>1?chain[1]->mx:chain[0]->mx))/(chain.size()>1?2:1);
        out.y=(chain[0]->my+(chain.size()>1?chain[1]->my:chain[0]->my))/(chain.size()>1?2:1);
        out.len=std::max(chain[0]->len,chain.size()>1?chain[1]->len:0.);
        auto sum=[&](size_t from,size_t to,auto f){double v=0;for(size_t i=from;i<to&&i<chain.size();++i)v+=f(*chain[i]);return v;};
        auto even=[&](size_t n){double mn=1e18,mx=0;for(size_t i=0;i<n&&i<chain.size();++i){mn=std::min(mn,chain[i]->len);mx=std::max(mx,chain[i]->len);}return mx>0?mn/mx:0.;};
        // Hard: 4 strokes within 1 s, total length >= 55 px, >= 1100 px/s,
        // each stroke >= 420 px/s, even enough.
        if(chain.size()>=4){
            double total=sum(0,4,[](const Stroke& s){return s.len;});
            double dur=sum(0,4,[](const Stroke& s){return s.dur;});
            bool every=true;
            for(size_t i=0;i<4;++i)if(chain[i]->len/chain[i]->dur<420)every=false;
            if(dur<=1&&total/4>=55&&total/dur>=1100&&every&&even(4)>=.25){
                out.kind=Kind::Hard;return out;
            }
        }
        // Soft: 3+ qualifying strokes within 2.6 s, controlled evenness and no
        // acceleration spike.
        size_t prefix=0;
        while(prefix<chain.size()&&t-chain[prefix]->t0<2600&&chain[prefix]->len<=200&&chain[prefix]->dur>=.06)++prefix;
        if(prefix>=3){
            double total=sum(0,prefix,[](const Stroke& s){return s.len;});
            double dur=sum(0,prefix,[](const Stroke& s){return s.dur;});
            double avg=total/dur;
            double speed12=sum(0,2,[](const Stroke& s){return s.len;})/sum(0,2,[](const Stroke& s){return s.dur;});
            double speedRest=sum(2,prefix,[](const Stroke& s){return s.len;})/sum(2,prefix,[](const Stroke& s){return s.dur;});
            double spread=dist(chain[0]->mx,chain[0]->my,chain[2]->mx,chain[2]->my);
            double tailDur=std::max(.03,(active.et-active.pt)/1e3);
            double tailLen=dist(active.ex,active.ey,active.px,active.py);
            bool spike=speed12>1.5*speedRest||(tailLen>.6*chain[0]->len&&tailLen/tailDur>1.5*1.25*avg);
            if((t-chain[prefix-1]->t0)/1e3>=.45&&dur/prefix<=.36&&avg>=40&&avg<1100&&
               speed12<1100&&even(3)>=.3&&spread<1.1*total/prefix&&!spike){
                out.kind=Kind::Soft;
            }
        }
        return out;
    }
};