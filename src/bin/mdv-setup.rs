#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("mdv-setup is the Windows installer target (x86_64-pc-windows-msvc).");
}

#[cfg(windows)]
mod win_setup {
    use std::env;
    use std::ffi::c_void;
    use std::fs;
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::ptr::{null, null_mut};
    use std::time::Duration;

    const ASFW_ANY: u32 = 0xFFFFFFFF;
    const MB_YESNO: u32 = 0x00000004;
    const MB_OK: u32 = 0x00000000;
    const MB_ICONINFORMATION: u32 = 0x00000040;
    const MB_ICONQUESTION: u32 = 0x00000020;
    const MB_ICONERROR: u32 = 0x00000010;
    const IDYES: i32 = 6;

    const HWND_BROADCAST: isize = 0xffff;
    const WM_SETTINGCHANGE: u32 = 0x001A;
    const SMTO_ABORTIFHUNG: u32 = 0x0002;

    const HKEY_CURRENT_USER: isize = -2147483647i32 as isize; // 0x80000001
    const KEY_READ: u32 = 0x20019;
    const KEY_SET_VALUE: u32 = 0x0002;
    const KEY_WRITE: u32 = 0x20006;
    const REG_SZ: u32 = 1;
    const REG_EXPAND_SZ: u32 = 2;
    const REG_DWORD: u32 = 4;

    const MOVEFILE_DELAY_UNTIL_REBOOT: u32 = 0x00000004;

    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const CLSCTX_INPROC_SERVER: u32 = 0x1;
    const S_OK: i32 = 0;
    const S_FALSE: i32 = 1;

