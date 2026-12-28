// Offline test of recorder.h. Shows a real DXGI flip chain in a hidden window, records it with a
// quiet tone playing from this process, then opens the MP4 again and checks what is in it.
//   recorder-test.exe [warp|hw|same] [sdr|hdr|resize|short|slow|pause|kill]
// same: encodes on the card that draws. hdr: an HDR picture. kill: a copy of this program is
// terminated while it records, and what it left behind must play.
#include "analog.cpp"
#include <cstdarg>
#include <mmsystem.h>
bool byQuality=false; // the encoder said so
void report(const char *fmt,...) {
    if(strstr(fmt,"steady quality")) byQuality=true;
    va_list v; va_start(v,fmt); vprintf(fmt,v); va_end(v); puts(""); fflush(stdout);
}
#define HR(expr) do { HRESULT hr_=(expr); if(FAILED(hr_)){report("FAIL line %d: %08lx %s",__LINE__,(unsigned long)hr_,#expr);return 1;} }while(0)
#define TEST(expr) do { if(!(expr)){report("FAIL line %d: %s",__LINE__,#expr);return 1;} }while(0)

float pqOf(float nits) {
    const float y=powf(nits/10000.f,0.1593017578f);
    return powf((0.8359375f+18.8515625f*y)/(1.f+18.6875f*y),78.84375f);
}

