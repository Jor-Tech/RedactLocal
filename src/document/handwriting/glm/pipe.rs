use super::*;
use std::io::{BufRead, BufReader};
use std::sync::mpsc::{self, Receiver, Sender};

pub(super) struct Runner {
    child: Child,
    #[cfg(windows)]
    _profile: tempfile::TempDir,
    input: std::cell::RefCell<Option<Sender<Vec<u8>>>>,
    output: Receiver<String>,
}

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Runner {
    pub(super) fn start() -> Result<Self> {
        let root = crate::ai::verified_root(Engine::Glm)?;
        let mut cmd = crate::platform::glm();
        cmd.env_clear();
        // llama.cpp looks up Windows profile and temporary directories. Provide
        // an empty profile so a user's llama configuration cannot affect OCR.
        #[cfg(windows)]
        let profile = tempfile::tempdir()?;
        #[cfg(windows)]
        {
            cmd.env(
                "SystemRoot",
                std::env::var_os("SystemRoot").context("SystemRoot")?,
            );
            for name in ["APPDATA", "LOCALAPPDATA", "USERPROFILE", "TEMP", "TMP"] {
                cmd.env(name, profile.path());
            }
        }
        let diagnostics = cfg!(test) && std::env::var_os("REDACTLOCAL_FETCH_TEST_MODELS").is_some();
        let mut child = cmd
            .current_dir(root)
            .args(model_args(Path::new(".")))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if diagnostics {
                Stdio::inherit()
            } else {
                Stdio::null()
            })
            .spawn()?;
        let mut stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let (input, requests) = mpsc::channel::<Vec<u8>>();
        let (responses, output) = mpsc::channel();
        // Keep both blocking pipe operations off the scan thread. A broken or
        // timed-out reader must never return a stale answer for the next field.
        std::thread::spawn(move || {
            for line in stdout.lines().map_while(Result::ok) {
                if responses.send(line).is_err() {
                    break;
                }
                let Ok(mut body) = requests.recv() else {
                    break;
                };
                body.push(b'\n');
                if stdin.write_all(&body).is_err() {
                    break;
                }
            }
        });
        let runner = Self {
            child,
            #[cfg(windows)]
            _profile: profile,
            input: std::cell::RefCell::new(Some(input)),
            output,
        };
        ensure!(
            runner
                .output
                .recv_timeout(Duration::from_secs(60))
                .context("Waiting for GLM startup")?
                == "ready",
            "GLM startup"
        );
        Ok(runner)
    }

    pub(super) fn infer(&self, data: Vec<u8>) -> Result<serde_json::Value> {
        let sender = self.input.take().context("GLM unavailable")?;
        sender
            .send(data)
            .map_err(|_| anyhow::anyhow!("GLM exited"))?;
        let timeout = if cfg!(windows) { 120 } else { 45 };
        let line = self
            .output
            .recv_timeout(Duration::from_secs(timeout))
            .context("Waiting for GLM inference")?;
        self.input.replace(Some(sender));
        Ok(serde_json::from_str(&line)?)
    }
}
