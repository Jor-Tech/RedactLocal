//! Backwards-compatible Linux source installation with the downloaded server.
use super::*;
use std::process::Command;
pub(super) struct Runner {
    child: Child,
    dir: tempfile::TempDir,
}

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Runner {
    pub(super) fn start() -> Result<Self> {
        let root = crate::ai::verified_root(Engine::Glm)?.canonicalize()?;
        let dir = tempfile::Builder::new()
            .prefix("redact-")
            .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .tempdir_in("/tmp")?;
        ensure!(
            Command::new("tar")
                .arg("xzf")
                .arg(root.join("runtime.tgz"))
                .arg("--strip-components=1")
                .current_dir(dir.path())
                .status()?
                .success(),
            "GLM runtime"
        );
        let socket = dir.path().join("ocr.sock");
        let child = Command::new(dir.path().join("llama-server"))
            .current_dir(dir.path())
            .env_clear()
            .env("LD_LIBRARY_PATH", dir.path())
            .env("HOME", dir.path())
            .args(model_args(&root))
            .arg("--host")
            .arg(socket)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut runner = Self { child, dir };
        for _ in 0..300 {
            ensure!(runner.child.try_wait()?.is_none(), "GLM exited");
            if runner.dir.path().join("ocr.sock").exists()
                && runner.request("/health", None).is_ok()
            {
                return Ok(runner);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        anyhow::bail!("GLM startup timeout")
    }

    pub(super) fn infer(&self, data: Vec<u8>) -> Result<serde_json::Value> {
        self.request("/v1/chat/completions", Some(data))
    }

    fn request(&self, path: &str, data: Option<Vec<u8>>) -> Result<serde_json::Value> {
        let mut cmd = Command::new("curl");
        cmd.env_clear()
            .args(["-q", "-fs", "--noproxy", "*", "--unix-socket"])
            .arg(self.dir.path().join("ocr.sock"))
            .args(["--max-time", if data.is_some() { "45" } else { "1" }])
            .arg(format!("http://localhost{path}"))
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if data.is_some() {
            cmd.args([
                "-H",
                "Content-Type: application/json",
                "--data-binary",
                "@-",
            ])
            .stdin(Stdio::piped());
        }
        let mut curl = cmd.spawn()?;
        if let Some(bytes) = data {
            let result = curl.stdin.take().unwrap().write_all(&bytes);
            if let Err(e) = result {
                let _ = curl.wait();
                return Err(e.into());
            }
        }
        let response = curl.wait_with_output()?;
        ensure!(response.status.success(), "GLM request failed");
        Ok(serde_json::from_slice(&response.stdout)?)
    }
}
