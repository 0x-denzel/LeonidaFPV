// Included by analog.cpp, inside its namespace. Records the finished picture, OSD included, and
// this process's own sound to an MP4.
//
// The render thread only ever adds one small GPU pass to a frame and moves on. If the encoder
// falls behind, a frame is left out there and the one before it is repeated in the file, so the
// video keeps its steady rate and the game is never made to wait. Everything slow (the encoder,
// the disk, the sound) happens on the recorder's own threads.
//
// Encoding on the card that draws the game costs the game about 0.7 ms a frame when that card is
// busy (RTX 3080 Ti Laptop, 3440x1440). So another graphics chip's encoder is used when there is
// one, such as a laptop's built-in graphics: about 0.3 ms.
//
// The file is written in fragments, each complete on disk, so a game that is killed leaves a video
// that plays up to its last moment. A recording that ends properly becomes a plain MP4 afterwards,
// which every editor reads. Always H.264 in normal colours: an HDR picture is
// converted (recorder.hlsl).
//
// The encoder holds a steady quality rather than a steady bitrate, so a calm shot takes a small
// file and a busy one gets the bits it needs. `mbps` picks the quality; it is a bitrate only for
// an encoder that refuses to work by quality.

enum { REC_OFF, REC_ON, REC_SAVING, REC_FAILED };
constexpr UINT REC_BACKLOG=20, SOUND_RATE=48000;
// A pause is noticed up to 0.3 s after the game's pause menu blurs the picture, so a pause takes
// back the last REC_CUT, and pictures wait REC_HOLD before they are written. 100 ns units.
constexpr LONGLONG REC_CUT=3600000, REC_HOLD=4100000;
constexpr UINT REC_SLOTS=33; // REC_HOLD at 60 fps, and a few for the encoder to be late

// Media Foundation is absent on some Windows editions: found at run time, so its absence only
// takes recording away and not the analog picture too.
struct MediaApi {
    decltype(&MFStartup) startup=nullptr;
    decltype(&MFShutdown) shutdown=nullptr;
    decltype(&MFCreateMediaType) type=nullptr;
    decltype(&MFCreateSample) sample=nullptr;
    decltype(&MFCreateMemoryBuffer) buffer=nullptr;
    decltype(&MFCreateAttributes) attributes=nullptr;
    decltype(&MFCreateSinkWriterFromURL) writer=nullptr;
    decltype(&MFCreateSourceReaderFromURL) reader=nullptr;
    decltype(&MFCreateDXGIDeviceManager) manager=nullptr;
    template<class T> static bool find(HMODULE dll,const char *name,T &out) {
        auto p=dll?GetProcAddress(dll,name):nullptr;
        memcpy(&out,&p,sizeof(p));
        return p!=nullptr;
    }
    bool load() {
        HMODULE plat=LoadLibraryExW(L"mfplat.dll",nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32);
        HMODULE rw=LoadLibraryExW(L"mfreadwrite.dll",nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32);
        return find(plat,"MFStartup",startup) && find(plat,"MFShutdown",shutdown) && find(plat,"MFCreateMediaType",type) &&
               find(plat,"MFCreateSample",sample) && find(plat,"MFCreateMemoryBuffer",buffer) &&
               find(plat,"MFCreateAttributes",attributes) && find(rw,"MFCreateSinkWriterFromURL",writer) &&
               find(rw,"MFCreateSourceReaderFromURL",reader) && find(plat,"MFCreateDXGIDeviceManager",manager);
    }
};

// From audioclientactivationparams.h, which MinGW does not ship.
struct LoopbackParams { int type; DWORD pid; int mode; };
constexpr wchar_t LOOPBACK_DEVICE[]=L"VAD\\Process_Loopback";

// Not in every MinGW header set.
constexpr GUID RATE_MODE={0x1c0608e9,0x370c,0x4710,{0x8a,0x58,0xcb,0x61,0x81,0xc4,0x24,0x23}}; // CODECAPI_AVEncCommonRateControlMode
constexpr GUID RATE_QUALITY={0xfcbf57a3,0x7ea5,0x4b0c,{0x96,0x44,0x69,0xb4,0x0c,0x39,0xc3,0x91}}; // CODECAPI_AVEncCommonQuality
constexpr GUID CODEC_API={0x901db4c7,0x31ce,0x41a2,{0x85,0xdc,0x8f,0xa0,0xbf,0x41,0xb8,0xda}}; // IID_ICodecAPI
constexpr UINT32 BY_QUALITY=3; // eAVEncCommonRateControlMode_Quality
constexpr GUID FRAGMENTED_MP4={0x9ba876f1,0x419f,0x4b77,{0xa1,0xe0,0x35,0x95,0x9d,0x9d,0x40,0x04}};

struct SoundReady final : IActivateAudioInterfaceCompletionHandler, IAgileObject {
    std::atomic<ULONG> refs{1};
    HANDLE done=CreateEventW(nullptr,TRUE,FALSE,nullptr);
    ~SoundReady() { CloseHandle(done); }
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID id,void **out) override {
        if(id==__uuidof(IUnknown) || id==__uuidof(IActivateAudioInterfaceCompletionHandler))
            *out=static_cast<IActivateAudioInterfaceCompletionHandler*>(this);
        else if(id==__uuidof(IAgileObject)) *out=static_cast<IAgileObject*>(this);
        else { *out=nullptr; return E_NOINTERFACE; }
        AddRef();
        return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override { return ++refs; }
    ULONG STDMETHODCALLTYPE Release() override { ULONG n=--refs; if(!n) delete this; return n; }
    HRESULT STDMETHODCALLTYPE ActivateCompleted(IActivateAudioInterfaceAsyncOperation*) override { SetEvent(done); return S_OK; }
};

inline LONGLONG ticks100ns() {
    static const LONGLONG freq=[]{ LARGE_INTEGER f; QueryPerformanceFrequency(&f); return f.QuadPart; }();
    LARGE_INTEGER t; QueryPerformanceCounter(&t);
    return t.QuadPart/freq*10000000+t.QuadPart%freq*10000000/freq;
}

