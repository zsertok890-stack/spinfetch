use crate::{logos, App, MODES};
use std::{collections::HashSet, env, fs, io, path::PathBuf};

pub const PALETTES: [&str; 5] = ["ice", "sunset", "mint", "violet", "auto"];

pub fn load(app: &mut App, seconds: &mut u64) -> io::Result<()> {
    let Some(base) = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            if cfg!(windows) {
                env::var_os("APPDATA").map(PathBuf::from)
            } else {
                None
            }
        })
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
    else {
        return Ok(());
    };
    let path = base.join("spinfetch/config.toml");
    let contents = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => {
            return Err(io::Error::new(
                e.kind(),
                format!("{} — {e}", path.display()),
            ))
        }
    };
    parse(&contents, app, seconds).map_err(|msg| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} — {msg}", path.display()),
        )
    })?;
    if let Some(image) = &mut app.image_path {
        *image = path.parent().unwrap().join(crate::photo::expand(image));
    }
    Ok(())
}

// Flat TOML subset with numeric, boolean and quoted enum values.
fn parse(contents: &str, app: &mut App, seconds: &mut u64) -> Result<(), String> {
    let mut seen = HashSet::new();
    for (i, raw) in contents.lines().enumerate() {
        let mut quote = None;
        let line = raw
            .split(|ch| {
                if quote == Some(ch) {
                    quote = None
                } else if quote.is_none() && matches!(ch, '"' | '\'') {
                    quote = Some(ch)
                }
                ch == '#' && quote.is_none()
            })
            .next()
            .unwrap_or("")
            .trim();
        if line.is_empty() {
            continue;
        }
        let err = |why: &str| format!("строка {} — {why}", i + 1);
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| err("ожидается ключ = значение"))?;
        let (key, v) = (key.trim(), value.trim());
        if !seen.insert(key) {
            return Err(err(&format!("повтор ключа {key}")));
        }
        let name = v
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .or_else(|| v.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')));
        let choice = |list: &[&str]| {
            list.iter().position(|s| Some(*s) == name).ok_or_else(|| {
                err(&format!(
                    "{key} — выбери значение в кавычках из {}",
                    list.join(", ")
                ))
            })
        };
        match key {
            "time" => {
                *seconds = v
                    .parse()
                    .map_err(|_| err("time должен быть целым числом от 0"))?
            }
            "speed" => {
                app.speed = v
                    .parse::<f32>()
                    .ok()
                    .filter(|x| (0.25..=5.).contains(x))
                    .ok_or_else(|| err("speed должен быть от 0.25 до 5.0"))?
            }
            "typelogo" => app.image_mode = choice(&["model", "img"])? == 1,
            "image" | "path" => {
                app.image_path = Some(PathBuf::from(
                    name.filter(|v| !v.is_empty())
                        .ok_or_else(|| err("укажи путь в кавычках"))?,
                ))
            }
            "model" => {
                app.shape = if matches!(v, "\"auto\"" | "'auto'") {
                    None
                } else {
                    Some(choice(logos::NAMES).map_err(|e| format!("{e}, auto"))?)
                }
            }
            "animation" => app.motion = choice(&MODES)?,
            "theme" => app.theme = choice(&PALETTES)?,
            "color" => {
                app.color = v
                    .parse()
                    .map_err(|_| err("color должен быть true или false"))?
            }
            _ => return Err(err(&format!("неизвестный ключ {key}"))),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_options() {
        let mut app = App::default();
        parse(
            "typelogo='img'\nimage='my #1.jpg' # text\nmodel='auto'",
            &mut app,
            &mut 0,
        )
        .unwrap();
        assert!(app.image_mode);
        assert_eq!(app.image_path, Some(PathBuf::from("my #1.jpg")));
    }
    #[test]
    fn options() {
        let mut app = App::default();
        let mut seconds = 7;
        parse(include_str!("../config.toml"), &mut app, &mut seconds).unwrap();
        assert_eq!(seconds, 0);
        parse(
            "time=12 # sec\nmodel='arch'\nspeed=2\ncolor=false\ntheme='mint'\nanimation='flip'",
            &mut app,
            &mut seconds,
        )
        .unwrap();
        assert_eq!(
            (seconds, app.shape, app.motion, app.theme, app.speed, app.color),
            (12, Some(3), 2, 2, 2., false)
        );
        parse("model='auto'", &mut app, &mut seconds).unwrap();
        assert_eq!(app.shape, None);
        for bad in [
            "time=-1",
            "time=1.5",
            "speed=NaN",
            "time=1\ntime=2",
            "model='abc'",
            "typo=4",
        ] {
            assert!(parse(bad, &mut app, &mut seconds).is_err());
        }
    }
}
