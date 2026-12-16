use std::env;
use std::fs;
use std::io::{self, Write};
use std::mem;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use flate2::read::DeflateDecoder;

use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_PAGE_URL: &str = "https://github.com/0x-denzel/LeonidaFPV/releases/latest";

pub struct PayloadFile {
    pub rel_path: &'static str,
    pub compressed: &'static [u8],
}

pub const PAYLOAD_FILES: &[PayloadFile] = &[
    PayloadFile {
        rel_path: "LeonidaFPV.dll",
        compressed: include_bytes!(env!("PAYLOAD_LOADER_DLL")),
    },
    PayloadFile {
        rel_path: "LeonidaFPV\\analog.dll",
        compressed: include_bytes!(env!("PAYLOAD_ANALOG_DLL")),
    },
    PayloadFile {
        rel_path: "LeonidaFPV\\fpvhost.dll",
        compressed: include_bytes!(env!("PAYLOAD_FPVHOST_DLL")),
    },
    PayloadFile {
        rel_path: "LeonidaFPV\\libfpv.dll",
        compressed: include_bytes!(env!("PAYLOAD_LIBFPV_DLL")),
    },
    PayloadFile {
        rel_path: "LeonidaFPV\\mods\\leonida_fpv.dll",
        compressed: include_bytes!(env!("PAYLOAD_MOD_DLL")),
    },
    PayloadFile {
        rel_path: "LeonidaFPV\\mods\\leonida_fpv.toml",
        compressed: include_bytes!(env!("PAYLOAD_MOD_TOML")),
    },
];

#[derive(Clone, Debug)]
pub struct RunnerTarget {
    pub name: String,
    pub mods_dir: PathBuf,
    pub runner_exists: bool,
    pub installed: bool,
    pub selected: bool,
}

pub fn local_app_data() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Local"))
}

pub fn is_mod_installed(mods_dir: &Path) -> bool {
    mods_dir.join("LeonidaFPV.dll").is_file()
        || mods_dir
            .join("LeonidaFPV")
            .join("mods")
            .join("leonida_fpv.dll")
            .is_file()
}

pub fn has_user_data(mods_dir: &Path) -> bool {
    let mod_dir = mods_dir.join("LeonidaFPV");
    mod_dir.join("leonidafpv.ini").is_file()
        || mod_dir.join("spots.txt").is_file()
        || mod_dir.join("QuadCache").is_dir()
}

pub fn detect_runners() -> Vec<RunnerTarget> {
    let base = local_app_data();
    let known: [(&str, &str); 6] = [
        ("Vodka", "larp"),
        ("Darner", "darner"),
        ("Victory", "victory"),
        ("CNF-Larp", "CNF-Larp"),
        ("CNF-Larp Community", "CNF-Larp-Community"),
        ("CNF-Larp AMD", "CNF-Larp-AMD"),
    ];

    let mut list = Vec::new();
    let mut any_exists = false;

    for (name, folder) in known {
        let runner_dir = base.join(folder);
        let mods_dir = runner_dir.join("mods");
        let runner_exists = runner_dir.is_dir();
        if runner_exists {
            any_exists = true;
        }
        let installed = is_mod_installed(&mods_dir);
        if runner_exists || installed {
            list.push(RunnerTarget {
                name: name.to_string(),
                mods_dir,
                runner_exists,
                installed,
                selected: installed || name == "Vodka",
            });
        }
    }

    // If no known runner folders were found at all, provide Vodka (%LOCALAPPDATA%\larp\mods)
    // as the default target so a fresh setup can still install with one click.
    if !any_exists && list.is_empty() {
        let mods_dir = base.join("larp").join("mods");
        list.push(RunnerTarget {
            name: "Vodka (default)".to_string(),
            mods_dir,
            runner_exists: false,
            installed: false,
            selected: true,
        });
    }

    list
}

