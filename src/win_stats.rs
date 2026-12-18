use super::Stats;
use std::{env, process::Command};

#[repr(C)]
#[derive(Default)]
struct Memory {
    length: u32,
    load: u32,
    total: u64,
    available: u64,
    other: [u64; 5],
}
#[repr(C)]
#[derive(Default)]
struct FileTime {
    low: u32,
    high: u32,
}
impl FileTime {
    fn ticks(&self) -> u64 {
        (self.high as u64) << 32 | self.low as u64
    }
}
#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount64() -> u64;
    fn GlobalMemoryStatusEx(status: *mut Memory) -> i32;
    fn GetSystemTimes(idle: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
    fn GetDiskFreeSpaceExW(
        path: *const u16,
        available: *mut u64,
        total: *mut u64,
        free: *mut u64,
    ) -> i32;
}
fn cpu() -> (u64, u64) {
    let (mut idle, mut kernel, mut user) = (
        FileTime::default(),
        FileTime::default(),
        FileTime::default(),
    );
    unsafe {
        GetSystemTimes(&mut idle, &mut kernel, &mut user);
    }
    (kernel.ticks() + user.ticks(), idle.ticks())
}
impl Stats {
    pub fn new() -> Self {
        let var = |key| env::var(key).unwrap_or_default();
        let sys = env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let output = Command::new(format!(
            r"{sys}\System32\WindowsPowerShell\v1.0\powershell.exe"
        ))
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r#"
            [Console]::OutputEncoding=[Text.Encoding]::UTF8
            $os=Get-CimInstance Win32_OperatingSystem
            "OS=$($os.Caption)"
            "Kernel=$($os.Version)"
            "CPU=$((Get-CimInstance Win32_Processor).Name -join ' + ')"
            "GPU=$((Get-CimInstance Win32_VideoController).Name -join ' + ')"
            "#,
        ])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
        let value = |prefix: &str| {
            output
                .lines()
                .find_map(|s| s.strip_prefix(prefix))
                .unwrap_or("")
                .to_string()
        };
        let mut s = Self {
            detected: crate::detect::system(&value("OS=")),
            title: format!("{}@{}", var("USERNAME"), var("COMPUTERNAME")),
            info: vec![
                (
                    "OS",
                    if value("OS=").is_empty() {
                        "Windows".into()
                    } else {
                        value("OS=")
                    },
                ),
                ("Kernel", value("Kernel=")),
                (
                    "CPU",
                    if value("CPU=").is_empty() {
                        var("PROCESSOR_IDENTIFIER")
                    } else {
                        value("CPU=")
                    },
                ),
                ("GPU", value("GPU=")),
                ("Uptime", String::new()),
            ],
            usage: [(0, 0); 3],
            prev: cpu(),
        };
        s.refresh();
        s.usage[0] = (0, 0);
        s
    }
    pub fn refresh(&mut self) {
        let mut mem = Memory {
            length: std::mem::size_of::<Memory>() as u32,
            ..Default::default()
        };
        let mut total = 0;
        let mut free = 0;
        let root: Vec<u16> = format!(
            "{}\\\0",
            env::var("SystemDrive").unwrap_or_else(|_| "C:".into())
        )
        .encode_utf16()
        .collect();
        unsafe {
            GlobalMemoryStatusEx(&mut mem);
            GetDiskFreeSpaceExW(root.as_ptr(), std::ptr::null_mut(), &mut total, &mut free);
            self.update(
                cpu(),
                GetTickCount64() / 1000,
                (mem.total.saturating_sub(mem.available), mem.total),
                (total.saturating_sub(free), total),
            )
        }
    }
}
