pub struct Stats {
    pub detected: usize,
    pub title: String,
    pub info: Vec<(&'static str, String)>,
    pub usage: [(u64, u64); 3],
    prev: (u64, u64),
}

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "win_stats.rs"]
mod platform;
#[cfg(all(unix, not(target_os = "linux")))]
#[path = "bsd.rs"]
mod platform;
impl Stats {
    fn update(&mut self, now: (u64, u64), t: u64, ram: (u64, u64), disk: (u64, u64)) {
        self.info.last_mut().unwrap().1 = format!(
            "{}d {:02}h {:02}m {:02}s",
            t / 86400,
            t / 3600 % 24,
            t / 60 % 60,
            t % 60
        );
        let dt = now.0.saturating_sub(self.prev.0);
        self.usage = [
            (dt.saturating_sub(now.1.saturating_sub(self.prev.1)), dt),
            ram,
            disk,
        ];
        self.prev = now;
    }
}
