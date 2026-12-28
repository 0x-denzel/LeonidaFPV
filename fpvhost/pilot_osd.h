// The OSD over the finished picture, after the recorder has its copy: the pilot sees it, the video
// doesn't. The movie (mod/movie: Osd.hx, DjiOsd.hx, AntigravityOsd.hx) draws the same OSD the rest of
// the time; what changes there has to change here and in pilot_styles.h. Painted with GDI+ on its own
// thread, 30 times a second at most: the render thread only copies a finished sheet. Included by
// analog.cpp, inside its namespace.
namespace gp=Gdiplus;
constexpr unsigned MOST=2048; // bridge.rs: PILOT_OSD_BYTES
constexpr wchar_t DEGREE=0xB0, DOT=0xB7;

#define FILE_BYTES(name,file) \
    extern "C" const unsigned char name[]; extern "C" const unsigned char name##_end[]; \
    asm(".section .rdata,\"dr\"\n.balign 16\n.globl " #name "\n" #name ":\n.incbin \"" file "\"\n.globl " #name "_end\n" #name "_end:\n.byte 0\n.text\n");
}
FILE_BYTES(font_bi,"../mod/movie/Saira-BoldItalic.ttf")
FILE_BYTES(font_ebi,"../mod/movie/Saira-ExtraBoldItalic.ttf")
FILE_BYTES(font_eb,"../mod/movie/Saira-ExtraBold.ttf")
FILE_BYTES(font_os,"../mod/movie/OpenSans-Regular.ttf")
FILE_BYTES(font_cp,"../mod/movie/ChakraPetch-Bold.ttf")
FILE_BYTES(font_cpi,"../mod/movie/ChakraPetch-BoldItalic.ttf")
FILE_BYTES(font_deja,"../mod/movie/DejaVuSans-Bold.ttf")
FILE_BYTES(betaflight_font,"../mod/movie/bfont.bin")
FILE_BYTES(combo_png,"../mod/movie/combo_sheet.png")
namespace {
struct Face {
    gp::PrivateFontCollection set;
    gp::FontFamily family;
    int style=0;
    float up=0, line=0; // of an em
    bool load(const unsigned char *from,const unsigned char *to) {
        int n=0;
        if(set.AddMemoryFont(from,int(to-from))!=gp::Ok || set.GetFamilies(1,&family,&n)!=gp::Ok || n!=1) return false;
        for(int s:{gp::FontStyleRegular,gp::FontStyleItalic,gp::FontStyleBold,gp::FontStyleBoldItalic})
            if(family.IsStyleAvailable(s)) {style=s; break;}
        const float em=float(family.GetEmHeight(style));
        if(em<=0) return false;
        up=family.GetCellAscent(style)/em;
        line=up+family.GetCellDescent(style)/em;
        return true;
    }
};
using Text=std::wstring;
Text wide(const std::string &s) {
    Text out(s.size(),L'\0');
    const int n=s.empty()?0:MultiByteToWideChar(CP_UTF8,0,s.data(),int(s.size()),&out[0],int(out.size()));
    out.resize(n>0?n:0);
    return out;
}
std::vector<std::string> split(const std::string &s,char by) {
    std::vector<std::string> out(1);
    for(char c:s) if(c==by) out.emplace_back(); else out.back()+=c;
    return out;
}
float number(const std::vector<std::string> &p,size_t i,float other=0) {
    if(i>=p.size()) return other;
    char *end=nullptr;
    const float v=strtof(p[i].c_str(),&end);
    return end==p[i].c_str() || !(fabsf(v)<1e7f) ? other : v;
}
struct Painter {
    static constexpr unsigned WHITE=0xFFFFFF, ORANGE=0xE88318, RED=0xE31B23, AMBER=0xFFAE2B;
    Face bi,ebi,eb,os,cp,cpi,deja;
    std::vector<unsigned> ink; // premultiplied BGRA
    int width=0,height=0;
    gp::Graphics *g=nullptr;
    gp::StringFormat plain{gp::StringFormat::GenericTypographic()};
    float bx=0,by=0,bw=0,bh=0,sc=1;
    bool open() {
        plain.SetFormatFlags(plain.GetFormatFlags()|gp::StringFormatFlagsMeasureTrailingSpaces);
        return bi.load(font_bi,font_bi_end) && ebi.load(font_ebi,font_ebi_end) && eb.load(font_eb,font_eb_end) && os.load(font_os,font_os_end) &&
            cp.load(font_cp,font_cp_end) && cpi.load(font_cpi,font_cpi_end) && deja.load(font_deja,font_deja_end);
    }
    float s(float px) const {return px*sc;}
    static gp::Color shade(unsigned rgb,float alpha) {
        return gp::Color(BYTE(fminf(1,fmaxf(0,alpha))*255+.5f),BYTE(rgb>>16),BYTE(rgb>>8),BYTE(rgb));
    }
    float size(float px) const {return fmaxf(8,roundf(px));}
    float wideOf(const Text &t,const Face &f,float px) const {
        if(t.empty()) return 0;
        gp::Font font(&f.family,px,f.style,gp::UnitPixel);
        gp::RectF box;
        g->MeasureString(t.c_str(),int(t.size()),&font,gp::PointF(0,0),&plain,&box);
        return box.Width;
    }
    void say(const Text &t,const Face &f,float px,float x,float y,unsigned rgb=WHITE,float alpha=1,bool edge=true) {
        if(t.empty()) return;
        gp::GraphicsPath path;
        path.AddString(t.c_str(),int(t.size()),&f.family,f.style,px,gp::PointF(x+2,y+2),&plain); // Flash's 2 px gutter
        if(edge) for(float w:{4.f,2.4f}) {
            gp::Pen pen(shade(0,(w>3?.28f:.62f)*alpha),w);
            pen.SetLineJoin(gp::LineJoinRound);
            g->DrawPath(&pen,&path);
        }
        gp::SolidBrush fill(shade(rgb,alpha));
        g->FillPath(&fill,&path);
    }
    // Centred in `room` from x, as the movie's placeVice does it.
    void centred(const Text &t,const Face &f,float px,float x,float y,float room,unsigned rgb=WHITE,float alpha=1) {
        say(t,f,px,x+(room-wideOf(t,f,px))/2-2,y,rgb,alpha);
    }
    void disc(float x,float y,float r,unsigned rgb,float alpha) {
        gp::SolidBrush fill(shade(rgb,alpha));
        g->FillEllipse(&fill,x-r,y-r,2*r,2*r);
    }
    void line(float w,unsigned rgb,float alpha,float x0,float y0,float x1,float y1) {
        gp::Pen pen(shade(rgb,alpha),w);
        pen.SetStartCap(gp::LineCapRound); pen.SetEndCap(gp::LineCapRound);
        g->DrawLine(&pen,x0,y0,x1,y1);
    }
    // Flash's drawRoundRect: `d` is the corner's width, twice its radius.
    void box(float x,float y,float w,float h,float d,unsigned rgb,float alpha,float edge=0,unsigned edgeRgb=0,float edgeAlpha=0) {
        gp::GraphicsPath path;
        d=fminf(d,fminf(w,h));
        if(d<.5f) path.AddRectangle(gp::RectF(x,y,w,h));
        else {
            path.AddArc(x,y,d,d,180,90); path.AddArc(x+w-d,y,d,d,270,90);
            path.AddArc(x+w-d,y+h-d,d,d,0,90); path.AddArc(x,y+h-d,d,d,90,90);
            path.CloseFigure();
        }
        if(alpha>0) {gp::SolidBrush fill(shade(rgb,alpha)); g->FillPath(&fill,&path);}
        if(edge>0) {gp::Pen pen(shade(edgeRgb,edgeAlpha),edge); g->DrawPath(&pen,&path);}
    }
    // osd_icons.h: rings of x,y, each closed by 1e9. `only` picks one ring, `flip` mirrors about x.
    template<size_t K> void icon(const float (&at)[K],float x,float y,float scale,unsigned rgb,float alpha=1,bool shadow=true,bool flip=false,int only=-1) {
        gp::GraphicsPath path(gp::FillModeAlternate);
        std::vector<gp::PointF> ring;
        int n=0;
        for(size_t i=0;i<K;) {
            if(at[i]>1e8f) {
                if((only<0 || only==n) && ring.size()>2) path.AddPolygon(ring.data(),int(ring.size()));
                ring.clear(); n++; i++;
                continue;
            }
            ring.emplace_back(flip?x-at[i]*scale:x+at[i]*scale,y+at[i+1]*scale);
            i+=2;
        }
        if(shadow) {
            gp::Matrix by; by.Translate(1.3f,1.5f);
            gp::GraphicsPath *under=path.Clone();
            under->Transform(&by);
            gp::SolidBrush dark(shade(0,alpha*.45f));
            g->FillPath(&dark,under);
            delete under;
        }
        gp::SolidBrush fill(shade(rgb,alpha));
        g->FillPath(&fill,&path);
    }

