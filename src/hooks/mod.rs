use crate::ime::InputMode;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookKind {
    Keyboard,
    Mouse,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookError {
    kind: HookKind,
    message: &'static str,
}

impl HookError {
    #[cfg(not(target_os = "windows"))]
    fn unsupported(kind: HookKind) -> Self {
        Self {
            kind,
            message: "Windows hooks are only available on Windows",
        }
    }
}

impl fmt::Display for HookError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}: {}", self.kind, self.message)
    }
}

impl std::error::Error for HookError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClickToTypeConfig {
    pub enabled: bool,
    pub mode: InputMode,
    pub require_alt: bool,
    pub movement_threshold_px: u32,
    pub suppress_double_click: bool,
}

impl Default for ClickToTypeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: InputMode::Vietnamese,
            require_alt: true,
            movement_threshold_px: 5,
            suppress_double_click: true,
        }
    }
}

#[cfg(target_os = "windows")]
mod windows_hooks {
    use super::{ClickToTypeConfig, HookError, HookKind};
    use crate::ime::InputMode;
    use std::sync::{Mutex, OnceLock};
    use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::SystemInformation::GetTickCount64;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
        KEYEVENTF_UNICODE, VK_MENU,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, SetWindowsHookExW, UnhookWindowsHookEx, HHOOK, MSLLHOOKSTRUCT,
        WH_KEYBOARD_LL, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP,
    };

    #[derive(Debug, Clone, Copy)]
    struct ClickState {
        config: ClickToTypeConfig,
        down_position: Option<POINT>,
        alt_was_down: bool,
        last_emitted_ms: Option<u64>,
    }

    static CLICK_STATE: OnceLock<Mutex<ClickState>> = OnceLock::new();

    pub struct HookHandle {
        hook: HHOOK,
    }

    impl Drop for HookHandle {
        fn drop(&mut self) {
            unsafe {
                let _ = UnhookWindowsHookEx(self.hook);
            }
        }
    }

    pub fn install_keyboard_hook() -> Result<HookHandle, HookError> {
        let hook = unsafe {
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), HINSTANCE::default(), 0)
        }
        .map_err(|_| HookError {
            kind: HookKind::Keyboard,
            message: "SetWindowsHookExW(WH_KEYBOARD_LL) failed",
        })?;
        Ok(HookHandle { hook })
    }

    pub fn install_mouse_hook(config: ClickToTypeConfig) -> Result<HookHandle, HookError> {
        let state = CLICK_STATE.get_or_init(|| {
            Mutex::new(ClickState {
                config,
                down_position: None,
                alt_was_down: false,
                last_emitted_ms: None,
            })
        });
        *state.lock().map_err(|_| HookError {
            kind: HookKind::Mouse,
            message: "mouse hook state is unavailable",
        })? = ClickState {
            config,
            down_position: None,
            alt_was_down: false,
            last_emitted_ms: None,
        };

        let hook =
            unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), HINSTANCE::default(), 0) }
                .map_err(|_| HookError {
                    kind: HookKind::Mouse,
                    message: "SetWindowsHookExW(WH_MOUSE_LL) failed",
                })?;
        Ok(HookHandle { hook })
    }

    unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        CallNextHookEx(HHOOK::default(), code, wparam, lparam)
    }

    unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 {
            let message = wparam.0 as u32;
            if message == WM_LBUTTONDOWN || message == WM_LBUTTONUP {
                let event = *(lparam.0 as *const MSLLHOOKSTRUCT);
                if let Some(state) = CLICK_STATE.get() {
                    if let Ok(mut state) = state.lock() {
                        if message == WM_LBUTTONDOWN {
                            state.down_position = Some(event.pt);
                            state.alt_was_down = GetAsyncKeyState(VK_MENU.0 as i32) < 0;
                        } else {
                            finish_click(&mut state, event.pt);
                        }
                    }
                }
            }
        }
        CallNextHookEx(HHOOK::default(), code, wparam, lparam)
    }

    fn finish_click(state: &mut ClickState, up_position: POINT) {
        let Some(down_position) = state.down_position.take() else {
            return;
        };
        let config = state.config;
        if !config.enabled
            || (config.require_alt && !state.alt_was_down)
            || distance_exceeds(down_position, up_position, config.movement_threshold_px)
        {
            return;
        }

        let now = unsafe { GetTickCount64() };
        if config.suppress_double_click
            && state
                .last_emitted_ms
                .is_some_and(|last| now.saturating_sub(last) < 500)
        {
            state.last_emitted_ms = Some(now);
            return;
        }

        let character = match config.mode {
            InputMode::Vietnamese => 'ư',
            InputMode::English => 'w',
        };
        if send_unicode(character) {
            state.last_emitted_ms = Some(now);
        }
    }

    fn distance_exceeds(start: POINT, end: POINT, threshold: u32) -> bool {
        let dx = i64::from(start.x) - i64::from(end.x);
        let dy = i64::from(start.y) - i64::from(end.y);
        dx * dx + dy * dy > i64::from(threshold) * i64::from(threshold)
    }

    fn send_unicode(character: char) -> bool {
        let scan = character as u16;
        let inputs = [
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: Default::default(),
                        wScan: scan,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: Default::default(),
                        wScan: scan,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
        ];
        unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) == inputs.len() as u32 }
    }
}

#[cfg(target_os = "windows")]
pub use windows_hooks::{install_keyboard_hook, install_mouse_hook, HookHandle};

#[cfg(not(target_os = "windows"))]
pub fn install_keyboard_hook() -> Result<(), HookError> {
    Err(HookError::unsupported(HookKind::Keyboard))
}

#[cfg(not(target_os = "windows"))]
pub fn install_mouse_hook(_config: ClickToTypeConfig) -> Result<(), HookError> {
    Err(HookError::unsupported(HookKind::Mouse))
}

#[cfg(test)]
mod tests {
    use super::ClickToTypeConfig;

    #[test]
    fn click_to_type_is_opt_in_and_alt_guarded_by_default() {
        let config = ClickToTypeConfig::default();
        assert!(!config.enabled);
        assert!(config.require_alt);
        assert!(config.suppress_double_click);
    }
}