struct Recorder {
    wchar_t path[MAX_PATH*2]{};
    UINT wantHeight=1080, fps=60, mbps=40;
    bool sameCard=false;
    // --- shared
    std::atomic<bool> stop{false}, prepared{false}, rolling{false}, gpuFailed{false};
    std::atomic<LONGLONG> began{0};     // the first frame's time, zero of both tracks; pauses move it on
    std::atomic<LONGLONG> pausedAt{0};  // 0 while running
    std::atomic<unsigned> seconds{0}, dropped{0};
    HANDLE wake=CreateEventW(nullptr,FALSE,FALSE,nullptr);
    // --- picture (render thread, under renderLock)
    ComPtr<ID3D12Device> device;
    ComPtr<ID3D12CommandQueue> queue;
    ComPtr<ID3D12Fence> fence;
    ComPtr<ID3D12RootSignature> root;
    ComPtr<ID3D12PipelineState> pipeline[2];
    ComPtr<ID3D12DescriptorHeap> srv, rtv;
    ComPtr<ID3D12Resource> source, plane[2];
    struct Slot {
        ComPtr<ID3D12Resource> read;
        BYTE *bytes=nullptr;
        ComPtr<ID3D12CommandAllocator> pool;
        ComPtr<ID3D12GraphicsCommandList> list;
        UINT64 value=0;
        LONGLONG index=0, at=0;
        std::atomic<bool> cut{false};
    } slots[REC_SLOTS];
    std::atomic<unsigned> taken{0}, given{0};   // frames written by the GPU side, read by the writer
    UINT64 submitted=0;
    LONGLONG lastIndex=-1;
    UINT width=0, height=0, pitchY=0, offsetUV=0;
    UINT sourceWidth=0, sourceHeight=0;
    DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN;
    char error[68]{};

    ~Recorder() { CloseHandle(wake); }
    void pause(bool on) { // under renderLock
        const LONGLONG now=ticks100ns(), since=pausedAt.load();
        if(on && !since) {
            const LONGLONG zero=began.load(), from=zero?std::max(zero,now-REC_CUT):now;
            pausedAt=from;
            // The writer has not reached these: it takes only pictures older than REC_HOLD.
            bool first=true;
            for(unsigned i=given.load();i!=taken.load();i++) {
                Slot &s=slots[i%REC_SLOTS];
                if(s.at<from) continue;
                s.cut=true;
                if(first) lastIndex=s.index-1;
                first=false;
            }
            AcquireSRWLockExclusive(&soundLock);
            const LONGLONG extra=zero?soundFrames-(from-zero)*SOUND_RATE/10000000:0;
            if(extra>0) {
                const size_t gone=std::min(sound.size(),size_t(extra)*2);
                sound.resize(sound.size()-gone);
                soundFrames-=LONGLONG(gone/2);
            }
            ReleaseSRWLockExclusive(&soundLock);
        }
        else if(!on && since) {
            if(const LONGLONG zero=began.load()) began=zero+now-since;
            pausedAt=0; // last: the sound thread reads it first
        }
    }
    bool fail(const char *why,HRESULT hr=0) {
        if(!error[0]) snprintf(error,sizeof(error),"%s",why);
        trace("recorder: %s (0x%08lx)",why,(unsigned long)hr);
        return false;
    }
    bool gpu(HRESULT hr,int line) {
        if(SUCCEEDED(hr)) return true;
        trace("recorder: GPU step %d failed 0x%08lx",line,(unsigned long)hr);
        gpuFailed=true;
        return fail("The graphics card refused the recording",hr);
    }
#define GPU(x) do {if(!gpu((x),__LINE__)) return false;} while(0)
    DXGI_FORMAT planeFormat(UINT i) const {
        return i?DXGI_FORMAT_R8G8_UNORM:DXGI_FORMAT_R8_UNORM;
    }
    static UINT even(double v) { return UINT(v/2+.5)*2; }