    std::vector<std::string> p; // DjiOsd.hx parsePayload
    std::string field(size_t i) const {return i<p.size()?p[i]:std::string();}
    Text word(size_t i) const {return wide(field(i));}

    void homePoint() {
        const std::string home=field(21);
        const float cy=by+bh/2, scale=s(1), h=27.46f*scale;
        if(home=="L") return icon(a1_HOME_POINT,bx+s(64),cy-h/2,scale,AMBER);
        if(home=="R") return icon(a1_HOME_POINT,bx+bw-s(64),cy-h/2,scale,AMBER,1,true,true);
        const auto at=split(home,',');
        const float u=fminf(.94f,fmaxf(.06f,number(at,0,.5f))), v=fminf(.88f,fmaxf(.08f,number(at,1,.5f)));
        icon(a1_HOME_CIRCLE_H,bx+bw*u-s(14),by+bh*v-s(14),s(28)/24,AMBER);
    }
    void storage() {
        const float right=bx+bw-s(88), w=s(40), h=s(26), px=size(s(27));
        float y=by+s(56);
        for(int row=0;row<2;row++) {
            const Text left=word(19+row);
            if(left.empty()) continue;
            const float x=right-w;
            if(row==0) {icon(ic_SA_CAM,x,y,w/415,WHITE); icon(ic_SA_TRI,x,y,w/415,WHITE);}
            else {icon(ic_SG_CAM,x,y,w/416,WHITE); icon(ic_SG_GOG,x,y,w/416,WHITE);}
            say(left,bi,px,x-s(10)-wideOf(left,bi,px)-s(4),y+(h-bi.line*px)*.45f);
            y+=h+s(10);
        }
    }
    void recTime() {
        const Text t=word(18);
        const float px=size(s(27)), x=bx+bw-s(88)-wideOf(t,ebi,px)-s(4), y=by+s(134);
        say(t,ebi,px,x,y);
        disc(x-s(31),y+ebi.line*px*.56f,s(7),0xF31628,1);
    }
    void gimbal() {
        const float left=bx+bw-s(106), w=s(26), top=by+s(228), h=s(610), cx=left+w/2, deg=number(p,17);
        for(int i=0;i<53;i++) {
            const float y=top+i/52.f*h;
            const bool big=i%10==2, mid=!big && i%5==2;
            const float tw=s(big?24:mid?17:10), th=s(big?2.2f:1.8f), alpha=big?1:.85f;
            box(cx-tw/2+s(1.2f),y-th/2+s(1.4f),tw,th,s(1),0,alpha*.45f);
            box(cx-tw/2,y-th/2,tw,th,s(1),WHITE,alpha);
        }
        const float y=top+fminf(.96f,fmaxf(.04f,(75-deg)/160))*h, r=s(9), x=left+w-s(4)-r;
        disc(x+s(1.2f),y+s(1.4f),r,0,.45f);
        disc(x,y,r,WHITE,1);
        const Text t=std::to_wstring(int(roundf(deg)))+DEGREE;
        const float px=size(s(29));
        say(t,bi,px,x-r-s(14)-wideOf(t,bi,px)-s(4),y-bi.line*px*.54f);
    }
    // Lines no wider than `room`, broken at spaces.
    std::vector<Text> wrap(const Text &t,float px,float room) const {
        std::vector<Text> lines(1);
        Text next;
        auto place=[&]() {
            const Text longer=lines.back().empty()?next:lines.back()+L' '+next;
            if(!lines.back().empty() && wideOf(longer,os,px)>room) lines.push_back(next); else lines.back()=longer;
            next.clear();
        };
        for(wchar_t c:t) {
            if(c==L' ') place();
            else if(c==L'\n') {place(); lines.emplace_back();}
            else next+=c;
        }
        place();
        return lines;
    }
    float card(const Text &t,float bottom,float px,float padX,float padY,float bar,float gap,float least,float most,float more,
               unsigned back,float backAlpha,float edge,unsigned edgeRgb,float edgeAlpha,unsigned barRgb,float barAlpha,float barTall,unsigned rgb,float alpha) {
        const float extra=padX*2+bar+gap;
        const auto lines=wrap(t,px,most-extra);
        float widest=0;
        for(const auto &l:lines) widest=fmaxf(widest,wideOf(l,os,px));
        const float w=fminf(most,fmaxf(least,widest+extra+more)), step=(os.line-.34f)*px;
        const float tall=os.line*px+step*float(lines.size()-1), inner=fmaxf(barTall,tall+s(4)), h=padY*2+inner;
        const float x=bx+bw-s(128)-w, y=bottom-h, mark=fminf(barTall,inner);
        box(x,y,w,h,s(8),back,backAlpha,edge,edgeRgb,edgeAlpha);
        box(x+padX,y+(h-mark)/2,bar,mark,s(3),barRgb,barAlpha);
        float ty=y+(h-tall)*.48f-2;
        for(const auto &l:lines) {say(l,os,px,x+padX+bar+gap,ty,rgb,alpha,false); ty+=step;}
        return y;
    }
    void prompts(const std::string &alerts) {
        const auto a=split(alerts,'\t');
        const Text info=wide(a[0]), status=a.size()>2?wide(a[2]):Text();
        const std::string sev=a.size()>1?a[1]:"";
        float bottom=by+bh-s(132);
        if(!sev.empty() && !status.empty()) {
            const bool crit=sev=="crit", ok=sev=="ok", off=sev=="disarmed", calm=sev=="neutral", note=sev=="info", pill=ok||off||calm;
            const unsigned edge=crit?0xFF8A8E:ok?0x34D399:off?0xFBBF24:calm?WHITE:note?0x22D3EE:ORANGE;
            bottom=card(status,bottom,size(s(21)),s(calm?14:20),s(calm?10:12),s(6),s(calm?10:14),s(calm?60:pill?72:260),s(640),s(calm?0:pill?2:12),
                crit?RED:ok?0x10281A:off?0x2E2206:0x1D2022,crit?.94f:calm?.82f:.9f,s(1.2f),edge,.55f,crit?unsigned(WHITE):edge,1,s(28),
                ok?0xD1FAE5:off?0xFEF08A:WHITE,.98f)-s(10);
        }
        if(!info.empty()) card(info,bottom,size(s(19.5f)),s(20),s(12),s(5),s(14),s(420),s(760),s(12),0x1D2022,.9f,s(1),0x22D3EE,.35f,0x22D3EE,.9f,s(26),WHITE,.94f);
    }
    float column(float x,float bottom,const Text &sub,const Text &label,const Text &value) {
        const float px=size(s(39)), small=size(s(27)), lw=wideOf(label,ebi,px), main=lw+s(16)+wideOf(value,ebi,px), sw=wideOf(sub,bi,small);
        const float w=fmaxf(main,sw), top=bottom-ebi.line*px+s(5);
        say(label,ebi,px,x+w-main,top);
        say(value,ebi,px,x+w-main+lw+s(16),top);
        say(sub,bi,small,x+w-sw,top-bi.line*small);
        return x+w;
    }
    void bottomLeft() {
        float x=bx+s(88);
        const float y=by+bh-s(50), w=s(78), h=s(64);
        const std::string mode=field(1);
        if(mode=="C") {
            const float px=size(s(60));
            say(L"C",ebi,px,x+(w-wideOf(L"C",ebi,px))/2,y-h/2-ebi.line*px*.52f);
        } else if(mode=="S") icon(ic_MODE_S,x,y-h,w/64,WHITE,.92f);
        else if(mode=="M") icon(ic_MODE_M,x,y-h,w/64,WHITE,.92f);
        else icon(ic_MODE_N,x,y-h,w/64,WHITE,.92f);
        x=column(x+w+s(48),y,word(3),L"H",word(2));
        x=column(x+s(48),y,word(5),L"D",word(4));
        const Text ground=word(6);
        if(ground.empty()) return;
        x+=s(42);
        const float px=size(s(38));
        icon(ic_GROUND_ARROW,x,y-s(32),s(20)/22,WHITE);
        say(ground,ebi,px,x+s(30),y-s(2)-ebi.line*px+s(5));
    }
    void signalRow(float x,float y,float h,const Text &tag,int level) {
        const float px=size(s(18)), bars=x+s(32);
        say(tag,bi,px,x,y+(h-bi.line*px)/2,WHITE,level<=0?.62f:1);
        if(level<=0) {
            for(int i=0;i<4;i++) box(bars+i*s(8.8f),y+(h-s(2.8f))/2,s(6.8f),s(2.8f),s(1),WHITE,.72f);
            return;
        }
        const unsigned live=level==1?RED:level==2?ORANGE:WHITE;
        for(int i=0;i<4;i++) icon(ic_SIG_BARS,bars,y+(h-s(18))/2,s(1),i<level?live:unsigned(WHITE),i<level?1:.28f,true,false,i);
    }
    void bottomRight(bool o4) {
        float x=bx+bw-s(88);
        const float cy=by+bh-s(74), gap=s(26);
        // A number standing right-aligned at x. Where it starts.
        auto figure=[&](const Text &t,float px,float back) {
            px=size(s(px));
            const float at=x-wideOf(t,ebi,px)-s(back);
            say(t,ebi,px,at,cy-ebi.line*px*.52f);
            return at;
        };
        x=figure(word(16),34,3)-s(11)-s(58);
        icon(ic_GOGGLES,x,cy-s(33)/2,s(58)/186,WHITE);
        x-=(o4?0:s(4))+gap;
        if(!o4) {
            const int sats=int(number(p,15));
            const unsigned dish=sats<6?0xF31628:sats<=10?ORANGE:WHITE, arcs=sats<6?0x590C18:dish;
            x-=s(80);
            icon(ic_ANT_DISH,x,cy-s(20),s(42)/86,dish);
            icon(ic_ANT_ARCS,x,cy-s(20),s(42)/86,arcs);
            say(word(15),ebi,size(s(20)),x+s(44),cy-s(24),dish);
            x-=gap+s(54);
            const std::string see=field(14);
            icon(ic_VISION,x,cy-s(20),s(54)/46,see=="warn"?RED:see=="off"?0x9CA3AF:WHITE);
            x-=gap;
        }
        const Text rate=word(13);
        const float big=size(s(27)), small=size(s(16)), rw=wideOf(rate,ebi,big), uw=wideOf(L"Mbps",bi,small), w=fmaxf(rw,uw);
        const float top=cy-(ebi.line*big+bi.line*small-s(6))*.52f;
        x-=w;
        say(rate,ebi,big,x+(w-rw)/2,top);
        say(L"Mbps",bi,small,x+(w-uw)/2,top+ebi.line*big-s(7));
        x-=gap+s(66);
        signalRow(x,cy-s(22.5f),s(20),L"RC",int(number(p,11)));
        signalRow(x,cy+s(2.5f),s(20),L"HD",int(number(p,12)));
        x-=gap;
        if(o4) {
            x-=s(6);
            x=figure(word(7),36,2);
            icon(ic_O4_CRAFT,x-s(40),cy-s(14),s(26)/24,WHITE);
            return;
        }
        x-=s(4);
        x=figure(word(10),37,2)-gap-s(82);
        const float k=s(82)/99, y=cy-s(22), full=73.15f*fminf(100,fmaxf(0,number(p,9)))/100*k;
        const int state=int(number(p,8));
        if(full>.5f) box(x+9.42f*k,y+9.42f*k,full,33.92f*k,fminf(8*k,full),state==2?RED:state==1?ORANGE:0xA1A1A1,state?.95f:.85f);
        icon(ic_BAT_FRAME,x,y,k,WHITE);
        const Text left=word(7);
        const float px=size(s(24));
        say(left,ebi,px,x+(s(73)-wideOf(left,ebi,px))/2-s(1),cy-ebi.line*px*.52f);
    }

