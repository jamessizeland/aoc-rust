use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode},
    execute,
    terminal::{
        Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode,
    },
};
use std::{
    fmt::Display,
    io::{self, Write},
    time::Duration,
};

/// Helper for either displaying or animating an input.
pub struct Frame {
    frame_delay: Option<Duration>,
}

impl Frame {
    /// Set an fps to animate, otherwise `.draw()` will println!("{frame}").
    pub fn new(fps: Option<u64>) -> io::Result<Self> {
        let frame_delay = fps
            .map(|fps| -> io::Result<_> {
                enable_raw_mode()?;
                let mut stdout = io::stdout();
                execute!(stdout, EnterAlternateScreen, Hide, Clear(ClearType::All))?;
                Ok(Duration::from_millis(1000 / fps.max(1)))
            })
            .transpose()?;
        Ok(Self { frame_delay })
    }

    /// Render a single frame and sleep for the frame duration.
    /// Returns `Ok(false)` if the user pressed `q` or `Esc` to abort early.
    pub fn draw(&self, frame: &impl Display) -> io::Result<bool> {
        let Some(frame_delay) = self.frame_delay else {
            println!("{frame}");
            return Ok(true);
        };
        let mut stdout = io::stdout();
        let rendered = frame.to_string().replace('\n', "\r\n");
        execute!(stdout, MoveTo(0, 0))?;
        write!(stdout, "{rendered}")?;
        stdout.flush()?;
        if event::poll(frame_delay)? {
            if let Event::Key(key) = event::read()? {
                if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        if self.frame_delay.is_some() {
            let mut stdout = io::stdout();
            let _ = execute!(stdout, Show, LeaveAlternateScreen);
            let _ = disable_raw_mode();
        }
    }
}
