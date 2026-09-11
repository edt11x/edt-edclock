/// Local timezone abbreviation such as `EDT`, `EST`, or `UTC`.
///
/// Chrono's `%Z` only prints an offset (`-04:00`). On Unix we use libc
/// `strftime("%Z")` so DST names match `date +%Z`.
pub fn local_abbrev() -> String {
    match unix_strftime_z() {
        Some(s) if !s.is_empty() => s,
        _ => chrono::Local::now().format("%:z").to_string(),
    }
}

#[cfg(unix)]
fn unix_strftime_z() -> Option<String> {
    use std::ffi::CStr;
    use std::mem::MaybeUninit;

    unsafe {
        let t = libc::time(std::ptr::null_mut());
        if t == -1 {
            return None;
        }
        let mut tm = MaybeUninit::<libc::tm>::zeroed();
        if libc::localtime_r(&t, tm.as_mut_ptr()).is_null() {
            return None;
        }
        let mut buf = [0u8; 64];
        // SAFETY: `tm` was filled by `localtime_r`. `strftime` writes a
        // NUL-terminated string into `buf` when the return value is non-zero.
        let n = libc::strftime(
            buf.as_mut_ptr() as *mut libc::c_char,
            buf.len(),
            b"%Z\0".as_ptr() as *const libc::c_char,
            tm.as_ptr(),
        );
        if n == 0 {
            return None;
        }
        let cstr = CStr::from_ptr(buf.as_ptr() as *const libc::c_char);
        Some(cstr.to_string_lossy().into_owned())
    }
}

#[cfg(not(unix))]
fn unix_strftime_z() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_abbrev_is_short_printable() {
        let s = local_abbrev();
        assert!(!s.is_empty(), "expected a timezone abbreviation or offset");
        assert!(s.len() <= 16, "abbreviation too long: {s:?}");
        assert!(
            s.chars().all(|c| !c.is_control()),
            "abbreviation has control chars: {s:?}"
        );
    }

    #[test]
    fn local_abbrev_matches_date_plus_z() {
        let output = std::process::Command::new("date")
            .arg("+%Z")
            .output();
        let Ok(output) = output else {
            return;
        };
        if !output.status.success() {
            return;
        }
        let expected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if expected.is_empty() {
            return;
        }
        assert_eq!(local_abbrev(), expected);
    }
}