    void sticks(const std::string &at,float top) { // Osd.hx drawSticks
        const auto v=split(at,',');
        const float side=s(88), gap=s(24), pad=s(9), cx=bx+bw/2, y=by+s(top);
        const float ax[2]={number(v,3),number(v,0)}, ay[2]={number(v,2),number(v,1)}, xs[2]={cx-gap/2-side,cx+gap/2};
        const unsigned cols[2]={0xFF3D8B,0xFF8A3D};
        for(int i=0;i<2;i++) {
            const float x=xs[i], mx=x+side/2, my=y+side/2;
            box(x-s(2.5f),y-s(2.5f),side+s(5),side+s(5),s(12),cols[i],.14f);
            box(x,y,side,side,s(10),0x18101C,.62f,fmaxf(1.2f,s(2)),cols[i],.82f);
            box(x+s(2),y+s(2),side-s(4),side-s(4),s(8),0,0,fmaxf(.8f,s(1)),WHITE,.14f);
            line(fmaxf(.9f,s(1)),WHITE,.22f,mx,y+s(6),mx,y+side-s(6));
            line(fmaxf(.9f,s(1)),WHITE,.22f,x+s(6),my,x+side-s(6),my);
            const float dx=x+pad+(fminf(1,fmaxf(-1,ax[i]))+1)/2*(side-pad*2), dy=y+side-pad-(fminf(1,fmaxf(-1,ay[i]))+1)/2*(side-pad*2);
            line(fmaxf(1.2f,s(2.2f)),cols[i],.78f,mx,my,dx,dy);
            disc(dx,dy,s(10),cols[i],.26f); disc(dx,dy,s(6.4f),cols[i],.88f);
            disc(dx,dy,s(4.4f),0x18101C,.9f); disc(dx,dy,s(3.2f),WHITE,.98f);
        }
    }
    void crosshair() {
        const float cx=bx+bw/2, cy=by+bh/2, gap=s(5.5f), arm=s(12.5f);
        for(int pass=0;pass<2;pass++) {
            const float w=pass?fmaxf(1.4f,s(2)):fmaxf(2.6f,s(3.6f)), a=pass?.94f:.65f;
            const unsigned c=pass?WHITE:0;
            line(w,c,a,cx-arm,cy,cx-gap,cy); line(w,c,a,cx+gap,cy,cx+arm,cy);
            line(w,c,a,cx,cy-arm,cx,cy-gap); line(w,c,a,cx,cy+gap,cx,cy+arm);
        }
        disc(cx,cy,fmaxf(2,s(2.8f)),0,.72f);
        disc(cx,cy,fmaxf(1.2f,s(1.7f)),WHITE,.96f);
    }
    void waypoint(float cx,float cy,float r) { // AntigravityIcons.drawWaypointBadge
        gp::GraphicsPath arcs;
        for(int i=0;i<4;i++) {
            arcs.AddArc(cx-r,cy-r,2*r,2*r,i*90-115.f,50);
            arcs.AddArc(cx-r*.77f,cy-r*.77f,r*1.54f,r*1.54f,i*90-65.f,-50);
            arcs.CloseFigure();
        }
        gp::SolidBrush white(shade(WHITE,.98f)), teal(shade(0x25F0C8,1));
        gp::Pen rim(shade(0x0B1418,.94f),fmaxf(1,r*.13f)), dark(shade(0,.96f),fmaxf(1.1f,r*.14f));
        g->FillPath(&white,&arcs); g->DrawPath(&rim,&arcs);
        const float py=cy-r*.12f, pr=r*.44f;
        gp::GraphicsPath pin;
        pin.AddArc(cx-pr,py-pr,2*pr,2*pr,25,-230);
        pin.AddLine(cx,cy+r*.56f,cx,cy+r*.56f);
        pin.CloseFigure();
        g->FillPath(&teal,&pin); g->DrawPath(&dark,&pin);
        disc(cx,py,r*.19f,0,.96f);
    }
    static Text metres(float m) {return std::to_wstring(int(roundf(m)))+L"m";}
    void nav(const std::string &payload,bool withSticks,bool a1) { // Osd.hx drawNav
        const auto n=split(payload.substr(4),',');
        const bool compass=number(n,0)==1;
        const float cx=bx+bw/2, small=roundf(fmaxf(10,s(12.5f)));
        if(compass) {
            const float w=s(640), left=cx-w/2, y=by+s(29), row=y+s(22), per=(w-s(48))/140, r=s(11.5f);
            box(left,y-s(1.5f),w,s(3),s(1.5f),0x161920,.48f,fmaxf(.8f,s(1)),WHITE,.1f);
            disc(cx,y,s(11),0,.9f); disc(cx,y,s(9),0x1E2128,.94f);
            const gp::PointF arrow[]={{cx,y-s(5.2f)},{cx+s(4.2f),y+s(4.2f)},{cx,y+s(2)},{cx-s(4.2f),y+s(4.2f)}};
            gp::SolidBrush white(shade(WHITE,.96f));
            g->FillPolygon(&white,arrow,4);
            for(int i=0;i<4;i++) {
                float off=fmodf(i*90-number(n,1),360);
                if(off>180) off-=360;
                if(off<-180) off+=360;
                if(fabsf(off)>68) continue;
                const float mid=1-fabsf(off)/68, px=roundf(fmaxf(10,s(12+3.5f*mid)));
                centred(Text(1,L"NESW"[i]),eb,px,cx+off*per-s(16),row-px*.65f,s(32),WHITE,.68f+.32f*mid);
            }
            const float home=number(n,2), hx=cx+fminf(68,fmaxf(-68,home))*per;
            disc(hx,row,r,0,.88f);
            icon(a1_HOME_CIRCLE_H,hx-s(9.5f),row-s(9.5f),s(19)/24,AMBER,1,false);
            auto under=[&](float x) {return fmaxf(left,fminf(left+w-s(72),x-s(36)));};
            centred((home<-68?L"< ":home>68?L"> ":L"")+metres(number(n,3)),os,small,under(hx),row+r+s(2),s(72));
            if(number(n,4)==1) {
                const float wx=cx+fminf(68,fmaxf(-68,number(n,5)))*per;
                waypoint(wx,row,r);
                centred(metres(number(n,6)),os,small,under(wx),row+r+s(fabsf(wx-hx)<s(44)?15:2),s(72));
            }
        }
        if(const int rth=a1?0:int(number(n,11))) { // the A1 has its own
            const float y=by+s(withSticks?(compass?202:124):(compass?94:24)), px=roundf(fmaxf(10,s(13))), h=s(30), mark=s(16);
            const Text dot=Text(L"  ")+DOT+L"  ";
            const Text t=Text(L"RTH ")+DOT+(rth==1?L" CLIMBING":rth==2?L" RETURNING HOME":L" AUTO LANDING")+dot+
                (rth==3?L"MOVE STICKS TO TAKE OVER":L"MOVE STICKS TO CANCEL");
            const float w=s(12+3.5f+8+16+8+14)+wideOf(t,eb,px), x=cx-w/2;
            const unsigned accent=rth==3?0xFF3D8B:AMBER;
            box(x+s(1.5f),y+s(2.5f),w,h,s(7),0,.36f);
            box(x,y,w,h,s(7),0x120E18,.86f,fmaxf(1,s(1.4f)),accent,.78f);
            box(x+s(12),y+(h-mark)/2,s(3.5f),mark,s(2),accent,1);
            icon(a1_HOME_CIRCLE_H,x+s(23.5f),y+(h-mark)/2,mark/24,accent,1,false);
            say(t,eb,px,x+s(47.5f),y+(h-eb.line*px)*.44f-2);
        }
        const int pilot=int(number(n,7));
        const float px=roundf(fmaxf(10,s(13)));
        if(pilot==1) {
            const float x=bx+number(n,8,.5f)*bw, y=by+number(n,9,.5f)*bh, half=s(11);
            icon(a1_HOME_POINT_DOWN,x-half,y-half,s(22)/24,AMBER);
            centred(metres(number(n,10)),eb,px,x-s(56),y-half-s(20),s(112),AMBER);
        } else if(pilot==2 || pilot==3) {
            const bool right=pilot==3;
            const float x=right?bx+bw-s(52):bx+s(52), y=by+bh*.4f, k=s(32)/40, h=27.46f*k;
            icon(a1_HOME_POINT,x,y-h/2,k,AMBER,1,true,right);
            centred(metres(number(n,10)),eb,px,x-s(right?52:12),y+h/2+s(3),s(64),AMBER);
        }
    }
};
#include "pilot_styles.h"

SRWLOCK textLock=SRWLOCK_INIT;
char textWanted[MOST];
ULONGLONG textAsked;
unsigned textRun; // one more each time the OSD comes back, so an old sheet never shows
HANDLE textWake;
// What is wanted now: 0 for nothing.
unsigned readText(char *out) {
    AcquireSRWLockShared(&textLock); // held for a copy of 1 KB at most
    if(out) memcpy(out,textWanted,MOST);
    const unsigned run=*textWanted && GetTickCount64()-textAsked<150 ? textRun : 0;
    ReleaseSRWLockShared(&textLock);
    return run;
}

SRWLOCK sheetLock=SRWLOCK_INIT; // the panel's sheets, and that there is a panel
struct Panel {
    enum State {FREE,READY,COPIED};
    struct Sheet {
        ComPtr<ID3D12Resource> buffer;
        unsigned char *to=nullptr;
        State state=FREE;
        UINT64 until=0;
        unsigned run=0;
    } sheets[3];
    ComPtr<ID3D12Device> device;
    ComPtr<ID3D12CommandQueue> queue;
    ComPtr<ID3D12Fence> fence;
    ComPtr<ID3D12RootSignature> root;
    ComPtr<ID3D12DescriptorHeap> rtv,srv;
    ComPtr<ID3D12PipelineState> pipeline;
    ComPtr<ID3D12Resource> picture;
    struct { ComPtr<ID3D12CommandAllocator> pool; ComPtr<ID3D12GraphicsCommandList> list; UINT64 completed=0; } frames[N];
    UINT64 submitted=0;
    DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN;
    UINT outW=0,outH=0,w=0,h=0,pitch=0;
    unsigned run=0; // of the picture
    bool laid=false,broken=false;
    bool ready() const {return !submitted || fence->GetCompletedValue()>=submitted;}
    bool check(HRESULT hr,int line) {
        if(SUCCEEDED(hr)) return true;
        trace("pilot osd: GPU step %d failed 0x%08lx; off",line,(unsigned long)hr);
        broken=true; return false;
    }
#define CHECK(x) do {if(!check((x),__LINE__)) return false;} while(0)
    bool init(ID3D12CommandQueue *q,const D3D12_RESOURCE_DESC &out) {
        queue=q; format=out.Format; outW=UINT(out.Width); outH=out.Height;
        const float shrink=fminf(1,1440.f/outH); // a 4K sheet would take four times as long to paint
        w=UINT(outW*shrink+.5f); h=UINT(outH*shrink+.5f); pitch=(w*4+255)&~255u;
        CHECK(q->GetDevice(IID_PPV_ARGS(&device)));
        CHECK(device->CreateFence(0,D3D12_FENCE_FLAG_NONE,IID_PPV_ARGS(&fence)));
        D3D12_DESCRIPTOR_RANGE range{D3D12_DESCRIPTOR_RANGE_TYPE_SRV,1,0,0,0};
        D3D12_ROOT_PARAMETER args[2]{};
        args[0].ParameterType=D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;
        args[0].DescriptorTable={1,&range};
        args[0].ShaderVisibility=D3D12_SHADER_VISIBILITY_PIXEL;
        args[1].ParameterType=D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS;
        args[1].Constants={0,0,1};
        args[1].ShaderVisibility=D3D12_SHADER_VISIBILITY_PIXEL;
        D3D12_STATIC_SAMPLER_DESC sampler{};
        sampler.Filter=D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT;
        sampler.AddressU=sampler.AddressV=sampler.AddressW=D3D12_TEXTURE_ADDRESS_MODE_CLAMP;
        sampler.ComparisonFunc=D3D12_COMPARISON_FUNC_ALWAYS;
        sampler.MaxAnisotropy=1;
        sampler.ShaderVisibility=D3D12_SHADER_VISIBILITY_PIXEL;
        D3D12_ROOT_SIGNATURE_DESC desc{2,args,1,&sampler,D3D12_ROOT_SIGNATURE_FLAG_NONE};
        ComPtr<ID3DBlob> blob;
        auto proc=GetProcAddress(GetModuleHandleW(L"d3d12.dll"),"D3D12SerializeRootSignature");
        decltype(&D3D12SerializeRootSignature) serialize=nullptr;
        memcpy(&serialize,&proc,sizeof(proc));
        if(!serialize) return false;
        CHECK(serialize(&desc,D3D_ROOT_SIGNATURE_VERSION_1,&blob,nullptr));
        CHECK(device->CreateRootSignature(0,blob->GetBufferPointer(),blob->GetBufferSize(),IID_PPV_ARGS(&root)));
        D3D12_DESCRIPTOR_HEAP_DESC heap{D3D12_DESCRIPTOR_HEAP_TYPE_RTV,N,D3D12_DESCRIPTOR_HEAP_FLAG_NONE,0};
        CHECK(device->CreateDescriptorHeap(&heap,IID_PPV_ARGS(&rtv)));
        heap={D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,1,D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,0};
        CHECK(device->CreateDescriptorHeap(&heap,IID_PPV_ARGS(&srv)));
        D3D12_GRAPHICS_PIPELINE_STATE_DESC p{};
        p.pRootSignature=root.Get();
        p.VS={po_panelcorner,sizeof(po_panelcorner)}; p.PS={po_panelcolour,sizeof(po_panelcolour)};
        p.SampleMask=UINT_MAX; p.SampleDesc.Count=1; p.NumRenderTargets=1; p.RTVFormats[0]=format;
        p.RasterizerState.FillMode=D3D12_FILL_MODE_SOLID;
        p.RasterizerState.CullMode=D3D12_CULL_MODE_NONE;
        p.RasterizerState.DepthClipEnable=TRUE;
        p.PrimitiveTopologyType=D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE;
        auto &blend=p.BlendState.RenderTarget[0];
        blend.BlendEnable=TRUE;
        blend.SrcBlend=D3D12_BLEND_ONE; blend.DestBlend=D3D12_BLEND_INV_SRC_ALPHA;
        blend.SrcBlendAlpha=D3D12_BLEND_ZERO; blend.DestBlendAlpha=D3D12_BLEND_ONE;
        blend.BlendOp=blend.BlendOpAlpha=D3D12_BLEND_OP_ADD;
        blend.LogicOp=D3D12_LOGIC_OP_NOOP;
        blend.RenderTargetWriteMask=D3D12_COLOR_WRITE_ENABLE_ALL;
        CHECK(device->CreateGraphicsPipelineState(&p,IID_PPV_ARGS(&pipeline)));
        D3D12_HEAP_PROPERTIES own{},up{};
        own.Type=D3D12_HEAP_TYPE_DEFAULT; up.Type=D3D12_HEAP_TYPE_UPLOAD;
        D3D12_RESOURCE_DESC tex{},buf{};
        tex.Dimension=D3D12_RESOURCE_DIMENSION_TEXTURE2D;
        tex.Width=w; tex.Height=h; tex.Format=DXGI_FORMAT_B8G8R8A8_UNORM;
        tex.DepthOrArraySize=tex.MipLevels=tex.SampleDesc.Count=1;
        CHECK(device->CreateCommittedResource(&own,D3D12_HEAP_FLAG_NONE,&tex,D3D12_RESOURCE_STATE_COPY_DEST,nullptr,IID_PPV_ARGS(&picture)));
        device->CreateShaderResourceView(picture.Get(),nullptr,srv->GetCPUDescriptorHandleForHeapStart());
        buf.Dimension=D3D12_RESOURCE_DIMENSION_BUFFER;
        buf.Width=UINT64(pitch)*h;
        buf.Height=buf.DepthOrArraySize=buf.MipLevels=buf.SampleDesc.Count=1;
        buf.Layout=D3D12_TEXTURE_LAYOUT_ROW_MAJOR;
        D3D12_RANGE noRead{};
        for(auto &s:sheets) {
            CHECK(device->CreateCommittedResource(&up,D3D12_HEAP_FLAG_NONE,&buf,D3D12_RESOURCE_STATE_GENERIC_READ,nullptr,IID_PPV_ARGS(&s.buffer)));
            void *to=nullptr;
            CHECK(s.buffer->Map(0,&noRead,&to));
            s.to=static_cast<unsigned char*>(to);
        }
        for(auto &fr:frames) {
            CHECK(device->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT,IID_PPV_ARGS(&fr.pool)));
            CHECK(device->CreateCommandList(0,D3D12_COMMAND_LIST_TYPE_DIRECT,fr.pool.Get(),nullptr,IID_PPV_ARGS(&fr.list)));
            CHECK(fr.list->Close());
        }
        return true;
    }
    // The painter's thread, with sheetLock. False when every sheet is still on its way to the card.
    bool take(const Painter &from,unsigned of) {
        Sheet *to=nullptr;
        for(auto &s:sheets) if(s.state==READY || (s.state==FREE && !to)) to=&s;
        if(!to) return false;
        for(UINT y=0;y<h;y++) memcpy(to->to+size_t(y)*pitch,from.ink.data()+size_t(y)*w,w*4);
        to->state=READY; to->run=of;
        return true;
    }
    bool draw(ID3D12Resource *back,unsigned want,bool pq) {
        const UINT idx=submitted%N;
        auto &f=frames[idx];
        const UINT64 done=fence->GetCompletedValue();
        if(done==UINT64_MAX) {broken=true; return false;}
        if(done<f.completed) return true; // never wait: this picture goes without
        Sheet *fresh=nullptr;
        if(TryAcquireSRWLockExclusive(&sheetLock)) { // busy: the last sheet stays a picture longer
            for(auto &s:sheets) {
                if(s.state==COPIED && done>=s.until) s.state=FREE;
                if(s.state==READY && s.run==want) {fresh=&s; s.state=COPIED; s.until=submitted+1;}
            }
            ReleaseSRWLockExclusive(&sheetLock);
        }
        if(!fresh && run!=want) return true;
        CHECK(f.pool->Reset());
        auto *cmd=f.list.Get();
        CHECK(cmd->Reset(f.pool.Get(),nullptr));
        auto barrier=[&](ID3D12Resource *res,D3D12_RESOURCE_STATES before,D3D12_RESOURCE_STATES after) {
            D3D12_RESOURCE_BARRIER b{};
            b.Type=D3D12_RESOURCE_BARRIER_TYPE_TRANSITION;
            b.Transition={res,D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,before,after};
            cmd->ResourceBarrier(1,&b);
        };
        if(fresh) {
            if(laid) barrier(picture.Get(),D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,D3D12_RESOURCE_STATE_COPY_DEST);
            D3D12_TEXTURE_COPY_LOCATION from{},to{};
            from.pResource=fresh->buffer.Get(); from.Type=D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT;
            from.PlacedFootprint.Footprint={DXGI_FORMAT_B8G8R8A8_UNORM,w,h,1,pitch};
            to.pResource=picture.Get(); to.Type=D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX;
            cmd->CopyTextureRegion(&to,0,0,0,&from,nullptr);
            barrier(picture.Get(),D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE);
            laid=true; run=want;
        }
        barrier(back,D3D12_RESOURCE_STATE_PRESENT,D3D12_RESOURCE_STATE_RENDER_TARGET);
        auto rt=rtv->GetCPUDescriptorHandleForHeapStart();
        rt.ptr+=idx*device->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV);
        device->CreateRenderTargetView(back,nullptr,rt);
        cmd->OMSetRenderTargets(1,&rt,FALSE,nullptr);
        const D3D12_VIEWPORT vp{0,0,float(outW),float(outH),0,1};
        const D3D12_RECT clip{0,0,LONG(outW),LONG(outH)};
        cmd->RSSetViewports(1,&vp); cmd->RSSetScissorRects(1,&clip);
        ID3D12DescriptorHeap *heaps[]={srv.Get()};
        cmd->SetDescriptorHeaps(1,heaps);
        cmd->SetGraphicsRootSignature(root.Get());
        cmd->SetPipelineState(pipeline.Get());
        cmd->IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        const float white=pq?.58f:1.f;
        cmd->SetGraphicsRootDescriptorTable(0,srv->GetGPUDescriptorHandleForHeapStart());
        cmd->SetGraphicsRoot32BitConstants(1,1,&white,0);
        cmd->DrawInstanced(3,1,0,0);
        barrier(back,D3D12_RESOURCE_STATE_RENDER_TARGET,D3D12_RESOURCE_STATE_PRESENT);
        CHECK(cmd->Close());
        ID3D12CommandList *lists[]={cmd};
        queue->ExecuteCommandLists(1,lists);
        f.completed=++submitted;
        CHECK(queue->Signal(fence.Get(),submitted));
        return true;
    }
