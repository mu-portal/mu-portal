//! The 1Password backend: the program `op`, run with a service account and nothing else.

use std::ffi::OsString;
use std::io;
use std::process::{Output, Stdio};

use mu_core::{Secret, SecretError, SecretRef};
use process_wrap::tokio::{CommandWrap, KillOnDrop, ProcessSession};
use serde_json::Value;
use tokio::io::AsyncWriteExt as _;

/// The longest part of the stderr of `op` that an error keeps, in characters.
const CAUSE_LIMIT: usize = 200;

/// The variables of the server that `op` gets. Each other variable is cleared.
const KEPT: [&str; 2] = ["HOME", "PATH"];

/// Runs `op`, the 1Password CLI.
pub struct OnePassword {
    program: OsString,
}

impl OnePassword {
    /// Runs `program` for each access.
    #[must_use]
    pub fn new(program: OsString) -> Self {
        Self { program }
    }

    /// Runs `op` with `args`, the token of the service account, and `stdin` or a closed stdin.
    /// `op` starts in a new session with no controlling terminal, and ends when the future drops.
    pub(crate) async fn run(
        &self,
        token: &Secret,
        args: &[&str],
        stdin: Option<&[u8]>,
    ) -> io::Result<Output> {
        let mut command = CommandWrap::with_new(&self.program, |command| {
            command.env_clear();
            for name in KEPT {
                if let Some(value) = std::env::var_os(name) {
                    command.env(name, value);
                }
            }
            command
                .env("OP_SERVICE_ACCOUNT_TOKEN", token.expose())
                .env("OP_BIOMETRIC_UNLOCK_ENABLED", "false")
                .args(args)
                .stdin(if stdin.is_some() {
                    Stdio::piped()
                } else {
                    Stdio::null()
                })
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
        });
        command.wrap(ProcessSession).wrap(KillOnDrop);
        before_fork();
        let mut child = command.spawn()?;
        if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin().take()) {
            match pipe.write_all(bytes).await {
                Ok(()) => {}
                // `op` ended before it read stdin, and its stderr says why.
                Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {}
                Err(error) => return Err(error),
            }
        }
        Box::into_pin(child.wait_with_output()).await
    }

    /// The value of `reference`: stdout of `op read` with one line end taken off.
    ///
    /// # Errors
    ///
    /// A [`SecretError`] that names the reference.
    pub async fn read(&self, reference: &SecretRef, token: &Secret) -> Result<Secret, SecretError> {
        let text = reference.to_string();
        let output = self
            .run(token, &["read", &text], None)
            .await
            .map_err(|error| self.not_run(reference, &error))?;
        if !output.status.success() {
            return Err(failure(reference, &output, &[token]));
        }
        let mut value = String::from_utf8(output.stdout)
            .map_err(|_| SecretError::NotUnicode(reference.clone()))?;
        if value.ends_with('\n') {
            value.pop();
            if value.ends_with('\r') {
                value.pop();
            }
        }
        if value.is_empty() {
            return Err(SecretError::Empty(reference.clone()));
        }
        Ok(Secret::new(value))
    }

    fn not_run(&self, reference: &SecretRef, error: &io::Error) -> SecretError {
        SecretError::Store {
            reference: reference.clone(),
            cause: self.not_run_cause(error),
        }
    }

    fn not_run_cause(&self, error: &io::Error) -> String {
        format!("cannot run {}: {error}", self.program.to_string_lossy())
    }

    /// Runs `op` with `args` and `stdin`, and gives its stdout. The error is the first line of
    /// stderr, with the token and `password` masked.
    async fn call(
        &self,
        token: &Secret,
        args: &[&str],
        stdin: Option<&[u8]>,
        password: Option<&Secret>,
    ) -> Result<Vec<u8>, String> {
        let output = self
            .run(token, args, stdin)
            .await
            .map_err(|error| self.not_run_cause(&error))?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            let mut secrets = vec![token];
            secrets.extend(password);
            Err(cause(&output.stderr, &secrets)
                .unwrap_or_else(|| format!("op ended with {}", output.status)))
        }
    }

    /// Creates an item in `vault` from `template`, which holds `password`, and gives its id.
    ///
    /// # Errors
    ///
    /// The cause, with the password masked.
    pub async fn create(
        &self,
        token: &Secret,
        vault: &str,
        template: &Value,
        password: &Secret,
    ) -> Result<String, String> {
        let stdin = template.to_string();
        let args = ["item", "create", "--vault", vault, "--format", "json", "-"];
        let stdout = self
            .call(token, &args, Some(stdin.as_bytes()), Some(password))
            .await?;
        let item: Value = serde_json::from_slice(&stdout)
            .map_err(|error| format!("op printed no item: {error}"))?;
        item.get("id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| "op printed an item with no id".to_owned())
    }

    /// The item `id` of `vault`, as `op item get --format json` prints it. It can hold a
    /// password, so the caller keeps it in memory only.
    ///
    /// # Errors
    ///
    /// The cause.
    pub async fn item(&self, token: &Secret, vault: &str, id: &str) -> Result<Value, String> {
        let stdout = self
            .call(token, &item_args("get", vault, id), None, None)
            .await?;
        serde_json::from_slice(&stdout).map_err(|error| format!("op printed no item: {error}"))
    }

    /// Writes `item`, which holds `password`, over the item `id` of `vault`.
    ///
    /// # Errors
    ///
    /// The cause, with the password masked.
    pub async fn edit(
        &self,
        token: &Secret,
        vault: &str,
        id: &str,
        item: &Value,
        password: &Secret,
    ) -> Result<(), String> {
        let stdin = item.to_string();
        self.call(
            token,
            &item_args("edit", vault, id),
            Some(stdin.as_bytes()),
            Some(password),
        )
        .await
        .map(drop)
    }

    /// Deletes the item `id` of `vault`.
    ///
    /// # Errors
    ///
    /// The cause.
    pub async fn delete(&self, token: &Secret, vault: &str, id: &str) -> Result<(), String> {
        self.call(token, &item_args("delete", vault, id), None, None)
            .await
            .map(drop)
    }
}

