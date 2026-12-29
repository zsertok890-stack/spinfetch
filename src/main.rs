mod config;
mod detect;
mod logos;
mod photo;
mod render;
mod stats;
use render::{rgb, THEMES};
use stats::Stats;
use std::{
    env,
    io::{self, IsTerminal, Write},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use unicode_width::UnicodeWidthChar;
static STOP: AtomicBool = AtomicBool::new(false);
#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix::{read_keys, size, Screen};
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::{read_keys, size, Screen};
fn fit(s: &str, n: usize) -> String {
    let mut left = n;
    s.chars()
        .filter(|c| !c.is_control())
        .take_while(|c| {
            let w = c.width().unwrap_or(0);
            if w > left {
                return false;
            }
            left -= w;
            true
        })
        .collect()
}
const MODES: [&str; 4] = ["orbit", "spin", "flip", "swing"];
struct App {
    motion: usize,
    shape: Option<usize>,
    image_mode: bool,
    image_path: Option<std::path::PathBuf>,
    photo: Option<photo::Photo>,
    theme: usize,
    color: bool,
    angle: f32,
    speed: f32,
}
impl App {
    fn lines(&self, s: &Stats, w: usize, h: usize, live: bool) -> Vec<String> {
        let shape = self.shape.unwrap_or(s.detected);
        let pal = if self.theme == THEMES.len() {
            logos::palette(shape)
        } else {
            THEMES[self.theme]
        };
        let paint = |i: usize, t: &str| {
            if self.color {
                format!("\x1b[38;2;{}m{t}\x1b[0m", rgb(pal[i]))
            } else {
                t.into()
            }
        };
        let side = w >= 60;
        let height = if side {
            ((w - 38) / 2)
                .min(h.saturating_sub(usize::from(live)))
                .min(24)
        } else {
            (w / 2).min(h.saturating_sub(13)).min(14)
        };
        let height = if height < 5 { 0 } else { height };
        let width = if side { w - 2 * height - 2 } else { w };
        let mut data = vec![
            paint(2, &fit(&s.title, width)),
            paint(1, &"─".repeat(width.min(30))),
        ];
        for (k, v) in &s.info {
            if !v.is_empty() {
                data.push(format!(
                    "{}{}",
                    paint(1, &fit(&format!("{k:<9}"), width)),
                    fit(v, width.saturating_sub(9))
                ));
            }
        }
        data.push(String::new());
        for (i, (used, total)) in s.usage.iter().copied().enumerate() {
            if total == 0 {
                continue;
            }
            let label = ["Load", "RAM", if cfg!(windows) { "Disk" } else { "Disk /" }][i];
            let p = used.min(total) as f64 / total as f64;
            let extra = if i > 0 && width >= 34 {
                format!(
                    "  {:.1}/{:.1} GiB",
                    used as f64 / 1073741824.,
                    total as f64 / 1073741824.
                )
            } else {
                String::new()
            };
            let n = width.saturating_sub(14 + extra.len()).min(15);
            let used = (p * n as f64).round() as usize;
            let bar = if n > 0 {
                format!(
                    "{}{} ",
                    paint(2, &"━".repeat(used)),
                    paint(0, &"─".repeat(n - used))
                )
            } else {
                String::new()
            };
            data.push(format!(
                "{}{}{}",
                paint(1, &fit(&format!("{label:<9}"), width)),
                bar,
                fit(
                    &format!("{:3.0}%{extra}", 100. * p),
                    width.saturating_sub(9 + n + usize::from(n > 0))
                )
            ));
        }
        let mut logo = render::draw(
            height,
            self.angle,
            self.motion,
            shape,
            pal,
            self.color,
            self.photo.as_ref(),
        );
        let mut rows = vec![];
        if side {
            let count = height.max(data.len());
            let off = (count - height) / 2;
            let top = (count - data.len()) / 2;
            for i in 0..count {
                let a = i
                    .checked_sub(off)
                    .and_then(|j| logo.get(j))
                    .cloned()
                    .unwrap_or_else(|| " ".repeat(height * 2));
                let b = i
                    .checked_sub(top)
                    .and_then(|j| data.get(j))
                    .map(String::as_str)
                    .unwrap_or("");
                rows.push(format!("{a}  {b}"));
            }
        } else {
            for row in &mut logo {
                *row = format!("{}{row}", " ".repeat(w / 2 - height))
            }
            rows.extend(logo);
            rows.extend(data);
        }
        if live {
            rows.truncate(h);
        }
        rows
    }
    fn run(&mut self, s: &mut Stats, seconds: u64) -> io::Result<()> {
        let _screen = Screen::open()?;
        let start = Instant::now();
        let mut last = start;
        let mut refresh = start;
        let mut pending = Vec::new();
        let mut prev_size = (0, 0);
        while !STOP.load(Ordering::Relaxed) && (seconds == 0 || start.elapsed().as_secs() < seconds)
        {
            let now = Instant::now();
            self.angle += now.duration_since(last).as_secs_f32() * self.speed;
            last = now;
            if refresh.elapsed() >= Duration::from_secs(1) {
                s.refresh();
                refresh = now
            }
            let (w, h) = size();
            let rows = self.lines(s, w.saturating_sub(1), h, true);
            let mut frame = String::from("\x1b[H");
            if prev_size != (w, h) {
                frame.push_str("\x1b[2J");
                prev_size = (w, h)
            }
            let top = (h - rows.len()) / 2;
            for (i, row) in rows.iter().enumerate() {
                frame.push_str(&format!("\x1b[{};1H{row}\x1b[K", top + i + 1))
            }
            frame.push_str("\x1b[J");
            io::stdout().write_all(frame.as_bytes())?;
            io::stdout().flush()?;
            let mut buf = [0u8; 32];
            let count = read_keys(&mut buf);
            pending.extend_from_slice(&buf[..count]);
            let mut consumed = 0;
            while consumed < pending.len() {
                let slice = &pending[consumed..];
                if slice.len() == 1 && matches!(slice[0], 0xd0 | 0xd1) {
                    break;
                }
                let n = if matches!(slice[0], 0xd0 | 0xd1) {
                    2
                } else {
                    1
                };
                let k = std::str::from_utf8(&slice[..n])
                    .ok()
                    .and_then(|s| s.chars().next())
                    .unwrap_or_default();
                consumed += n;
                match k.to_lowercase().next().unwrap() {
                    'q' | 'й' | '\x1b' | '\n' => return Ok(()),
                    _ => (),
                }
            }
            pending.drain(..consumed);
            std::thread::sleep(Duration::from_millis(40).saturating_sub(now.elapsed()));
        }
        Ok(())
    }
}
impl Default for App {
    fn default() -> Self {
        Self {
            motion: 0,
            shape: None,
            image_mode: false,
            image_path: None,
            photo: None,
            theme: THEMES.len(),
            color: env::var_os("NO_COLOR").is_none(),
            angle: 0.,
            speed: 1.,
        }
    }
}
fn main() -> io::Result<()> {
    let tty = io::stdout().is_terminal() && env::var("TERM").as_deref() != Ok("dumb");
    let mut app = App::default();
    let mut seconds = 0;
    if !env::args()
        .skip(1)
        .any(|s| matches!(s.as_str(), "--help" | "-h" | "--list-models"))
    {
        config::load(&mut app, &mut seconds)?;
    }
    app.color &= tty;
    let mut show_model = false;
    let mut live = tty && io::stdin().is_terminal();
    let mut args = env::args().skip(1);
    let invalid = || -> ! {
        eprintln!("Некорректный аргумент. Справка — spinfetch --help");
        std::process::exit(2)
    };
    while let Some(a) = args.next() {
        let mut value = || args.next().unwrap_or_else(|| invalid());
        match a.as_str() {
            "--show-model" => show_model = true,
            "--static" => live = false,
            "--color" => app.color = true,
            "--no-color" => app.color = false,
            "--live" => seconds = 0,
            "--seconds" => seconds = value().parse().unwrap_or_else(|_| invalid()),
            "--animation" => {
                let v = value();
                app.motion = MODES
                    .iter()
                    .position(|t| *t == v)
                    .unwrap_or_else(|| invalid())
            }
            "--typelogo" => {
                app.image_mode = match value().as_str() {
                    "img" => true,
                    "model" => false,
                    _ => invalid(),
                }
            }
            "--image" | "--img" => {
                app.image_path = Some(photo::expand(std::path::Path::new(&value())));
                app.image_mode = true;
            }
            "--model" => {
                app.image_mode = false;
                let v = value();
                app.shape = if v == "auto" {
                    None
                } else {
                    Some(
                        logos::NAMES
                            .iter()
                            .position(|t| *t == v)
                            .unwrap_or_else(|| invalid()),
                    )
                }
            }
            "--theme" => {
                let v = value();
                app.theme = config::PALETTES
                    .iter()
                    .position(|t| *t == v)
                    .unwrap_or_else(|| invalid())
            }
            "--list-models" => {
                println!("{}", logos::NAMES.join("\n"));
                return Ok(());
            }
            "-h" | "--help" => {
                println!(
                    "spinfetch — системная сводка Linux, BSD и Windows с 3D-анимацией
  --live           до нажатия q, Esc или Enter
  --seconds N      время в секундах (по умолчанию 0 — без ограничения)
  --static         один кадр
  --animation NAME orbit, spin, flip, swing
  --model NAME     auto (по системе) или имя модели, например gentoo
  --typelogo TYPE  model или img
  --image PATH     загрузить картинку и включить img
  --list-models    показать все модели
  --show-model     вывести имя выбранной модели
  --theme NAME     auto, ice, sunset, mint, violet
  --color          включить True Color даже при NO_COLOR
  --no-color       без цвета
Конфиг Linux и BSD — ~/.config/spinfetch/config.toml
Конфиг Windows — %APPDATA%\\spinfetch\\config.toml
Аргументы имеют приоритет. Для выхода нажми Q, Й, Esc или Enter."
                );
                return Ok(());
            }
            _ => invalid(),
        }
    }
    if app.image_mode {
        let path = app.image_path.as_ref().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Укажи путь через --image или image в конфиге",
            )
        })?;
        app.photo = Some(
            photo::Photo::load(path)
                .map_err(|e| io::Error::new(e.kind(), format!("{} — {e}", path.display())))?,
        );
        app.shape = Some(logos::SEROST);
        if show_model {
            println!("img");
            return Ok(());
        }
    }
    let mut s = Stats::new();
    if show_model {
        println!("{}", logos::NAMES[app.shape.unwrap_or(s.detected)]);
        return Ok(());
    }
    #[cfg(windows)]
    let _console = if tty {
        let console = windows::Console::enable();
        if console.is_none() {
            live = false;
            app.color = false;
        }
        console
    } else {
        None
    };
    if live {
        app.run(&mut s, seconds)?
    }
    let (w, h) = size();
    let out = app.lines(&s, w, h, false).join("\n");
    writeln!(io::stdout(), "{out}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr;
    #[test]
    fn safe_output() {
        assert_eq!(fit("a\x1b界b", 3), "a界");
    }
    #[test]
    fn models_rotate() {
        let mut frames = std::collections::HashSet::new();
        for model in 0..logos::NAMES.len() {
            let frame = |angle| render::draw(16, angle, 0, model, THEMES[0], false, None);
            let first = frame(0.);
            assert!(
                first.iter().any(|row| !row.trim().is_empty()),
                "{}",
                logos::NAMES[model]
            );
            assert!(frames.insert(first.clone()), "{}", logos::NAMES[model]);
            assert_ne!(first, frame(1.));
            assert!(first.iter().all(|l| l.width() == 32 && !l.contains('\x1b')));
        }
    }
    #[test]
    fn layouts_fit() {
        let mut s = Stats::new();
        s.usage = [(55, 100); 3];
        let app = App {
            color: false,
            ..App::default()
        };
        for w in [0, 1, 8, 13, 14, 15, 34, 40, 59, 60, 80, 120] {
            for h in [1, 12, 24, 40] {
                let lines = app.lines(&s, w, h, true);
                assert!(lines.len() <= h);
                for line in lines {
                    assert!(line.width() <= w, "{w} {line}")
                }
            }
        }
    }
}
