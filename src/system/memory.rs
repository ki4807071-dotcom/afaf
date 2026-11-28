use std::fmt;

#[derive(Debug)]
pub struct MemoryError {
    message: &'static str,
}

impl fmt::Display for MemoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl std::error::Error for MemoryError {}

#[cfg(target_os = "windows")]
pub fn working_set_bytes() -> Result<usize, MemoryError> {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;

    let mut counters = PROCESS_MEMORY_COUNTERS::default();
    counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let counter_size = counters.cb;
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counter_size) }.map_err(
        |_| MemoryError {
            message: "GetProcessMemoryInfo failed",
        },
    )?;
    Ok(counters.WorkingSetSize)
}

#[cfg(not(target_os = "windows"))]
pub fn working_set_bytes() -> Result<usize, MemoryError> {
    Err(MemoryError {
        message: "process working-set measurement is only available on Windows",
    })
}
