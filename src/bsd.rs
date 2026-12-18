use super::Stats;
use std::{
    env,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
fn run(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}
fn sys(key: &str) -> String {
    run("sysctl", &["-n", key])
}
fn number(s: &str) -> u64 {
    s.parse().unwrap_or_default()
}
fn cpu() -> (u64, u64) {
    for key in ["kern.cp_time", "kern.cp_time2"] {
        let v = sys(key);
        let counts: Vec<u64> = v
            .split([' ', ',', '\t'])
            .filter_map(|s| s.parse().ok())
            .collect();
        if counts.len() >= 5 {
            return (counts.iter().sum(), *counts.last().unwrap());
        }
    }
    (0, 0)
}
fn memory() -> (u64, u64) {
    let total = number(&sys("hw.physmem64")).max(number(&sys("hw.physmem")));
    let page = number(&sys("hw.pagesize"));
    let free = sys("vm.stats.vm.v_free_count");
    let available = if !free.is_empty() {
        number(&free) + number(&sys("vm.stats.vm.v_inactive_count"))
    } else {
        let vm = run("vmstat", &["-s"]);
        let Some(n) = vm
            .lines()
            .find(|line| line.contains("pages free") || line.contains("free pages"))
            .and_then(|line| line.split_whitespace().next())
        else {
            return (0, 0);
        };
        number(n)
    };
    if page == 0 {
        return (0, 0);
    }
    (total.saturating_sub(available * page), total)
}
fn disk() -> (u64, u64) {
    let df = run("df", &["-kP", "/"]);
    let mut fields = df.lines().nth(1).unwrap_or("").split_whitespace().skip(1);
    let total = number(fields.next().unwrap_or(""));
    let used = number(fields.next().unwrap_or(""));
    (used * 1024, total * 1024)
}
impl Stats {
    pub fn new() -> Self {
        let var = |key| env::var(key).unwrap_or_default();
        let os = sys("kern.ostype");
        let mut s = Self {
            detected: crate::detect::system(&os),
            title: format!("{}@{}", var("USER"), sys("kern.hostname")),
            info: vec![
                ("OS", os),
                ("Kernel", sys("kern.osrelease")),
                (
                    "Shell",
                    var("SHELL").rsplit('/').next().unwrap_or("").to_owned(),
                ),
                ("Desktop", var("XDG_CURRENT_DESKTOP")),
                ("CPU", sys("hw.model")),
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
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let boot = sys("kern.boottime")
            .split(|c: char| !c.is_ascii_digit())
            .find_map(|s| s.parse::<u64>().ok().filter(|n| *n > 100000000));
        self.update(
            cpu(),
            now.saturating_sub(boot.unwrap_or(now)),
            memory(),
            disk(),
        );
        if boot.is_none() {
            self.info.last_mut().unwrap().1.clear()
        }
    }
}