#undef CHECK
};
Panel *panel;       // changed by the render thread, with sheetLock
unsigned panelBorn; // one more with each panel: a new one starts empty

DWORD WINAPI paintLoop(void*) {
    SetThreadPriority(GetCurrentThread(),THREAD_PRIORITY_BELOW_NORMAL);
    gp::GdiplusStartupInput in;
    ULONG_PTR token=0;
    if(gp::GdiplusStartup(&token,&in,nullptr)!=gp::Ok) {trace("pilot osd: no GDI+, off"); return 0;}
    auto *painter=new Stylist; // for good, like the thread
    if(!painter->open()) {trace("pilot osd: its fonts didn't load, off"); return 0;}
    char text[MOST],last[MOST]="";
    unsigned lastRun=0,lastBorn=0;
    bool live=false;
    for(;;) {
        WaitForSingleObject(textWake,live?33:INFINITE);
        const unsigned run=readText(text);
        live=run!=0;
        if(!run) continue;
        AcquireSRWLockShared(&sheetLock);
        const unsigned born=panelBorn, w=panel && !panel->broken?panel->w:0, h=w?panel->h:0;
        ReleaseSRWLockShared(&sheetLock);
        if(!w || (run==lastRun && born==lastBorn && !strcmp(text,last))) continue;
        painter->paint(text,int(w),int(h));
        AcquireSRWLockExclusive(&sheetLock);
        const bool taken=panel && panelBorn==born && panel->take(*painter,run);
        ReleaseSRWLockExclusive(&sheetLock);
        if(taken) {memcpy(last,text,MOST); lastRun=run; lastBorn=born;}
    }
}

void drawPanel(ID3D12CommandQueue *q,ID3D12Resource *back,unsigned run,bool pq) {
    const auto d=back->GetDesc();
    if(!drawable(d) || (panel && panel->broken)) return;
    if(!panel || panel->queue.Get()!=q || panel->format!=d.Format || panel->outW!=d.Width || panel->outH!=d.Height) {
        if((panel && !panel->ready()) || !TryAcquireSRWLockExclusive(&sheetLock)) return;
        delete panel;
        panel=new(std::nothrow) Panel;
        panelBorn++;
        if(panel && !panel->init(q,d)) panel->broken=true;
        ReleaseSRWLockExclusive(&sheetLock);
        return;
    }
    panel->draw(back,run,pq && d.Format==DXGI_FORMAT_R10G10B10A2_UNORM);
}
