// The other OSD styles for pilot_osd.h: Antigravity A1 (mod/movie/AntigravityOsd.hx), Betaflight's grid,
// Simple, the warnings and the tricks counter (Osd.hx).
struct Stop {unsigned rgb; float alpha; int at;}; // Flash's gradient stops, 0 to 255
using Stops=std::vector<Stop>;
using Points=std::vector<float>; // x,y pairs
struct Stylist : Painter {
    float px0=0,py0=0,kx=1,ky=1; // where polygon points go
    void place(float x,float y,float sx=1,float sy=1) {px0=x; py0=y; kx=sx; ky=sy;}
    std::vector<gp::PointF> at(const Points &p) const {
        std::vector<gp::PointF> out;
        for(size_t i=0;i+1<p.size();i+=2) out.emplace_back(px0+p[i]*kx,py0+p[i+1]*ky);
        return out;
    }
    void fill(const Points &p,const gp::Brush &with) {
        const auto v=at(p);
        g->FillPolygon(&with,v.data(),int(v.size()));
    }
    void fill(const Points &p,unsigned rgb,float alpha) {fill(p,gp::SolidBrush(shade(rgb,alpha)));}
    // GDI+ repeats a gradient past its ends and Flash holds the last colour: make it three times as long.
    struct Along : gp::LinearGradientBrush {
        Along(float x0,float y0,float x1,float y1,const Stops &c):
            gp::LinearGradientBrush(gp::PointF(2*x0-x1,2*y0-y1),gp::PointF(2*x1-x0,2*y1-y0),gp::Color(),gp::Color()) {
            std::vector<gp::Color> col{shade(c[0].rgb,c[0].alpha)};
            std::vector<float> pos{0};
            for(const auto &s:c) {col.push_back(shade(s.rgb,s.alpha)); pos.push_back((1+s.at/255.f)/3);}
            col.push_back(col.back()); pos.push_back(1);
            SetInterpolationColors(col.data(),pos.data(),int(col.size()));
        }
    };
    // From the middle out. Every one of these is clear at its edge, where GDI+ stops painting.
    void glow(gp::GraphicsPath &shape,float cx,float cy,float rx,float ry,const Stops &c) {
        gp::GraphicsPath round;
        round.AddEllipse(cx-rx,cy-ry,2*rx,2*ry);
        gp::PathGradientBrush with(&round);
        with.SetCenterPoint(gp::PointF(cx,cy));
        std::vector<gp::Color> col;
        std::vector<float> pos;
        for(size_t i=c.size();i--;) {
            const float p=1-c[i].at/255.f;
            if(pos.empty() && p>0) {col.push_back(shade(c[i].rgb,c[i].alpha)); pos.push_back(0);}
            col.push_back(shade(c[i].rgb,c[i].alpha)); pos.push_back(p);
        }
        if(pos.back()<1) {col.push_back(col.back()); pos.push_back(1);}
        with.SetInterpolationColors(col.data(),pos.data(),int(col.size()));
        g->FillPath(&with,&shape);
    }
    void glow(const Points &p,float cx,float cy,float rx,float ry,const Stops &c) {
        gp::GraphicsPath shape;
        const auto v=at(p);
        shape.AddPolygon(v.data(),int(v.size()));
        glow(shape,cx,cy,rx,ry,c);
    }
    void ribbon(const Points &p,float half,const Stops &c,float x0,float x1) {
        Along with(px0+x0*kx,0,px0+x1*kx,0,c);
        gp::Pen pen(&with,half*2);
        pen.SetLineJoin(gp::LineJoinMiterClipped); pen.SetMiterLimit(2.8f);
        const auto v=at(p);
        g->DrawLines(&pen,v.data(),int(v.size()));
    }
    // Draws with (x, y) as the origin, turned like a Flash sprite.
    template<class F> void turned(float x,float y,float deg,F draw) {
        const auto was=g->Save();
        g->TranslateTransform(x,y); g->RotateTransform(deg);
        draw();
        g->Restore(was);
    }