    bool makeSource(const D3D12_RESOURCE_DESC &d) {
        D3D12_HEAP_PROPERTIES props{};
        props.Type=D3D12_HEAP_TYPE_DEFAULT; props.CreationNodeMask=props.VisibleNodeMask=1;
        D3D12_RESOURCE_DESC tex{};
        tex.Dimension=D3D12_RESOURCE_DIMENSION_TEXTURE2D;
        tex.DepthOrArraySize=tex.MipLevels=tex.SampleDesc.Count=1;
        tex.Width=d.Width; tex.Height=d.Height; tex.Format=d.Format;
        source.Reset();
        GPU(device->CreateCommittedResource(&props,D3D12_HEAP_FLAG_NONE,&tex,
            D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,nullptr,IID_PPV_ARGS(&source)));
        device->CreateShaderResourceView(source.Get(),nullptr,srv->GetCPUDescriptorHandleForHeapStart());
        sourceWidth=(UINT)d.Width; sourceHeight=d.Height; format=d.Format;
        return true;
    }
    bool init(ID3D12CommandQueue *q,const D3D12_RESOURCE_DESC &d) {
        queue=q;
        GPU(q->GetDevice(IID_PPV_ARGS(&device)));
        GPU(device->CreateFence(0,D3D12_FENCE_FLAG_NONE,IID_PPV_ARGS(&fence)));
        height=wantHeight && wantHeight<d.Height ? wantHeight : d.Height;
        width=even(double(d.Width)*height/d.Height);
        if(width>4096) { height=UINT(height*4096.0/width); width=4096; } // the most H.264 encoders take
        height=even(height);

        D3D12_DESCRIPTOR_RANGE range{D3D12_DESCRIPTOR_RANGE_TYPE_SRV,1,0,0,0};
        D3D12_ROOT_PARAMETER args[2]{};
        args[0].ParameterType=D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;
        args[0].DescriptorTable={1,&range};
        args[1].ParameterType=D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS;
        args[1].Constants={0,0,4};
        args[0].ShaderVisibility=args[1].ShaderVisibility=D3D12_SHADER_VISIBILITY_PIXEL;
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
        if(!serialize) return gpu(E_NOTIMPL,__LINE__);
        GPU(serialize(&desc,D3D_ROOT_SIGNATURE_VERSION_1,&blob,nullptr));
        GPU(device->CreateRootSignature(0,blob->GetBufferPointer(),blob->GetBufferSize(),IID_PPV_ARGS(&root)));
        D3D12_DESCRIPTOR_HEAP_DESC heap{D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,1,D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,0};
        GPU(device->CreateDescriptorHeap(&heap,IID_PPV_ARGS(&srv)));
        heap={D3D12_DESCRIPTOR_HEAP_TYPE_RTV,2,D3D12_DESCRIPTOR_HEAP_FLAG_NONE,0};
        GPU(device->CreateDescriptorHeap(&heap,IID_PPV_ARGS(&rtv)));
        if(!makeSource(d)) return false;

        D3D12_GRAPHICS_PIPELINE_STATE_DESC p{};
        p.pRootSignature=root.Get();
        p.VS={rec_vertex,sizeof(rec_vertex)};
        p.SampleMask=UINT_MAX; p.SampleDesc.Count=1; p.NumRenderTargets=1;
        p.RasterizerState.FillMode=D3D12_FILL_MODE_SOLID;
        p.RasterizerState.CullMode=D3D12_CULL_MODE_NONE;
        p.RasterizerState.DepthClipEnable=TRUE;
        p.PrimitiveTopologyType=D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE;
        auto &blend=p.BlendState.RenderTarget[0];
        blend.SrcBlend=blend.SrcBlendAlpha=D3D12_BLEND_ONE;
        blend.DestBlend=blend.DestBlendAlpha=D3D12_BLEND_ZERO;
        blend.BlendOp=blend.BlendOpAlpha=D3D12_BLEND_OP_ADD;
        blend.LogicOp=D3D12_LOGIC_OP_NOOP;
        blend.RenderTargetWriteMask=D3D12_COLOR_WRITE_ENABLE_ALL;
        D3D12_HEAP_PROPERTIES props{};
        props.Type=D3D12_HEAP_TYPE_DEFAULT; props.CreationNodeMask=props.VisibleNodeMask=1;
        auto target=rtv->GetCPUDescriptorHandleForHeapStart();
        for(UINT i=0;i<2;i++) {
            const DXGI_FORMAT f=planeFormat(i);
            p.PS=i?D3D12_SHADER_BYTECODE{rec_chroma,sizeof(rec_chroma)}:D3D12_SHADER_BYTECODE{rec_luma,sizeof(rec_luma)};
            p.RTVFormats[0]=f;
            GPU(device->CreateGraphicsPipelineState(&p,IID_PPV_ARGS(&pipeline[i])));
            D3D12_RESOURCE_DESC tex{};
            tex.Dimension=D3D12_RESOURCE_DIMENSION_TEXTURE2D;
            tex.DepthOrArraySize=tex.MipLevels=tex.SampleDesc.Count=1;
            tex.Width=i?width/2:width; tex.Height=i?height/2:height; tex.Format=f;
            tex.Flags=D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
            GPU(device->CreateCommittedResource(&props,D3D12_HEAP_FLAG_NONE,&tex,D3D12_RESOURCE_STATE_COPY_SOURCE,
                nullptr,IID_PPV_ARGS(&plane[i])));
            device->CreateRenderTargetView(plane[i].Get(),nullptr,target);
            target.ptr+=device->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV);
        }
        // Both planes share the row length, so one pitch serves the two.
        pitchY=(width+255)&~255u;
        offsetUV=(pitchY*height+511)&~511u;
        D3D12_RESOURCE_DESC buf{};
        buf.Dimension=D3D12_RESOURCE_DIMENSION_BUFFER;
        buf.Width=UINT64(offsetUV)+UINT64(pitchY)*(height/2);
        buf.Height=buf.DepthOrArraySize=buf.MipLevels=buf.SampleDesc.Count=1;
        buf.Layout=D3D12_TEXTURE_LAYOUT_ROW_MAJOR;
        D3D12_HEAP_PROPERTIES back{};
        back.Type=D3D12_HEAP_TYPE_READBACK; back.CreationNodeMask=back.VisibleNodeMask=1;
        for(auto &s:slots) {
            GPU(device->CreateCommittedResource(&back,D3D12_HEAP_FLAG_NONE,&buf,D3D12_RESOURCE_STATE_COPY_DEST,nullptr,IID_PPV_ARGS(&s.read)));
            GPU(s.read->Map(0,nullptr,reinterpret_cast<void**>(&s.bytes)));
            GPU(device->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT,IID_PPV_ARGS(&s.pool)));
            GPU(device->CreateCommandList(0,D3D12_COMMAND_LIST_TYPE_DIRECT,s.pool.Get(),nullptr,IID_PPV_ARGS(&s.list)));
            GPU(s.list->Close());
        }
        trace("recorder: picture %ux%u format %u -> %ux%u at %u",sourceWidth,sourceHeight,(unsigned)format,width,height,fps);
        return true;
    }
    // On the render thread, right before the frame is shown.
    bool capture(ID3D12CommandQueue *q,ID3D12Resource *back,bool pq) {
        if(gpuFailed || stop) return false;
        auto d=back->GetDesc();
        if(d.Dimension!=D3D12_RESOURCE_DIMENSION_TEXTURE2D || d.SampleDesc.Count!=1 || d.Width<64 || d.Height<64) return true;
        if(d.Format!=DXGI_FORMAT_R8G8B8A8_UNORM && d.Format!=DXGI_FORMAT_B8G8R8A8_UNORM && d.Format!=DXGI_FORMAT_R10G10B10A2_UNORM) {
            gpuFailed=true;
            return fail("This picture format can't be recorded",(HRESULT)d.Format);
        }
        if(!prepared) {
            if(!init(q,d)) return false;
            prepared=true;
            SetEvent(wake);
            return true;
        }
        if(!rolling || pausedAt.load()) return true;
        if(q!=queue.Get()) { gpuFailed=true; return fail("The game changed its graphics output"); }
        if(d.Width!=sourceWidth || d.Height!=sourceHeight || d.Format!=format) {
            if(fence->GetCompletedValue()<submitted) return true; // still using the old size
            if(!makeSource(d)) return false;
        }
        const LONGLONG now=ticks100ns();
        LONGLONG zero=began.load();
        if(!zero) began=zero=now;
        const LONGLONG index=(now-zero)*fps/10000000;
        if(index<=lastIndex) return true;
        const unsigned n=taken.load();
        if(n-given.load()>=REC_SLOTS) { ++dropped; return true; }
        Slot &s=slots[n%REC_SLOTS];
        GPU(s.pool->Reset());
        auto *cmd=s.list.Get();
        GPU(cmd->Reset(s.pool.Get(),nullptr));
        auto barrier=[&](ID3D12Resource *res,D3D12_RESOURCE_STATES before,D3D12_RESOURCE_STATES after) {
            D3D12_RESOURCE_BARRIER b{};
            b.Type=D3D12_RESOURCE_BARRIER_TYPE_TRANSITION;
            b.Transition={res,D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,before,after};
            cmd->ResourceBarrier(1,&b);
        };
        barrier(back,D3D12_RESOURCE_STATE_PRESENT,D3D12_RESOURCE_STATE_COPY_SOURCE);
        barrier(source.Get(),D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,D3D12_RESOURCE_STATE_COPY_DEST);
        cmd->CopyResource(source.Get(),back);
        barrier(source.Get(),D3D12_RESOURCE_STATE_COPY_DEST,D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE);
        barrier(back,D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_PRESENT);
        ID3D12DescriptorHeap *heaps[]={srv.Get()};
        cmd->SetDescriptorHeaps(1,heaps);
        cmd->SetGraphicsRootSignature(root.Get());
        cmd->IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        const float settings[]={1.f/sourceWidth,1.f/sourceHeight,
            pq && format==DXGI_FORMAT_R10G10B10A2_UNORM?1.f:0.f,sourceHeight>height*2?1.f:0.f};
        cmd->SetGraphicsRoot32BitConstants(1,4,settings,0);
        cmd->SetGraphicsRootDescriptorTable(0,srv->GetGPUDescriptorHandleForHeapStart());
        auto target=rtv->GetCPUDescriptorHandleForHeapStart();
        for(UINT i=0;i<2;i++) {
            const LONG w=i?width/2:width, h=i?height/2:height;
            barrier(plane[i].Get(),D3D12_RESOURCE_STATE_COPY_SOURCE,D3D12_RESOURCE_STATE_RENDER_TARGET);
            cmd->OMSetRenderTargets(1,&target,FALSE,nullptr);
            const D3D12_VIEWPORT vp{0,0,float(w),float(h),0,1};
            const D3D12_RECT clip{0,0,w,h};
            cmd->RSSetViewports(1,&vp); cmd->RSSetScissorRects(1,&clip);
            cmd->SetPipelineState(pipeline[i].Get());
            cmd->DrawInstanced(3,1,0,0);
            barrier(plane[i].Get(),D3D12_RESOURCE_STATE_RENDER_TARGET,D3D12_RESOURCE_STATE_COPY_SOURCE);
            D3D12_TEXTURE_COPY_LOCATION from{},to{};
            from.pResource=plane[i].Get(); from.Type=D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX;
            to.pResource=s.read.Get(); to.Type=D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT;
            to.PlacedFootprint.Offset=i?offsetUV:0;
            to.PlacedFootprint.Footprint={planeFormat(i),UINT(w),UINT(h),1,pitchY};
            cmd->CopyTextureRegion(&to,0,0,0,&from,nullptr);
            target.ptr+=device->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV);
        }
        GPU(cmd->Close());
        ID3D12CommandList *lists[]={cmd};
        queue->ExecuteCommandLists(1,lists);
        s.value=++submitted;
        s.index=lastIndex=index;
        s.at=now; s.cut=false;
        GPU(queue->Signal(fence.Get(),submitted));
        taken=n+1;
        SetEvent(wake);
        return true;
    }