pub fn detect_running_processes() -> Vec<String> {
    const WATCHED: &[&str] = &[
        "vodka.exe",
        "larp.exe",
        "larp-image.exe",
        "darner.exe",
        "victory.exe",
        "gta6.exe",
        "series-x.exe",
    ];

    let mut found = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return found;
        }

        let mut entry: PROCESSENTRY32W = mem::zeroed();
        entry.dwSize = mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe = String::from_utf16_lossy(&entry.szExeFile[..len]);
                let lower = exe.to_ascii_lowercase();
                if WATCHED.contains(&lower.as_str()) && !found.iter().any(|x: &String| x.eq_ignore_ascii_case(&exe)) {
                    found.push(exe);
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    found
}

pub struct InstallReport {
    pub files_written: usize,
    pub preserved_config: bool,
}

pub fn install_to_target<F>(mods_dir: &Path, mut on_step: F) -> Result<InstallReport, String>
where
    F: FnMut(usize, usize, &str),
{
    let total = PAYLOAD_FILES.len();
    let preserved_config = has_user_data(mods_dir);

    for (idx, file) in PAYLOAD_FILES.iter().enumerate() {
        let dest = mods_dir.join(file.rel_path);
        on_step(idx, total, &format!("Writing {}...", file.rel_path));

        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create folder {}: {e}", parent.display()))?;
        }

        // Write via a temporary sibling file then replace, so partial writes never corrupt DLLs.
        let tmp = dest.with_extension("tmp");
        {
            let mut f = fs::File::create(&tmp)
                .map_err(|e| format!("Failed to write {}: {e}", dest.display()))?;
            let mut decoder = DeflateDecoder::new(file.compressed);
            io::copy(&mut decoder, &mut f)
                .map_err(|e| format!("Failed to extract {}: {e}", dest.display()))?;
            f.flush()
                .map_err(|e| format!("Failed to flush {}: {e}", dest.display()))?;
        }

        if dest.exists() {
            if let Err(e) = fs::remove_file(&dest) {
                let _ = fs::remove_file(&tmp);
                return Err(format!(
                    "Cannot replace {} ({e}). Close GTA VI / Vodka / Larp and try again.",
                    dest.display()
                ));
            }
        }

        if let Err(e) = fs::rename(&tmp, &dest) {
            let _ = fs::remove_file(&tmp);
            return Err(format!("Failed to finalize {}: {e}", dest.display()));
        }
    }

    on_step(total, total, "Installed.");
    Ok(InstallReport {
        files_written: total,
        preserved_config,
    })
}

pub struct UninstallReport {
    pub files_removed: usize,
    pub preserved_config: bool,
}

pub fn uninstall_from_target<F>(mods_dir: &Path, mut on_step: F) -> Result<UninstallReport, String>
where
    F: FnMut(usize, usize, &str),
{
    let total = PAYLOAD_FILES.len();
    let mut removed = 0usize;

    for (idx, file) in PAYLOAD_FILES.iter().enumerate() {
        let dest = mods_dir.join(file.rel_path);
        on_step(idx, total, &format!("Removing {}...", file.rel_path));
        if dest.is_file() {
            fs::remove_file(&dest).map_err(|e| {
                format!(
                    "Cannot remove {} ({e}). Close GTA VI / Vodka / Larp and try again.",
                    dest.display()
                )
            })?;
            removed += 1;
        }
    }

    // Remove LeonidaFPV\mods and LeonidaFPV only if they are empty (preserves leonidafpv.ini, spots.txt, logs, etc.).
    let inner_mods = mods_dir.join("LeonidaFPV").join("mods");
    if inner_mods.is_dir() && is_dir_empty(&inner_mods) {
        let _ = fs::remove_dir(&inner_mods);
    }
    let root_mod = mods_dir.join("LeonidaFPV");
    if root_mod.is_dir() && is_dir_empty(&root_mod) {
        let _ = fs::remove_dir(&root_mod);
    }

    on_step(total, total, "Uninstalled.");
    Ok(UninstallReport {
        files_removed: removed,
        preserved_config: has_user_data(mods_dir),
    })
}