/// Sets libnotify up before `op` forks. `ProcessSession` makes std fork, because `setsid` runs in
/// `pre_exec`. On macOS the fork handler of libnotify kills the child when another thread sets
/// libnotify up during the fork. This call waits for that thread, so no fork comes in the middle
/// of the setup.
#[cfg(target_os = "macos")]
#[expect(
    unsafe_code,
    reason = "libnotify has no Rust binding, and std has no safe way to call it"
)]
fn before_fork() {
    // SAFETY: libSystem, which every macOS process links, exports this function with this
    // signature (`<notify.h>`). It takes any int, and it touches only the state of libnotify.
    unsafe extern "C" {
        safe fn notify_is_valid_token(token: std::ffi::c_int) -> bool;
    }
    notify_is_valid_token(0);
}

#[cfg(not(target_os = "macos"))]
fn before_fork() {}

/// The arguments of `op item <verb>` for the item `id` in `vault`. The id follows `--`, so `op`
/// never reads an id that starts with `-` as a flag.
fn item_args<'a>(verb: &'a str, vault: &'a str, id: &'a str) -> [&'a str; 8] {
    ["item", verb, "--vault", vault, "--format", "json", "--", id]
}

/// The error of a run of `op` that failed: the first line of its stderr, with each of `secrets`
/// masked. The error names `reference` itself, so a `…` takes its place in the line, and the cut
/// keeps more of the cause.
pub(crate) fn failure(reference: &SecretRef, output: &Output, secrets: &[&Secret]) -> SecretError {
    let line = first_line(&output.stderr, secrets).replace(&reference.to_string(), "…");
    SecretError::Store {
        reference: reference.clone(),
        cause: cut(&line).unwrap_or_else(|| format!("op ended with {}", output.status)),
    }
}