    // ---- Antigravity A1: a 1080 square in the middle of the picture
    static constexpr unsigned GREEN=0x38D66B, YELLOW=0xFFDE1F, HOLD=0xEEB128, HOT=0xE25A58, CRIT=0xEA544A, SPORT=0xF04438, GRAY=0x9CA3AF, ALARM=0xFF4B42;
    float ox=0,oy=0;
    float ax(float v) const {return ox+v*sc;}
    float ay(float v) const {return oy+v*sc;}
    float wx(float part) const {return ax(88+904*part);}
    float wy(float part) const {return ay(768.8f+163.2f*part);}
    int whole(size_t i,int other) const {return int(number(p,i,float(other)));}
    void a1Status(const std::vector<std::string> &a) {
        const std::string state=a[0].empty()?"ok":a[0];
        const Text t=a.size()>1 && !a[1].empty()?wide(a[1]):L"IN FLIGHT";
        const bool crit=state=="crit";
        const float x=ax(314), y=ay(114), sx=s(452/397.f), sy=s(48/42.f);
        place(x,y,sx,sy);
        glow({82,15.5f,106.53f,2.02f,290.36f,2.02f,315,15.5f,290.72f,39.62f,106.53f,39.62f},x+198.5f*sx,y+21*sy,124*sx,23*sy,
            crit?Stops{{0x2C0D0C,.42f,0},{0x240B0A,.18f,158},{0x1C0808,0,255}}:Stops{{0x101216,.36f,0},{0x14181E,.16f,158},{0x181C22,0,255}});
        const unsigned c0=crit?CRIT:0xD8D8D8, c1=crit?0xF2665C:0xF2F2F2;
        const float ca=crit?.92f:.78f;
        fill({90,12.69f,106.17f,.125f,290.73f,.125f,306.89f,12.69f,304.93f,13.14f,290.36f,2.02f,106.53f,2.02f,91.97f,13.14f},
            Along(x+90*sx,y,x+307*sx,y,{{c0,0,0},{c1,ca,23},{c1,ca,232},{c0,0,255}}));
        fill({.02f,5.74f,81.57f,15.72f,106.53f,39.62f,178.44f,39.9f,180.1f,37.41f,215.56f,37.41f,217.12f,39.9f,290.72f,39.62f,315.32f,15.72f,396.88f,5.74f,
              395.45f,6.49f,373.79f,10.06f,368.09f,14.08f,364.31f,14.08f,368.78f,10.73f,365.85f,10.73f,359.14f,15.37f,317.17f,20.01f,291.1f,41.28f,178.44f,41.07f,
              105.49f,41.07f,79.72f,20.01f,37.76f,15.37f,31.04f,10.73f,28.12f,10.73f,32.58f,14.08f,28.8f,14.08f,23.11f,10.06f,1.45f,6.49f},
            Along(x,y,x+397*sx,y,crit?Stops{{CRIT,0,0},{CRIT,.56f,26},{CRIT,.86f,61},{CRIT,.86f,194},{CRIT,.56f,230},{CRIT,0,255}}
                :Stops{{0xC8C8C8,0,0},{0xDFDFDF,.58f,23},{0xF2F2F2,.82f,61},{0xF2F2F2,.82f,194},{0xDFDFDF,.58f,232},{0xC8C8C8,0,255}}));
        fill({178.44f,39.9f,180.1f,37.41f,215.56f,37.41f,217.12f,39.9f,215.9f,41.15f,179.7f,41.15f},crit?0xD92D20:state=="warn"?YELLOW:GREEN,1);
        const float px=size(s(16));
        centred(t,cp,px,x+s(114),y+(s(48)-cp.line*px)*.44f,s(224));
    }
    void a1Rec() {
        const Text t=word(17);
        const float px=size(s(17)), x=ax(78), h=s(28);
        for(int row=0;row<2;row++) {
            const float y=ay(186)+row*s(35), art=s(row?18:12), w=fmaxf(s(104),s(31)+art+wideOf(t,cp,px)), a=s(7), b=s(2);
            const Points pill={a,0,w-b,0,w,b,w,h-a,w-a,h,b,h,0,h-b,0,a};
            place(x+s(1.2f),y+s(1.8f)); fill(pill,0,.36f);
            place(x,y); fill(pill,HOT,1);
            if(row) icon(a1_REC_GOGGLES,x+s(11),y+(h-s(15.2f))/2,art/40,WHITE,1,false);
            else icon(a1_REC_DOT,x+s(11),y+(h-art)/2,art/40,WHITE,1,false);
            say(t,cp,px,x+s(19)+art,y+(h-cp.line*px)*.44f,WHITE,1,false);
        }
    }
    void a1Camera() {
        const Text res=word(20), mode=word(21), ev=word(22), wb=word(23), zoom=word(27);
        const float px=size(s(15)), small=size(s(14)), bw_=s(24), bh_=s(21), gap=s(9), evW=wideOf(ev,cp,px);
        const float x=ax(954)-fmaxf(bw_+gap+wideOf(res,cp,px),bw_+gap+s(18)+evW+gap+wideOf(wb,cp,px)), y0=ay(214), y1=y0+bh_+s(8), tx=x+bw_+gap;
        auto high=[&](float y,float size) {return y+(bh_-cp.line*size)*.45f;};
        for(float y:{y0,y1}) {
            const float c=s(5);
            place(x,y);
            const auto v=at({0,0,bw_-c,0,bw_,c,bw_,bh_,c,bh_,0,bh_-c});
            gp::Pen rim(shade(WHITE,.72f),fmaxf(1,s(1.4f)));
            g->DrawPolygon(&rim,v.data(),int(v.size()));
        }
        icon(a1_CAM_VIDEO,x+(bw_-s(15))/2,y0+(bh_-s(11))/2,s(15)/40,WHITE,1,false);
        say(res,cp,px,tx,high(y0,px));
        say(mode,cp,small,x+(bw_-wideOf(mode,cp,small))/2-s(1),high(y1,small));
        icon(a1_CAM_EV,tx,y1+(bh_-s(14))/2,s(14)/39.69f,WHITE);
        say(ev,cp,px,tx+s(18),high(y1,px));
        say(wb,cp,px,tx+s(18)+evW+gap,high(y1,px));
        say(zoom,cp,px,tx,high(y1+bh_+s(8),px));
    }
    void a1Home() {
        const std::string home=field(26);
        const float k=s(34)/40, y=ay(421)-27.46f*k/2;
        if(home=="L") return icon(a1_HOME_POINT,ax(84),y,k,AMBER);
        if(home=="R") return icon(a1_HOME_POINT,ax(996),y,k,AMBER,1,true,true);
        const auto to=split(home,',');
        if(to.size()<2) return;
        icon(a1_HOME_POINT_DOWN,bx+bw*fminf(.94f,fmaxf(.06f,number(to,0,.5f)))-s(10),by+bh*fminf(.88f,fmaxf(.08f,number(to,1,.5f)))-s(10),s(20)/24,AMBER);
    }
    void a1Aim(bool fpv) {
        const bool low=field(7)=="1";
        const float cx=ax(540), cy=ay(540), k=s(52)/40;
        icon(a1_NAV_POINT,cx-20*k,cy-16.4f*k,k,low?SPORT:!field(6).empty() && field(16)=="warn"?YELLOW:WHITE);
        if(!fpv) return;
        const auto tilt=split(field(25),',');
        const float off=fmaxf(-s(110),fminf(s(110),s(number(tilt,1)*1.4f)));
        turned(cx,cy+off,-number(tilt,0),[&]() {
            const float in=s(38), out=s(88), drop=s(8);
            for(int pass=0;pass<2;pass++) {
                gp::Pen pen(shade(pass?WHITE:0,pass?.94f:.58f),pass?fmaxf(1.5f,s(2.5f)):fmaxf(2.2f,s(4.2f)));
                pen.SetStartCap(gp::LineCapRound); pen.SetEndCap(gp::LineCapRound); pen.SetLineJoin(gp::LineJoinRound);
                const gp::PointF l[]={{-out,drop},{-out,0},{-in,0}}, r[]={{in,0},{out,0},{out,drop}};
                g->DrawLines(&pen,l,3); g->DrawLines(&pen,r,3);
            }
        });
    }
    static Points mirrored(Points p) {for(size_t i=0;i<p.size();i+=2) p[i]=852.8f-p[i]; return p;}
    void a1Wings(bool fpv) {
        const float x=ax(88), y=ay(768.8f), sx=s(904/853.f), sy=s(163.2f/154);
        place(x,y,sx,sy);
        const Points apron={353.79f,152.66f,380,176,18,176,54.77f,152.66f,287.81f,107.06f};
        const Points wing={330.78f,46.14f,286.69f,96.93f,43.78f,140.42f,.53f,115.12f,8.82f,41.39f,159.8f,35.94f,169.84f,30.1f,293.8f,30.1f};
        const Points inner={8.82f,41.39f,159.8f,35.94f,169.84f,30.1f,293.8f,30.1f,330.78f,46.14f,286.69f,96.93f,43.78f,140.42f};
        const Points top={70.39f,14.59f,94.72f,33.76f,156.8f,31.85f,168.14f,26.29f,293.8f,26.29f,368.14f,58.77f};
        const Points bottom={319.88f,65.2f,287.81f,101.1f,43.78f,144.8f,16.81f,129.42f};
        const Points chevron={353.79f,152.66f,287.81f,107.06f,54.77f,152.66f};
        const unsigned c0=fpv?0x2CE4F4:0xE4E4E4, c1=fpv?0x1496B4:0xC8C8C8, c2=fpv?0x0A6078:0x737373;
        const unsigned w0=fpv?0x2CE4F4:0xE8E8E8, w1=fpv?0x1496B4:0xB8B8B8, rail=fpv?0x30E0F0:0xFFFFFF, sub=fpv?0x2CE4F4:0xFFFFFF;
        const Stops low={{c0,fpv?.26f:.21f,0},{c1,fpv?.11f:.1f,fpv?148:143},{c2,0,255}};
        const Stops body={{w0,fpv?.38f:.28f,0},{w1,fpv?.16f:.14f,fpv?166:148},{c2,0,255}};
        const Stops in=fpv?Stops{{rail,0,0},{rail,.74f,46},{rail,.86f,204},{rail,.28f,237},{rail,0,255}}
            :Stops{{rail,0,0},{rail,.34f,46},{rail,.52f,140},{rail,.48f,204},{rail,.14f,237},{rail,0,255}};
        const Stops rails={{rail,0,0},{rail,fpv?.84f:.68f,36},{rail,fpv?.86f:.76f,199},{rail,fpv?.42f:.32f,255}};
        const Stops subs={{sub,fpv?.06f:.04f,0},{sub,.36f,184},{sub,fpv?.1f:.08f,255}};
        for(int side=0;side<2;side++) {
            auto of=[&](const Points &p) {return side?mirrored(p):p;};
            auto h=[&](float v) {return side?853-v:v;};
            glow(of(apron),x+h(268)*sx,y+108*sy,235*sx,62*sy,low);
            fill(of(wing),Along(x+h(324.64f)*sx,y+46.32f*sy,x+h(20)*sx,y+82.05f*sy,body));
            ribbon(of(inner),s(.5f),in,h(18),h(331));
            ribbon(of(top),s(.55f),rails,h(0),h(368));
            ribbon(of(bottom),s(.55f),rails,h(0),h(368));
            ribbon(of(chevron),s(.45f),subs,h(55),h(354));
            if(!fpv) continue;
            ribbon(of(bottom),s(2.5f),{{sub,0,0},{sub,.24f,60},{sub,.22f,255}},h(0),h(320));
            ribbon(of(bottom),s(1.05f),{{sub,0,0},{sub,.92f,50},{sub,.85f,255}},h(0),h(320));
        }
    }
    void a1Left(bool lost) {
        turned(wx(.2019f),wy(.018f),-1.41f,[&]() {
            const Text a=word(18), b=word(19);
            const float px=size(s(14.5f)), aw=wideOf(a,cp,px), ico=s(18), ty=-cp.line*px*.54f;
            float x=-(ico*2+s(23.5f)+aw+wideOf(b,cp,px))/2;
            icon(a1_STORAGE_DRONE,x,-s(7.5f),ico/40,WHITE); x+=ico+s(4);
            say(a,cp,px,x,ty); x+=aw+s(7);
            box(x,-s(6),s(1.5f),s(12),0,WHITE,.45f); x+=s(8.5f);
            icon(a1_STORAGE_GOGGLES,x,-s(7.5f),ico/40,WHITE);
            say(b,cp,px,x+ico+s(4),ty);
        });
        turned(wx(.254f),wy(.3517f),-6.17f,[&]() {
            const Text t=lost?Text(L"--"):word(10);
            const float px=size(s(19)), tw=wideOf(t,cpi,px), w=s(40), x0=-(tw+s(7)+w)/2, x=x0+tw+s(7), y=-s(23.91f)/2, k=s(1);
            const int left=whole(8,65), state=whole(9,0);
            say(t,cpi,px,x0,-cpi.line*px*.52f,lost?GRAY:WHITE);
            const float full=28*fminf(100,fmaxf(0,float(left)))/100*k;
            if(!lost && full>.5f) box(x+4*k,y+4*k,full,15.9f*k,s(1.6f),state==2?HOT:state==1?AMBER:WHITE,state==2?.88f:state==1?.78f:.34f);
            icon(a1_BATTERY_DRONE,x,y,k,lost?GRAY:WHITE);
            if(lost || left<=0) return;
            const Text n=std::to_wstring(left);
            const float small=size(s(12));
            say(n,cp,small,x+(w-s(4)-wideOf(n,cp,small))/2-s(1.5f),-cp.line*small*.54f);
        });
        turned(wx(.2477f),wy(.5471f),-5.91f,[&]() {
            const Text a=word(11), b=word(12);
            const float px=size(s(17.5f)), aw=wideOf(a,cpi,px), bw_=wideOf(b,cpi,px), ty=-cpi.line*px*.54f;
            float x=-(aw+bw_+s(51.8f))/2;
            say(a,cpi,px,x,ty); x+=aw+s(4);
            icon(a1_GRIP_CONTROLLER,x,-s(9.5f),s(15.8f)/33.29f,WHITE); x+=s(24.8f);
            say(b,cpi,px,x,ty);
            icon(a1_VISION_GOGGLES,x+bw_+s(4),-s(8),s(19)/40,WHITE);
        });
    }
    void a1Line(float x,float y,float deg,const Text &key,const Text &value,const Text &speed) {
        turned(x,y,deg,[&]() {
            const float px=size(s(17.5f)), small=size(s(13)), kw=wideOf(key,cpi,px), vw=wideOf(value,cpi,px), top=-cpi.line*px*.56f;
            const float x0=-(kw+vw+wideOf(speed,cpi,small)+s(10))/2;
            say(key,cpi,px,x0,top);
            say(value,cpi,px,x0+kw+s(5),top);
            say(speed,cpi,small,x0+kw+vw+s(10),top+cpi.line*(px-small)-s(1.5f),WHITE,.96f);
        });
    }
    void a1Right(bool lost) {
        turned(wx(.6965f),wy(.4168f),7.4f,[&]() {
            const Text t=word(1);
            const float px=size(s(t==L"ATTI"?12:20));
            icon(a1_MODE_BRACKETS,-s(25),-s(18.2f),s(50)/40,WHITE,.84f);
            say(t,cpi,px,-wideOf(t,cpi,px)/2-s(1.5f),-cpi.line*px*.54f,t==L"S"?SPORT:WHITE);
        });
        a1Line(wx(.8057f),wy(.4168f),7.77f,L"D",lost?L"--m":word(4),lost?L"--m/s":word(5));
        a1Line(wx(.7973f),wy(.5629f),6.84f,L"H",lost?L"--m":word(2),lost?L"--m/s":word(3));
        turned(wx(.779f),wy(.032f),2,[&]() {
            float x=-s(192)/2;
            for(int hd=0;hd<2;hd++) {
                const int level=whole(13+hd,4);
                const unsigned c=level<=0?GRAY:level==1?ALARM:level==2?HOLD:WHITE;
                if(hd) icon(a1_HD_BADGE,x,-s(7.5f),s(22)/40,c); else icon(a1_RC_BADGE,x,-s(7.5f),s(22)/40,c);
                for(int i=0;i<4;i++) box(x+s(27+i*5.5f),s(7.5f-5-3*i),s(3),s(5+3.f*i),s(1),i<level?c:WHITE,i<level?1:.28f);
                x+=s(56.5f);
            }
            const int sats=whole(15,0);
            const unsigned c=lost?GRAY:sats<6?ALARM:sats<=10?HOLD:WHITE;
            const float px=size(s(18.5f));
            icon(a1_GNSS_SAT,x,-s(9.5f),s(19)/40,c);
            say(lost?Text(L"--"):std::to_wstring(sats),cp,px,x+s(23),-cp.line*px*.54f,c);
            x+=s(58);
            const std::string see=field(16);
            const unsigned o=lost?GRAY:see=="off"?ALARM:see=="warn"?HOLD:WHITE;
            if(!lost && see=="off") icon(a1_OA_OFF,x,-s(10.5f),s(21)/40,o);
            else icon(a1_OA_ON,x,-s(10.5f),s(21)/(see=="off"?40:37.93f),o);
        });
    }
    void a1Radar() {
        const float cx=wx(.5f), cy=wy(.52f), k=s(134/248.f), turn=3.14159265f/180;
        const auto way=split(field(24),',');
        if(const Text down=word(6); !down.empty()) {
            const float y=cy-s(85), w=s(112), px=size(s(14));
            const unsigned c=field(7)=="1"?SPORT:HOLD;
            place(cx-w/2,y,w/116,s(9)/8.8f);
            fill({0,0,116,0,116,3.2f,65.5f,3.2f,60.2f,8.8f,55.8f,8.8f,50.5f,3.2f,0,3.2f},Along(cx-w/2,y,cx+w/2,y,{{c,0,0},{c,.96f,71},{c,.96f,184},{c,0,255}}));
            centred(down,cp,px,cx-s(40),y-s(3)-cp.line*px,s(80),c);
        }
        const float r=123*k;
        gp::GraphicsPath disc_;
        disc_.AddEllipse(cx-r,cy-r,2*r,2*r);
        glow(disc_,cx,cy,r,r,{{0x141619,.78f,0},{0x22252A,.54f,133},{0x32363D,.16f,209},{0x32363D,0,255}});
        const struct {float r; unsigned in; float a; unsigned rim; float ra,w;} rings[]={
            {94.61f,0x1A1D22,.28f,0x9E9E9E,.72f,1.084f},{68.65f,0x181B1F,.24f,0x747474,.78f,1.8f},{42.68f,0x14171B,.2f,0x747474,.78f,1.8f}};
        for(const auto &q:rings) {
            disc(cx,cy,q.r*k,q.in,q.a);
            gp::Pen rim(shade(q.rim,q.ra),fmaxf(.8f,q.w*k));
            g->DrawEllipse(&rim,cx-q.r*k,cy-q.r*k,2*q.r*k,2*q.r*k);
        }
        gp::Pen dash(shade(0x7094A1,.85f),fmaxf(.8f,1.2f*k));
        for(int i=0;i<48;i++) g->DrawArc(&dash,cx-93.52f*k,cy-93.52f*k,187.04f*k,187.04f*k,i*7.5f,3.75f);
        gp::GraphicsPath cone;
        cone.AddPie(cx-s(50),cy-s(50),s(100),s(100),-116,52);
        glow(cone,cx,cy,s(50),s(50),{{0x49A5B3,.7f,30},{0x49A5B3,0,255}});
        const float north=(-number(way,0)-90)*turn, px=size(s(11));
        centred(L"N",cp,px,cx+cosf(north)*s(52)-s(9),cy+sinf(north)*s(52)-cp.line*px*.52f,s(18));
        icon(a1_RADAR_DRONE,cx-s(12),cy-32.12f*s(.6f)*.52f,s(.6f),WHITE);
        const float far_=number(way,2);
        if(whole(15,0)<6 || far_<2) return;
        const float home=(number(way,1)-90)*turn, d=fmaxf(s(18),fminf(s(53),far_/160*s(53))), hx=cx+cosf(home)*d, hy=cy+sinf(home)*d, a=s(11.5f), b=s(10.5f);
        const Points hex={-a/2,-b,a/2,-b,a,0,a/2,b,-a/2,b,-a,0};
        place(hx+s(1),hy+s(1.2f)); fill(hex,0,.45f);
        place(hx,hy); fill(hex,YELLOW,1);
        const float hp=size(s(13));
        say(L"H",cp,hp,hx-wideOf(L"H",cp,hp)/2-2,hy-cp.line*hp*.54f,0x141414,1,false);
    }
    float a1Card(const Text &t,float bottom,unsigned back,float alpha,unsigned rim,float rimAlpha,unsigned rgb,bool sign) {
        const float right=ax(972), w=s(316), px=size(s(13)), in=s(12)+(sign?s(26):0), step=os.line*px-roundf(px*.25f);
        const auto lines=wrap(t,px,w-s(12)-in);
        const float tall=os.line*px+step*float(lines.size()-1), h=fmaxf(s(36),s(16)+fmaxf(s(20),tall+s(2))), x=right-w, y=bottom-h;
        box(x+s(1),y+s(3),w,h,s(5),0,.35f);
        box(x,y,w,h,s(5),back,alpha,rimAlpha>0?fmaxf(1,s(1)):0,rim,rimAlpha);
        if(sign) icon(a1_WARN_TRI,x+s(12),y+(h-s(15))/2,s(17)/20,rgb,1,false);
        float ty=y+(h-tall)*.46f;
        for(const auto &l:lines) {say(l,os,px,x+in,ty,rgb,.98f,false); ty+=step;}
        return y-s(7);
    }
    void a1Notes(const std::vector<std::string> &a) {
        auto part=[&](size_t i) {return i<a.size()?wide(a[i]):Text();};
        float bottom=ay(750.8f);
        if(const Text t=part(4); !t.empty()) bottom=a1Card(t,bottom,CRIT,.94f,0,0,WHITE,true);
        if(const Text t=part(3); !t.empty()) bottom=a1Card(t,bottom,0x1E2126,.88f,WHITE,.1f,HOLD,true);
        if(const Text t=part(2); !t.empty()) bottom=a1Card(t,bottom,0x24282E,.82f,WHITE,.22f,WHITE,false);
        const Text t=part(6);
        if(t.empty()) return;
        const bool ok=a[5]=="ok", off=a[5]=="disarmed";
        const unsigned mark=ok?0x32D74B:off?HOLD:WHITE;
        const float px=size(s(14)), tall=os.line*px, w=fmaxf(s(54),s(45)+wideOf(t,os,px)), h=s(14)+fmaxf(s(18),tall), x=ax(972)-w, y=bottom-h, m=fminf(s(16),h-s(10));
        box(x,y,w,h,s(5),ok?0x10281A:off?0x2E2206:0x1E2126,.9f,fmaxf(1,s(1)),mark,.55f);
        box(x+s(14),y+(h-m)/2,s(4),m,s(2),mark,1);
        say(t,os,px,x+s(27),y+(h-tall)*.48f,ok?0xD1FAE5:off?0xFEF08A:WHITE,.98f,false);
    }
    void antigravity(const std::string &alerts,bool aim) {
        const auto a=split(alerts,'\t');
        const float side=fminf(bw,bh);
        sc=side/1080; ox=bx+(bw-side)/2; oy=by+(bh-side)/2;
        const bool fpv=field(0)=="fpv", lost=whole(14,4)<=0;
        a1Status(a);
        if(!field(17).empty()) a1Rec();
        a1Camera();
        a1Home();
        if(aim) a1Aim(fpv);
        a1Wings(fpv);
        a1Left(lost);
        a1Right(lost);
        a1Radar();
        a1Notes(a);
    }