#undef GPU

    // --- sound (its own thread): 48 kHz stereo, 16 bit, laid out against the video's clock
    SRWLOCK soundLock=SRWLOCK_INIT;
    std::vector<int16_t> sound;     // not written to the file yet
    std::atomic<LONGLONG> soundFrames{0}; // laid out so far
    std::atomic<bool> soundOn{false};

    void lay(const int16_t *pcm,LONGLONG frames) { // null: silence
        if(frames<=0) return;
        AcquireSRWLockExclusive(&soundLock);
        // A writer stuck for half a minute must not eat the memory.
        if(sound.size()<SOUND_RATE*2*30) {
            if(pcm) sound.insert(sound.end(),pcm,pcm+frames*2);
            else sound.resize(sound.size()+size_t(frames)*2);
            soundFrames+=frames;
        }
        ReleaseSRWLockExclusive(&soundLock);
    }
    void soundTrack() {
        CoInitializeEx(nullptr,COINIT_MULTITHREADED);
        {
            HMODULE dll=LoadLibraryExW(L"mmdevapi.dll",nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32);
            decltype(&ActivateAudioInterfaceAsync) activate=nullptr;
            ComPtr<IAudioClient> client;
            ComPtr<IAudioCaptureClient> reader;
            HRESULT hr=MediaApi::find(dll,"ActivateAudioInterfaceAsync",activate)?S_OK:E_NOTIMPL;
            if(SUCCEEDED(hr)) {
                LoopbackParams want{1,GetCurrentProcessId(),0}; // this process and what it started
                PROPVARIANT v{};
                v.vt=VT_BLOB; v.blob.cbSize=sizeof(want); v.blob.pBlobData=reinterpret_cast<BYTE*>(&want);
                ComPtr<SoundReady> ready;
                ready.Attach(new SoundReady);
                ComPtr<IActivateAudioInterfaceAsyncOperation> op;
                hr=activate(LOOPBACK_DEVICE,__uuidof(IAudioClient),&v,ready.Get(),&op);
                if(SUCCEEDED(hr) && WaitForSingleObject(ready->done,3000)!=WAIT_OBJECT_0) hr=E_ABORT;
                ComPtr<IUnknown> got;
                HRESULT inner=E_FAIL;
                if(SUCCEEDED(hr)) hr=op->GetActivateResult(&inner,&got);
                if(SUCCEEDED(hr)) hr=inner;
                if(SUCCEEDED(hr)) hr=got.As(&client);
            }
            WAVEFORMATEX f{WAVE_FORMAT_PCM,2,SOUND_RATE,SOUND_RATE*4,4,16,0};
            if(SUCCEEDED(hr)) hr=client->Initialize(AUDCLNT_SHAREMODE_SHARED,AUDCLNT_STREAMFLAGS_LOOPBACK|0x80000000u/*AUTOCONVERTPCM*/,
                                                   2000000,0,&f,nullptr);
            if(SUCCEEDED(hr)) hr=client->GetService(IID_PPV_ARGS(&reader));
            if(SUCCEEDED(hr)) hr=client->Start();
            if(FAILED(hr)) trace("recorder: this Windows can't record the game's sound (0x%08lx); picture only",(unsigned long)hr);
            soundOn=SUCCEEDED(hr);
            soundReady=true;
            SetEvent(wake);
            unsigned late=0, gaps=0;
            while(SUCCEEDED(hr) && !stop) {
                Sleep(8);
                UINT32 packet=0;
                while(SUCCEEDED(hr=reader->GetNextPacketSize(&packet)) && packet) {
                    BYTE *data=nullptr; UINT32 frames=0; DWORD flags=0; UINT64 pos=0,at=0;
                    if(FAILED(hr=reader->GetBuffer(&data,&frames,&flags,&pos,&at))) break;
                    const LONGLONG held=pausedAt.load(), zero=began.load();
                    if(zero && !(held && LONGLONG(at)>=held)) {
                        LONGLONG skip=0;
                        if(!(flags&AUDCLNT_BUFFERFLAGS_TIMESTAMP_ERROR) && at) {
                            const LONGLONG where=(LONGLONG(at)-zero)*SOUND_RATE/10000000, off=where-soundFrames;
                            // Packet times jitter by a few ms; only a real gap or overlap moves the sound.
                            if(off>1440) { lay(nullptr,off); ++gaps; }
                            else if(off<-1440) { skip=-off; ++late; }
                        }
                        if(skip<frames)
                            lay(flags&AUDCLNT_BUFFERFLAGS_SILENT?nullptr:reinterpret_cast<int16_t*>(data)+skip*2,frames-skip);
                    }
                    reader->ReleaseBuffer(frames);
                }
                // Nothing playing means no packets at all: keep the track as long as the picture.
                const LONGLONG held=pausedAt.load();
                if(const LONGLONG zero=began.load()) {
                    const LONGLONG due=((held?held:ticks100ns())-zero-2500000)*SOUND_RATE/10000000;
                    if(due>soundFrames) lay(nullptr,due-soundFrames);
                }
            }
            if(client) client->Stop();
            if(soundOn) trace("recorder: sound ended after %lld frames, %u gaps, %u overlaps (0x%08lx)",soundFrames.load(),gaps,late,(unsigned long)hr);
        }
        CoUninitialize();
    }
    std::atomic<bool> soundReady{false};
    static DWORD WINAPI soundEntry(void *self) { static_cast<Recorder*>(self)->soundTrack(); return 0; }

    // --- the file (its own thread)
    MediaApi mf;
    ComPtr<IMFSinkWriter> writer;
    DWORD videoStream=0, soundStream=0;
    bool withSound=false;
    // The graphics chip that encodes, when it is not the game's.
    ComPtr<ID3D11Device> helper;
    ComPtr<IMFDXGIDeviceManager> helperManager;

    HRESULT useHelper(IDXGIAdapter1 *adapter) {
        static PFN_D3D11_CREATE_DEVICE create=nullptr;
        if(!create && !MediaApi::find(LoadLibraryExW(L"d3d11.dll",nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32),"D3D11CreateDevice",create)) return E_NOTIMPL;
        helper.Reset(); helperManager.Reset();
        HRESULT hr=create(adapter,D3D_DRIVER_TYPE_UNKNOWN,nullptr,D3D11_CREATE_DEVICE_VIDEO_SUPPORT,nullptr,0,D3D11_SDK_VERSION,&helper,nullptr,nullptr);
        ComPtr<ID3D10Multithread> threads;
        if(SUCCEEDED(hr)) hr=helper.As(&threads);
        if(SUCCEEDED(hr)) threads->SetMultithreadProtected(TRUE);
        UINT token=0;
        if(SUCCEEDED(hr)) hr=mf.manager(&token,&helperManager);
        if(SUCCEEDED(hr)) hr=helperManager->ResetDevice(helper.Get(),token);
        return hr;
    }
    bool inHardware() {
        ComPtr<IMFSinkWriterEx> ex;
        ComPtr<IMFTransform> encoder;
        ComPtr<IMFAttributes> a;
        GUID kind{};
        UINT32 async=0;
        return SUCCEEDED(writer.As(&ex)) && SUCCEEDED(ex->GetTransformForStream(videoStream,0,&kind,&encoder)) &&
               SUCCEEDED(encoder->GetAttributes(&a)) && a && SUCCEEDED(a->GetUINT32(MF_TRANSFORM_ASYNC,&async)) && async;
    }
    // 1 to 100. On an RTX 3080 Ti and Intel Iris Xe at 1080p60: 70 takes 5 to 11 Mbit/s, 80 takes
    // 7 to 17, 90 takes 13 to 34. Above 80 the gain is hard to see.
    UINT32 quality() const { return mbps<30?70:mbps<60?80:90; }
    bool keepsQuality() {
        ComPtr<IMFSinkWriterEx> ex;
        ComPtr<IMFTransform> encoder;
        ComPtr<ICodecAPI> codec;
        GUID kind{};
        VARIANT v{};
        return SUCCEEDED(writer.As(&ex)) && SUCCEEDED(ex->GetTransformForStream(videoStream,0,&kind,&encoder)) &&
               SUCCEEDED(encoder->QueryInterface(CODEC_API,reinterpret_cast<void**>(codec.GetAddressOf()))) &&
               SUCCEEDED(codec->GetValue(&RATE_MODE,&v)) && v.vt==VT_UI4 && v.ulVal==BY_QUALITY;
    }
    HRESULT open(bool hardware) {
        HRESULT hr=open(hardware,true);
        if(FAILED(hr)) {
            trace("recorder: no encoding by quality (0x%08lx), trying by bitrate",(unsigned long)hr);
            hr=open(hardware,false);
        }
        if(SUCCEEDED(hr)) {
            if(keepsQuality()) trace("recorder: steady quality %u",quality());
            else trace("recorder: steady bitrate, %u Mbit/s",mbps);
        }
        return hr;
    }
    // Every other graphics chip first, then the game's own, then Windows' software encoder.
    HRESULT openBest() {
        ComPtr<IDXGIFactory1> factory;
        if(!sameCard && SUCCEEDED(CreateDXGIFactory2(0,IID_PPV_ARGS(&factory)))) {
            const LUID game=device->GetAdapterLuid();
            ComPtr<IDXGIAdapter1> adapter;
            for(UINT i=0;factory->EnumAdapters1(i,adapter.ReleaseAndGetAddressOf())!=DXGI_ERROR_NOT_FOUND;i++) {
                DXGI_ADAPTER_DESC1 d{};
                if(FAILED(adapter->GetDesc1(&d)) || (d.Flags&DXGI_ADAPTER_FLAG_SOFTWARE) || !memcmp(&d.AdapterLuid,&game,sizeof(game))) continue;
                HRESULT hr=useHelper(adapter.Get());
                if(SUCCEEDED(hr)) hr=open(true);
                if(SUCCEEDED(hr) && inHardware()) {
                    trace("recorder: encoding on %ls, away from the game's card",d.Description);
                    return hr;
                }
                trace("recorder: no encoder on %ls (0x%08lx)",d.Description,(unsigned long)hr);
                writer.Reset(); helperManager.Reset(); helper.Reset();
                DeleteFileW(path); // the empty start of this recording's own file
            }
        }
        HRESULT hr=open(true);
        if(SUCCEEDED(hr)) trace("recorder: encoding %s",inHardware()?"on the game's graphics card":"in software");
        else {
            trace("recorder: no hardware encoder (0x%08lx), trying Windows' own",(unsigned long)hr);
            hr=open(false);
        }
        return hr;
    }

    HRESULT open(bool hardware,bool byQuality) {
        ComPtr<IMFAttributes> a,how;
        HRESULT hr=mf.attributes(&a,4);
#define TRY(x) if(SUCCEEDED(hr)) hr=(x)
        TRY(a->SetUINT32(MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,hardware));
        // Its throttle holds a picture back until the sound catches up, and one thread writes both:
        // it would wait for itself. `backlog` keeps the queue short instead.
        TRY(a->SetUINT32(MF_SINK_WRITER_DISABLE_THROTTLING,TRUE));
        TRY(a->SetGUID(MF_TRANSCODE_CONTAINERTYPE,FRAGMENTED_MP4));
        if(helperManager) TRY(a->SetUnknown(MF_SINK_WRITER_D3D_MANAGER,helperManager.Get()));
        writer.Reset();
        TRY(mf.writer(path,nullptr,a.Get(),&writer));
        ComPtr<IMFMediaType> out,in;
        TRY(mf.type(&out));
        TRY(mf.type(&in));
        for(int i=0;i<2;i++) {
            IMFMediaType *t=i?in.Get():out.Get();
            TRY(t->SetGUID(MF_MT_MAJOR_TYPE,MFMediaType_Video));
            TRY(t->SetGUID(MF_MT_SUBTYPE,i?MFVideoFormat_NV12:MFVideoFormat_H264));
            TRY(t->SetUINT64(MF_MT_FRAME_SIZE,(UINT64(width)<<32)|height));
            TRY(t->SetUINT64(MF_MT_FRAME_RATE,(UINT64(fps)<<32)|1));
            TRY(t->SetUINT64(MF_MT_PIXEL_ASPECT_RATIO,(1ull<<32)|1));
            TRY(t->SetUINT32(MF_MT_INTERLACE_MODE,MFVideoInterlace_Progressive));
            TRY(t->SetUINT32(MF_MT_VIDEO_NOMINAL_RANGE,MFNominalRange_16_235));
            TRY(t->SetUINT32(MF_MT_YUV_MATRIX,MFVideoTransferMatrix_BT709));
            TRY(t->SetUINT32(MF_MT_VIDEO_PRIMARIES,MFVideoPrimaries_BT709));
            TRY(t->SetUINT32(MF_MT_TRANSFER_FUNCTION,MFVideoTransFunc_709));
        }
        TRY(out->SetUINT32(MF_MT_AVG_BITRATE,mbps*1000000));
        TRY(out->SetUINT32(MF_MT_MPEG2_PROFILE,100)); // High
        TRY(in->SetUINT32(MF_MT_DEFAULT_STRIDE,width));
        TRY(writer->AddStream(out.Get(),&videoStream));
        if(byQuality) {
            TRY(mf.attributes(&how,2));
            TRY(how->SetUINT32(RATE_MODE,BY_QUALITY));
            TRY(how->SetUINT32(RATE_QUALITY,quality()));
        }
        TRY(writer->SetInputMediaType(videoStream,in.Get(),how.Get()));
        if(withSound) {
            ComPtr<IMFMediaType> aac,pcm;
            TRY(mf.type(&aac));
            TRY(mf.type(&pcm));
            for(int i=0;i<2;i++) {
                IMFMediaType *t=i?pcm.Get():aac.Get();
                TRY(t->SetGUID(MF_MT_MAJOR_TYPE,MFMediaType_Audio));
                TRY(t->SetGUID(MF_MT_SUBTYPE,i?MFAudioFormat_PCM:MFAudioFormat_AAC));
                TRY(t->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND,SOUND_RATE));
                TRY(t->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS,2));
                TRY(t->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE,16));
                TRY(t->SetUINT32(MF_MT_AUDIO_AVG_BYTES_PER_SECOND,i?SOUND_RATE*4:24000)); // 192 kbit/s
            }
            TRY(pcm->SetUINT32(MF_MT_AUDIO_BLOCK_ALIGNMENT,4));
            TRY(writer->AddStream(aac.Get(),&soundStream));
            TRY(writer->SetInputMediaType(soundStream,pcm.Get(),nullptr));
        }
        TRY(writer->BeginWriting());
        return hr;
    }
    HRESULT write(DWORD stream,IMFMediaBuffer *buf,DWORD size,LONGLONG at,LONGLONG length) {
        ComPtr<IMFSample> s;
        HRESULT hr=buf->SetCurrentLength(size);
        TRY(mf.sample(&s));
        TRY(s->AddBuffer(buf));
        TRY(s->SetSampleTime(at));
        TRY(s->SetSampleDuration(length));
        TRY(writer->WriteSample(stream,s.Get()));
        return hr;
    }
    ULONGLONG backlog() { // pictures given to the encoder that it has not finished
        MF_SINK_WRITER_STATISTICS s{};
        s.cb=sizeof(s);
        if(FAILED(writer->GetStatistics(videoStream,&s)) || s.qwNumSamplesEncoded>s.qwNumSamplesReceived) return 0;
        return s.qwNumSamplesReceived-s.qwNumSamplesEncoded;
    }
    LONGLONG soundWritten=0;
    LONGLONG soundReadyTo() const { // in frames: what a pause can no longer take back
        const LONGLONG held=pausedAt.load(), zero=began.load(); // `held` first: a resume moves `began` before it
        return zero?std::max<LONGLONG>(0,(held?held:ticks100ns()-REC_HOLD)-zero)*SOUND_RATE/10000000:0;
    }
    HRESULT writeSound(LONGLONG until) { // in frames
        std::vector<int16_t> part;
        AcquireSRWLockExclusive(&soundLock);
        size_t n=sound.size();
        n=size_t(fmax(0.,fmin(double(n),double(until-soundWritten)*2)));
        part.assign(sound.begin(),sound.begin()+n);
        sound.erase(sound.begin(),sound.begin()+n);
        ReleaseSRWLockExclusive(&soundLock);
        HRESULT hr=S_OK;
        for(size_t at=0;at<part.size() && SUCCEEDED(hr);) {
            const size_t count=part.size()-at<SOUND_RATE/5*2?part.size()-at:SOUND_RATE/5*2;
            ComPtr<IMFMediaBuffer> b;
            BYTE *to=nullptr;
            TRY(mf.buffer(DWORD(count*2),&b));
            TRY(b->Lock(&to,nullptr,nullptr));
            if(FAILED(hr)) break;
            memcpy(to,part.data()+at,count*2);
            b->Unlock();
            const LONGLONG frames=count/2, t0=soundWritten*10000000/SOUND_RATE;
            soundWritten+=frames;
            hr=write(soundStream,b.Get(),DWORD(count*2),t0,soundWritten*10000000/SOUND_RATE-t0);
            at+=count;
        }
        return hr;
    }
    HRESULT writePicture(const Slot &s,LONGLONG &next) {
        const DWORD row=width, size=row*height*3/2;
        ComPtr<IMFMediaBuffer> b;
        BYTE *to=nullptr;
        HRESULT hr=mf.buffer(size,&b);
        TRY(b->Lock(&to,nullptr,nullptr));
        if(FAILED(hr)) return hr;
        for(UINT y=0;y<height;y++) memcpy(to+size_t(y)*row,s.bytes+size_t(y)*pitchY,row);
        BYTE *uv=to+size_t(row)*height;
        for(UINT y=0;y<height/2;y++) memcpy(uv+size_t(y)*row,s.bytes+offsetUV+size_t(y)*pitchY,row);
        b->Unlock();
        // A frame the game was too slow for, or that was left out, repeats: a steady rate cuts well.
        // The new picture stands for them; at most a second, a longer stall stays one long frame.
        if(s.index-next>LONGLONG(fps)) next=s.index;
        for(;next<=s.index && SUCCEEDED(hr);next++) {
            const LONGLONG at=next*10000000/fps;
            hr=write(videoStream,b.Get(),size,at,(next+1)*10000000/fps-at);
        }
        return hr;
    }
    // The finished fragments as a plain MP4: the same pictures and sound, not encoded again.
    HRESULT copyPlain(const wchar_t *to) {
        ComPtr<IMFSourceReader> in;
        ComPtr<IMFSinkWriter> out;
        ComPtr<IMFAttributes> a;
        HRESULT hr=mf.reader(path,nullptr,&in);
        TRY(mf.attributes(&a,2));
        TRY(a->SetUINT32(MF_SINK_WRITER_DISABLE_THROTTLING,TRUE));
        TRY(a->SetGUID(MF_TRANSCODE_CONTAINERTYPE,MFTranscodeContainerType_MPEG4));
        TRY(mf.writer(to,nullptr,a.Get(),&out));
        DWORD track[2]{}, tracks=0;
        for(;tracks<2 && SUCCEEDED(hr);tracks++) {
            ComPtr<IMFMediaType> type;
            if(FAILED(in->GetNativeMediaType(tracks,0,&type))) break;
            TRY(in->SetStreamSelection(tracks,TRUE));
            TRY(out->AddStream(type.Get(),&track[tracks]));
            TRY(out->SetInputMediaType(track[tracks],type.Get(),nullptr));
        }
        if(SUCCEEDED(hr) && tracks!=(withSound?2u:1u)) hr=E_UNEXPECTED;
        TRY(out->BeginWriting());
        for(DWORD ended=0;ended<tracks && SUCCEEDED(hr);) {
            DWORD from=0, flags=0;
            LONGLONG at=0;
            ComPtr<IMFSample> s;
            TRY(in->ReadSample(MF_SOURCE_READER_ANY_STREAM,0,&from,&flags,&at,&s));
            if(SUCCEEDED(hr) && (flags&MF_SOURCE_READERF_ERROR)) hr=E_FAIL;
            if(SUCCEEDED(hr) && s && from<tracks) hr=out->WriteSample(track[from],s.Get());
            if(flags&MF_SOURCE_READERF_ENDOFSTREAM) ended++;
            for(int i=0;i<5000 && SUCCEEDED(hr);i++) { // reading is faster than writing: keep it out of the memory
                MF_SINK_WRITER_STATISTICS q{};
                q.cb=sizeof(q);
                if(FAILED(out->GetStatistics(MF_SINK_WRITER_ALL_STREAMS,&q)) || q.dwByteCountQueued<(64u<<20)) break;
                Sleep(2);
            }
        }
        TRY(out->Finalize());
        return hr;
    }