/// The first line of `stderr` as [`first_line`] gives it, cut as [`cut`] says.
fn cause(stderr: &[u8], secrets: &[&Secret]) -> Option<String> {
    cut(&first_line(stderr, secrets))
}

/// The first line of `stderr`, with each of `secrets` masked. The mask covers each secret as it is
/// and as JSON writes it, because `op` can quote the template that it got.
fn first_line(stderr: &[u8], secrets: &[&Secret]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let mut line = text.lines().next().unwrap_or_default().trim().to_owned();
    for secret in secrets {
        let quoted = Value::from(secret.expose()).to_string();
        let escaped = Secret::new(quoted[1..quoted.len() - 1].to_owned());
        line = escaped.mask(&secret.mask(&line));
    }
    line
}

/// The first [`CAUSE_LIMIT`] characters of `line`, or none if it is empty.
fn cut(line: &str) -> Option<String> {
    let cut: String = line.chars().take(CAUSE_LIMIT).collect();
    (!cut.is_empty()).then_some(cut)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::Value;
    use tempfile::TempDir;

    use super::*;

    /// A folder with the fake `op`, its state and its records.
    pub(crate) struct FakeOp {
        dir: TempDir,
    }

    impl FakeOp {
        /// A fake `op` that answers from `state`. It is a link to the script, not a copy, because a
        /// file that the test process writes can stay open in a process that another test forks.
        pub(crate) fn new(state: &Value) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/fake_op.py");
            std::os::unix::fs::symlink(script, dir.path().join("op")).unwrap();
            fs::write(dir.path().join("op-state.json"), state.to_string()).unwrap();
            Self { dir }
        }

        pub(crate) fn path(&self) -> &Path {
            self.dir.path()
        }

        pub(crate) fn program(&self) -> PathBuf {
            self.dir.path().join("op")
        }

        /// The pid that a fake `op` in the mode `hang` writes to the FIFO `op.ready` once it holds
        /// `op.lock`. If `call` ends first, no `op` opens the FIFO, so the test fails with the
        /// result of `call`.
        pub(crate) async fn held<T: std::fmt::Debug>(
            &self,
            call: &mut tokio::task::JoinHandle<T>,
        ) -> String {
            let ready = self.path().join("op.ready");
            let mut opened = tokio::task::spawn_blocking({
                let ready = ready.clone();
                move || fs::read_to_string(ready).unwrap()
            });
            tokio::select! {
                pid = &mut opened => pid.unwrap(),
                result = call => {
                    // Opens the FIFO for the reader, so that its thread ends and the runtime can stop.
                    fs::write(&ready, "").unwrap();
                    panic!("op ended before it held its lock: {result:?}");
                }
            }
        }

        /// The record of each run, in order.
        pub(crate) fn runs(&self) -> Vec<Value> {
            fs::read_to_string(self.dir.path().join("op-runs.jsonl"))
                .unwrap_or_default()
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect()
        }
    }

    fn output(stderr: &str) -> Output {
        std::process::Command::new("false")
            .output()
            .map(|mut output| {
                output.stderr = stderr.as_bytes().to_vec();
                output
            })
            .unwrap()
    }

    #[test]
    fn the_stderr_line_is_cut_on_a_character() {
        let reference: SecretRef = "op://MUSH/aria/password".parse().unwrap();
        let long = "é".repeat(201);
        let SecretError::Store { cause, .. } = failure(&reference, &output(&long), &[]) else {
            panic!("a store error");
        };
        assert_eq!(cause, "é".repeat(200));
        let exact = "a".repeat(200);
        let SecretError::Store { cause, .. } = failure(&reference, &output(&exact), &[]) else {
            panic!("a store error");
        };
        assert_eq!(cause, exact);
        let error = failure(&reference, &output(""), &[]);
        assert!(
            error.to_string().contains("op://MUSH/aria/password"),
            "{error}"
        );
    }

    #[test]
    fn a_failure_names_the_reference_one_time_and_keeps_the_cause() {
        let text = format!("op://MUSH/{}/password", "i".repeat(100));
        let reference: SecretRef = text.parse().unwrap();
        let stderr = format!(
            "[ERROR] 2026/01/02 03:04:05 could not read secret '{text}': error initializing \
             client: dial tcp 192.0.2.1:443: connect: network is unreachable"
        );
        let error = failure(&reference, &output(&stderr), &[]).to_string();
        assert_eq!(error.matches(&text).count(), 1, "{error}");
        assert!(
            error.ends_with("connect: network is unreachable"),
            "{error}"
        );
    }

    #[test]
    fn a_failure_that_repeats_the_reference_two_times() {
        let text = "op://MUSH/aria/password";
        let reference: SecretRef = text.parse().unwrap();
        let stderr = format!("could not read '{text}': no item for {text}");
        let error = failure(&reference, &output(&stderr), &[]).to_string();
        assert_eq!(error.matches(text).count(), 1, "{error}");
        assert!(
            error.ends_with("could not read '…': no item for …"),
            "{error}"
        );
    }

    #[tokio::test]
    async fn an_op_that_ends_before_it_reads_stdin() {
        let fake = FakeOp::new(&serde_json::json!({"mode": "fail-early", "stderr": "bad token\n"}));
        let op = OnePassword::new(fake.program().into_os_string());
        let token = Secret::new("tok".to_owned());
        // More than a pipe holds, so the write ends only when `op` has ended.
        let stdin = vec![b'x'; 1 << 20];
        let output = op
            .run(&token, &["item", "create"], Some(&stdin))
            .await
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&output.stderr), "bad token\n");
    }

    #[test]
    fn a_failure_masks_the_password() {
        let reference: SecretRef = "op://MUSH/aria/password".parse().unwrap();
        let password = Secret::new("s3cret-pw".to_owned());
        let error = failure(&reference, &output("bad s3cret-pw\nmore"), &[&password]);
        assert!(!error.to_string().contains("s3cret-pw"), "{error}");
    }

    #[test]
    fn a_failure_masks_the_password_as_json_writes_it() {
        let password = Secret::new("pw\"x\\y".to_owned());
        let line = format!("bad {}", Value::from(password.expose()));
        let cause = cause(line.as_bytes(), &[&password]).unwrap();
        assert!(!cause.contains(r#"pw\"x\\y"#), "{cause}");
    }

    #[test]
    fn a_failure_masks_the_token() {
        let reference: SecretRef = "op://MUSH/aria/password".parse().unwrap();
        let token = Secret::new("ops_tok3n".to_owned());
        let error = failure(&reference, &output("bad ops_tok3n"), &[&token]);
        assert!(!error.to_string().contains("ops_tok3n"), "{error}");
    }

    #[test]
    fn a_failure_masks_a_token_that_overlaps_the_reference() {
        let reference: SecretRef = "op://MUSH/aria/password".parse().unwrap();
        let token = Secret::new("ops_tok3nop".to_owned());
        let stderr = output("bad ops_tok3nop://MUSH/aria/password");
        let error = failure(&reference, &stderr, &[&token]);
        assert!(!error.to_string().contains("ops_tok3n"), "{error}");
    }

    #[test]
    fn an_item_id_follows_the_end_of_the_flags() {
        assert_eq!(
            item_args("get", "MUSH", "-x"),
            [
                "item", "get", "--vault", "MUSH", "--format", "json", "--", "-x"
            ]
        );
    }

    #[tokio::test]
    async fn a_read_takes_off_one_line_end() {
        let fake = FakeOp::new(&serde_json::json!({
            "values": {"op://MUSH/aria/password": "s3cret-pw\n"}
        }));
        let op = OnePassword::new(fake.program().into());
        let reference: SecretRef = "op://MUSH/aria/password".parse().unwrap();
        let token = Secret::new("tok".to_owned());
        assert_eq!(
            op.read(&reference, &token).await.unwrap().expose(),
            "s3cret-pw\n"
        );
    }
}
