use super::Stats;
use std::{env, ffi::CString, fs, mem::MaybeUninit};
fn read(path: &str) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_owned()
}
fn field(s: &str, key: &str) -> String {
    s.lines()
        .find_map(|l| l.strip_prefix(key))
        .unwrap_or("")
        .trim()
        .trim_matches('"')
        .to_owned()
}
fn gpu() -> String {
    let mut names = vec![];
    for dir in fs::read_dir("/proc/driver/nvidia/gpus")
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = field(
            &read(&dir.path().join("information").to_string_lossy()),
            "Model:",
        );
        if !name.is_empty() {
            names.push(name)
        }
    }
    for i in 0..16 {
        let p = format!("/sys/class/drm/card{i}/device/");
        let vendor = read(&(p.clone() + "vendor"));
        let name = match vendor.as_str() {
            "0x8086" => "Intel",
            "0x1002" => "AMD",
            "0x10de" if names.is_empty() => "NVIDIA",
            _ => continue,
        };
        let model = read(&(p.clone() + "product_name"));
        names.push(if model.is_empty() {
            format!("{name} {}", read(&(p + "device")))
        } else {
            model
        });
    }
    names.join(" + ")
}
fn cpu() -> (u64, u64) {
    let a: Vec<u64> = read("/proc/stat")
        .split_whitespace()
        .skip(1)
        .take(8)
        .filter_map(|s| s.parse().ok())
        .collect();
    (
        a.iter().sum(),
        a.get(3).unwrap_or(&0) + a.get(4).unwrap_or(&0),
    )
}
fn disk() -> (u64, u64) {
    let mut st = MaybeUninit::uninit();
    let path = CString::new("/").unwrap();
    // statvfs initializes the output on success.
    unsafe {
        if libc::statvfs(path.as_ptr(), st.as_mut_ptr()) != 0 {
            return (0, 0);
        }
        let s = st.assume_init();
        (
            (s.f_blocks - s.f_bfree) * s.f_frsize,
            s.f_blocks * s.f_frsize,
        )
    }
}
impl Stats {
    pub fn new() -> Self {
        let var = |key| env::var(key).unwrap_or_default();
        let cpuinfo = read("/proc/cpuinfo");
        let model = field(&cpuinfo, "model name")
            .trim_start_matches([' ', ':'])
            .to_owned();
        let release = os_release(read);
        let mut s = Self {
            detected: crate::detect::linux(&release),
            title: format!("{}@{}", var("USER"), read("/proc/sys/kernel/hostname")),
            info: vec![
                ("OS", field(&release, "PRETTY_NAME=")),
                ("Kernel", read("/proc/sys/kernel/osrelease")),
                (
                    "Shell",
                    var("SHELL").rsplit('/').next().unwrap_or("").to_string(),
                ),
                ("Desktop", var("XDG_CURRENT_DESKTOP")),
                (
                    "CPU",
                    if model.is_empty() {
                        env::consts::ARCH.into()
                    } else {
                        model
                    },
                ),
                ("GPU", gpu()),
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
        let t = read("/proc/uptime")
            .split('.')
            .next()
            .unwrap_or("")
            .parse::<u64>()
            .unwrap_or(0);
        let mem = read("/proc/meminfo");
        let kb = |key| {
            field(&mem, key)
                .split_whitespace()
                .next()
                .unwrap_or("")
                .parse::<u64>()
                .unwrap_or(0)
                * 1024
        };
        let total = kb("MemTotal:");
        self.update(
            cpu(),
            t,
            (total.saturating_sub(kb("MemAvailable:")), total),
            disk(),
        );
    }
}

// A Bedrock stratum can have its own /etc/os-release.
fn os_release(load: impl Fn(&str) -> String) -> String {
    for path in [
        "/bedrock/strata/bedrock/etc/os-release",
        "/etc/os-release",
        "/usr/lib/os-release",
    ] {
        let data = load(path);
        if !data.is_empty() {
            return data;
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bedrock_takes_priority_over_local_stratum() {
        for (bedrock, expected) in [("ID=bedrock", "bedrock"), ("", "gentoo")] {
            let release = os_release(|path| match path {
                "/bedrock/strata/bedrock/etc/os-release" => bedrock.into(),
                "/etc/os-release" => "ID=gentoo".into(),
                _ => unreachable!(),
            });
            assert_eq!(
                crate::logos::NAMES[crate::detect::linux(&release)],
                expected
            );
        }
    }
}
