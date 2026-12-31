use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

use flate2::write::DeflateEncoder;
use flate2::Compression;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir.parent().unwrap();
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Locate the 6 mod payload files.
    // Prefer LEONIDA_PAYLOAD_DIR if set (e.g. from package.ps1), else check dist/, else build outputs.
    let dist_mods = repo_root
        .join("dist")
        .join(format!("LeonidaFPV-v{version}"))
        .join("Larp")
        .join("mods");

    let payload_root = env::var("LEONIDA_PAYLOAD_DIR")
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        // a dist folder from before the wings lacks files this version installs
        .or_else(|| dist_mods.join("LeonidaFPV/wing/chupito.dll").exists().then_some(dist_mods));

    let files: [(&str, &str, PathBuf); 6] = if let Some(ref dir) = payload_root {
        [
            ("PAYLOAD_LOADER_DLL", "loader_dll.deflate", dir.join("LeonidaFPV.dll")),
            ("PAYLOAD_ANALOG_DLL", "analog_dll.deflate", dir.join("LeonidaFPV").join("analog.dll")),
            ("PAYLOAD_FPVHOST_DLL", "fpvhost_dll.deflate", dir.join("LeonidaFPV").join("fpvhost.dll")),
            ("PAYLOAD_LIBFPV_DLL", "libfpv_dll.deflate", dir.join("LeonidaFPV").join("libfpv.dll")),
            ("PAYLOAD_MOD_DLL", "mod_dll.deflate", dir.join("LeonidaFPV").join("mods").join("leonida_fpv.dll")),
            ("PAYLOAD_MOD_TOML", "mod_toml.deflate", dir.join("LeonidaFPV").join("mods").join("leonida_fpv.toml")),
        ]
    } else {
        [
            ("PAYLOAD_LOADER_DLL", "loader_dll.deflate", repo_root.join("loader/target/release/LeonidaFPV.dll")),
            ("PAYLOAD_ANALOG_DLL", "analog_dll.deflate", repo_root.join("build/fpvhost/analog.dll")),
            ("PAYLOAD_FPVHOST_DLL", "fpvhost_dll.deflate", repo_root.join("build/fpvhost/fpvhost.dll")),
            ("PAYLOAD_LIBFPV_DLL", "libfpv_dll.deflate", repo_root.join("build/libfpv/libfpv.dll")),
            ("PAYLOAD_MOD_DLL", "mod_dll.deflate", repo_root.join("mod/target/x86_64-pc-windows-msvc/release/leonida_fpv.dll")),
            ("PAYLOAD_MOD_TOML", "mod_toml.deflate", repo_root.join("mod/leonida_fpv.toml")),
        ]
    };

    for (env_key, out_name, path) in &files {
        let abs = fs::canonicalize(path).unwrap_or_else(|e| {
            panic!(
                "Missing installer payload file {} ({}): {e}. Build the mod DLLs first.",
                env_key,
                path.display()
            )
        });
        println!("cargo:rerun-if-changed={}", abs.display());

        let raw = fs::read(&abs).unwrap_or_else(|e| panic!("Failed to read {}: {e}", abs.display()));
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
        encoder.write_all(&raw).unwrap();
        let compressed = encoder.finish().unwrap();

        let compressed_path = out_dir.join(out_name);
        fs::write(&compressed_path, compressed).unwrap();
        println!("cargo:rustc-env={env_key}={}", compressed_path.display());
    }

    println!("cargo:rerun-if-env-changed=LEONIDA_PAYLOAD_DIR");

    // Licence files, installed to <mods>\LeonidaFPV\licenses\. package.ps1 lays them out in
    // dist\LeonidaFPV-v<version>\licenses (two levels above the payload's Larp\mods folder);
    // a plain dev build uses the same files straight from the repo.
    let packaged_licenses = payload_root
        .as_ref()
        .and_then(|p| p.parent().and_then(|p| p.parent()).map(|p| p.join("licenses")))
        .filter(|p| p.is_dir());
    let licenses: Vec<(String, PathBuf)> = if let Some(dir) = packaged_licenses {
        let mut v: Vec<(String, PathBuf)> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
            .collect();
        v.sort();
        v
    } else {
        [
            ("NOTICE.txt", "NOTICE.md"),
            ("GPL-3.0.txt", "LICENSE"),
            ("libfpv-GPL-3.0.txt", "refs/libfpv/LICENSE"),
            ("libfpv-MIT.txt", "refs/libfpv/LICENSE-MIT"),
            ("zstd-BSD.txt", "refs/libfpv/third_party/zstd/LICENSE"),
            ("Z-ROX-LICENSE.txt", "zrox/LICENSE"),
            ("vicerpf-MIT.txt", "tools/zdr/LICENSE.vicerpf"),
            ("vise-skate-MIT.txt", "tools/zdr/LICENSE.third-party"),
            ("quad-CC0.md", "tools/quad/README.md"),
            ("quad-dependencies.txt", "tools/quad/NOTICE.txt"),
            ("DejaVu-LICENSE.txt", "mod/movie/DejaVu-LICENSE"),
            ("Saira-OFL.txt", "mod/movie/Saira-OFL.txt"),
            ("ChakraPetch-OFL.txt", "mod/movie/ChakraPetch-OFL.txt"),
            ("OpenSans-OFL.txt", "mod/movie/OpenSans-OFL.txt"),
            ("NotoSansCJK-OFL.txt", "mod/movie/NotoSansCJK-OFL.txt"),
            ("Betaflight-font.md", "mod/movie/BFONT-README.md"),
            ("INAV-LICENSE.txt", "build/wing/build/wing/licenses/INAV-LICENSE.txt"),
            ("INAV-AUTHORS.txt", "build/wing/build/wing/licenses/INAV-AUTHORS.txt"),
            ("JSBSim-LGPL-2.1.txt", "build/wing/build/wing/licenses/JSBSim-LGPL-2.1.txt"),
            ("JSBSim-Expat.txt", "build/wing/build/wing/licenses/JSBSim-Expat.txt"),
            ("JSBSim-GeographicLib.txt", "build/wing/build/wing/licenses/JSBSim-GeographicLib.txt"),
        ]
        .iter()
        .map(|(name, rel)| (name.to_string(), repo_root.join(rel)))
        .collect()
    };
    if !licenses.iter().any(|(n, _)| n == "Saira-OFL.txt") {
        panic!("Saira-OFL.txt must ship with the installer: it embeds the Saira fonts");
    }
    let mut table = String::from("pub const LICENSE_FILES: &[PayloadFile] = &[\n");
    for (i, (name, path)) in licenses.iter().enumerate() {
        let abs = fs::canonicalize(path)
            .unwrap_or_else(|e| panic!("Missing licence file {} ({}): {e}", name, path.display()));
        println!("cargo:rerun-if-changed={}", abs.display());
        let raw = fs::read(&abs).unwrap();
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
        encoder.write_all(&raw).unwrap();
        let out = out_dir.join(format!("license_{i}.deflate"));
        fs::write(&out, encoder.finish().unwrap()).unwrap();
        table.push_str(&format!(
            "    PayloadFile {{ rel_path: {:?}, compressed: include_bytes!({:?}) }},\n",
            format!("LeonidaFPV\\licenses\\{name}"),
            out.display().to_string()
        ));
    }
    table.push_str("];\n");

    // The INAV wings: each has its own flight controller DLL and airframe file.
    let wing_dir = payload_root
        .as_ref()
        .map_or_else(|| repo_root.join("build/wing/build/wing"), |p| p.join("LeonidaFPV").join("wing"));
    table.push_str("pub const WING_FILES: &[PayloadFile] = &[\n");
    for name in ["chupito.dll", "chupito.xml", "mojito.dll", "mojito.xml"] {
        let abs = fs::canonicalize(wing_dir.join(name))
            .unwrap_or_else(|e| panic!("Missing wing file {name}: {e}. Run fpvhost\\wing\\build.ps1 first."));
        println!("cargo:rerun-if-changed={}", abs.display());
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
        encoder.write_all(&fs::read(&abs).unwrap()).unwrap();
        let out = out_dir.join(format!("{name}.deflate"));
        fs::write(&out, encoder.finish().unwrap()).unwrap();
        table.push_str(&format!(
            "    PayloadFile {{ rel_path: {:?}, compressed: include_bytes!({:?}) }},\n",
            format!("LeonidaFPV\\wing\\{name}"),
            out.display().to_string()
        ));
    }
    table.push_str("];\n");
    fs::write(out_dir.join("licenses.rs"), table).unwrap();

    // Embed Saira & Saira Condensed fonts from mod/movie/ so the installer matches the in-game menu.
    let font_dir = repo_root.join("mod").join("movie");
    let fonts = [
        ("FONT_SAIRA_COND_BOLD", "SairaCondensed-Bold.ttf"),
        ("FONT_SAIRA_COND_SEMI", "SairaCondensed-SemiBold.ttf"),
        ("FONT_SAIRA_REG", "Saira-Regular.ttf"),
        ("FONT_SAIRA_SEMI", "Saira-SemiBold.ttf"),
    ];
    for (env_key, filename) in fonts {
        let abs = fs::canonicalize(font_dir.join(filename))
            .unwrap_or_else(|e| panic!("Missing font {filename}: {e}"));
        println!("cargo:rustc-env={env_key}={}", abs.display());
        println!("cargo:rerun-if-changed={}", abs.display());
    }

    // Embed Windows manifest (Common Controls v6 + PerMonitorV2 DPI + asInvoker).
    let manifest_path = out_dir.join("LeonidaFPV-Setup.manifest");
    let manifest_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="1.0.0.0" processorArchitecture="amd64" name="LeonidaFPV.Setup" type="win32"/>
  <description>LeonidaFPV Mod Installer</description>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;
    fs::write(&manifest_path, manifest_xml).unwrap();

    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
            manifest_path.display()
        );

        // Compile and link the application icon resource (assets/installer.rc -> LeonidaFPV-Setup.ico).
        let rc_file = manifest_dir.join("assets").join("installer.rc");
        let ico_file = manifest_dir.join("assets").join("LeonidaFPV-Setup.ico");
        println!("cargo:rerun-if-changed={}", rc_file.display());
        println!("cargo:rerun-if-changed={}", ico_file.display());

        let res_file = out_dir.join("installer.res");
        if let Some(rc_exe) = find_rc_exe() {
            let status = std::process::Command::new(&rc_exe)
                .arg("/nologo")
                .arg("/fo")
                .arg(&res_file)
                .arg(&rc_file)
                .status()
                .expect("failed to invoke rc.exe");
            if !status.success() {
                panic!("rc.exe failed to compile {}", rc_file.display());
            }
            println!("cargo:rustc-link-arg={}", res_file.display());
        } else {
            println!("cargo:warning=rc.exe not found; skipping .exe icon resource");
        }
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let cand = dir.join("rc.exe");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(&kits) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path().join("x64").join("rc.exe")))
            .filter(|p| p.is_file())
            .collect();
        versions.sort();
        if let Some(latest) = versions.pop() {
            return Some(latest);
        }
    }
    None
}
