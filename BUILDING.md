# Building LeonidaFPV

Windows only. Run every command from the repo root in PowerShell unless a step says otherwise.

## Toolchain

Rust (MSVC target, rust-lld), MinGW-w64 gcc and g++ with D3D12 headers, CMake, Ninja, Git, Haxe 4.3 and Python 3. `tools/env.ps1` puts portable copies on PATH; say where yours are in `tools/env.local.ps1` (see the comment in `env.ps1`). Load it once per shell:

```powershell
. .\tools\env.ps1
```

## 1. libfpv 1.10.0 (patched)

LeonidaFPV uses [libfpv v1.10.0](https://github.com/hammerill/libfpv/releases/tag/v1.10.0) with the patches in `patches/`. Patches 0001 to 0023 come from LarpFPV; 0024 to 0036 are LeonidaFPV's own. 0028 (LED strip) is ported from [bwcon's libfpv fork](https://github.com/bwcon/libfpv).

```powershell
git clone --depth 1 --branch v1.10.0 --recurse-submodules --shallow-submodules https://github.com/hammerill/libfpv.git refs/libfpv
```

SimITL's nested `extern/betaflight` and `extern/libwebsockets` submodules use SSH URLs and fail over HTTPS. They aren't needed; only `fmt` is:

```powershell
git -C refs/libfpv/third_party/SimITL submodule update --init --depth 1 extern/fmt
```

Apply the patches in numerical order:

```powershell
Get-ChildItem patches -Filter 'libfpv-*.patch' | Sort-Object Name | ForEach-Object { git -C refs/libfpv apply $_.FullName }
Get-ChildItem patches -Filter 'sdl-*.patch' | Sort-Object Name | ForEach-Object { git -C refs/libfpv/third_party/SDL apply $_.FullName }
Get-ChildItem patches -Filter 'betaflight-*.patch' | Sort-Object Name | ForEach-Object { git -C refs/libfpv/third_party/betaflight apply $_.FullName }
```

`.gitattributes` keeps the patches' exact bytes (SimITL has CRLF files), so plain `git apply` works. Don't edit `refs/libfpv` without updating the patches.

Add the ERA presets, then build:

```powershell
Copy-Item tools\era\presets\* refs\libfpv\assets\presets\ -Recurse -Force
cmake -S refs/libfpv -B build/libfpv -G Ninja -DCMAKE_BUILD_TYPE=Release -DLIBFPV_SPLIT_PROCESS=OFF
cmake --build build/libfpv --parallel
```

### Wings

The Chupito and Mojito GT are separate DLLs with INAV and JSBSim inside. Rebuild them whenever `libfpv.h` changes:

```powershell
git clone --depth 1 --branch 9.0.1 https://github.com/iNavFlight/inav.git refs/inav
git clone --depth 1 --branch v1.2.3 https://github.com/JSBSim-Team/jsbsim.git refs/jsbsim
.\fpvhost\wing\build.ps1 -InavRoot refs\inav -JSBSimRoot refs\jsbsim -LibfpvRoot refs\libfpv -LibfpvBuild build\libfpv -BuildDir build\wing -Test
```

## 2. fpvhost and the analog receiver

```powershell
.\fpvhost\build-analog.ps1 -Test
gcc -O2 -Wall -Wextra -Wno-format-truncation -shared -o build\fpvhost\fpvhost.dll fpvhost\fpvhost.c -Irefs\libfpv\include -Lbuild\libfpv -lfpv -lwinmm -lshell32 -lole32 -lws2_32 -lgdi32 -luser32 -lwinhttp -static-libgcc
```

Never package an `fpvhost.dll` built with `-DLEONIDA_PERSONAL_MACROS=1`; `tools\package.ps1` refuses it.

## 3. Overlay movie

Build the movie **before** the mod, because the mod embeds it:

```powershell
.\tools\build-movie.ps1
```

Menu translations are in `tools/i18n/menu.tsv`. After editing it, run `python tools\gen_i18n.py` before building the movie; it rewrites `mod\movie\I18n.hx` and says when a Chinese, Japanese or Ukrainian cell needs a character the cut-down fonts lack. Then run it once with `--fonts` and the three full fonts (see the script's header).

## 4. Mod

Build from inside `mod\`, not with `--manifest-path`:

```powershell
cd mod; cargo build --release; cd ..
```

Check that `mod\target\x86_64-pc-windows-msvc\release\leonida_fpv.dll` has `AddressOfEntryPoint == 0x0`.

## 5. Loader

Before the first loader build, check out vicerpf (the loader uses its MIT-licensed core crate; players don't need it):

```powershell
git clone https://github.com/0x000NULL/vicerpf tools/dl/vicerpf-quad
git -C tools/dl/vicerpf-quad checkout --detach 582b5abee574c5a748728199322627dd7914d8ef
cd loader; cargo build --release; cd ..
```

## 6. Offline tests

Put `build\libfpv` on PATH and copy `libfpv.dll` next to `fpvhost.dll` in `build\fpvhost`, then run each test there.

```powershell
$env:PATH = "$PWD\build\libfpv;$env:PATH"
Copy-Item build\libfpv\libfpv.dll build\fpvhost\
gcc -O2 -o build\fpvhost\smoke.exe fpvhost\smoke.c
$flags = '-Irefs\libfpv\include', '-Lbuild\libfpv', '-lfpv', '-lwinmm', '-lshell32', '-lole32', '-lws2_32', '-lgdi32', '-lwinhttp', '-static-libgcc'
gcc -O2 -o build\fpvhost\rates-test.exe fpvhost\rates_test.c @flags
gcc -O2 -o build\fpvhost\camera-step-test.exe fpvhost\camera_step_test.c @flags
gcc -O2 -o build\fpvhost\camera-clock-test.exe fpvhost\camera_clock_test.c @flags
gcc -O2 -o build\fpvhost\replay-test.exe fpvhost\replay_test.c @flags
gcc -O2 -o build\fpvhost\camera-mode-test.exe fpvhost\camera_mode_test.c @flags
gcc -O2 -o build\fpvhost\record-test.exe fpvhost\record_test.c @flags
gcc -O2 -o build\fpvhost\update-test.exe fpvhost\update_test.c @flags
cd build\fpvhost; .\smoke.exe; .\rates-test.exe; .\camera-step-test.exe; .\camera-clock-test.exe; .\replay-test.exe; .\record-test.exe; .\update-test.exe; .\camera-mode-test.exe freestyler-5; cd ..\..
```

After rebuilding libfpv, copy `build\libfpv\libfpv.dll` to `build\fpvhost`: the tests load the copy next to them first. `smoke.exe` ends with `PASS` or the first `FAIL`. The tests create private profiles in their working directory. `smoke.exe` needs the wings in `build\fpvhost\wing`. `camera-mode-test.exe` takes any number of quad presets, about 9 s each; run several copies side by side to fly them all. `camera-mode-test.exe roof freestyler-5` flies Return home from under a bridge.

`build-analog.ps1 -Test` also builds `recorder-test.exe`, which records a hidden window and a quiet tone, then reads the MP4 back. One run terminates a recording copy of itself and checks that its video plays. It needs a sound device for the sound checks, and the PC otherwise idle for the smoothness check.

The LED lights and the race reader, with no game:

```powershell
gcc -O2 -Wall -Wextra -o build\fpvhost\race-led-test.exe fpvhost\race-led-test.c -Irefs\libfpv\include; .\build\fpvhost\race-led-test.exe
```

libfpv's own tests are in `build\libfpv\tests`. `fpv_tests.exe` has six expected failures: three for the Meteor75 and three in `battery_endurance`, because patch 0025 makes packs last longer. Leave tests out with `LIBFPV_TEST_SKIP` (comma-separated). Copies running side by side each need their own `TEMP`.

Rust-only tests:

```powershell
rustc --edition 2021 --test mod/src/rest.rs -o build/test-rest.exe; .\build\test-rest.exe
rustc --edition 2021 --test tools/test-dji-osd.rs -o build/test-dji-osd.exe; .\build\test-dji-osd.exe
rustc --edition 2021 --crate-type rlib --crate-name libm tools/test-tricks-libm.rs -o build/liblibm.rlib
rustc --edition 2021 --test --extern libm=build/liblibm.rlib tools/test-tricks.rs -o build/test-tricks.exe; .\build\test-tricks.exe
rustc --edition 2021 --test --extern libm=build/liblibm.rlib tools/test-race.rs -o build/test-race.exe; .\build\test-race.exe
cd loader; cargo test --release; cd ..
cd installer; cargo test --release; cd ..
```

Clearance test, after building libfpv and the mod: `.\tools\gaps\run.ps1` (add `-Whoops` for guard clearance).

## 7. Package

```powershell
.\tools\package.ps1 -Version <x.y.z>
```

The version must match `loader/Cargo.toml`, `mod/Cargo.toml`, `installer/Cargo.toml` and `FPVHOST_VERSION` in `fpvhost/fpvhost.c`. It writes `dist\LeonidaFPV-v<x.y.z>.zip` and `dist\LeonidaFPV-v<x.y.z>-Setup.exe`. Both include the `licenses` folder.

To sign the DLLs and Setup.exe, set `LEONIDA_SIGNTOOL` (path to `signtool.exe`) and `LEONIDA_SIGN_CERT_SHA1` (certificate thumbprint) before packaging. Never commit certificates or keys.

F5 to F10 belong to Larp and Vodka; don't bind mod keys there.
