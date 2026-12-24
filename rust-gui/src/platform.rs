use std::path::{Path, PathBuf};
use std::process::Command;

pub fn current_exe_directory() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(any(windows, test))]
fn extract_tag_name(json: &str) -> Option<String> {
    let key = "\"tag_name\"";
    let key_index = json.find(key)?;
    let mut rest = &json[key_index + key.len()..];
    let colon = rest.find(':')?;
    rest = &rest[colon + 1..];
    let start = rest.find('"')?;
    rest = &rest[start + 1..];
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

#[cfg(any(windows, test))]
fn parse_version(value: &str) -> Option<(u32, u32, u32)> {
    let value = value.trim().trim_start_matches(['v', 'V']);
    let mut parts = value.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::c_void;

    use windows_sys::Win32::Foundation::{HANDLE, HWND, SYSTEMTIME};
    use windows_sys::Win32::Globalization::{
        GetUserDefaultLocaleName, WideCharToMultiByte, CP_ACP, WC_NO_BEST_FIT_CHARS,
    };
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
        WINHTTP_FLAG_SECURE,
    };
    use windows_sys::Win32::Security::Cryptography::{
        BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    };
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    use windows_sys::Win32::UI::Shell::{SHGetFolderPathW, CSIDL_PERSONAL};

    pub fn fill_secure_random(buffer: &mut [u8]) -> Result<(), String> {
        if buffer.is_empty() {
            return Ok(());
        }
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        };
        if status != 0 {
            return Err("Failed to acquire cryptographically secure random bytes.".to_owned());
        }
        Ok(())
    }

    pub fn acp_encode(text: &str) -> Result<Vec<u8>, String> {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut used_default = 0i32;
        let size = unsafe {
            WideCharToMultiByte(
                CP_ACP,
                WC_NO_BEST_FIT_CHARS,
                wide.as_ptr(),
                wide.len() as i32,
                std::ptr::null_mut(),
                0,
                std::ptr::null(),
                &mut used_default,
            )
        };
        if size <= 0 || used_default != 0 {
            return Err(
                "Input contains characters not representable in the current ANSI code page."
                    .to_owned(),
            );
        }

        let mut buffer = vec![0u8; size as usize];
        let written = unsafe {
            WideCharToMultiByte(
                CP_ACP,
                WC_NO_BEST_FIT_CHARS,
                wide.as_ptr(),
                wide.len() as i32,
                buffer.as_mut_ptr(),
                size,
                std::ptr::null(),
                &mut used_default,
            )
        };
        if written <= 0 || used_default != 0 {
            return Err(
                "Input contains characters not representable in the current ANSI code page."
                    .to_owned(),
            );
        }
        buffer.truncate(written as usize);
        Ok(buffer)
    }

    fn utf16_to_string(buffer: &[u16]) -> String {
        let length = buffer
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..length])
    }

    pub fn system_language_mode() -> &'static str {
        let mut buffer = [0u16; 85];
        let length = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
        if length <= 0 {
            return "en-US";
        }
        let name = utf16_to_string(&buffer[..(length as usize).saturating_sub(1)]).to_lowercase();

        if name == "zh-cn"
            || name == "zh-sg"
            || name.starts_with("zh-hans")
            || name.starts_with("zh-cn")
        {
            "zh-CN"
        } else if name == "zh-hk"
            || name == "zh-mo"
            || name == "zh-tw"
            || name.starts_with("zh-hant")
            || name.starts_with("zh-tw")
            || name.starts_with("zh-hk")
        {
            "zh-HK"
        } else {
            "en-US"
        }
    }

    pub fn documents_directory() -> PathBuf {
        let mut buffer = [0u16; 260];
        let result = unsafe {
            SHGetFolderPathW(
                std::ptr::null_mut::<c_void>() as HWND,
                CSIDL_PERSONAL as i32,
                std::ptr::null_mut::<c_void>() as HANDLE,
                0,
                buffer.as_mut_ptr(),
            )
        };
        if result >= 0 {
            let path = utf16_to_string(&buffer);
            if !path.is_empty() {
                return PathBuf::from(path);
            }
        }

        if let Some(profile) = std::env::var_os("USERPROFILE") {
            let path = PathBuf::from(profile).join("Documents");
            if path.is_dir() {
                return path;
            }
        }

        current_exe_directory()
    }

    pub fn winrar_directory() -> PathBuf {
        let app_data = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("USERPROFILE")
                    .map(|home| PathBuf::from(home).join("AppData\\Roaming"))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        app_data.join("WinRAR")
    }

    pub fn local_timestamp() -> String {
        let mut time: SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut time) };
        format!(
            "{:04}{:02}{:02}_{:02}{:02}{:02}",
            time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
        )
    }

    pub fn open_folder(path: &Path) {
        if let Some(path) = path.to_str() {
            let _ = Command::new("explorer.exe").arg(path).spawn();
        }
    }

    pub fn open_url(url: &str) {
        let _ = Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }

    struct InternetHandle(*mut c_void);

    impl Drop for InternetHandle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { WinHttpCloseHandle(self.0) };
            }
        }
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn check_for_update(current_version: &str) -> Option<(bool, String)> {
        let agent = wide("WinRarKeygenGUI");
        let session = InternetHandle(unsafe {
            WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            )
        });
        if session.0.is_null() {
            return None;
        }
        unsafe {
            WinHttpSetTimeouts(session.0, 5000, 5000, 5000, 5000);
        }

        let host = wide("api.github.com");
        let connect = InternetHandle(unsafe {
            WinHttpConnect(session.0, host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0)
        });
        if connect.0.is_null() {
            return None;
        }

        let verb = wide("GET");
        let path = wide("/repos/bitcookies/winrar-keygen/releases/latest");
        let request = InternetHandle(unsafe {
            WinHttpOpenRequest(
                connect.0,
                verb.as_ptr(),
                path.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            )
        });
        if request.0.is_null() {
            return None;
        }

        let sent =
            unsafe { WinHttpSendRequest(request.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) };
        if sent == 0 {
            return None;
        }

        if unsafe { WinHttpReceiveResponse(request.0, std::ptr::null_mut()) } == 0 {
            return None;
        }

        let mut body = Vec::new();
        loop {
            let mut available = 0u32;
            if unsafe { WinHttpQueryDataAvailable(request.0, &mut available) } == 0
                || available == 0
            {
                break;
            }
            let mut buffer = vec![0u8; available as usize];
            let mut read = 0u32;
            if unsafe {
                WinHttpReadData(
                    request.0,
                    buffer.as_mut_ptr() as *mut c_void,
                    available,
                    &mut read,
                )
            } == 0
            {
                return None;
            }
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buffer[..read as usize]);
        }

        let body = String::from_utf8_lossy(&body);
        let tag = extract_tag_name(&body)?;
        let remote = parse_version(&tag)?;
        let local = parse_version(current_version)?;
        Some((remote > local, tag))
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use std::fs::File;
    use std::io::Read;
    use std::time::{SystemTime, UNIX_EPOCH};

    pub fn fill_secure_random(buffer: &mut [u8]) -> Result<(), String> {
        if buffer.is_empty() {
            return Ok(());
        }
        let mut source = File::open("/dev/urandom")
            .map_err(|error| format!("Failed to open /dev/urandom: {error}"))?;
        source
            .read_exact(buffer)
            .map_err(|error| format!("Failed to acquire cryptographically secure random bytes: {error}"))
    }

    pub fn acp_encode(text: &str) -> Result<Vec<u8>, String> {
        // Linux locales use UTF-8, so the system encoding is UTF-8 here.
        Ok(text.as_bytes().to_vec())
    }

    pub fn system_language_mode() -> &'static str {
        let locale = std::env::var("LC_ALL")
            .ok()
            .filter(|value| !value.is_empty())
            .or_else(|| {
                std::env::var("LC_MESSAGES")
                    .ok()
                    .filter(|value| !value.is_empty())
            })
            .or_else(|| std::env::var("LANG").ok().filter(|value| !value.is_empty()))
            .unwrap_or_default()
            .to_lowercase();

        if locale.starts_with("zh_cn")
            || locale.starts_with("zh-cn")
            || locale.starts_with("zh_sg")
            || locale.starts_with("zh-sg")
            || locale.starts_with("zh_hans")
            || locale.starts_with("zh-hans")
        {
            "zh-CN"
        } else if locale.starts_with("zh_hk")
            || locale.starts_with("zh-hk")
            || locale.starts_with("zh_mo")
            || locale.starts_with("zh-mo")
            || locale.starts_with("zh_tw")
            || locale.starts_with("zh-tw")
            || locale.starts_with("zh_hant")
            || locale.starts_with("zh-hant")
        {
            "zh-HK"
        } else {
            "en-US"
        }
    }

    pub fn documents_directory() -> PathBuf {
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            let documents = home.join("Documents");
            if documents.is_dir() {
                return documents;
            }
            if home.is_dir() {
                return home;
            }
        }

        current_exe_directory()
    }

    pub fn winrar_directory() -> PathBuf {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        config.join("WinRAR")
    }

    pub fn local_timestamp() -> String {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0);
        let days = seconds.div_euclid(86_400);
        let time_of_day = seconds.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        let hour = time_of_day / 3_600;
        let minute = (time_of_day % 3_600) / 60;
        let second = time_of_day % 60;
        format!("{year:04}{month:02}{day:02}_{hour:02}{minute:02}{second:02}")
    }

    fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
        let shifted = days_since_epoch + 719_468;
        let era = if shifted >= 0 {
            shifted
        } else {
            shifted - 146_096
        } / 146_097;
        let day_of_era = (shifted - era * 146_097) as u64;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let year = year_of_era as i64 + era * 400;
        let day_of_year =
            day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_prime = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
        let month = if month_prime < 10 {
            month_prime + 3
        } else {
            month_prime - 9
        };
        let year = year + i64::from(month <= 2);
        (year, month as u32, day as u32)
    }

    pub fn open_folder(path: &Path) {
        if let Some(path) = path.to_str() {
            let _ = Command::new("xdg-open").arg(path).spawn();
        }
    }

    pub fn open_url(url: &str) {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }

    pub fn check_for_update(_current_version: &str) -> Option<(bool, String)> {
        None
    }
}

pub use imp::{
    acp_encode, check_for_update, documents_directory, fill_secure_random, local_timestamp,
    open_folder, open_url, system_language_mode, winrar_directory,
};

#[cfg(test)]
mod tests {
    use super::{acp_encode, extract_tag_name, parse_version};

    #[test]
    fn extracts_tag_name() {
        let json = r#"{"url":"x","tag_name":"v4.4.0","name":"Release"}"#;
        assert_eq!(extract_tag_name(json).as_deref(), Some("v4.4.0"));
    }

    #[test]
    fn parses_versions() {
        assert_eq!(parse_version("v4.3.1"), Some((4, 3, 1)));
        assert_eq!(parse_version("4.10"), Some((4, 10, 0)));
    }

    #[test]
    fn acp_encodes_ascii() {
        assert_eq!(acp_encode("Github").unwrap(), b"Github");
    }
}
