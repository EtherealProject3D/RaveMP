//! Only the MSI creates associations. Update existing, owned icons on the settings worker.
use crate::formats;
use std::{
    io,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::*,
    UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify},
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn read(key: &str) -> io::Result<Option<String>> {
    let mut data = vec![0u16; 32768];
    let mut bytes = (data.len() * 2) as u32;
    // SAFETY: key is terminated, data is writable for the supplied byte count.
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            null(),
            RRF_RT_REG_SZ,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    match code {
        ERROR_SUCCESS => Ok(Some(String::from_utf16_lossy(
            &data[..(bytes as usize / 2).saturating_sub(1)],
        ))),
        ERROR_FILE_NOT_FOUND => Ok(None),
        _ => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

fn write_existing(key: &str, value: &str) -> io::Result<()> {
    let mut handle = null_mut();
    let value = wide(value);
    // SAFETY: only open existing per-user keys. Close the handle on every successful open.
    unsafe {
        let code = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut handle,
        );
        if code != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(code as i32));
        }
        let code = RegSetValueExW(
            handle,
            null(),
            0,
            REG_SZ,
            value.as_ptr().cast(),
            (value.len() * 2) as u32,
        );
        RegCloseKey(handle);
        if code != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(code as i32));
        }
    }
    Ok(())
}

fn command(exe: &str) -> String {
    format!(r#""{exe}" "%1""#)
}

pub fn installed() -> Option<String> {
    if cfg!(any(test, feature = "review")) {
        return None;
    }
    let path = std::env::current_exe().ok()?;
    if path.parent()?.parent()?.join("portable.txt").exists() {
        return None;
    }
    let exe = path.to_str()?;
    let owner = read(r"Software\Classes\Applications\RAVE MP.exe\shell\open\command").ok()??;
    owner
        .eq_ignore_ascii_case(&command(exe))
        .then(|| exe.to_owned())
}

pub fn sync(exe: &str, style: usize) -> io::Result<()> {
    let mut changed = false;
    for (_, ext, id) in formats::resources(style) {
        let class = format!(r"Software\Classes\RaveMP.{ext}");
        if !read(&format!(r"{class}\shell\open\command"))?
            .is_some_and(|c| c.eq_ignore_ascii_case(&command(exe)))
        {
            continue;
        }
        let key = format!(r"{class}\DefaultIcon");
        let value = format!(r#""{exe}",-{id}"#);
        if read(&key)?.is_some_and(|old| old != value) {
            write_existing(&key, &value)?;
            changed = true;
        }
    }
    if changed {
        // SAFETY: association changes carry no item pointers.
        unsafe {
            SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, null(), null());
        }
    }
    Ok(())
}

#[test]
fn all_styles_cover_every_format_with_distinct_icons() {
    let mut ids = std::collections::HashSet::new();
    for style in 0..formats::STYLES.len() {
        let mut extensions = std::collections::HashSet::new();
        for (_, ext, id) in formats::resources(style) {
            assert!(extensions.insert(ext));
            assert!(ids.insert(id));
        }
        assert_eq!(extensions.len(), 28);
    }
    assert!(installed().is_none());
}