#undef TRY
    void makePlain() {
        WIN32_FILE_ATTRIBUTE_DATA d{};
        GetFileAttributesExW(path,GetFileExInfoStandard,&d);
        const ULONGLONG size=(ULONGLONG(d.nFileSizeHigh)<<32)|d.nFileSizeLow;
        if(!room(size+(300ull<<20))) { trace("recorder: no room for a second copy, the video stays in fragments"); return; }
        wchar_t part[MAX_PATH*2+8];
        lstrcpynW(part,path,MAX_PATH*2);
        lstrcatW(part,L".part");
        const ULONGLONG since=GetTickCount64();
        HRESULT hr=copyPlain(part);
        if(SUCCEEDED(hr) && !MoveFileExW(part,path,MOVEFILE_REPLACE_EXISTING)) hr=HRESULT_FROM_WIN32(GetLastError());
        if(FAILED(hr)) DeleteFileW(part); // ours, and the video itself is whole
        trace("recorder: plain MP4 %s after %llu ms (0x%08lx)",SUCCEEDED(hr)?"ready":"not made, the video stays in fragments",GetTickCount64()-since,(unsigned long)hr);
    }
    bool room(ULONGLONG least) {
        wchar_t folder[MAX_PATH*2];
        lstrcpynW(folder,path,MAX_PATH*2);
        if(wchar_t *slash=wcsrchr(folder,L'\\')) *slash=0;
        ULARGE_INTEGER left{};
        return !GetDiskFreeSpaceExW(folder,&left,nullptr,nullptr) || left.QuadPart>=least;
    }
    void run();
};

