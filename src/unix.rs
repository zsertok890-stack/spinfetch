use super::{io, Ordering, Write, STOP};
extern "C" fn stop(_: i32) {
    STOP.store(true, Ordering::Relaxed)
}
pub struct Screen(libc::termios);
impl Screen {
    pub fn open() -> io::Result<Self> {
        // Save the original line discipline before enabling single-key input.
        unsafe {
            let mut mode = std::mem::zeroed();
            if libc::tcgetattr(0, &mut mode) != 0 {
                return Err(io::Error::last_os_error());
            }
            let old = Self(mode);
            for sig in [
                libc::SIGINT,
                libc::SIGTERM,
                libc::SIGHUP,
                libc::SIGQUIT,
                libc::SIGTSTP,
            ] {
                libc::signal(sig, stop as *const () as libc::sighandler_t);
            }
            mode.c_lflag &= !(libc::ICANON | libc::ECHO);
            mode.c_cc[libc::VMIN] = 0;
            mode.c_cc[libc::VTIME] = 0;
            if libc::tcsetattr(0, libc::TCSANOW, &mode) != 0 {
                return Err(io::Error::last_os_error());
            }
            write!(io::stdout(), "\x1b[?1049h\x1b[?25l\x1b[2J")?;
            Ok(old)
        }
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(0, libc::TCSANOW, &self.0);
        }
        let _ = write!(io::stdout(), "\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
    }
}
pub fn size() -> (usize, usize) {
    let mut s: libc::winsize = unsafe { std::mem::zeroed() };
    if unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut s) } == 0 && s.ws_col > 0 && s.ws_row > 0 {
        (s.ws_col as usize, s.ws_row as usize)
    } else {
        (90, 24)
    }
}

pub fn read_keys(buf: &mut [u8]) -> usize {
    unsafe { libc::read(0, buf.as_mut_ptr().cast(), buf.len()).max(0) as usize }
}