int main(int argc,char **argv) {
    const bool warp=argc>1 && !strcmp(argv[1],"warp");
    const char *kind=argc>2?argv[2]:"sdr";
    const bool pausing=!strcmp(kind,"pause"), victim=!strcmp(kind,"victim"), killed=!strcmp(kind,"kill");
    const bool hdr=!strcmp(kind,"hdr"), resize=!strcmp(kind,"resize"), brief=!strcmp(kind,"short"), slow=!strcmp(kind,"slow");
    SetProcessDPIAware();
    CoInitializeEx(nullptr,COINIT_MULTITHREADED);
    if(killed) {
        wchar_t self[MAX_PATH], line[MAX_PATH+40];
        GetModuleFileNameW(nullptr,self,MAX_PATH);
        _snwprintf(line,MAX_PATH+40,L"\"%ls\" %hs victim",self,argv[1]);
        STARTUPINFOW si{}; si.cb=sizeof si;
        PROCESS_INFORMATION pi{};
        TEST(CreateProcessW(self,line,nullptr,nullptr,FALSE,0,nullptr,nullptr,&si,&pi));
        TEST(WaitForSingleObject(pi.hProcess,30000)==WAIT_OBJECT_0);
        wchar_t path[MAX_PATH*2];
        GetCurrentDirectoryW(MAX_PATH,path);
        _snwprintf(path+wcslen(path),MAX_PATH,L"\\recorder-test-%hs-victim-%lu.mp4",argv[1],pi.dwProcessId);
        HR(MFStartup(MF_VERSION,MFSTARTUP_FULL));
        ComPtr<IMFSourceReader> in; HR(MFCreateSourceReaderFromURL(path,nullptr,&in));
        ComPtr<IMFMediaType> t; HR(MFCreateMediaType(&t));
        HR(t->SetGUID(MF_MT_MAJOR_TYPE,MFMediaType_Video)); HR(t->SetGUID(MF_MT_SUBTYPE,MFVideoFormat_NV12));
        HR(in->SetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM,nullptr,t.Get()));
        int count=0; LONGLONG last=0;
        for(;;) {
            DWORD flags=0; LONGLONG at=0; ComPtr<IMFSample> s;
            if(FAILED(in->ReadSample(MF_SOURCE_READER_FIRST_VIDEO_STREAM,0,nullptr,&flags,&at,&s)) || (flags&MF_SOURCE_READERF_ENDOFSTREAM)) break;
            if(s) { count++; last=at; }
        }
        report("terminated after 5.0 s: %d frames play, up to %.2f s",count,last*1e-7);
        in.Reset();
        TEST(count>180);
        TEST(DeleteFileW(path)); // our own test file
        report("PASS");
        return 0;
    }
    TEST(analog_start_v2(report,1));
    RecorderStatus st;
    recorder_poll(&st);
    TEST(!st.available);
    ComPtr<IDXGIFactory4> fac; HR(CreateDXGIFactory2(0,IID_PPV_ARGS(&fac)));
    ComPtr<IDXGIAdapter> adapter;
    if(warp) HR(fac->EnumWarpAdapter(IID_PPV_ARGS(&adapter)));
    ComPtr<ID3D12Device> dev;
    HR(D3D12CreateDevice(adapter.Get(),D3D_FEATURE_LEVEL_11_0,IID_PPV_ARGS(&dev)));
    D3D12_COMMAND_QUEUE_DESC qd{};
    ComPtr<ID3D12CommandQueue> q; HR(dev->CreateCommandQueue(&qd,IID_PPV_ARGS(&q)));
    WNDCLASSW wc{};
    wc.lpfnWndProc=DefWindowProcW; wc.hInstance=GetModuleHandleW(nullptr); wc.lpszClassName=L"LeonidaFPV-Test";
    TEST(RegisterClassW(&wc));
    HWND wnd=CreateWindowW(wc.lpszClassName,L"Recorder test",WS_OVERLAPPEDWINDOW,0,0,320,200,nullptr,nullptr,wc.hInstance,nullptr);
    TEST(wnd);
    DXGI_SWAP_CHAIN_DESC1 desc{};
    desc.BufferCount=3; desc.Width=2560; desc.Height=1440;
    desc.SampleDesc.Count=1; desc.BufferUsage=DXGI_USAGE_RENDER_TARGET_OUTPUT;
    desc.Format=hdr?DXGI_FORMAT_R10G10B10A2_UNORM:DXGI_FORMAT_R8G8B8A8_UNORM; desc.SwapEffect=DXGI_SWAP_EFFECT_FLIP_DISCARD;
    ComPtr<IDXGISwapChain1> raw;
    HR(fac->CreateSwapChainForHwnd(q.Get(),wnd,&desc,nullptr,nullptr,&raw));
    ComPtr<IDXGISwapChain3> sc; HR(raw.As(&sc));
    if(hdr) {
        HR(sc->SetColorSpace1(DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020));
        TEST(colourSpace==DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020);
    }
    ComPtr<ID3D12DescriptorHeap> rt;
    D3D12_DESCRIPTOR_HEAP_DESC hd{D3D12_DESCRIPTOR_HEAP_TYPE_RTV,1,D3D12_DESCRIPTOR_HEAP_FLAG_NONE,0};
    HR(dev->CreateDescriptorHeap(&hd,IID_PPV_ARGS(&rt)));
    ComPtr<ID3D12Fence> sync; HR(dev->CreateFence(0,D3D12_FENCE_FLAG_NONE,IID_PPV_ARGS(&sync)));
    ComPtr<ID3D12CommandAllocator> pool[3];
    ComPtr<ID3D12GraphicsCommandList> list;
    for(auto &p:pool) HR(dev->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT,IID_PPV_ARGS(&p)));
    HR(dev->CreateCommandList(0,D3D12_COMMAND_LIST_TYPE_DIRECT,pool[0].Get(),nullptr,IID_PPV_ARGS(&list)));
    HR(list->Close());
    UINT64 value=0;
    // Left red, right a grey, and a white bar that crosses the picture once in two seconds.
    const char *own="11\x1e""dji\x1e""avata2\tN\t55m\t2m/s\t40m\t2m/s\t\t80\t0\t80\t15'30\"\t4\t4\t24\tok\t20\t75%\t0\t00:12\t15min\t10min\tL\t2x\x1e\tcrit\tNot in the video, however long this warning is\x1e" "0,0,0,0\x1e""1\x1enav:1,0,0,40,0,0,0,1,0.75,0.5,40,1";
    bool menu=false; // the game's pause menu is up: none of it may reach the video
    auto paint=[&](double t) -> int {
        while(sync->GetCompletedValue()+2<value) Sleep(0);
        auto &p=pool[value%3];
        HR(p->Reset()); HR(list->Reset(p.Get(),nullptr));
        ComPtr<ID3D12Resource> back; HR(sc->GetBuffer(sc->GetCurrentBackBufferIndex(),IID_PPV_ARGS(&back)));
        auto h=rt->GetCPUDescriptorHandleForHeapStart();
        dev->CreateRenderTargetView(back.Get(),nullptr,h);
        D3D12_RESOURCE_BARRIER b{};
        b.Transition={back.Get(),0,D3D12_RESOURCE_STATE_PRESENT,D3D12_RESOURCE_STATE_RENDER_TARGET};
        list->ResourceBarrier(1,&b);
        const float g=hdr?pqOf(100.f):.5f;   // 100 nits, or mid grey
        const float w=hdr?pqOf(1000.f):1.f;
        const float grey[]={g,g,g,1}, red[]={hdr?0.f:.8f,hdr?0.f:.1f,hdr?0.f:.1f,1}, white[]={w,w,w,1};
        list->ClearRenderTargetView(h,grey,0,nullptr);
        const LONG W=desc.Width,H=desc.Height;
        const D3D12_RECT left{0,0,W/2,H};
        list->ClearRenderTargetView(h,red,1,&left);
        const LONG x=LONG(fmod(t,2.)/2.*(W-W/16));
        const D3D12_RECT bar{x,H*3/4,x+W/16,H};
        list->ClearRenderTargetView(h,white,1,&bar);
        const float black[]={0,0,0,1};
        const D3D12_RECT panel{W*5/8,H*3/8,W*7/8,H*5/8};
        if(menu) list->ClearRenderTargetView(h,black,1,&panel);
        std::swap(b.Transition.StateBefore,b.Transition.StateAfter);
        list->ResourceBarrier(1,&b);
        HR(list->Close());
        ID3D12CommandList *ls[]={list.Get()};
        q->ExecuteCommandLists(1,ls);
        overlay_grid(3,1); // on screen, over the places the video is checked at below
        overlay_osd(own);
        HR(sc->Present(0,0));
        HR(q->Signal(sync.Get(),++value));
        return 0;
    };
    if(paint(0)) return 1;

    static int16_t tone[48000*2*8];
    for(int i=0;i<48000*8;i++) tone[2*i]=tone[2*i+1]=int16_t(900*sin(i*440.*6.283185307/48000));
    WAVEFORMATEX wf{WAVE_FORMAT_PCM,2,48000,192000,4,16,0};
    HWAVEOUT out=nullptr; WAVEHDR head{};
    head.lpData=reinterpret_cast<char*>(tone); head.dwBufferLength=sizeof tone;
    const bool sounding=waveOutOpen(&out,WAVE_MAPPER,&wf,0,0,CALLBACK_NULL)==MMSYSERR_NOERROR;
    if(sounding) { waveOutPrepareHeader(out,&head,sizeof head); waveOutWrite(out,&head,sizeof head); }
    else report("no sound device: picture only");

    wchar_t path[MAX_PATH*2], cwd[MAX_PATH];
    GetCurrentDirectoryW(MAX_PATH,cwd);
    _snwprintf(path,MAX_PATH*2,L"%ls\\recorder-test-%hs-%hs-%lu.mp4",cwd,argc>1?argv[1]:"hw",kind,GetCurrentProcessId());
    RecorderSettings want{};
    want.path=path; want.height=1080; want.fps=60; want.mbps=40;
    want.same_card=argc>1 && !strcmp(argv[1],"same");
    TEST(recorder_start_v3(&want));
    TEST(!recorder_start_v3(&want)); // one at a time
    const double length=brief?.6:5., kept=length-(pausing?REC_CUT*1e-7:0); // a pause takes back its start
    LONGLONG t0=0, slowest=0, spent=0; int frames=0;
    LONGLONG held=0;
    for(const LONGLONG since=ticks100ns();;) {
        const LONGLONG now=ticks100ns();
        menu=pausing && t0 && (held>0 || (!held && now-t0>17000000));
        if(pausing && t0 && !held && now-t0>20000000) { recorder_pause(1); recorder_pause(1); held=now; }
        if(pausing && held>0 && now-held>15000000) { recorder_pause(0); held=-1; menu=false; }
        if(victim && t0 && now-t0>50000000) TerminateProcess(GetCurrentProcess(),0);
        if(!t0) {
            Recorder *r=recording.load();
            if(r && r->began) t0=r->began;
            recorder_poll(&st);
            TEST(st.state==REC_ON && now-since<100000000);
        }
        if(t0 && now-t0>LONGLONG((length+(pausing?1.5:victim?9:0))*1e7)) break;
        if(resize && t0 && desc.Width==2560 && now-t0>25000000) {
            for(int i=0;i<3000 && sync->GetCompletedValue()<value;i++) Sleep(1);
            desc.Width=1920; desc.Height=1080;
            HR(sc->ResizeBuffers(3,desc.Width,desc.Height,desc.Format,0));
        }
        const LONGLONG a=ticks100ns();
        if(paint(t0?(now-t0)*1e-7:0)) return 1;
        const LONGLONG took=ticks100ns()-a;
        if(t0) { frames++; spent+=took; if(took>slowest) slowest=took; }
        const LONGLONG due=now+(slow?1700000:1000000/9); // 90 fps, like a game, or a stuttering 6
        while(ticks100ns()<due) { overlay_osd(own); Sleep(due-ticks100ns()>25000?1:0); } // the host sends it all the time
    }
    recorder_poll(&st);
    const unsigned dropped=st.dropped;
    recorder_stop();
    for(int i=0;i<2000;i++) { recorder_poll(&st); if(st.state!=REC_ON && st.state!=REC_SAVING) break; if(paint(0)) return 1; Sleep(5); }
    report("state %d \"%s\"; %d frames shown, %.2f ms each, slowest %.1f; %u left out",st.state,st.text,frames,spent*1e-4/fmax(1,frames),slowest*1e-4,dropped);
    TEST(st.state==REC_OFF && strstr(st.text,".mp4"));
    TEST(!recording.load());
    TEST(grid && !grid->broken && grid->submitted>UINT64(frames)/2);
    TEST(panel && !panel->broken && panel->submitted>UINT64(frames)/2);
    if(sounding) { waveOutReset(out); waveOutClose(out); }

    // Read it back.
    HR(MFStartup(MF_VERSION,MFSTARTUP_FULL));
    ComPtr<IMFSourceReader> in;
    HR(MFCreateSourceReaderFromURL(path,nullptr,&in));
    ComPtr<IMFMediaType> t;
    HR(MFCreateMediaType(&t));
    HR(t->SetGUID(MF_MT_MAJOR_TYPE,MFMediaType_Video)); HR(t->SetGUID(MF_MT_SUBTYPE,MFVideoFormat_NV12));
    HR(in->SetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM,nullptr,t.Get()));
    ComPtr<IMFMediaType> real; HR(in->GetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM,&real));
    UINT64 size=0; HR(real->GetUINT64(MF_MT_FRAME_SIZE,&size));
    const UINT w=UINT(size>>32),h=UINT(size);
    ComPtr<IMFMediaType> stored; HR(in->GetNativeMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM,0,&stored));
    GUID codec{}; UINT32 transfer=0;
    HR(stored->GetGUID(MF_MT_SUBTYPE,&codec)); stored->GetUINT32(MF_MT_TRANSFER_FUNCTION,&transfer);
    UINT64 shown=0; HR(stored->GetUINT64(MF_MT_FRAME_SIZE,&shown)); // a decoder may round the height up
    report("codec %.4s, transfer %u",reinterpret_cast<const char*>(&codec.Data1),transfer);
    TEST(codec==MFVideoFormat_H264 && byQuality);
    if(argc>3) CopyFileW(path,L"kept.mp4",FALSE);
    int count=0; LONGLONG last=-1, gap=0; double travel=0; int lastBar=-1, still=0;
    for(;;) {
        DWORD flags=0; LONGLONG at=0; ComPtr<IMFSample> s;
        HR(in->ReadSample(MF_SOURCE_READER_FIRST_VIDEO_STREAM,0,nullptr,&flags,&at,&s));
        if(flags&MF_SOURCE_READERF_ENDOFSTREAM) break;
        if(!s) continue;
        ComPtr<IMFMediaBuffer> b; HR(s->ConvertToContiguousBuffer(&b));
        BYTE *d=nullptr; DWORD n=0; HR(b->Lock(&d,nullptr,&n));
        const UINT rows=n*2/3/w; // the decoder may pad the height
        auto Y=[&](UINT x,UINT y) { return d[y*w+x]; };
        auto UV=[&](UINT x,UINT y,int c) { return d[rows*w+(y/2)*w+(x&~1u)+c]; };
        if(count==20) {
            const int l=Y(w/4,h/4),lu=UV(w/4,h/4,0),lv=UV(w/4,h/4,1),r=Y(w*3/4,h/4),ru=UV(w*3/4,h/4,0),rv=UV(w*3/4,h/4,1);
            report("%ux%u left %d/%d/%d right %d/%d/%d",w,h,l,lu,lv,r,ru,rv);
            if(hdr) TEST(abs(l-16)<4 && abs(r-(16+219*.73))<14 && abs(ru-128)<4 && abs(rv-128)<4);
            else TEST(abs(l-70)<5 && abs(lu-110)<5 && abs(lv-206)<6 && abs(r-126)<4 && abs(ru-128)<4 && abs(rv-128)<4);
        }
        TEST(Y(w*3/4,h/2)>40); // the pause menu
        int bar=-1; // its left edge: the picture must move, and in order
        for(UINT x=0;x<w;x+=2) if(Y(x,h*7/8)>190) { bar=int(x); break; }
        TEST(bar>=0);
        for(int x=int(w/4);x<int(w/2)-8;x++) // the pilot's own OSD
            TEST((x>bar-16 && x<bar+int(w/16)+16) || Y(UINT(x),h*93/100)<150);
        if(lastBar>=0 && bar>=lastBar) travel+=bar-lastBar;
        still+=bar==lastBar;
        lastBar=bar;
        b->Unlock();
        if(last>=0 && at-last>gap) gap=at-last;
        last=at; count++;
    }
    const double seconds=(last+166667)*1e-7;
    double crossings=0,energy=0; LONGLONG soundEnd=0; long samples=0; bool low=false; // a crossing, not hiss near zero
    ComPtr<IMFMediaType> pcm; HR(MFCreateMediaType(&pcm));
    HR(pcm->SetGUID(MF_MT_MAJOR_TYPE,MFMediaType_Audio)); HR(pcm->SetGUID(MF_MT_SUBTYPE,MFAudioFormat_PCM));
    const bool track=SUCCEEDED(in->SetCurrentMediaType(MF_SOURCE_READER_FIRST_AUDIO_STREAM,nullptr,pcm.Get()));
    if(track) {
        PROPVARIANT zero{}; zero.vt=VT_I8;
        HR(in->SetCurrentPosition(GUID_NULL,zero));
        for(;;) {
            DWORD flags=0; LONGLONG at=0,length100=0; ComPtr<IMFSample> s;
            HR(in->ReadSample(MF_SOURCE_READER_FIRST_AUDIO_STREAM,0,nullptr,&flags,&at,&s));
            if(flags&MF_SOURCE_READERF_ENDOFSTREAM) break;
            if(!s) continue;
            s->GetSampleDuration(&length100); soundEnd=at+length100;
            ComPtr<IMFMediaBuffer> b; HR(s->ConvertToContiguousBuffer(&b));
            BYTE *d=nullptr; DWORD n=0; HR(b->Lock(&d,nullptr,&n));
            auto *v=reinterpret_cast<int16_t*>(d);
            for(DWORD i=0;i<n/4;i++) { energy+=double(v[2*i])*v[2*i]; if(v[2*i]<-150) low=true; else if(low && v[2*i]>150) { crossings++; low=false; } samples++; }
            b->Unlock();
        }
    }
    const double loud=samples?sqrt(energy/samples):0, pitch=samples?crossings*48000/samples:0;
    WIN32_FILE_ATTRIBUTE_DATA fd{}; GetFileAttributesExW(path,GetFileExInfoStandard,&fd);
    report("video %d frames %.2f s, longest gap %.1f ms, %d stood still; sound %s %.2f s rms %.0f pitch %.0f Hz; %.1f MB",
           count,seconds,gap*1e-4,still,track?"yes":"no",soundEnd*1e-7,loud,pitch,fd.nFileSizeLow/1048576.);
    TEST(UINT(shown>>32)==1920 && UINT(shown)>=1080 && UINT(shown)<=1088 && w==1920 && h>=1080 && h<=1088);
    TEST(fabs(seconds-kept)<.25 && abs(count-int(seconds*60+.5))<=1 && gap<=170000);
    if(!warp && !brief && !slow) TEST(still<count/8+(pausing?4:0) && dropped<count/20u && travel>w*.9*(length/2-1)); // smooth, not a slide show
    if(sounding) TEST(track && loud>300 && fabs(pitch-440)<(brief?40:12) && fabs(soundEnd*1e-7-seconds)<.35);
    in.Reset();
    TEST(DeleteFileW(path)); // our own test file
    MFShutdown();
    report("PASS");
    return 0;
}
