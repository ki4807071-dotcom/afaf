use std::fmt;

#[derive(Debug)]
pub struct StartupError {
    message: &'static str,
}

impl fmt::Display for StartupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl std::error::Error for StartupError {}

#[cfg(target_os = "windows")]
pub fn set_startup_enabled(enabled: bool) -> Result<(), StartupError> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let value_name: Vec<u16> = "VietKey AI\0".encode_utf16().collect();
    let mut key = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        )
    };
    if status.0 != 0 {
        return Err(StartupError {
            message: "could not open the current-user Run registry key",
        });
    }

    let result = (|| {
        if enabled {
            let executable = std::env::current_exe().map_err(|_| StartupError {
                message: "could not determine the application executable path",
            })?;
            let value: Vec<u16> = format!("\"{}\"\0", executable.display())
                .encode_utf16()
                .collect();
            let bytes = unsafe {
                std::slice::from_raw_parts(
                    value.as_ptr().cast::<u8>(),
                    value.len() * std::mem::size_of::<u16>(),
                )
            };
            let status =
                unsafe { RegSetValueExW(key, PCWSTR(value_name.as_ptr()), 0, REG_SZ, Some(bytes)) };
            if status.0 == 0 {
                Ok(())
            } else {
                Err(StartupError {
                    message: "could not write the startup registry value",
                })
            }
        } else {
            let status = unsafe { RegDeleteValueW(key, PCWSTR(value_name.as_ptr())) };
            if status.0 == 0 {
                Ok(())
            } else {
                Err(StartupError {
                    message: "could not remove the startup registry value",
                })
            }
        }
    })();
    unsafe {
        let _ = RegCloseKey(key);
    }
    result
}

#[cfg(not(target_os = "windows"))]
pub fn set_startup_enabled(_enabled: bool) -> Result<(), StartupError> {
    Err(StartupError {
        message: "Windows startup registration is only available on Windows",
    })
}
