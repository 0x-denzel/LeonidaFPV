// Paints every OSD style of pilot_osd.h to a PNG over a grey street-like picture, to look at beside the
// movie's own, and times each. Usage: pilot-osd-test [folder] [width height]
#include "analog.cpp"
#include <cstdarg>
#include <cstdlib>
void report(const char *fmt,...) {
    va_list v; va_start(v,fmt); vprintf(fmt,v); va_end(v); puts("");
}
int main(int argc,char **argv) {
    trace=report;
    gp::GdiplusStartupInput in;
    ULONG_PTR token=0;
    gp::GdiplusStartup(&token,&in,nullptr);
    const int w=argc>3?atoi(argv[2]):1920, h=argc>3?atoi(argv[3]):1080;
    auto *art=new Stylist;
    if(!art->open()) {report("FAIL: fonts"); return 1;}
    const std::string nav="nav:1,340,25,180,1,-40,320,1,0.62,0.40,180,2", trick="trick:1|4|12500|62|power-loop:1,roll:2,split-s:1,skim:3|skim|40|48200|90000|0|100|2|";
    std::string cells(480,' ');
    auto put=[&](int row,int col,const char *t) {for(;*t;t++) cells[size_t(row*30+col++)]=*t;};
    put(1,2,"\x01" "99"); put(1,20,"\x06" "16.2V"); put(7,8,"LOW VOLTAGE"); put(14,2,"ANGL"); put(14,12,"\x9c" "12:34"); put(14,22,"\x7f" "42.0M");
    std::string grid="16\t";
    for(unsigned char c:cells) {char two[3]; snprintf(two,3,"%02x",c); grid+=two;}
    const std::string avata="avata2\tN\t55m\t2.1m/s\t140m\t12m/s\t3.4m\t80\t0\t80\t12'30\"\t4\t3\t42\tok\t20\t95%\t-40\t00:12\t15min\t10min\tL\t2x";
    const std::string o4="o4\tM\t55m\t2.1m/s\t140m\t42.0km/h\t\t15.2V\t1\t24\t\t4\t2\t31\toff\t20\t95%\t25\t00:12\t\t\t\t";
    const std::string a1="fpv\tS\t110m\t3.0m/s\t543m\t8.0m/s\t4.2m\t0\t65\t0\t08'36\"\t96%\t94%\t4\t3\t29\twarn\t00:12\t1h59min\t1h32min\t8K/30\tA\t+0.0\t6500K\t340,25,120\t8,4\tL\t2x";
    const struct {const char *name; std::string text;} all[]={
        {"dji-avata2","11\x1e" "dji\x1e"+avata+"\x1eReady: Press Cross (A) to arm, then push the left stick up\twarn\tLow aircraft battery. Return to home in time\x1e" "0.3,-0.4,0.6,0\x1e" "1\x1e"+nav+"\x1e\x1e"},
        {"dji-o4","11\x1e" "dji\x1e"+o4+"\x1e\tcrit\tBattery level critically low. Land immediately\x1e\x1e" "1\x1e\x1e"+trick+"\x1e"},
        {"antigravity","11\x1e" "a1\x1e"+a1+"\x1ewarn\tIN FLIGHT\tReady: Press Cross (A) to arm\tObstacle below, fly with caution\t\tok\tARMED\x1e" "0.3,-0.4,0.6,0\x1e" "1\x1enav:1,340,25,180,0,0,0,0,0.5,0.5,0,0\x1e\x1e"},
        {"betaflight","11\x1e" "grid\x1e"+grid+"\x1e\x1e\x1e" "1\x1e\x1etrick:2|4|12500|0|||0|48200|40000|90|200|0|\x1e"},
        {"simple","01\x1e" "simple\x1e" "3.85V\t42 km/h\t2x   55 m\x1e\x1e\x1e" "0\x1e\x1etrick:3|4|12500|0|||0|48200|90000|90|100|0|\x1e" "Lower throttle & press Arm to take off (F12 > RADIO > CONTROL)"},
    };
    CLSID png; CLSIDFromString(L"{557CF406-1A04-11D3-9A73-0000F81EF32E}",&png);
    for(const auto &one:all) {
        if(one.text.size()>=2044) {report("FAIL: %s takes %zu bytes",one.name,one.text.size()); return 1;}
        LARGE_INTEGER t0,t1,f;
        QueryPerformanceFrequency(&f);
        art->paint(one.text.c_str(),w,h); // the first one also decodes the art
        QueryPerformanceCounter(&t0);
        for(int i=0;i<5;i++) art->paint(one.text.c_str(),w,h);
        QueryPerformanceCounter(&t1);
        size_t inked=0;
        for(unsigned c:art->ink) inked+=c>>24!=0;
        report("%-12s %.1f ms, %.2f%% of the picture, %zu bytes",one.name,double(t1.QuadPart-t0.QuadPart)*200/double(f.QuadPart),100.*double(inked)/double(art->ink.size()),one.text.size());
        if(inked<art->ink.size()/400) {report("FAIL: almost nothing drawn"); return 1;}
        if(argc<2) continue;
        gp::Bitmap out(w,h,PixelFormat32bppRGB);
        gp::Graphics to(&out);
        gp::LinearGradientBrush sky(gp::Point(0,0),gp::Point(0,h),gp::Color(255,120,150,180),gp::Color(255,70,75,70));
        to.FillRectangle(&sky,0,0,w,h);
        gp::Bitmap over(w,h,w*4,PixelFormat32bppPARGB,reinterpret_cast<BYTE*>(art->ink.data()));
        to.DrawImage(&over,0,0,w,h);
        const std::string path=std::string(argv[1])+"\\"+one.name+".png";
        if(out.Save(wide(path).c_str(),&png,nullptr)!=gp::Ok) {report("FAIL: could not save %s",path.c_str()); return 1;}
    }
    report("PASS");
    fflush(stdout);
    return 0;
}
