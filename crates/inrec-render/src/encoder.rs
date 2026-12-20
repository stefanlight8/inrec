use std::{
    io::Write,
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
};

use anyhow::Error;

pub struct FfmpegEncoder {
    child: Child,
    stdin: ChildStdin,
}

impl FfmpegEncoder {
    pub fn new(output: impl AsRef<Path>, width: u32, height: u32, fps: u32) -> Result<Self, Error> {
        let mut child = Command::new("ffmpeg")
            .args([
                "-y",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-s",
                &format!("{width}x{height}"),
                "-r",
                &fps.to_string(),
                "-i",
                "-",
                "-c:v",
                "prores_ks",
                "-profile:v",
                "4444",
                "-pix_fmt",
                "yuva444p10le",
                "-alpha_bits",
                "8",
                output.as_ref().to_str().unwrap(),
            ])
            .stdin(Stdio::piped())
            .spawn()?;

        Ok(Self {
            stdin: child.stdin.take().unwrap(),
            child,
        })
    }

    pub fn write_frame(&mut self, pixels: &[u8]) -> Result<(), Error> {
        self.stdin.write_all(pixels)?;
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), Error> {
        self.stdin.flush()?;
        drop(self.stdin);
        self.child.wait()?;
        Ok(())
    }
}
