# From the project root after dot-sourcing tools/env.ps1
param([string]$Out = "$PSScriptRoot\..\build\fpvhost", [switch]$Test)
$ErrorActionPreference='Stop'
$outDir=(New-Item -ItemType Directory -Force -Path $Out).FullName
Push-Location $PSScriptRoot
try {
    g++ -std=c++17 -O2 -static analog_compile.cpp -o "$outDir\compile-analog.exe" -ld3dcompiler_47
    if ($LASTEXITCODE) {throw 'Shader compiler build failed'}
    $version = (Select-String -Path fpvhost.c -Pattern '^#define FPVHOST_VERSION "(.*)"').Matches.Groups[1].Value
    if (!$version) {throw 'Missing host version'}
    "#define ANALOG_VERSION `"$version`"" | Set-Content -Encoding Ascii "$outDir\analog_shader.h"
    & "$outDir\compile-analog.exe" | Add-Content -Encoding Ascii "$outDir\analog_shader.h"
    if ($LASTEXITCODE) {throw 'Shader compilation failed'}
    # The movie's icons, for pilot_osd.h: rings of x,y, each closed by 1e9
    $movie = "$(Split-Path $PSScriptRoot)\mod\movie"
    $icons = foreach ($part in @('DjiIcons', '.', 'ic'), @('AntigravityIcons', '.', 'a1')) {
        [regex]::Matches((Get-Content -Raw "$movie\$($part[0]).hx"), '(?s)static var (\w+):[^=]+= (\[.*?\]);') |
            Where-Object {$_.Groups[1].Value -match $part[1]} | ForEach-Object {
                $rings = [regex]::Matches($_.Groups[2].Value, '\[([-\d.,\s]+)\]') | ForEach-Object {$_.Groups[1].Value + ',1e9'}
                "static const float $($part[2])_$($_.Groups[1].Value)[] = {$($rings -join ',')};"
            }
    }
    if ($icons.Count -lt 38) {throw 'Icons missing'}
    $icons | Set-Content -Encoding Ascii "$outDir\osd_icons.h"
    # The tricks art's pieces: {"name",x,y,w,h}
    [regex]::Matches((Get-Content -Raw "$movie\ComboSheet.hx"), 'case "([\w-]+)": \[([\d, ]+)\];') |
        ForEach-Object {"{`"$($_.Groups[1].Value)`",$($_.Groups[2].Value)},"} | Set-Content -Encoding Ascii "$outDir\combo_pieces.h"
    g++ -std=c++17 -O2 -Wall -Wextra -static -shared analog.cpp "-I$outDir" -o "$outDir\analog.dll" -ldxgi -ldxguid -luuid -lmfuuid -lole32 -lgdi32 -lgdiplus
    if ($LASTEXITCODE) {throw 'Receiver build failed'}
    if ($Test) {
        g++ -std=c++17 -O2 -Wall -Wextra -static analog_test.cpp "-I$outDir" -o "$outDir\analog-test.exe" -ld3d12 -ldxgi -ldxguid -luuid -lmfuuid -lole32 -lgdi32 -lgdiplus
        if ($LASTEXITCODE) {throw 'Test build failed'}
        & "$outDir\analog-test.exe"
        if ($LASTEXITCODE) {throw 'WARP test failed'}
        & "$outDir\analog-test.exe" hardware
        if ($LASTEXITCODE) {throw 'Hardware test failed'}
        g++ -std=c++17 -O2 -Wall -Wextra -static recorder_test.cpp "-I$outDir" -o "$outDir\recorder-test.exe" -ld3d12 -ldxgi -ldxguid -luuid -lmfuuid -lmfplat -lmfreadwrite -lole32 -lgdi32 -lgdiplus -lwinmm
        if ($LASTEXITCODE) {throw 'Recorder test build failed'}
        Push-Location $outDir
        try {
            foreach ($run in 'hw sdr', 'same sdr', 'hw hdr', 'hw pause', 'hw kill', 'hw resize', 'hw short', 'hw slow', 'warp sdr') {
                & .\recorder-test.exe ($run -split ' ')
                if ($LASTEXITCODE) {throw "Recorder test failed: $run"}
            }
        } finally {Pop-Location}
    }
} finally {Pop-Location}
