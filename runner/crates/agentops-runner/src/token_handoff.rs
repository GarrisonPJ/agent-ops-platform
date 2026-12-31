//! On-disk handoff of the per-Run Environment capability token.
//!
//! `Worker::supervise_attempt` acquires a lease before launching either child,
//! and the record is removed only after the Control Plane acknowledges terminal
//! completion. One logical Run keeps one token across Attempts, held under an
//! exclusive lock, and an unsafe or malformed file fails closed. Read `lib.rs`
//! (`supervise_attempt`) next.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
use std::os::fd::AsRawFd;
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};

pub(crate) const MAX_CACHED_ENVIRONMENT_TOKENS: usize = 1024;
pub(crate) const ENV_TOKEN_RECORD_SUFFIX: &str = ".token";
pub(crate) const ENV_TOKEN_LOCK_SUFFIX: &str = ".lock";
static TOKEN_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);
#[cfg(test)]
static TEST_HANDOFF_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
pub(crate) struct TokenHandoff {
    pub(crate) directory: PathBuf,
}

pub(crate) struct LockedFile(pub(crate) File);

impl Drop for LockedFile {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            // An inherited descriptor can keep an open-file-description lock
            // alive until a concurrently spawning child reaches exec. Unlock
            // explicitly so closing this process's descriptor releases the
            // lock for every descriptor sharing that description.
            unsafe {
                nix::libc::flock(self.0.as_raw_fd(), nix::libc::LOCK_UN);
            }
        }
    }
}

pub(crate) struct TokenLease {
    _lock_file: LockedFile,
    pub(crate) token: String,
}

impl TokenHandoff {
    pub(crate) fn new(directory: Option<PathBuf>) -> Result<Self> {
        let directory = directory
            .or_else(default_environment_token_handoff_dir)
            .context("Environment token handoff directory is not configured")?;
        ensure_secure_handoff_directory(&directory)?;
        Ok(Self { directory })
    }

    pub(crate) fn acquire(&self, run_id: &str) -> Result<TokenLease> {
        if run_id.is_empty() || run_id.len() > 256 {
            bail!("logical Run identifier is invalid for token handoff");
        }
        ensure_secure_handoff_directory(&self.directory)?;
        let key = run_id_file_key(run_id);
        let record_path = self
            .directory
            .join(format!("{key}{ENV_TOKEN_RECORD_SUFFIX}"));
        let lock_path = self.directory.join(format!("{key}{ENV_TOKEN_LOCK_SUFFIX}"));
        let capacity_path = self.directory.join(".capacity.lock");
        let capacity_lock = open_locked_file(&capacity_path)?;
        let lock_file = open_locked_file(&lock_path)?;
        let token = match read_token_record(&record_path, run_id)? {
            Some(token) => token,
            None => {
                let count = count_token_records(&self.directory)?;
                if count >= MAX_CACHED_ENVIRONMENT_TOKENS {
                    bail!("Environment token handoff capacity is full");
                }
                let token = fresh_environment_token()?;
                write_token_record(&record_path, run_id, &token)?;
                token
            }
        };
        drop(capacity_lock);
        Ok(TokenLease {
            _lock_file: lock_file,
            token,
        })
    }

    /// Remove a logical Run's token record after authoritative Control Plane
    /// terminal-completion acknowledgement. The caller must establish that
    /// acknowledgement; this local API does not contact or infer it. The
    /// capacity and per-run locks are held while the record is inspected and
    /// removed. A missing record is a successful no-op and never creates a
    /// replacement token.
    pub(crate) fn cleanup_after_terminal_ack(&self, run_id: &str) -> Result<bool> {
        if run_id.is_empty() || run_id.len() > 256 {
            bail!("logical Run identifier is invalid for token handoff");
        }
        ensure_secure_handoff_directory(&self.directory)?;
        let key = run_id_file_key(run_id);
        let record_path = self
            .directory
            .join(format!("{key}{ENV_TOKEN_RECORD_SUFFIX}"));
        let lock_path = self.directory.join(format!("{key}{ENV_TOKEN_LOCK_SUFFIX}"));
        let capacity_path = self.directory.join(".capacity.lock");
        let _capacity_lock = open_locked_file(&capacity_path)?;
        let _run_lock = open_locked_file(&lock_path)?;

        if read_token_record(&record_path, run_id)?.is_none() {
            return Ok(false);
        }
        fs::remove_file(&record_path)
            .with_context(|| "failed to remove Environment token handoff record")?;
        Ok(true)
    }
}

#[cfg(test)]
pub(crate) fn unique_test_handoff_directory(label: &str) -> PathBuf {
    loop {
        let counter = TEST_HANDOFF_COUNTER.fetch_add(1, Ordering::Relaxed);
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "{label}-{}-{timestamp}-{counter}",
            std::process::id()
        ));
        match fs::create_dir(&path) {
            Ok(()) => {
                #[cfg(unix)]
                fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
                    .expect("failed to secure test handoff directory");
                return path;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("failed to create test handoff directory: {error}"),
        }
    }
}

