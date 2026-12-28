# Copies the current build into Vodka on this PC, for playtests. Vodka loads `mods` beside its own
# vodka.exe. Vodka's own launcher and AmericasLauncher share one install since 22 Dec 2026:
#   %LOCALAPPDATA%\VODKA\mods
# %LOCALAPPDATA%\larp\mods is kept in step: a launcher that passes it as LARP_MODS_DIR makes it win.
# Tequila (from AmericasLauncher) reads %LOCALAPPDATA%\tequila-n\mods, Vodka Continued
# %LOCALAPPDATA%\vodka-continued\mods.
# Replaced files are kept in dist\deploy-backup\<time>\. Settings, spots and scores are never
# overwritten; a folder without them gets a copy of the ones in larp\mods.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$build = [ordered]@{
    'LeonidaFPV.dll'                  = 'loader\target\release\LeonidaFPV.dll'
    'LeonidaFPV\fpvhost.dll'          = 'build\fpvhost\fpvhost.dll'
    'LeonidaFPV\analog.dll'           = 'build\fpvhost\analog.dll'
    'LeonidaFPV\libfpv.dll'           = 'build\libfpv\libfpv.dll'
    'LeonidaFPV\mods\leonida_fpv.dll' = 'mod\target\x86_64-pc-windows-msvc\release\leonida_fpv.dll'
}
# The INAV wings (fpvhost\wing\build.ps1 -BuildDir build\wing) with their licences.
foreach ($w in Get-ChildItem "$root\build\wing\build\wing" -Recurse -File) {
    $rel = $w.FullName.Substring("$root\build\wing\build\".Length)
    $build["LeonidaFPV\$rel"] = "build\wing\build\$rel"
}
foreach ($f in $build.Values) { if (-not (Test-Path "$root\$f")) { throw "Not built: $f" } }
$running = Get-Process | Where-Object { $_.ProcessName -in 'vodka', 'vodka-continued', 'larp', 'tequila', 'game_scarlett_master' }
if ($running) { throw "Close the game first: $($running.ProcessName -join ', ')" }

$backup = "$root\dist\deploy-backup\$(Get-Date -Format yyyyMMdd-HHmmss)"
$bad = 0
$runners = [ordered]@{
    larp  = "$env:LOCALAPPDATA\larp"
    VODKA = "$env:LOCALAPPDATA\VODKA"
    tequila = "$env:LOCALAPPDATA\tequila-n"
    'vodka-continued' = "$env:LOCALAPPDATA\vodka-continued"
}
foreach ($name in $runners.Keys) {
    if (-not (Test-Path $runners[$name])) { "SKIP $name (not installed)"; continue }
    $mods = "$($runners[$name])\mods"
    New-Item -ItemType Directory -Force "$mods\LeonidaFPV\mods", "$mods\LeonidaFPV\wing\licenses" | Out-Null
    foreach ($k in $build.Keys) {
        $from = "$root\$($build[$k])"; $to = "$mods\$k"
        $hash = (Get-FileHash $from).Hash
        if ((Test-Path $to) -and (Get-FileHash $to).Hash -eq $hash) { "same     $to"; continue }
        if (Test-Path $to) {
            New-Item -ItemType Directory -Force (Split-Path "$backup\$name\$k") | Out-Null
            Copy-Item $to "$backup\$name\$k"
        }
        Copy-Item $from $to -Force
        if ((Get-FileHash $to).Hash -eq $hash) { "updated  $to" } else { $bad++; "BAD      $to" }
    }
    $toml = "$mods\LeonidaFPV\mods\leonida_fpv.toml"
    if (-not (Test-Path $toml)) { Copy-Item "$root\mod\leonida_fpv.toml" $toml }
    foreach ($n in 'leonidafpv.ini', 'hotkeys.txt', 'flip_bind.txt', 'highscore.txt', 'spots.txt') {
        $own = "$env:LOCALAPPDATA\larp\mods\LeonidaFPV\$n"
        if ((Test-Path $own) -and -not (Test-Path "$mods\LeonidaFPV\$n")) { Copy-Item $own "$mods\LeonidaFPV\$n"; "settings $mods\LeonidaFPV\$n" }
    }
}
"DEPLOY DONE, $bad bad. Replaced files: $backup"
if ($bad) { exit 1 }