    // ---- Betaflight: 12 by 18 pixels a character, two bits each, black outline then white
    void betaflight(const std::string &text,bool digital) {
        const auto part=split(text,'\t');
        if(part.size()<2) return;
        const int rows=int(fminf(16,fmaxf(1,number(part,0,16))));
        const float gw=digital?fminf(bw,bh*4/3):bw, gx=bx+(bw-gw)/2, px=gw/360, py=bh/float(rows)/18;
        const std::string &hex=part[1];
        g->SetSmoothingMode(gp::SmoothingModeNone); // or thin gaps show between the pixels
        gp::SolidBrush ink_[2]={gp::SolidBrush(shade(0,1)),gp::SolidBrush(shade(WHITE,1))};
        for(size_t i=0;i*2+1<hex.size() && int(i)<rows*30;i++) {
            const char two[3]={hex[i*2],hex[i*2+1],0};
            const unsigned code=unsigned(strtoul(two,nullptr,16));
            if(!code || code==0x20) continue;
            const unsigned char *glyph=betaflight_font+code*54;
            const float x=gx+float(i%30)*12*px, y=by+float(i/30)*18*py;
            for(int row=0;row<18;row++) for(int col=0;col<12;) {
                auto of=[&](int c) {return glyph[row*3+(c>>2)]>>(6-2*(c&3))&3;};
                const int v=of(col), from=col;
                while(col<12 && of(col)==v) col++;
                if(v!=0 && v!=2) continue;
                const float l=roundf(x+from*px), t=roundf(y+row*py), r=roundf(x+col*px), b=roundf(y+(row+1)*py);
                g->FillRectangle(&ink_[v==2],l,t,r-l,b-t);
            }
        }
        g->SetSmoothingMode(gp::SmoothingModeAntiAlias);
    }
    void outlined(const Text &t,float px,float x,float y,float room,int side) { // Osd.hx place
        const float w=wideOf(t,deja,px);
        x+=side<0?0:side>0?room-w-4:(room-w)/2-2;
        for(float dx:{-1.f,1.f}) say(t,deja,px,x+dx*.6f,y,0,.9f);
        say(t,deja,px,x,y);
    }
    void simple() {
        const float px=roundf(height*.042f), y=by+bh*.865f, w=bw*.3f;
        outlined(word(0),px,bx+bw*.05f,y,w,-1);
        outlined(word(1),px,width/2.f-w/2,y,w,0);
        outlined(word(2),px,bx+bw*.95f-w,y,w,1);
    }
    void warning(const std::string &raw,bool withSticks) { // Osd.hx fpv_notice
        const Text t=wide(raw);
        const float w=float(width), h=float(height), px=fmaxf(15,roundf(fminf(h*.024f,w*.017f))), y=h*(withSticks?.215f:.145f), tw=wideOf(t,deja,px);
        auto starts=[&](const char *with) {return raw.compare(0,strlen(with),with)==0;};
        const unsigned back=raw=="ARMED"?0x104E2C:raw=="DISARMED"?0xA16207:
            starts("Angle mode")||starts("Acro mode")||starts("Camera mode")||starts("Ready")||starts("Bind Arm")?0x17242C:
            starts("Lower throttle")||starts("Toggle arm")?0xB45309:0xC81E24;
        const float pw=fminf(w*.88f,fmaxf(120,tw+36));
        box((w-pw)/2,y-5,pw,deja.line*px+14,8,back,.92f);
        outlined(t,px,0,y,w,0);
    }

