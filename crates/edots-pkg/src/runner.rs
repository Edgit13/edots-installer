//! Runs install/remove/update tasks one at a time (pacman holds a lock anyway)
//! and streams log lines and progress back to the UI.

use crate::model::*;
use crate::parse::{parse_progress, strip_ansi};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub type Notify = Arc<dyn Fn() + Send + Sync>;

pub struct Runner {
    jobs: Sender<Task>,
    pub events: Receiver<TaskEvent>,
}

impl Runner {
    pub fn new(demo: bool, notify: Notify) -> Runner {
        let (jobs, job_rx) = channel::<Task>();
        let (ev_tx, events) = channel::<TaskEvent>();
        thread::Builder::new()
            .name("edots-runner".into())
            .spawn(move || {
                while let Ok(task) = job_rx.recv() {
                    let emit = |e: TaskEvent| {
                        let _ = ev_tx.send(e);
                        notify();
                    };
                    emit(TaskEvent::Started(task.id));
                    let res = if demo { run_demo(&task, &emit) } else { run_real(&task, &emit) };
                    emit(TaskEvent::Finished(task.id, res));
                }
            })
            .expect("spawn runner thread");
        Runner { jobs, events }
    }

    pub fn submit(&self, task: Task) {
        let _ = self.jobs.send(task);
    }
}

/// Splits a byte stream at `\n` and `\r`, remembering which one ended the line.
fn pump(mut r: impl Read, tx: Sender<(String, bool)>) {
    let mut buf = [0u8; 4096];
    let mut line: Vec<u8> = Vec::new();
    while let Ok(n) = r.read(&mut buf) {
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            if b == b'\n' || b == b'\r' {
                if !line.is_empty() {
                    let _ = tx.send((String::from_utf8_lossy(&line).into_owned(), b == b'\r'));
                    line.clear();
                }
            } else {
                line.push(b);
            }
        }
    }
    if !line.is_empty() {
        let _ = tx.send((String::from_utf8_lossy(&line).into_owned(), false));
    }
}

fn shape(s: &str) -> String {
    s.chars().filter(|c| !c.is_ascii_digit()).collect()
}

fn run_real(task: &Task, emit: &dyn Fn(TaskEvent)) -> Result<(), String> {
    let (bin, args) = task.command.split_first().ok_or("empty command")?;
    emit(TaskEvent::Log(task.id, format!("$ {}", task.command.join(" "))));
    let mut child = Command::new(bin)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {bin}: {e}"))?;
    let (tx, rx) = channel();
    let mut readers = Vec::new();
    if let Some(o) = child.stdout.take() {
        let tx = tx.clone();
        readers.push(thread::spawn(move || pump(o, tx)));
    }
    if let Some(e) = child.stderr.take() {
        let tx = tx.clone();
        readers.push(thread::spawn(move || pump(e, tx)));
    }
    drop(tx);
    let mut last_transient = String::new();
    for (raw, transient) in rx {
        let line = strip_ansi(&raw);
        if line.trim().is_empty() {
            continue;
        }
        if let Some(p) = parse_progress(&line) {
            emit(TaskEvent::Progress(task.id, p));
        }
        // Progress bars redraw the same line with `\r`: log them only when the text really changes.
        if transient {
            let sh = shape(&line);
            if sh == last_transient {
                continue;
            }
            last_transient = sh;
        }
        emit(TaskEvent::Log(task.id, line));
    }
    for r in readers {
        let _ = r.join();
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        return Ok(());
    }
    Err(match status.code() {
        Some(126) => "Authentication was dismissed or not authorised".into(),
        Some(127) => format!("{bin}: command not found"),
        Some(c) => format!("{bin} exited with code {c}"),
        None => format!("{bin} was terminated by a signal"),
    })
}

fn run_demo(task: &Task, emit: &dyn Fn(TaskEvent)) -> Result<(), String> {
    let id = task.id;
    let name = match &task.target {
        Target::Package(p) => p.id.clone(),
        Target::Everything(s) => s.label().to_lowercase(),
    };
    let steps = [
        "resolving dependencies...",
        "looking for conflicting packages...",
        "downloading",
        "checking package integrity",
        "installing",
        "running post-transaction hooks",
    ];
    emit(TaskEvent::Log(id, format!("$ {}", task.command.join(" "))));
    for (i, st) in steps.iter().enumerate() {
        thread::sleep(Duration::from_millis(380));
        let f = (i + 1) as f32 / steps.len() as f32;
        emit(TaskEvent::Progress(id, f * 0.95));
        if matches!(*st, "downloading" | "installing") {
            emit(TaskEvent::Log(id, format!("({}/{}) {st} {name}...", i + 1, steps.len())));
        } else {
            emit(TaskEvent::Log(id, (*st).to_string()));
        }
        if name.contains("broken") && i == 3 {
            return Err("invalid or corrupted package (demo failure)".into());
        }
    }
    emit(TaskEvent::Progress(id, 1.0));
    Ok(())
}
