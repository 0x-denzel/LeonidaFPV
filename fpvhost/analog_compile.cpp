// Build-time Shader Model 5 compiler. No shader compilation on the render thread.
#include <windows.h>
#include <d3dcompiler.h>
#include <cstdio>
int main() {
    const char *entry[] = {"vertex","sensor","receiver","display","vertex","luma","chroma","gridline","gridcolour","panelcorner","panelcolour"};
    for (unsigned i=0; i<11; i++) {
        const bool rec=i>=4 && i<7, word=i>=9, vs=i==0 || i==4 || i==7 || i==9;
        ID3DBlob *code=nullptr,*errors=nullptr;
        HRESULT hr=D3DCompileFromFile(rec?L"recorder.hlsl":word?L"pilot_osd.hlsl":L"analog.hlsl",nullptr,nullptr,entry[i],vs?"vs_5_0":"ps_5_0",
              D3DCOMPILE_OPTIMIZATION_LEVEL3|D3DCOMPILE_WARNINGS_ARE_ERRORS,0,&code,&errors);
        if(errors) { fprintf(stderr,"%s\n",(char*)errors->GetBufferPointer()); errors->Release(); }
        if(FAILED(hr)) return 1;
        printf("static const unsigned char %s_%s[] = {\n",rec?"rec":word?"po":"fx",entry[i]);
        for(size_t j=0;j<code->GetBufferSize();j++)
            printf("%u,%s",((unsigned char*)code->GetBufferPointer())[j],j%32==31?"\n":"");
        printf("};\n");
        code->Release();
    }
}