    // ---- Tricks: the art's pieces, from ComboSheet.hx
    gp::Bitmap *sheet=nullptr;
    bool tried=false;
    struct Piece {const char *name; int x,y,w,h;};
    static const Piece *piece(const std::string &name) {
        static const Piece all[]={
#include "combo_pieces.h"
        };
        for(const auto &q:all) if(name==q.name) return &q;
        return nullptr;
    }
    bool art() {
        if(tried) return sheet!=nullptr;
        tried=true;
        const size_t n=size_t(combo_png_end-combo_png);
        IStream *from=nullptr;
        HGLOBAL mem=GlobalAlloc(GMEM_MOVEABLE,n);
        if(!mem) return false;
        memcpy(GlobalLock(mem),combo_png,n); GlobalUnlock(mem);
        if(CreateStreamOnHGlobal(mem,TRUE,&from)!=S_OK) {GlobalFree(mem); return false;}
        gp::Bitmap png(from);
        auto *own=new gp::Bitmap(int(png.GetWidth()),int(png.GetHeight()),PixelFormat32bppPARGB); // decoded once
        {
            gp::Graphics to(own);
            to.DrawImage(&png,0,0,int(png.GetWidth()),int(png.GetHeight()));
        }
        from->Release();
        if(png.GetLastStatus()==gp::Ok && own->GetLastStatus()==gp::Ok) sheet=own; else delete own;
        return sheet!=nullptr;
    }
    // Its top left corner at x,y, turned about it. `cut` keeps the left part, `dim` darkens it. How wide it is.
    float put(const std::string &name,float x,float y,float k,float alpha=1,float cut=1,float turn=0,bool dim=false) {
        const Piece *q=piece(name);
        if(!q || alpha<=0) return 0;
        turned(x,y,turn,[&]() {
            const float w=q->w*k, h=q->h*k;
            if(cut<1) {
                const float c=w*cut, lean=35*k;
                const gp::PointF keep[]={{0,0},{fmaxf(0,c+lean),0},{fmaxf(0,c-lean),h},{0,h}};
                gp::GraphicsPath path; path.AddPolygon(keep,4);
                g->SetClip(&path,gp::CombineModeIntersect);
            }
            gp::ColorMatrix m={{{dim?.32f:1,0,0,0,0},{0,dim?.26f:1,0,0,0},{0,0,dim?.38f:1,0,0},{0,0,0,alpha,0},{0,0,0,0,1}}};
            gp::ImageAttributes how; how.SetColorMatrix(&m);
            g->SetInterpolationMode(gp::InterpolationModeHighQualityBilinear);
            g->DrawImage(sheet,gp::RectF(0,0,w,h),float(q->x),float(q->y),float(q->w),float(q->h),gp::UnitPixel,&how);
        });
        return q->w*k;
    }
    static Text commas(int n) {
        Text t=std::to_wstring(n<0?-n:n);
        for(int i=int(t.size())-3;i>0;i-=3) t.insert(size_t(i),1,L',');
        return n<0?L'-'+t:t;
    }
    // Centred in `room` and turned about the middle of its box, as turnAboutCentre does.
    void leaning(const Text &t,float px,float x,float y,float room,float turn,float alpha=1) {
        const float hh=px*1.45f/2;
        turned(x+room/2,y+hh,turn,[&]() {centred(t,ebi,px,-room/2,-hh,room,WHITE,alpha);});
    }
    void tricks(const std::string &payload) {
        const auto t=split(payload.compare(0,6,"trick:")==0?payload.substr(6):payload,'|');
        auto n=[&](size_t i) {return int(number(t,i));};
        auto part=[](float v) {return fminf(1,fmaxf(0,v/100));};
        if(!art()) return;
        sc=fminf(bh/1080,bw/1920);
        const float k=sc*.6f, right=bx+bw-s(150), left=bx+s(48), top=by+s(150);
        const int phase=n(0), session=n(7), best=n(8), fade=n(10), older=n(11);
        float y=by+s(34);
        const float big=roundf(fmaxf(11,s(24)));
        if(session>0 && fade>0) {
            const bool high=fade>100 && best>0;
            say((high?Text(session>=best?L"NEW HIGH SCORE ":L"HIGH SCORE ")+commas(best):L"SCORE "+commas(session)),ebi,big,left,y,high?0xFF8A3D:WHITE,
                high?(fade-100)/100.f:fade/100.f);
        }
        y+=big*1.6f;
        const std::string chain=t.size()>4?t[4]:"";
        const float flash=part(number(t,6));
        if(phase==1 && !chain.empty()) {
            const auto items=split(chain,',');
            for(int row=0,i=int(items.size())-1;i>=0 && row<4;i--,row++) {
                const auto kv=split(items[size_t(i)],':');
                std::string name=kv[0];
                int count=kv.size()>1?int(number(kv,1)):1;
                if(name=="roll" && (count==2 || count==3)) {name=count==2?"double-roll":"triple-roll"; count=1;}
                const float z=row?.85f:1.15f+.2f*flash, a=row?.8f:1, tall=96*z*k, w=put(name,left,y,z*k,a), px=roundf(fmaxf(11,44*z*k));
                Text label=w>0?Text():wide(name);
                if(count>1) label+=(w>0?L"\u00d7":L" \u00d7")+std::to_wstring(count);
                say(label,ebi,px,left+(w>0?w+6*k:0),y+tall/2-px*.74f,WHITE,a);
                y+=tall+4*k;
            }
            if(older>0) say(L"+"+std::to_wstring(older)+L" more",ebi,roundf(fmaxf(10,s(18))),left,y+2*k,WHITE,.75f);
        }
        const std::string mult="x"+std::to_string(n(1)<1?1:n(1)>10?10:n(1));
        const Piece *mq=piece(mult);
        const int score=n(2);
        const float show=part(number(t,9)), alpha=fminf(1,show*3);
        if(!mq) return;
        if(phase==1) {
            const float x=right-640*k, h=253*k, mid=top+h/2, rest=part(number(t,3)), pop=1+.25f*flash, ty=top+h-20*k, px=roundf(50*k);
            put("banner",x,top,k,1,1,0,true);
            put("banner",x,top,k,1,rest>=1?1:.07f+.86f*rest);
            put("combo-word",x+70*k,mid-82.5f*k,k);
            put(mult,right+24*k-mq->w*k/2*(1+pop),mid-26*k-mq->h*k*pop/2,k*pop);
            put("points-tag",right-250*k,ty,k);
            leaning(commas(score),px,right-250*k,ty+72.5f*k-px*.74f,250*k,-6.5f);
        } else if(phase==2) {
            const float pop=show>.85f?1+(show-.85f)*1.2f:1, cx=right-214.5f*k, ms=170/197.f*k*pop, cs=96/157.f*k*pop, y2=top+300*k, x=right-350*k, px=roundf(58*k);
            put("vi-badge",cx-214.5f*k*pop,top-20*k,k*pop,alpha);
            put("combo-word",cx+10*k-172.5f*cs,top+210*k,cs,alpha);
            put(mult,cx+20*k-mq->w*ms/2,top+60*k,ms,alpha);
            put("brush-tag",x,y2,k,alpha);
            leaning(L"+"+commas(score),px,x,y2+93*k-px*.74f,360*k,-12,alpha);
        } else if(phase==3) {
            const float c=cosf(-.10471976f), z=sinf(-.10471976f), x=right-640*k, y2=top+77*k, mx=x+(320*c-129*z)*k, my=y2+(320*z+129*c)*k;
            put("banner-cracked",x,y2,k,alpha,1,-6);
            put("bailed-word",mx+(-132*c+60*z)*k,my+(-132*z-60*c)*k,k,alpha,1,-6);
            const Text lost=commas(score);
            const float px=roundf(50*k), w=wideOf(lost,ebi,px), y3=top+300*k;
            say(lost,ebi,px,right-20*k-w-4,y3,0xB8BCC4,alpha);
            for(int pass=0;pass<2;pass++) line(pass?fmaxf(2,6*k):fmaxf(3,12*k),pass?0xFF3D8B:0x0E0812,alpha,right-36*k-w,y3+px*.95f,right-12*k,y3+px*.55f);
        }
    }