    const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
    static EMBEDDED_MDV_EXE: &[u8] = include_bytes!(env!("MDV_EXE_PATH"));

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const CLSID_SHELL_LINK: Guid = Guid {
        data1: 0x00021401,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    const IID_ISHELL_LINK_W: Guid = Guid {
        data1: 0x000214F9,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    const IID_IPERSIST_FILE: Guid = Guid {
        data1: 0x0000010B,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    #[repr(C)]
    struct IShellLinkW {
        lp_vtbl: *const IShellLinkWVtbl,
    }

    #[repr(C)]
    struct IShellLinkWVtbl {
        query_interface:
            unsafe extern "system" fn(*mut IShellLinkW, *const Guid, *mut *mut c_void) -> i32,
        add_ref: unsafe extern "system" fn(*mut IShellLinkW) -> u32,
        release: unsafe extern "system" fn(*mut IShellLinkW) -> u32,
        get_path:
            unsafe extern "system" fn(*mut IShellLinkW, *mut u16, i32, *mut c_void, u32) -> i32,
        get_id_list: unsafe extern "system" fn(*mut IShellLinkW, *mut *mut c_void) -> i32,
        set_id_list: unsafe extern "system" fn(*mut IShellLinkW, *const c_void) -> i32,
        get_description: unsafe extern "system" fn(*mut IShellLinkW, *mut u16, i32) -> i32,
        set_description: unsafe extern "system" fn(*mut IShellLinkW, *const u16) -> i32,
        get_working_directory: unsafe extern "system" fn(*mut IShellLinkW, *mut u16, i32) -> i32,
        set_working_directory: unsafe extern "system" fn(*mut IShellLinkW, *const u16) -> i32,
        get_arguments: unsafe extern "system" fn(*mut IShellLinkW, *mut u16, i32) -> i32,
        set_arguments: unsafe extern "system" fn(*mut IShellLinkW, *const u16) -> i32,
        get_hotkey: unsafe extern "system" fn(*mut IShellLinkW, *mut u16) -> i32,
        set_hotkey: unsafe extern "system" fn(*mut IShellLinkW, u16) -> i32,
        get_show_cmd: unsafe extern "system" fn(*mut IShellLinkW, *mut i32) -> i32,
        set_show_cmd: unsafe extern "system" fn(*mut IShellLinkW, i32) -> i32,
        get_icon_location:
            unsafe extern "system" fn(*mut IShellLinkW, *mut u16, i32, *mut i32) -> i32,
        set_icon_location: unsafe extern "system" fn(*mut IShellLinkW, *const u16, i32) -> i32,
        set_relative_path: unsafe extern "system" fn(*mut IShellLinkW, *const u16, u32) -> i32,
        resolve: unsafe extern "system" fn(*mut IShellLinkW, isize, u32) -> i32,
        set_path: unsafe extern "system" fn(*mut IShellLinkW, *const u16) -> i32,
    }

    #[repr(C)]
    struct IPersistFile {
        lp_vtbl: *const IPersistFileVtbl,
    }

    #[repr(C)]
    struct IPersistFileVtbl {
        query_interface:
            unsafe extern "system" fn(*mut IPersistFile, *const Guid, *mut *mut c_void) -> i32,
        add_ref: unsafe extern "system" fn(*mut IPersistFile) -> u32,
        release: unsafe extern "system" fn(*mut IPersistFile) -> u32,
        get_class_id: unsafe extern "system" fn(*mut IPersistFile, *mut Guid) -> i32,
        is_dirty: unsafe extern "system" fn(*mut IPersistFile) -> i32,
        load: unsafe extern "system" fn(*mut IPersistFile, *const u16, u32) -> i32,
        save: unsafe extern "system" fn(*mut IPersistFile, *const u16, i32) -> i32,
        save_completed: unsafe extern "system" fn(*mut IPersistFile, *const u16) -> i32,
        get_cur_file: unsafe extern "system" fn(*mut IPersistFile, *mut *mut u16) -> i32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn AllowSetForegroundWindow(dwProcessId: u32) -> i32;
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, utype: u32) -> i32;
        fn SendMessageTimeoutW(
            hwnd: isize,
            msg: u32,
            wparam: usize,
            lparam: *const u16,
            flags: u32,
            timeout: u32,
            result: *mut usize,
        ) -> isize;
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn RegCreateKeyExW(
            hKey: isize,
            lpSubKey: *const u16,
            Reserved: u32,
            lpClass: *const u16,
            dwOptions: u32,
            samDesired: u32,
            lpSecurityAttributes: *const c_void,
            phkResult: *mut isize,
            lpdwDisposition: *mut u32,
        ) -> i32;
        fn RegOpenKeyExW(
            hKey: isize,
            lpSubKey: *const u16,
            ulOptions: u32,
            samDesired: u32,
            phkResult: *mut isize,
        ) -> i32;
        fn RegQueryValueExW(
            hKey: isize,
            lpValueName: *const u16,
            lpReserved: *mut u32,
            lpType: *mut u32,
            lpData: *mut u8,
            lpcbData: *mut u32,
        ) -> i32;
        fn RegSetValueExW(
            hKey: isize,
            lpValueName: *const u16,
            Reserved: u32,
            dwType: u32,
            lpData: *const u8,
            cbData: u32,
        ) -> i32;
        fn RegDeleteValueW(hKey: isize, lpValueName: *const u16) -> i32;
        fn RegDeleteTreeW(hKey: isize, lpSubKey: *const u16) -> i32;
        fn RegCloseKey(hKey: isize) -> i32;
    }

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(pvReserved: *mut c_void, dwCoInit: u32) -> i32;
        fn CoUninitialize();
        fn CoCreateInstance(
            rclsid: *const Guid,
            pUnkOuter: *mut c_void,
            dwClsContext: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(
            lpExistingFileName: *const u16,
            lpNewFileName: *const u16,
            dwFlags: u32,
        ) -> i32;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn msg_box(title: &str, body: &str, flags: u32) -> i32 {
        let t = to_wide(title);
        let b = to_wide(body);
        unsafe { MessageBoxW(0, b.as_ptr(), t.as_ptr(), flags) }
    }

    fn broadcast_env_change() {
        let env_wide = to_wide("Environment");
        let mut res: usize = 0;
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                env_wide.as_ptr(),
                SMTO_ABORTIFHUNG,
                2500,
                &mut res,
            );
        }
    }

    /// Politely ask any active local mdv daemon instances to shut down via loopback HTTP.
    fn stop_running_mdv() {
        let mut dirs_to_scan = Vec::new();
        if let Some(c) = dirs::cache_dir() {
            dirs_to_scan.push(c.join("mdv").join("daemons"));
        }
        if let Some(cfg) = dirs::config_dir() {
            let p = cfg.join("mdv").join("daemons");
            if !dirs_to_scan.contains(&p) {
                dirs_to_scan.push(p);
            }
        }
        let mut sent_any = false;
        for d in dirs_to_scan {
            let Ok(entries) = fs::read_dir(&d) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                        if let Some(port) = val.get("port").and_then(|v| v.as_u64()) {
                            if let Ok(port_u16) = u16::try_from(port) {
                                if port_u16 > 0 {
                                    let addr = SocketAddr::from(([127, 0, 0, 1], port_u16));
                                    if let Ok(mut s) =
                                        TcpStream::connect_timeout(&addr, Duration::from_millis(140))
                                    {
                                        let _ =
                                            s.set_write_timeout(Some(Duration::from_millis(140)));
                                        let req = format!(
                                            "POST /api/daemon-stop HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                            port_u16
                                        );
                                        let _ = s.write_all(req.as_bytes());
                                        let _ = s.flush();
                                        sent_any = true;
                                    }
                                }
                            }
                        }
                    }
                }
                let _ = fs::remove_file(&path);
            }
        }
        if sent_any {
            std::thread::sleep(Duration::from_millis(220));
        }
    }

    fn reg_set_sz(subkey: &str, value_name: Option<&str>, data: &str, reg_type: u32) -> Result<(), String> {
        let subkey_w = to_wide(subkey);
        let mut hkey: isize = 0;
        let rc = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                null(),
                0,
                KEY_WRITE,
                null(),
                &mut hkey,
                null_mut(),
            )
        };
        if rc != 0 || hkey == 0 {
            return Err(format!("RegCreateKeyExW({}) falló con código {}", subkey, rc));
        }
        let val_w = value_name.map(to_wide);
        let val_ptr = val_w.as_ref().map(|v| v.as_ptr()).unwrap_or(null());
        let data_w = to_wide(data);
        let set_rc = unsafe {
            RegSetValueExW(
                hkey,
                val_ptr,
                0,
                reg_type,
                data_w.as_ptr() as *const u8,
                (data_w.len() * 2) as u32,
            )
        };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        if set_rc != 0 {
            return Err(format!(
                "RegSetValueExW({}\\{:?}) falló con código {}",
                subkey, value_name, set_rc
            ));
        }
        Ok(())
    }

    fn reg_set_dword(subkey: &str, value_name: &str, value: u32) -> Result<(), String> {
        let subkey_w = to_wide(subkey);
        let mut hkey: isize = 0;
        let rc = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                null(),
                0,
                KEY_WRITE,
                null(),
                &mut hkey,
                null_mut(),
            )
        };
        if rc != 0 || hkey == 0 {
            return Err(format!("RegCreateKeyExW({}) falló con código {}", subkey, rc));
        }
        let val_w = to_wide(value_name);
        let bytes = value.to_le_bytes();
        let set_rc = unsafe {
            RegSetValueExW(
                hkey,
                val_w.as_ptr(),
                0,
                REG_DWORD,
                bytes.as_ptr(),
                bytes.len() as u32,
            )
        };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        if set_rc != 0 {
            return Err(format!(
                "RegSetValueExW({}\\{}) falló con código {}",
                subkey, value_name, set_rc
            ));
        }
        Ok(())
    }

    fn reg_read_raw_sz(subkey: &str, value_name: &str) -> Option<String> {
        let subkey_w = to_wide(subkey);
        let mut hkey: isize = 0;
        let rc = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                KEY_READ,
                &mut hkey,
            )
        };
        if rc != 0 || hkey == 0 {
            return None;
        }
        let val_w = to_wide(value_name);
        let mut data_type: u32 = 0;
        let mut byte_len: u32 = 0;
        let q1 = unsafe {
            RegQueryValueExW(
                hkey,
                val_w.as_ptr(),
                null_mut(),
                &mut data_type,
                null_mut(),
                &mut byte_len,
            )
        };
        if q1 != 0 || (data_type != REG_SZ && data_type != REG_EXPAND_SZ) || byte_len == 0 {
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            return None;
        }
        let word_len = ((byte_len as usize) + 1) / 2;
        let mut buf = vec![0u16; word_len];
        let mut actual_bytes = (buf.len() * 2) as u32;
        let q2 = unsafe {
            RegQueryValueExW(
                hkey,
                val_w.as_ptr(),
                null_mut(),
                &mut data_type,
                buf.as_mut_ptr() as *mut u8,
                &mut actual_bytes,
            )
        };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        if q2 != 0 {
            return None;
        }
        let used = (actual_bytes as usize) / 2;
        let slice = &buf[..used.min(buf.len())];
        let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
        Some(String::from_utf16_lossy(&slice[..end]))
    }

    fn reg_delete_tree(subkey: &str) {
        let subkey_w = to_wide(subkey);
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, subkey_w.as_ptr());
        }
    }

    fn reg_delete_value(subkey: &str, value_name: &str) {
        let subkey_w = to_wide(subkey);
        let mut hkey: isize = 0;
        let rc = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut hkey,
            )
        };
        if rc == 0 && hkey != 0 {
            let val_w = to_wide(value_name);
            unsafe {
                let _ = RegDeleteValueW(hkey, val_w.as_ptr());
                let _ = RegCloseKey(hkey);
            }
        }
    }

    fn normalize_dir_entry(s: &str) -> String {
        s.trim().trim_end_matches('\\').to_ascii_lowercase()
    }

    fn add_dir_to_user_path(dir: &Path) -> Result<(), String> {
        let app_dir = dir.to_string_lossy().to_string();
        let target_norm = normalize_dir_entry(&app_dir);
        let raw_path = reg_read_raw_sz("Environment", "Path").unwrap_or_default();
        let already_present = raw_path
            .split(';')
            .filter(|p| !p.trim().is_empty())
            .any(|p| normalize_dir_entry(p) == target_norm);
        if !already_present {
            let new_path = if raw_path.is_empty() {
                app_dir
            } else if raw_path.ends_with(';') {
                format!("{}{}", raw_path, app_dir)
            } else {
                format!("{};{}", raw_path, app_dir)
            };
            reg_set_sz("Environment", Some("Path"), &new_path, REG_EXPAND_SZ)?;
        }
        Ok(())
    }

    fn remove_dir_from_user_path(dir: &Path) {
        let app_dir = dir.to_string_lossy().to_string();
        let target_norm = normalize_dir_entry(&app_dir);
        let Some(raw_path) = reg_read_raw_sz("Environment", "Path") else {
            return;
        };
        let filtered: Vec<&str> = raw_path
            .split(';')
            .filter(|p| !p.trim().is_empty() && normalize_dir_entry(p) != target_norm)
            .collect();
        let joined = filtered.join(";");
        let _ = reg_set_sz("Environment", Some("Path"), &joined, REG_EXPAND_SZ);
    }

    fn start_menu_shortcut_path() -> Option<PathBuf> {
        let appdata = env::var("APPDATA").ok()?;
        Some(
            PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("mdv.lnk"),
        )
    }

    fn create_start_menu_shortcut(exe_path: &Path, work_dir: &Path) -> Result<(), String> {
        let Some(lnk_path) = start_menu_shortcut_path() else {
            return Ok(());
        };
        if let Some(parent) = lnk_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let hr_init = unsafe { CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED) };
        let should_uninit = hr_init == S_OK || hr_init == S_FALSE;

        let result = unsafe {
            let mut sl_ptr: *mut c_void = null_mut();
            let hr = CoCreateInstance(
                &CLSID_SHELL_LINK,
                null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_ISHELL_LINK_W,
                &mut sl_ptr,
            );
            if hr < 0 || sl_ptr.is_null() {
                Err(format!("CoCreateInstance(IShellLinkW) falló: 0x{:08X}", hr as u32))
            } else {
                let sl = sl_ptr as *mut IShellLinkW;
                let exe_w = to_wide(&exe_path.to_string_lossy());
                let work_w = to_wide(&work_dir.to_string_lossy());
                let desc_w = to_wide("mdv — Modern Markdown & WSL Terminal Workspace");

                let _ = ((*(*sl).lp_vtbl).set_path)(sl, exe_w.as_ptr());
                let _ = ((*(*sl).lp_vtbl).set_working_directory)(sl, work_w.as_ptr());
                let _ = ((*(*sl).lp_vtbl).set_icon_location)(sl, exe_w.as_ptr(), 0);
                let _ = ((*(*sl).lp_vtbl).set_description)(sl, desc_w.as_ptr());

                let mut pf_ptr: *mut c_void = null_mut();
                let qi_hr = ((*(*sl).lp_vtbl).query_interface)(sl, &IID_IPERSIST_FILE, &mut pf_ptr);
                let save_res = if qi_hr >= 0 && !pf_ptr.is_null() {
                    let pf = pf_ptr as *mut IPersistFile;
                    let lnk_w = to_wide(&lnk_path.to_string_lossy());
                    let save_hr = ((*(*pf).lp_vtbl).save)(pf, lnk_w.as_ptr(), 1);
                    let _ = ((*(*pf).lp_vtbl).release)(pf);
                    if save_hr >= 0 {
                        Ok(())
                    } else {
                        Err(format!("IPersistFile::Save falló: 0x{:08X}", save_hr as u32))
                    }
                } else {
                    Err(format!(
                        "QueryInterface(IPersistFile) falló: 0x{:08X}",
                        qi_hr as u32
                    ))
                };

                let _ = ((*(*sl).lp_vtbl).release)(sl);
                save_res
            }
        };

        if should_uninit {
            unsafe {
                CoUninitialize();
            }
        }
        result
    }

    fn register_windows_integration(
        dir: &Path,
        exe_path: &Path,
        uninst_path: &Path,
    ) -> Result<(), String> {
        // 1. Add install directory to HKCU\Environment\Path cleanly (preserving unexpanded %VAR%)
        add_dir_to_user_path(dir)?;

        let exe_s = exe_path.to_string_lossy();
        let uninst_s = uninst_path.to_string_lossy();
        let dir_s = dir.to_string_lossy();
        let icon_val = format!("\"{}\",0", exe_s);
        let dir_cmd_val = format!("\"{}\" -- \"%V\"", exe_s);
        let file_cmd_val = format!("\"{}\" -- \"%1\"", exe_s);

        // 2. Explorer Folder Context Menu ("Abrir en mdv")
        for base in [
            r"Software\Classes\Directory\shell\mdv",
            r"Software\Classes\Directory\Background\shell\mdv",
        ] {
            reg_set_sz(base, None, "Abrir en mdv", REG_SZ)?;
            reg_set_sz(base, Some("Icon"), &icon_val, REG_SZ)?;
            reg_set_sz(&format!(r"{}\command", base), None, &dir_cmd_val, REG_SZ)?;
        }

        // 3. .md / .markdown Open With registration
        reg_set_sz(
            r"Software\Classes\mdv.MarkdownFile",
            None,
            "Markdown Document (mdv)",
            REG_SZ,
        )?;
        reg_set_sz(
            r"Software\Classes\mdv.MarkdownFile\DefaultIcon",
            None,
            &icon_val,
            REG_SZ,
        )?;
        reg_set_sz(
            r"Software\Classes\mdv.MarkdownFile\shell\open\command",
            None,
            &file_cmd_val,
            REG_SZ,
        )?;
        for ext in [".md", ".markdown"] {
            reg_set_sz(
                &format!(r"Software\Classes\{}\OpenWithProgids", ext),
                Some("mdv.MarkdownFile"),
                "",
                REG_SZ,
            )?;
        }

        // 4. Start Menu Shortcut (.lnk via native COM IShellLinkW)
        let home = user_home_dir();
        create_start_menu_shortcut(exe_path, &home)?;

        // 5. Windows Installed Apps Uninstall Entry
        let uninst_reg = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\mdv";
        reg_set_sz(
            uninst_reg,
            Some("DisplayName"),
            "mdv (Markdown & WSL Viewer)",
            REG_SZ,
        )?;
        reg_set_sz(uninst_reg, Some("DisplayVersion"), APP_VERSION, REG_SZ)?;
        reg_set_sz(uninst_reg, Some("Publisher"), "Daniel Molina", REG_SZ)?;
        reg_set_sz(
            uninst_reg,
            Some("DisplayIcon"),
            &format!("{},0", exe_s),
            REG_SZ,
        )?;
        reg_set_sz(uninst_reg, Some("InstallLocation"), &dir_s, REG_SZ)?;
        reg_set_sz(
            uninst_reg,
            Some("UninstallString"),
            &format!("\"{}\" --uninstall", uninst_s),
            REG_SZ,
        )?;
        reg_set_sz(
            uninst_reg,
            Some("QuietUninstallString"),
            &format!("\"{}\" --uninstall --silent", uninst_s),
            REG_SZ,
        )?;
        reg_set_dword(uninst_reg, "NoModify", 1)?;
        reg_set_dword(uninst_reg, "NoRepair", 1)?;

        Ok(())
    }

    fn install_dir() -> PathBuf {
        let local = env::var("LOCALAPPDATA").unwrap_or_else(|_| r"C:\Users\Public".to_string());
        PathBuf::from(local).join("Programs").join("mdv")
    }

    fn user_home_dir() -> PathBuf {
        dirs::home_dir()
            .or_else(|| env::var("USERPROFILE").ok().map(PathBuf::from))
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| PathBuf::from(r"C:\"))
    }

    fn launch_installed_app(exe_path: &Path) {
        if !exe_path.is_file() {
            return;
        }
        let home = user_home_dir();
        unsafe {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
        }
        let mut cmd = Command::new(exe_path);
        cmd.arg(&home)
            .current_dir(&home)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(app_dir) = exe_path.parent() {
            let cur_path = env::var("PATH").unwrap_or_default();
            cmd.env("PATH", format!("{};{}", app_dir.display(), cur_path));
        }
        if let Ok(child) = cmd.spawn() {
            unsafe {
                let _ = AllowSetForegroundWindow(child.id());
            }
        }
    }

    pub fn run() {
        let args: Vec<String> = env::args().skip(1).collect();
        let silent = args.iter().any(|a| {
            let u = a.to_ascii_uppercase();
            u == "/S" || u == "/VERYSILENT" || u == "/SILENT" || u == "--SILENT"
        });
        let launch_after = args.iter().any(|a| {
            a.eq_ignore_ascii_case("--launch") || a.eq_ignore_ascii_case("/launch")
        });
        let uninstall = args.iter().any(|a| {
            a.eq_ignore_ascii_case("--uninstall") || a.eq_ignore_ascii_case("/uninstall")
        });

        if uninstall {
            run_uninstall(silent);
        } else {
            run_install(silent, launch_after);
        }
    }

    fn run_install(silent: bool, launch_after: bool) {
        let dir = install_dir();
        if !silent {
            let prompt = format!(
                "¿Deseas instalar mdv v{ver} en Windows?\n\n\
                 Carpeta de destino:\n  {dir}\n\n\
                 Se configurará automáticamente:\n\
                 • Ejecutable nativo mdv.exe (WebView2 + Rust)\n\
                 • Comando 'mdv' añadido a tu PATH de usuario\n\
                 • 'Abrir en mdv' en el menú contextual de carpetas\n\
                 • Acceso directo en el Menú Inicio y Desinstalador",
                ver = APP_VERSION,
                dir = dir.display()
            );
            if msg_box(
                &format!("Instalador de mdv v{}", APP_VERSION),
                &prompt,
                MB_YESNO | MB_ICONQUESTION,
            ) != IDYES
            {
                return;
            }
        }

        if let Err(e) = perform_install(&dir) {
            if !silent {
                msg_box(
                    "Error al instalar mdv",
                    &format!("No se pudo completar la instalación:\n{}", e),
                    MB_OK | MB_ICONERROR,
                );
            }
            std::process::exit(1);
        }

        broadcast_env_change();

        let exe_path = dir.join("mdv.exe");
        if !silent {
            let done_msg = format!(
                "✓ mdv v{ver} se instaló correctamente.\n\n\
                 • Acceso directo creado en el Menú Inicio\n\
                 • 'Abrir en mdv' añadido al clic derecho sobre carpetas\n\
                 • Comando 'mdv' añadido a tu PATH de Windows\n\n\
                 ¿Deseas abrir mdv ahora?",
                ver = APP_VERSION
            );
            if msg_box(
                &format!("Instalación completada — mdv v{}", APP_VERSION),
                &done_msg,
                MB_YESNO | MB_ICONINFORMATION,
            ) == IDYES
            {
                launch_installed_app(&exe_path);
            }
        } else if launch_after {
            launch_installed_app(&exe_path);
        }
    }

    fn perform_install(dir: &Path) -> Result<(), String> {
        if EMBEDDED_MDV_EXE.len() < 1024 || !EMBEDDED_MDV_EXE.starts_with(b"MZ") {
            return Err(
                "Este instalador se compiló sin embeber un ejecutable mdv.exe válido (MDV_EXE_PATH)."
                    .to_string(),
            );
        }

        fs::create_dir_all(dir).map_err(|e| format!("Crear directorio: {}", e))?;
        let exe_path = dir.join("mdv.exe");
        let uninst_path = dir.join("mdv-uninstall.exe");

        // Politely stop any running background daemon of mdv.exe before writing
        stop_running_mdv();

        // Clean up any stale .old update backups
        let _ = fs::remove_file(dir.join("mdv.exe.old"));
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let s = entry.file_name().to_string_lossy().to_string();
                if s.starts_with("mdv.exe.") && s.ends_with(".old") {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }

        // Write mdv.exe, moving any still-open binary aside if Windows still holds an image lock
        let mut last_err = None;
        for attempt in 0..16 {
            match fs::write(&exe_path, EMBEDDED_MDV_EXE) {
                Ok(()) => {
                    last_err = None;
                    break;
                }
                Err(e) => {
                    last_err = Some(e);
                    if exe_path.exists() {
                        let old_slot = dir.join(format!("mdv.exe.{}.old", attempt));
                        let _ = fs::remove_file(&old_slot);
                        if fs::rename(&exe_path, &old_slot).is_ok() {
                            continue;
                        }
                    }
                    if attempt % 4 == 3 {
                        stop_running_mdv();
                    } else {
                        std::thread::sleep(Duration::from_millis(200));
                    }
                }
            }
        }
        if let Some(e) = last_err {
            return Err(format!(
                "Escribir mdv.exe (cierra ventanas activas de mdv e intenta de nuevo): {}",
                e
            ));
        }

        // Copy current setup binary as uninstaller
        if let Ok(self_exe) = env::current_exe() {
            if self_exe != uninst_path {
                let _ = fs::copy(&self_exe, &uninst_path);
            }
        }

        register_windows_integration(dir, &exe_path, &uninst_path)
    }

    fn schedule_delete_on_reboot(path: &Path) {
        let wide = to_wide(&path.to_string_lossy());
        unsafe {
            let _ = MoveFileExW(wide.as_ptr(), null(), MOVEFILE_DELAY_UNTIL_REBOOT);
        }
    }

    fn run_uninstall(silent: bool) {
        let dir = install_dir();
        if !silent {
            if msg_box(
                "Desinstalar mdv",
                "¿Deseas desinstalar mdv de tu cuenta de Windows?",
                MB_YESNO | MB_ICONQUESTION,
            ) != IDYES
            {
                return;
            }
        }

        stop_running_mdv();

        remove_dir_from_user_path(&dir);
        reg_delete_tree(r"Software\Classes\Directory\shell\mdv");
        reg_delete_tree(r"Software\Classes\Directory\Background\shell\mdv");
        reg_delete_tree(r"Software\Classes\mdv.MarkdownFile");
        reg_delete_value(r"Software\Classes\.md\OpenWithProgids", "mdv.MarkdownFile");
        reg_delete_value(
            r"Software\Classes\.markdown\OpenWithProgids",
            "mdv.MarkdownFile",
        );
        reg_delete_tree(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\mdv");

        if let Some(lnk) = start_menu_shortcut_path() {
            let _ = fs::remove_file(lnk);
        }

        broadcast_env_change();

        // Remove installed files; if the uninstaller itself is running from inside `dir`,
        // schedule any locked file + folder for standard Win32 delayed removal.
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if fs::remove_file(&p).is_err() {
                    schedule_delete_on_reboot(&p);
                }
            }
        }
        if fs::remove_dir(&dir).is_err() {
            schedule_delete_on_reboot(&dir);
        }

        if !silent {
            msg_box(
                "Desinstalación completada",
                "mdv fue desinstalado correctamente.",
                MB_OK | MB_ICONINFORMATION,
            );
        }
    }
}

#[cfg(windows)]
fn main() {
    win_setup::run();
}