fn is_dir_empty(dir: &Path) -> bool {
    fs::read_dir(dir)
        .map(|mut it| it.next().is_none())
        .unwrap_or(false)
}

#[derive(Debug, PartialEq, Eq)]
pub enum UpdateCheck {
    UpToDate(String),
    Available { latest: String, url: String },
    NoReleasesYet,
}

fn parse_semver(s: &str) -> Option<(u64, u64, u64)> {
    let clean = s.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let maj = parts.next()?.parse().ok()?;
    let min = parts.next().unwrap_or("0").parse().ok()?;
    let pat = parts.next().unwrap_or("0").parse().ok()?;
    Some((maj, min, pat))
}

fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let body = &after_colon[1..];
    let end = body.find('"')?;
    Some(body[..end].to_string())
}

pub fn evaluate_release_json(json: &str, current_version: &str) -> Result<UpdateCheck, String> {
    let tag = extract_json_str(json, "tag_name")
        .ok_or_else(|| "Unexpected response from GitHub releases API.".to_string())?;
    let url = extract_json_str(json, "html_url")
        .unwrap_or_else(|| RELEASES_PAGE_URL.to_string());

    let cur = parse_semver(current_version).unwrap_or((0, 0, 0));
    let lat = parse_semver(&tag).unwrap_or((0, 0, 0));
    if lat > cur {
        Ok(UpdateCheck::Available { latest: tag, url })
    } else {
        Ok(UpdateCheck::UpToDate(tag))
    }
}