    // Parts by \x1e, as lib.rs pilot_osd() writes them: 16:9 and digital, the style, its text, its alerts,
    // sticks, crosshair, compass, tricks, warning.
    void paint(const char *text,int w,int h) {
        width=w; height=h;
        ink.assign(size_t(w)*h,0);
        gp::Bitmap page(w,h,w*4,PixelFormat32bppPARGB,reinterpret_cast<BYTE*>(ink.data()));
        gp::Graphics canvas(&page);
        canvas.SetSmoothingMode(gp::SmoothingModeAntiAlias);
        canvas.SetPixelOffsetMode(gp::PixelOffsetModeHalf);
        canvas.SetTextRenderingHint(gp::TextRenderingHintAntiAlias);
        g=&canvas;
        auto part=split(text,'\x1e');
        part.resize(9);
        part[0].resize(2,'0');
        p=split(part[2],'\t');
        if(part[0][0]=='1') { // Osd.hx osdBox
            bw=fminf(float(w),h*16/9.f); bh=bw*9/16;
        } else {
            bw=fminf(float(w),h*4/3.f); bh=float(h);
        }
        bx=(w-bw)/2; by=(h-bh)/2;
        const bool a1=part[1]=="a1", aim=part[5]=="1", compass=part[6].compare(0,6,"nav:1,")==0;
        if(part[1]=="grid") betaflight(part[2],part[0][1]=='1');
        if(part[1]=="simple") {p.resize(3); simple();}
        if(part[1]=="dji" && p.size()>=22) {sc=fminf(bh/1080,bw/1920); dji(part[3]);}
        if(a1 && p.size()>=27) antigravity(part[3],aim);
        sc=fminf(h/1080.f,w/1920.f);
        if(!part[4].empty()) sticks(part[4],a1?186:compass?102:24);
        if(aim && !a1) crosshair();
        if(part[6].compare(0,4,"nav:")==0) nav(part[6],!part[4].empty(),a1);
        if(!part[7].empty()) tricks(part[7]);
        if(!part[8].empty()) warning(part[8],!part[4].empty());
        canvas.Flush(gp::FlushIntentionSync);
        g=nullptr;
    }
    void dji(const std::string &alerts) {
        const bool o4=p[0]=="o4";
        if(!o4 && !p[21].empty()) homePoint();
        if(!o4) storage();
        if(!p[18].empty()) recTime();
        if(!p[17].empty()) gimbal();
        if(const Text zoom=word(22); !zoom.empty()) {
            const float px=size(s(29));
            say(zoom,bi,px,bx+bw-s(93)-wideOf(zoom,bi,px)/2-s(2),by+s(850));
        }
        prompts(alerts);
        if(!o4) bottomLeft();
        bottomRight(o4);
    }
};