pub(crate) fn default_environment_token_handoff_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    Some(base.join("agentops-runner-token-handoff"))
}

fn ensure_secure_handoff_directory(directory: &Path) -> Result<()> {
    if let Ok(metadata) = fs::symlink_metadata(directory) {
        if !metadata.is_dir() {
            bail!("Environment token handoff path is not a directory");
        }
    } else {
        fs::create_dir_all(directory)
            .with_context(|| "failed to create Environment token handoff directory")?;
        #[cfg(unix)]
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700))?;
    }
    let metadata = fs::symlink_metadata(directory)
        .with_context(|| "failed to inspect Environment token handoff directory")?;
    #[cfg(unix)]
    {
        if metadata.uid() != unsafe { nix::libc::geteuid() as u32 }
            || metadata.permissions().mode() & 0o777 != 0o700
        {
            bail!("Environment token handoff directory permissions are unsafe");
        }
    }
    Ok(())
}

pub(crate) fn open_locked_file(path: &Path) -> Result<LockedFile> {
    // Reject path redirection atomically. NONBLOCK prevents a nonregular
    // target from blocking before descriptor metadata can be validated.
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(path)
        .with_context(|| "failed to open Environment token handoff lock")?;
    #[cfg(unix)]
    {
        let metadata = file.metadata()?;
        if !metadata.is_file()
            || metadata.uid() != unsafe { nix::libc::geteuid() as u32 }
            || metadata.permissions().mode() & 0o777 != 0o600
        {
            bail!("Environment token handoff lock permissions are unsafe");
        }
        let result =
            unsafe { nix::libc::flock(file.as_raw_fd(), nix::libc::LOCK_EX | nix::libc::LOCK_NB) };
        if result != 0 {
            bail!("Environment token handoff lock is busy or unavailable");
        }
    }
    Ok(LockedFile(file))
}

pub(crate) fn run_id_file_key(run_id: &str) -> String {
    run_id
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn validate_token_record_metadata(metadata: &fs::Metadata) -> Result<()> {
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        bail!("Environment token handoff record is not a regular file");
    }
    #[cfg(unix)]
    if metadata.uid() != unsafe { nix::libc::geteuid() as u32 }
        || metadata.permissions().mode() & 0o777 != 0o600
    {
        bail!("Environment token handoff record permissions are unsafe");
    }
    Ok(())
}

pub(crate) fn read_token_record(path: &Path, expected_run_id: &str) -> Result<Option<String>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).context("failed to inspect Environment token handoff"),
    };
    validate_token_record_metadata(&metadata)?;

    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    options.custom_flags(nix::libc::O_NOFOLLOW);
    let mut file = options
        .open(path)
        .context("failed to read Environment token handoff")?;
    validate_token_record_metadata(&file.metadata()?)?;
    let mut encoded = String::new();
    file.read_to_string(&mut encoded)
        .context("failed to read Environment token handoff")?;
    let value: Value =
        serde_json::from_str(&encoded).context("malformed Environment token handoff record")?;
    let object = value
        .as_object()
        .filter(|object| object.len() == 3)
        .context("malformed Environment token handoff record")?;
    if object.get("version").and_then(Value::as_u64) != Some(1)
        || object.get("run_id").and_then(Value::as_str) != Some(expected_run_id)
    {
        bail!("Environment token handoff record collision or mismatch");
    }
    let token = object
        .get("token")
        .and_then(Value::as_str)
        .context("malformed Environment token handoff record")?;
    if token.len() != 64
        || !token
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        bail!("malformed Environment token handoff record");
    }
    Ok(Some(token.to_owned()))
}

fn count_token_records(directory: &Path) -> Result<usize> {
    let mut count = 0;
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry
            .file_name()
            .to_string_lossy()
            .ends_with(ENV_TOKEN_RECORD_SUFFIX)
        {
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)?;
            validate_token_record_metadata(&metadata)?;
            count += 1;
        }
    }
    Ok(count)
}

pub(crate) fn write_token_record(path: &Path, run_id: &str, token: &str) -> Result<()> {
    let nonce = TOKEN_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp_path = path.with_extension(format!("token.tmp.{}.{}", std::process::id(), nonce));
    let encoded = serde_json::to_vec(&json!({"version": 1, "run_id": run_id, "token": token}))?;
    let result = (|| -> Result<()> {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&temp_path)?;
        file.write_all(&encoded)?;
        file.sync_all()?;
        #[cfg(unix)]
        if file.metadata()?.permissions().mode() & 0o777 != 0o600 {
            bail!("Environment token handoff record permissions are unsafe");
        }
        drop(file);
        fs::rename(&temp_path, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

fn fresh_environment_token() -> Result<String> {
    let mut bytes = [0_u8; 32];
    getrandom::getrandom(&mut bytes)
        .map_err(|error| anyhow::anyhow!("failed to generate Environment capability: {error}"))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}
