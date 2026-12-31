//! Runner configuration read from the operator's environment variables.
//!
//! The CLI calls `RunnerConfig::from_env` once, before `Worker::new`; no Run
//! input reaches this module. Child commands come only from operator-owned
//! variables, as argument arrays, and a blank `RUNNER_TOKEN` or an
//! out-of-bounds runner id is refused before the first claim. Read
//! `token_handoff.rs` next for the handoff directory chosen here.

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{bail, Context, Result};

use crate::token_handoff::default_environment_token_handoff_dir;
use crate::TrustedCommand;

const ENV_TOKEN_HANDOFF_ENV: &str = "AGENTOPS_ENV_TOKEN_HANDOFF_DIR";

#[derive(Debug, Clone)]
pub struct RunnerConfig {
    pub server_url: String,
    pub runner_token: String,
    pub runner_id: String,
    /// Operator-only break-glass command retained for local compatibility tests.
    pub agent_program: String,
    pub agent_args: Vec<String>,
    pub agent_workdir: Option<PathBuf>,
    pub agent_override: Option<TrustedCommand>,
    pub environment_program: String,
    pub environment_args: Vec<String>,
    pub environment_workdir: Option<PathBuf>,
    pub poll_interval: Duration,
    pub environment_token_handoff_dir: Option<PathBuf>,
}

/// The backend strips RUNNER_TOKEN (phase1_main.py); do the same so a trailing
/// newline from a secrets file cannot make every claim fail with 401.
pub(crate) fn normalize_runner_token(raw: &str) -> Result<String> {
    let token = raw.trim();
    if token.is_empty() {
        bail!("RUNNER_TOKEN must not be empty");
    }
    Ok(token.to_string())
}

/// Same bound as the backend's `ClaimRequest.runner_id` (1..=100 characters).
pub(crate) fn validate_runner_id(runner_id: &str) -> Result<()> {
    if !(1..=100).contains(&runner_id.chars().count()) {
        bail!("AGENTOPS_RUNNER_ID must contain 1 to 100 characters");
    }
    Ok(())
}

impl RunnerConfig {
    pub fn from_env() -> Result<Self> {
        let server_url = std::env::var("AGENTOPS_SERVER_URL")
            .unwrap_or_else(|_| "http://localhost:8000".into())
            .trim_end_matches('/')
            .to_string();
        let runner_token = normalize_runner_token(
            &std::env::var("RUNNER_TOKEN").context("RUNNER_TOKEN must be set")?,
        )?;
        let runner_id = std::env::var("AGENTOPS_RUNNER_ID")
            .unwrap_or_else(|_| format!("local-{}", std::process::id()));
        validate_runner_id(&runner_id)?;
        let agent_program =
            std::env::var("AGENTOPS_AGENT_PROGRAM").unwrap_or_else(|_| "python".into());
        let agent_args = match std::env::var("AGENTOPS_AGENT_ARGS") {
            Ok(raw) => serde_json::from_str::<Vec<String>>(&raw)
                .context("AGENTOPS_AGENT_ARGS must be a JSON string array")?,
            Err(_) => vec!["-m".into(), "app.fixture_agent".into()],
        };
        let agent_workdir = std::env::var_os("AGENTOPS_AGENT_WORKDIR").map(PathBuf::from);
        let agent_override = std::env::var_os("AGENTOPS_AGENT_PROGRAM").map(|_| TrustedCommand {
            program: agent_program.clone(),
            args: agent_args.clone(),
            workdir: agent_workdir.clone(),
        });
        let environment_workdir = std::env::var_os("AGENTOPS_ENVIRONMENT_WORKDIR")
            .map(PathBuf::from)
            .or_else(|| agent_workdir.clone());
        let environment_program =
            std::env::var("AGENTOPS_ENVIRONMENT_PROGRAM").unwrap_or_else(|_| "python".into());
        let environment_args = match std::env::var("AGENTOPS_ENVIRONMENT_ARGS") {
            Ok(raw) => serde_json::from_str::<Vec<String>>(&raw)
                .context("AGENTOPS_ENVIRONMENT_ARGS must be a JSON string array")?,
            Err(_) => vec!["-m".into(), "app.env_server".into()],
        };
        let environment_token_handoff_dir = std::env::var_os(ENV_TOKEN_HANDOFF_ENV)
            .map(PathBuf::from)
            .or_else(default_environment_token_handoff_dir);
        Ok(Self {
            server_url,
            runner_token,
            runner_id,
            agent_program,
            agent_args,
            agent_workdir,
            agent_override,
            environment_program,
            environment_args,
            environment_workdir,
            poll_interval: Duration::from_secs(1),
            environment_token_handoff_dir,
        })
    }
}