pub fn check_for_updates() -> Result<UpdateCheck, String> {
    let to_w = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let ua = to_w(&format!("LeonidaFPV-Installer/{VERSION}"));
    let host = to_w("api.github.com");
    let verb = to_w("GET");
    let path = to_w("/repos/0x-denzel/LeonidaFPV/releases/latest");
    let headers = to_w("Accept: application/vnd.github+json\r\n");

    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            null(),
            null(),
            0,
        );
        if session.is_null() {
            return Err("Could not initialize Windows HTTP client.".to_string());
        }

        let conn = WinHttpConnect(session, host.as_ptr(), 443, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err("Could not connect to api.github.com.".to_string());
        }

        let req = WinHttpOpenRequest(
            conn,
            verb.as_ptr(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Could not create update request.".to_string());
        }

        let ok = WinHttpSendRequest(
            req,
            headers.as_ptr(),
            u32::MAX,
            null(),
            0,
            0,
            0,
        ) != 0
            && WinHttpReceiveResponse(req, null_mut()) != 0;

        if !ok {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Could not reach GitHub (check your internet connection).".to_string());
        }

        let mut status_code: u32 = 0;
        let mut status_size: u32 = mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status_code as *mut _ as *mut _,
            &mut status_size,
            null_mut(),
        );

        if status_code == 404 {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Ok(UpdateCheck::NoReleasesYet);
        }
        if status_code != 200 {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(format!("GitHub returned HTTP {status_code}."));
        }

        let mut body = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                break;
            }
            let mut buf = vec![0u8; avail as usize];
            let mut read: u32 = 0;
            if WinHttpReadData(req, buf.as_mut_ptr() as *mut _, avail, &mut read) == 0 || read == 0 {
                break;
            }
            body.extend_from_slice(&buf[..read as usize]);
            if body.len() > 256 * 1024 {
                break;
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);

        let text = String::from_utf8_lossy(&body);
        evaluate_release_json(&text, VERSION)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!("leonida-fpv-installer-test-{tag}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn install_preserves_user_config_and_uninstall_cleans_only_mod_files() {
        let mods_dir = temp_dir("roundtrip");
        let mod_root = mods_dir.join("LeonidaFPV");
        fs::create_dir_all(&mod_root).unwrap();

        // Pre-existing user config and spots that must survive install/update and uninstall.
        let ini_path = mod_root.join("leonidafpv.ini");
        let spots_path = mod_root.join("spots.txt");
        let other_mod = mods_dir.join("OtherMod.dll");
        fs::write(&ini_path, "[settings]\nanalog_gpu=2\n").unwrap();
        fs::write(&spots_path, "spot1 10 20 30\n").unwrap();
        fs::write(&other_mod, b"keep-me").unwrap();

        assert!(!is_mod_installed(&mods_dir));
        assert!(has_user_data(&mods_dir));

        let report = install_to_target(&mods_dir, |_, _, _| {}).expect("install succeeded");
        assert_eq!(report.files_written, PAYLOAD_FILES.len());
        assert!(report.preserved_config);
        assert!(is_mod_installed(&mods_dir));

        // Verify all 6 payload files exist and match decompressed payload bytes.
        for pf in PAYLOAD_FILES {
            let written = fs::read(mods_dir.join(pf.rel_path)).unwrap();
            let mut expected = Vec::new();
            io::copy(&mut DeflateDecoder::new(pf.compressed), &mut expected).unwrap();
            assert_eq!(written.len(), expected.len(), "size mismatch for {}", pf.rel_path);
            assert_eq!(written, expected, "content mismatch for {}", pf.rel_path);
        }

        // Verify user config and other mods untouched.
        assert_eq!(fs::read_to_string(&ini_path).unwrap(), "[settings]\nanalog_gpu=2\n");
        assert_eq!(fs::read_to_string(&spots_path).unwrap(), "spot1 10 20 30\n");
        assert_eq!(fs::read(&other_mod).unwrap(), b"keep-me");

        // Uninstall must remove all 6 payload files while preserving user config & other mods.
        let un = uninstall_from_target(&mods_dir, |_, _, _| {}).expect("uninstall succeeded");
        assert_eq!(un.files_removed, PAYLOAD_FILES.len());
        assert!(un.preserved_config);
        assert!(!is_mod_installed(&mods_dir));
        for pf in PAYLOAD_FILES {
            assert!(!mods_dir.join(pf.rel_path).exists(), "{} should be removed", pf.rel_path);
        }
        assert!(ini_path.is_file());
        assert!(spots_path.is_file());
        assert!(other_mod.is_file());

        let _ = fs::remove_dir_all(&mods_dir);
    }

    #[test]
    fn clean_install_and_uninstall_removes_empty_mod_folders() {
        let mods_dir = temp_dir("clean");
        let report = install_to_target(&mods_dir, |_, _, _| {}).expect("install succeeded");
        assert!(!report.preserved_config);
        assert!(is_mod_installed(&mods_dir));

        let un = uninstall_from_target(&mods_dir, |_, _, _| {}).expect("uninstall succeeded");
        assert_eq!(un.files_removed, PAYLOAD_FILES.len());
        assert!(!un.preserved_config);
        assert!(!mods_dir.join("LeonidaFPV").exists());

        let _ = fs::remove_dir_all(&mods_dir);
    }

    #[test]
    fn update_json_comparison_detects_newer_and_current_versions() {
        let newer = r#"{"tag_name":"v0.2.0","html_url":"https://github.com/0x-denzel/LeonidaFPV/releases/tag/v0.2.0"}"#;
        assert_eq!(
            evaluate_release_json(newer, "0.1.0").unwrap(),
            UpdateCheck::Available {
                latest: "v0.2.0".to_string(),
                url: "https://github.com/0x-denzel/LeonidaFPV/releases/tag/v0.2.0".to_string(),
            }
        );

        let same = r#"{"tag_name":"v0.1.0","html_url":"https://github.com/0x-denzel/LeonidaFPV/releases/tag/v0.1.0"}"#;
        assert_eq!(
            evaluate_release_json(same, "0.1.0").unwrap(),
            UpdateCheck::UpToDate("v0.1.0".to_string())
        );
    }
}

