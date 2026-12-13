use std::io;
use std::process::Command;

/// Runs external commands. Real providers use SystemRunner; tests inject fakes.
pub trait CommandRunner: Send + Sync {
    fn output(&self, program: &str, args: &[&str]) -> io::Result<String>;
}

#[derive(Default)]
pub struct SystemRunner;

impl CommandRunner for SystemRunner {
    fn output(&self, program: &str, args: &[&str]) -> io::Result<String> {
        let out = Command::new(program)
            .args(args)
            .env("LC_ALL", "C")
            .env("FLATPAK_FANCY_OUTPUT", "0")
            .output()?;
        if !out.status.success() {
            return Err(io::Error::other(format!("exited with {}", out.status)));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

#[cfg(test)]
pub struct FakeRunner {
    pub stdout: String,
}

#[cfg(test)]
impl CommandRunner for FakeRunner {
    fn output(&self, _program: &str, _args: &[&str]) -> io::Result<String> {
        Ok(self.stdout.clone())
    }
}
