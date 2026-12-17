use std::io::{self, Write};
type Handle = *mut std::ffi::c_void;
#[repr(C)]
#[derive(Default)]
struct BufferInfo {
    size: [i16; 2],
    cursor: [i16; 2],
    attributes: u16,
    window: [i16; 4],
    maximum: [i16; 2],
}
#[link(name = "kernel32")]
extern "system" {
    fn GetStdHandle(id: u32) -> Handle;
    fn GetConsoleMode(h: Handle, mode: *mut u32) -> i32;
    fn SetConsoleMode(h: Handle, mode: u32) -> i32;
    fn GetConsoleScreenBufferInfo(h: Handle, info: *mut BufferInfo) -> i32;
}
extern "C" {
    fn _kbhit() -> i32;
    fn _getwch() -> u16;
}
pub struct Console(Handle, u32);
impl Console {
    pub fn enable() -> Option<Self> {
        unsafe {
            let h = GetStdHandle(-11i32 as u32);
            let mut mode = 0;
            // ENABLE_VIRTUAL_TERMINAL_PROCESSING
            if GetConsoleMode(h, &mut mode) == 0 || SetConsoleMode(h, mode | 4) == 0 {
                None
            } else {
                Some(Self(h, mode))
            }
        }
    }
}
impl Drop for Console {
    fn drop(&mut self) {
        unsafe {
            SetConsoleMode(self.0, self.1);
        }
    }
}
pub struct Screen;
impl Screen {
    pub fn open() -> io::Result<Self> {
        write!(io::stdout(), "\x1b[?1049h\x1b[?25l\x1b[2J")?;
        Ok(Self)
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = write!(io::stdout(), "\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
    }
}
pub fn size() -> (usize, usize) {
    let mut info = BufferInfo::default();
    if unsafe { GetConsoleScreenBufferInfo(GetStdHandle(-11i32 as u32), &mut info) } == 0 {
        return (90, 24);
    }
    let [l, t, r, b] = info.window;
    ((r - l) as usize + 1, (b - t) as usize + 1)
}
pub fn read_keys(buf: &mut [u8]) -> usize {
    unsafe {
        if _kbhit() == 0 {
            return 0;
        }
        let key = _getwch();
        if key == 0 || key == 224 {
            _getwch();
            return 0;
        }
        if matches!(key, 3 | 13 | 27 | 81 | 113 | 1049 | 1081) {
            buf[0] = b'q';
            return 1;
        }
        0
    }
}