SRWLOCK recorderLock=SRWLOCK_INIT;  // the state and the last message
std::atomic<Recorder*> recording{nullptr};
std::atomic<int> recState{REC_OFF};
std::atomic<int> colourSpace{0};    // DXGI_COLOR_SPACE_TYPE of the game's output
char recText[68];

void recorderSay(int state,const char *text) {
    AcquireSRWLockExclusive(&recorderLock);
    snprintf(recText,sizeof(recText),"%s",text);
    recState=state;
    ReleaseSRWLockExclusive(&recorderLock);
}

void Recorder::run() {
    CoInitializeEx(nullptr,COINIT_MULTITHREADED);
    HANDLE soundThread=nullptr;
    bool started=false, opened=false;
    HRESULT hr=S_OK;
    if(!room(1ull<<30)) fail("Less than 1 GB is free for the video");
    else if(!mf.load() || FAILED(hr=mf.startup(MF_VERSION,MFSTARTUP_FULL))) fail("Windows' Media Feature Pack is needed to record",hr);
    else started=true;
    if(started) {
        soundThread=CreateThread(nullptr,0,soundEntry,this,0,nullptr);
        const ULONGLONG since=GetTickCount64();
        while(!stop && !gpuFailed && (!prepared || (soundThread && !soundReady))) {
            WaitForSingleObject(wake,50);
            if(GetTickCount64()-since>6000) { fail("The game showed no picture to record"); break; }
        }
        if(prepared && !gpuFailed && !stop && !error[0]) {
            withSound=soundOn;
            hr=openBest();
            opened=SUCCEEDED(hr);
            if(!opened) fail("No video encoder accepted the recording",hr);
            else trace("recorder: writing %ls",path);
        }
    }
    LONGLONG next=0;
    if(opened) {
        rolling=true;
        ULONGLONG checked=GetTickCount64(), moved=checked;
        HANDLE done=CreateEventW(nullptr,FALSE,FALSE,nullptr);
        for(;;) {
            const bool last=stop || gpuFailed;
            if(last) {
                // No frame is added after this: the render thread skips the recorder from here on.
                AcquireSRWLockExclusive(&renderLock);
                recording=nullptr;
                ReleaseSRWLockExclusive(&renderLock);
            } else WaitForSingleObject(wake,20);
            while(given.load()!=taken.load() && SUCCEEDED(hr)) {
                const Slot &s=slots[given.load()%REC_SLOTS];
                if(!last && ticks100ns()-s.at<REC_HOLD) { moved=GetTickCount64(); break; }
                if(s.cut) { ++given; continue; }
                if(backlog()>REC_BACKLOG) {
                    if(GetTickCount64()-moved>10000) hr=HRESULT_FROM_WIN32(ERROR_TIMEOUT);
                    break;
                }
                moved=GetTickCount64();
                if(fence->GetCompletedValue()<s.value) {
                    fence->SetEventOnCompletion(s.value,done);
                    if(WaitForSingleObject(done,3000)!=WAIT_OBJECT_0) { hr=E_ABORT; break; }
                }
                if(fence->GetCompletedValue()==UINT64_MAX) { hr=DXGI_ERROR_DEVICE_REMOVED; break; }
                hr=writePicture(s,next);
                ++given;
                seconds=unsigned(next/fps);
            }
            if(given.load()==taken.load()) moved=GetTickCount64();
            if(SUCCEEDED(hr) && withSound) hr=writeSound(last?next*SOUND_RATE/fps:soundReadyTo());
            if(FAILED(hr)) { fail("The video could not be written",hr); break; }
            if(last && given.load()==taken.load()) break;
            if(last) Sleep(5); // the encoder is still busy with earlier pictures
            if(GetTickCount64()-checked>5000) {
                checked=GetTickCount64();
                if(!room(300ull<<20)) { fail("The disk is almost full, so recording stopped"); stop=true; }
            }
        }
        CloseHandle(done);
    }
    stop=true;
    recState=REC_SAVING;
    AcquireSRWLockExclusive(&renderLock);
    recording=nullptr;
    ReleaseSRWLockExclusive(&renderLock);
    if(soundThread) { WaitForSingleObject(soundThread,INFINITE); CloseHandle(soundThread); }
    bool saved=false;
    if(opened) {
        HRESULT end=next?writer->Finalize():E_ABORT;
        saved=SUCCEEDED(end);
        if(!saved) fail(next?"The video could not be finished":"Nothing was recorded",end);
    }
    writer.Reset();
    helperManager.Reset(); helper.Reset();
    if(saved) makePlain();
    if(!next) DeleteFileW(path); // this recording's own file, empty
    if(started) mf.shutdown();
    // The GPU may still be on the last frames; its resources go only once it is done.
    for(int i=0;i<300 && fence && fence->GetCompletedValue()<submitted;i++) Sleep(10);
    char name[68]{};
    if(saved) {
        const wchar_t *file=wcsrchr(path,L'\\');
        WideCharToMultiByte(CP_UTF8,0,file?file+1:path,-1,name,sizeof(name)-1,nullptr,nullptr);
    }
    trace("recorder: %s, %lld frames, %u left out",saved?"saved":"not saved",next,dropped.load());
    // A file cut short by a full disk is still a file: say why, and that it is there.
    recorderSay(error[0]?REC_FAILED:REC_OFF,error[0]?error:name);
    CoUninitialize();
}
DWORD WINAPI recorderEntry(void *arg) {
    auto *r=static_cast<Recorder*>(arg);
    r->run();
    delete r;
    return 0;
}
