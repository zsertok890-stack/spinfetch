use std::{
    borrow::Cow,
    env,
    fs::File,
    io,
    path::{Path, PathBuf},
    process::Command,
};

pub struct Photo {
    pub width: usize,
    pub height: usize,
    pub pixels: Cow<'static, [u8]>,
}
pub static SEROST: Photo = Photo {
    width: 48,
    height: 50,
    pixels: Cow::Borrowed(include_bytes!("../assets/serost.rgb")),
};

pub fn expand(path: &Path) -> PathBuf {
    if let Ok(rest) = path.strip_prefix("~") {
        if let Some(home) = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
            return PathBuf::from(home).join(rest);
        }
    }
    path.to_owned()
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Не удалось прочитать изображение",
    )
}

impl Photo {
    pub fn load(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        if !file.metadata()?.is_file() {
            return Err(invalid());
        }
        // Pass a file handle, never a user-supplied ImageMagick expression.
        let mut programs = vec!["magick"];
        if cfg!(unix) {
            programs.push("convert")
        }
        if let Some(bin) = option_env!("SPINFETCH_MAGICK") {
            programs.push(bin)
        }
        for program in programs {
            let result = Command::new(program)
                .stdin(file.try_clone()?)
                .args([
                    "-[0]",
                    "-auto-orient",
                    "-resize",
                    "50x50",
                    "-background",
                    "#222222",
                    "-alpha",
                    "remove",
                    "-alpha",
                    "off",
                    "-colorspace",
                    "sRGB",
                    "-depth",
                    "8",
                    "-print",
                    "%w %h\\n",
                    "rgb:-",
                ])
                .output();
            let out = match result {
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                other => other?,
            };
            if !out.status.success() {
                return Err(invalid());
            }
            return Self::decode(&out.stdout);
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Для typelogo = img нужен ImageMagick (magick или convert)",
        ))
    }
    fn decode(data: &[u8]) -> io::Result<Self> {
        let split = data.iter().position(|&b| b == b'\n').ok_or_else(invalid)?;
        let header = std::str::from_utf8(&data[..split]).map_err(|_| invalid())?;
        let (w, h) = header.trim().split_once(' ').ok_or_else(invalid)?;
        let width = w.parse::<usize>().map_err(|_| invalid())?;
        let height = h.parse::<usize>().map_err(|_| invalid())?;
        let pixels = &data[split + 1..];
        if !(1..=50).contains(&width)
            || !(1..=50).contains(&height)
            || pixels.len() != width * height * 3
        {
            return Err(invalid());
        }
        Ok(Self {
            width,
            height,
            pixels: Cow::Owned(pixels.to_vec()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_rgb() {
        let photo = Photo::decode(b"2 1\n\xff\0\0\0\xff\0").unwrap();
        assert_eq!((photo.width, photo.height), (2, 1));
        assert!(Photo::decode(b"2 1\nabc").is_err());
        assert!(Photo::decode(b"0 1\n").is_err());
    }
}
