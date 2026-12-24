//! Own the provider process tree for the lifetime of a single connection.
use std::io;
use std::process::{Child, Command, Stdio};

pub struct Process {
    pub child: Child,
    #[cfg(windows)]
    job: std::os::windows::io::OwnedHandle,
}

impl Process {
    pub fn start(command: &mut Command) -> io::Result<Self> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        #[cfg(windows)]
        let job = match windows::bind(&child) {
            Ok(handle) => handle,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        Ok(Self {
            child,
            #[cfg(windows)]
            job,
        })
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        self.child.stdin.take();
        #[cfg(windows)]
        windows::terminate(&self.job);
        #[cfg(unix)]
        {
            unsafe extern "C" {
                fn kill(pid: i32, sig: i32) -> i32;
            }
            // The child has not been reaped, so its dedicated group ID is reserved.
            unsafe {
                kill(-(self.child.id() as i32), 9);
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(windows)]
mod windows {
    use std::{
        io,
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle},
        process::Child,
    };
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(attributes: RawHandle, name: *const u16) -> RawHandle;
        fn AssignProcessToJobObject(job: RawHandle, process: RawHandle) -> i32;
        fn TerminateJobObject(job: RawHandle, code: u32) -> i32;
    }
    pub fn bind(child: &Child) -> io::Result<OwnedHandle> {
        // Anonymous job with a single owning handle. No inherited handles.
        unsafe {
            let raw = CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
            if raw.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = OwnedHandle::from_raw_handle(raw);
            if AssignProcessToJobObject(raw, child.as_raw_handle()) == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(job)
        }
    }
    pub fn terminate(job: &OwnedHandle) {
        // Only the job created by bind is targeted.
        if unsafe { TerminateJobObject(job.as_raw_handle(), 1) } == 0 {
            eprintln!("Provider process tree cleanup could not be confirmed.");
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    #[test]
    fn dropping_provider_closes_descendant_pipe() {
        let mut command = Command::new("python.exe");
        command.args(["-I", "-c", r#"import sys, subprocess
input()
subprocess.run([sys.executable, "-I", "-c", "import time;print('descendant-ready',flush=True);time.sleep(30)"])"#]);
        let mut p = Process::start(&mut command).unwrap();
        let output = p.child.stdout.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if line.trim() == "descendant-ready" {
                    tx.send(true).unwrap();
                }
            }
            let _ = tx.send(false);
        });
        writeln!(p.child.stdin.as_mut().unwrap(), "start").unwrap();
        let wait = std::time::Duration::from_secs(8);
        assert!(rx.recv_timeout(wait).unwrap());
        drop(p);
        assert!(!rx.recv_timeout(wait).unwrap());
    }
}
