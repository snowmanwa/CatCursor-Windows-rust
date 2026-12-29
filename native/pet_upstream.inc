struct Pet {
    SpriteSupply supply;
    Layer cat,yarn;
    HMONITOR screen=nullptr;
    RECT area{};
    double dpi=1,x=0,y=0,angle=-pi/4,phase=0,lastMove=0,actionTime=-10;
    double ballX=0,ballY=0,vx=0,vy=0,spin=0,released=-10,wake=-10;
    int size=78;
    int coat=0,opacity=100;
    bool drag=false,shapes=true,flipped=false;
    POINT last{};
    Clip action{};
    double duration=0;
    audio::Player sound;
    ShakeDetector shake;
    bool gestureSeen=false;
    bool voice=true;
    double gestureX=0,gestureY=0,gestureT=-10,gestureReady=-10;
    bool turnSound=false;

    void stopSounds(){sound.stopAll();turnSound=false;}
    void silenceHappy(){sound.stopHappy();turnSound=false;}
    void resetGesture(){shake.reset();gestureSeen=false;gestureReady=-10;}
    void play(Clip clip,double seconds,double t){
        if(turnSound && clip.kind!=black_purr360.kind){
            sound.stopHappy();turnSound=false;
        }
        action=clip;duration=seconds;actionTime=t;lastMove=t;wake=-10;
    }
    void drop(double t){
        if(!drag)return;
        drag=false; released=t; lastMove=t; resetGesture();
    }
    double render(POINT p,double t,double dt){
        auto monitor=MonitorFromPoint(p,MONITOR_DEFAULTTONEAREST);
        bool changed=monitor!=screen;
        if(changed){
            screen=monitor;
            MONITORINFO info{};info.cbSize=sizeof(info);
            GetMonitorInfo(screen,&info);area=info.rcMonitor;
            UINT a=96,b=96;GetDpiForMonitor(screen,MDT_EFFECTIVE_DPI,&a,&b);
            dpi=a/96.;
        }
        double s=dpi*size/100.;
        if(changed){
            x=p.x+36*s;y=p.y-10*s;last=p;lastMove=t;
            released=-10;vx=vy=0;
        }
        double dx=p.x-last.x,dy=p.y-last.y;
        if(dx||dy){
            if(t-lastMove>4.4)wake=t;
            lastMove=t;
            if(drag){
                shake.reset();gestureSeen=false;
            }else{
                double lx=p.x/dpi,ly=p.y/dpi,ms=t*1000;
                double gap=gestureSeen?std::hypot(lx-gestureX,ly-gestureY):0;
                double age=ms-gestureT;
                if(gestureSeen && gap>150 && age>70)shake.reset();
                gestureX=lx;gestureY=ly;gestureT=ms;gestureSeen=true;
                if(shake.add(lx,ly,ms)){
                    auto r=shake.read(ms);
                    if(r.kind!=ShakeDetector::Kind::None && t>=gestureReady &&
                       !(action.kind==black_spinFall.kind && t-actionTime<duration) &&
                       !(r.kind==ShakeDetector::Kind::Soft &&
                         action.kind==black_purr360.kind && t-actionTime<duration)){
                        gestureReady=t+1.2;
                        if(r.kind==ShakeDetector::Kind::Hard){
                            play(black_spinFall,2.2,t);
                        }else{
                            play(black_purr360,2.6,t);
                            if(voice&&sound.available()){
                                sound.turn(audio::packForCoat(coats[coat].key),2.6);
                                turnSound=true;
                            }
                        }
                        shake.reset();gestureSeen=false;
                    }
                }
            }
        }
        last=p;
        double quiet=t-lastMove;
        double ax=p.x-x,ay=p.y-y;
        double dist=std::hypot(ax,ay);
        double desired=angle;
        if(dist>6*s)desired=std::atan2(ax,ay/.55);
        if(quiet>.35&&!drag)desired=-pi/4;
        angle=std::remainder(angle+std::clamp(std::remainder(desired-angle,tau),-14*dt,14*dt),tau);
        // While dragging, the pointer keeps its real cursor shape (the I-beam
        // when selecting text), so the yarn ball no longer sits on the pointer.
        // The ball disc (radius 20.4 rig units, centre 15.75 units above the
        // sprite anchor) is pushed back along the pointer-to-cat axis until it
        // clears the same 12 logical px pointer circle that resting frames keep
        // clear, and the cat keeps its original 48-unit reach behind the ball.
        // The cat-to-ball spacing keeps the original elliptical (0.42) squash;
        // only the ball's offset from the pointer is measured as true distance.
        double ex=std::sin(angle),ey=.42*std::cos(angle),el=std::hypot(ex,ey);
        double nx=ex/el,ny=ey/el;
        double ballDist=drag?(20.4*s+12*dpi+1.5):0;
        double bcx=p.x-ballDist*nx,bcy=p.y-ballDist*ny;
        double gap=drag?0:36*s;
        double tx=drag?bcx-48*s*ex:p.x-gap*ex;
        double ty=drag?bcy-48*s*ey:p.y-gap*ey;
        tx=std::clamp(tx,area.left+32*s,area.right-32*s);
        // Paw swipes, rolling, spinning and dragging keep the original close
        // hover; resting/travelling frames keep the pointer circle (12 logical
        // px x DPI) and the top strip (44 logical px x DPI) clear of the sprite.
        bool interactive=drag || t-actionTime<duration;
        if(turnSound && !(t-actionTime<duration && action.kind==black_purr360.kind))silenceHappy();
        if(interactive) ty=std::clamp(ty,area.top+80*s,area.bottom-12*s);
        else ty=std::min(ty,area.bottom-12*s);
        double radius=12*dpi+0.5,minTop=area.top+44*dpi;
        double ntx=tx,nty=ty;
        Clip clip=black_idle;
double progress=std::fmod(t/4,1.),hz=60,speed=0;
        int id=-1;
        bool movingClip=false,anchored=false;
        double nextPhase=phase;
        for(int pass=0;pass<3;pass++){
            if(!interactive && id>=0){
                auto fb=supply.sprite(id,s/2);
                if(!fb->silhouette.empty()){
                    placement::place(p.x,p.y,ntx,nty,fb->silhouette,radius,minTop);
                    anchored=true;
                }
            }
            speed=std::hypot(ntx-x,nty-y)/s;
            clip=black_idle;progress=std::fmod(t/4,1.);hz=60;movingClip=false;
            if(drag){
                clip=black_stretch;progress=std::fmod(t/2.8,1.);
            }else if(t-actionTime<duration){
                clip=action;progress=(t-actionTime)/duration;
            }else if(t-wake<.32 && speed<45){
                clip=black_wake;progress=(t-wake)/.32;
            }else if(quiet>=sleepAfter){
                // Finish one breathing cycle, then hold the first sleeping pose.
                clip=black_sleep;
                bool settled=quiet>=sleepAfter+sleepCycle;
                progress=settled?0.:(quiet-sleepAfter)/sleepCycle;
                hz=settled?0:10;
            }else if(quiet>=2.3){
                clip=black_lieDown;progress=(quiet-2.3)/2.1;hz=20;
            }else if(quiet>=1.1){
                clip=black_sit;progress=(quiet-1.1)/4;hz=12;
            }else if(speed>2.5){
                clip=speed>20?black_run:black_walk;movingClip=true;
                nextPhase=std::fmod(phase+dt*(speed>20?2.27:1.39),1.);
                progress=nextPhase;
            }else if(quiet>.85)hz=15;
            int nid=spriteId(coat,clip,clip.at(angle,progress));
            if(nid==id)break;
            id=nid;anchored=false;
        }
        if(movingClip)phase=nextPhase;
        auto fb=supply.sprite(id,s/2);
        if(!interactive && !anchored && !fb->silhouette.empty()){
            placement::place(p.x,p.y,ntx,nty,fb->silhouette,radius,minTop);
            speed=std::hypot(ntx-x,nty-y)/s;
        }
        double follow=1-std::exp(-dt*(drag?28:15));
        if(changed){x=ntx;y=nty;}
        else{
            x+=(ntx-x)*follow;y+=(nty-y)*follow;
            if(speed<.3){x=ntx;y=nty;}
        }
        if(!interactive && !fb->silhouette.empty())
            placement::place(p.x,p.y,x,y,fb->silhouette,radius,minTop);
        int catAlpha=(std::clamp(opacity,10,100)*255+50)/100;
        cat.show(*fb,x,y,catAlpha);
        if(drag || t-released<.9){
            if(drag){
                vx=std::clamp(.65*vx+.35*dx/dt,-1100*s,1100*s);
                vy=std::clamp(.65*vy+.35*dy/dt,-1100*s,1100*s);
                // Mirror the ball sprite when the ball sits to the pointer's
                // left so its loose tail trails away from the pointer instead
                // of curling into the clearance circle. The dead band is kept
                // to ~4.6 degrees: measured against the baked frames, the
                // wrong mirror still keeps >= 12 px at sin <= 0.1 but dips to
                // 11.1 px by sin 0.17.
                if(std::sin(angle)>.08)flipped=true;
                else if(std::sin(angle)<-.08)flipped=false;
                // Sprite anchor is the bottom-centre of the 20.4-unit disc;
                // its centre sits 15.75 units above the anchor.
                ballX=bcx;ballY=bcy+15.75*s;
            }else{
                vx*=std::exp(-5*dt);vy*=std::exp(-5*dt);
                ballX+=vx*dt;ballY+=vy*dt;
            }
            spin=std::fmod(spin+std::hypot(vx,vy)*dt/(tau*17*s),1.);
            int alpha=drag?255:int(255*std::min(1.,(.9-t+released)*2));
            alpha=(alpha*catAlpha+127)/255;
            const Clip& ballClip=flipped?ballFlip:ball;
            auto bs=supply.sprite(spriteId(0,ballClip,ballClip.at(0,spin)),s/2);
            bool yarnWasHidden=yarn.last==-1;
            yarn.show(*bs,ballX,ballY,alpha);
            // Both layers are topmost; raise the cat above the yarn once when
            // the ball appears instead of reordering every frame.
            if(yarnWasHidden) SetWindowPos(cat.hwnd,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER);
            hz=60;
        }else yarn.hide();
        return hz?1/hz:0;
    }
};
