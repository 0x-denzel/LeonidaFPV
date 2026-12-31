# Builds the release zip (dist\LeonidaFPV-v<version>.zip) and self-contained GUI installer
# (dist\LeonidaFPV-v<version>-Setup.exe) from the last builds of the DLLs.
# Run after building libfpv, the wings (fpvhost\wing\build.ps1 -BuildDir build\wing), fpvhost, the analog receiver, the loader and the mod (see BUILDING.md).
# Optional signing: set LEONIDA_SIGNTOOL (path to signtool.exe) and LEONIDA_SIGN_CERT_SHA1 (certificate
# thumbprint in the Windows store or on a token). Never commit certificates or keys.
# -Version must be the version the DLLs were built as: loader\Cargo.toml, mod\Cargo.toml,
# installer\Cargo.toml and FPVHOST_VERSION in fpvhost\fpvhost.c, all checked below with the built files.
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [switch]$SkipInstaller
)
$ErrorActionPreference = 'Stop'
$top = Split-Path $PSScriptRoot
Set-Location $top

# One version everywhere: the sources say it, and the built DLLs carry it.
$sources = @{
    'loader\Cargo.toml'    = (Select-String -Path loader\Cargo.toml -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches.Groups[1].Value
    'mod\Cargo.toml'       = (Select-String -Path mod\Cargo.toml -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches.Groups[1].Value
    'installer\Cargo.toml' = (Select-String -Path installer\Cargo.toml -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches.Groups[1].Value
    'fpvhost\fpvhost.c'    = (Select-String -Path fpvhost\fpvhost.c -Pattern '^#define FPVHOST_VERSION "(.*)"' | Select-Object -First 1).Matches.Groups[1].Value
}
foreach ($s in $sources.GetEnumerator()) {
    if ($s.Value -ne $Version) { throw "$($s.Key) says version '$($s.Value)', not $Version" }
}
# The menu shows mod\Cargo.toml's version. One typed into the movie would go stale.
if (Select-String -Path mod\movie\MenuPanel.hx -Pattern '"[^"]*V\d+\.\d+[^"]*"' -CaseSensitive) { throw 'mod\movie\MenuPanel.hx has a version typed in: use verStr' }
$built = 'loader\target\release\LeonidaFPV.dll', 'build\fpvhost\fpvhost.dll', 'build\fpvhost\analog.dll', 'mod\target\x86_64-pc-windows-msvc\release\leonida_fpv.dll'
foreach ($dll in $built) {
    $text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Resolve-Path $dll)))
    if (-not $text.Contains($Version)) { throw "$dll has no '$Version' in it: rebuild it after the version change" }
    if ($text.Contains('splash test: ')) { throw "$dll was built with the splash-test feature; rebuild it without" }
    if ($text.Contains('jitter test: ')) { throw "$dll was built for the jitter test; rebuild it without" }
}
$hostText = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Resolve-Path 'build\fpvhost\fpvhost.dll')))
if ($hostText.Contains('LEONIDA_PERSONAL_MACROS_BUILD')) {
    throw "build\fpvhost\fpvhost.dll was compiled with LEONIDA_PERSONAL_MACROS=1; rebuild clean before packaging a public release"
}

$signTool = $env:LEONIDA_SIGNTOOL
$signThumb = $env:LEONIDA_SIGN_CERT_SHA1
$canSign = $signTool -and $signThumb
if (-not $canSign) { Write-Host 'Signing skipped (LEONIDA_SIGNTOOL / LEONIDA_SIGN_CERT_SHA1 not set)' }
function Invoke-Sign([string[]]$Files) {
    if (-not $canSign) { return }
    & $signTool sign /fd sha256 /tr http://timestamp.digicert.com /td sha256 /sha1 $signThumb @Files
    if ($LASTEXITCODE -ne 0) { throw "Signing failed" }
}

$root = "dist\LeonidaFPV-v$Version"
if (Test-Path $root) { Remove-Item $root -Recurse -Force -Confirm:$false }
$m = "$root\Larp\mods"
New-Item -ItemType Directory -Force "$m\LeonidaFPV\mods", "$m\LeonidaFPV\wing", "$root\licenses" | Out-Null
Copy-Item loader\target\release\LeonidaFPV.dll $m\
Copy-Item build\fpvhost\fpvhost.dll, build\fpvhost\analog.dll, build\libfpv\libfpv.dll "$m\LeonidaFPV\"
Copy-Item mod\target\x86_64-pc-windows-msvc\release\leonida_fpv.dll, mod\leonida_fpv.toml "$m\LeonidaFPV\mods\"
$wing = 'build\wing\build\wing'
Copy-Item "$wing\chupito.dll", "$wing\chupito.xml", "$wing\mojito.dll", "$wing\mojito.xml" "$m\LeonidaFPV\wing\"
Copy-Item "$wing\licenses\*.txt" "$root\licenses\"
Copy-Item LICENSE "$root\licenses\GPL-3.0.txt"
Copy-Item tools\zdr\LICENSE.vicerpf "$root\licenses\vicerpf-MIT.txt"
Copy-Item tools\quad\NOTICE.txt "$root\licenses\quad-dependencies.txt"
Copy-Item tools\zdr\LICENSE.third-party "$root\licenses\vise-skate-MIT.txt"
Copy-Item tools\quad\README.md "$root\licenses\quad-CC0.md"
$expected = @('LeonidaFPV.dll','LeonidaFPV\analog.dll','LeonidaFPV\fpvhost.dll','LeonidaFPV\libfpv.dll','LeonidaFPV\mods\leonida_fpv.dll','LeonidaFPV\mods\leonida_fpv.toml',
    'LeonidaFPV\wing\chupito.dll','LeonidaFPV\wing\chupito.xml','LeonidaFPV\wing\mojito.dll','LeonidaFPV\wing\mojito.xml')
$base = (Resolve-Path $m).Path
$actual = Get-ChildItem $base -File -Recurse -Force | ForEach-Object { $_.FullName.Substring($base.Length + 1) }
if (Compare-Object $expected $actual) { throw "Unexpected files in the mod package" }
Invoke-Sign (Get-ChildItem $base -Filter *.dll -File -Recurse | ForEach-Object FullName)
Copy-Item refs\libfpv\LICENSE-MIT "$root\licenses\libfpv-MIT.txt"
Copy-Item refs\libfpv\third_party\zstd\LICENSE "$root\licenses\zstd-BSD.txt"
Copy-Item mod\movie\DejaVu-LICENSE "$root\licenses\DejaVu-LICENSE.txt"
Copy-Item mod\movie\Saira-OFL.txt "$root\licenses\Saira-OFL.txt"
Copy-Item mod\movie\ChakraPetch-OFL.txt "$root\licenses\ChakraPetch-OFL.txt"
Copy-Item NOTICE.md "$root\licenses\NOTICE.txt"
Copy-Item refs\libfpv\LICENSE "$root\licenses\libfpv-GPL-3.0.txt"
Copy-Item zrox\LICENSE "$root\licenses\Z-ROX-LICENSE.txt"
Copy-Item mod\movie\OpenSans-OFL.txt "$root\licenses\OpenSans-OFL.txt"
Copy-Item mod\movie\NotoSansCJK-OFL.txt "$root\licenses\NotoSansCJK-OFL.txt"
Copy-Item mod\movie\BFONT-README.md "$root\licenses\Betaflight-font.md"
(Get-Content tools\README-release.txt -Raw).Replace('{VERSION}', $Version) | Set-Content "$root\README.txt" -Encoding utf8 -NoNewline

$zip = "dist\LeonidaFPV-v$Version.zip"
if (Test-Path $zip) { Remove-Item $zip -Confirm:$false }
Compress-Archive -Path "$root\*" -DestinationPath $zip
Get-Item $zip | Select-Object FullName, Length

if (-not $SkipInstaller) {
    $env:LEONIDA_PAYLOAD_DIR = (Resolve-Path $m).Path
    try {
        Push-Location installer
        try {
            cargo build --release
            if ($LASTEXITCODE -ne 0) { throw "Installer build failed" }
        } finally {
            Pop-Location
        }
    } finally {
        Remove-Item Env:LEONIDA_PAYLOAD_DIR -ErrorAction SilentlyContinue
    }
    $setupOut = "dist\LeonidaFPV-v$Version-Setup.exe"
    Copy-Item "installer\target\release\LeonidaFPV-Setup.exe" $setupOut -Force
    Invoke-Sign @((Resolve-Path $setupOut).Path)
    Get-Item $setupOut | Select-Object FullName, Length
}
