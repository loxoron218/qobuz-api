//! Credential management: `.env` file I/O, web player extraction.
//!
//! Web player extraction lives in [`web`].

pub mod web;

use std::{
    fs::{read_to_string, write},
    io::Error,
    path::Path,
};

#[cfg(unix)]
use std::{
    fs::{Permissions, set_permissions},
    os::unix::fs::PermissionsExt,
};

use serde::{Deserialize, Serialize};

use crate::errors::{
    CredentialStage::EnvFile,
    QobuzApiError::{self, CredentialsError},
};

/// User authentication credentials for the Qobuz API.
///
/// All fields are optional to accommodate different authentication methods.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Credential {
    /// Qobuz user ID.
    pub user_id: Option<String>,
    /// Authentication token.
    pub user_auth_token: Option<String>,
    /// Email address.
    pub email: Option<String>,
    /// MD5-hashed password.
    pub password: Option<String>,
    /// Application ID.
    pub app_id: Option<String>,
    /// Application secret.
    pub app_secret: Option<String>,
}

/// Reads `QOBUZ_APP_ID` and `QOBUZ_APP_SECRET` from a `.env` file.
///
/// # Arguments
///
/// * `path` - Path to the `.env` file
///
/// # Returns
///
/// `Some((app_id, app_secret))` if both values are found, `None` otherwise.
///
/// # Errors
///
/// Returns `QobuzApiError::CredentialsError` if the file cannot be read or parsed.
pub fn load_app_credentials(path: &Path) -> Result<Option<(String, String)>, QobuzApiError> {
    if !path.exists() {
        return Ok(None);
    }

    let mut app_id = None;
    let mut app_secret = None;

    for (key, value) in parse_env_file(path).map_err(|e| CredentialsError {
        message: format!("Failed to read .env file: {e}"),
        stage: EnvFile,
    })? {
        match key.as_str() {
            "QOBUZ_APP_ID" => app_id = Some(value),
            "QOBUZ_APP_SECRET" => app_secret = Some(value),
            _ => {}
        }
    }

    match (app_id, app_secret) {
        (Some(id), Some(secret)) => Ok(Some((id, secret))),
        _ => Ok(None),
    }
}

/// Writes `QOBUZ_APP_ID` and `QOBUZ_APP_SECRET` to a `.env` file with `0600` permissions.
///
/// # Arguments
///
/// * `path` - Path to the `.env` file
/// * `app_id` - Application ID to store
/// * `app_secret` - Application secret to store
///
/// # Returns
///
/// `Ok(())` on success.
///
/// # Errors
///
/// Returns `QobuzApiError::IoError` if the file cannot be written or permissions set.
pub fn save_app_credentials(
    path: &Path,
    app_id: &str,
    app_secret: &str,
) -> Result<(), QobuzApiError> {
    let existing = if path.exists() {
        read_to_string(path)?
    } else {
        String::new()
    };

    let lines: Vec<&str> = existing.lines().collect();
    let mut updated_lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
    let mut id_written = false;
    let mut secret_written = false;

    for line in &mut updated_lines {
        if line.starts_with("QOBUZ_APP_ID=") || line == "# QOBUZ_APP_ID=" {
            *line = format!("QOBUZ_APP_ID={app_id}");
            id_written = true;
        }
        if line.starts_with("QOBUZ_APP_SECRET=") || line == "# QOBUZ_APP_SECRET=" {
            *line = format!("QOBUZ_APP_SECRET={app_secret}");
            secret_written = true;
        }
    }

    if !id_written {
        updated_lines.push(format!("QOBUZ_APP_ID={app_id}"));
    }
    if !secret_written {
        updated_lines.push(format!("QOBUZ_APP_SECRET={app_secret}"));
    }

    let content = updated_lines.join("\n");
    write(path, content)?;

    set_file_permissions(path)?;

    Ok(())
}

/// Sets file permissions to owner-only read/write (`0600`) on Unix systems.
///
/// # Arguments
///
/// * `path` - Path to the file
///
/// # Returns
///
/// `Ok(())` on success.
///
/// # Errors
///
/// Returns a `QobuzApiError` if file permissions cannot be set.
fn set_file_permissions(path: &Path) -> Result<(), QobuzApiError> {
    #[cfg(unix)]
    {
        set_permissions(path, Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// Parses a single line of a `.env` file into a key-value pair.
///
/// Returns `None` for blank lines and comment lines (starting with `#`).
fn parse_env_line(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }

    let (key, value) = trimmed.split_once('=')?;
    let key = key.trim().to_string();
    let value = value.trim();

    let value = unquote(value).to_string();

    Some((key, value))
}

/// Strips surrounding single or double quotes from a value string.
fn unquote(s: &str) -> &str {
    s.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .or_else(|| {
            let inner = s.strip_prefix('\'')?;
            inner.strip_suffix('\'')
        })
        .unwrap_or(s)
}

/// Parses a `.env` file and returns all key-value pairs.
///
/// Handles comments, blank lines, and optional quoting on values.
///
/// # Arguments
///
/// * `path` - Path to the `.env` file
///
/// # Returns
///
/// An `io::Result` with the parsed key-value pairs.
///
/// # Errors
///
/// Returns an I/O error if the file cannot be read.
pub fn parse_env_file(path: &Path) -> Result<Vec<(String, String)>, Error> {
    let content = read_to_string(path)?;
    Ok(content.lines().filter_map(parse_env_line).collect())
}

#[cfg(test)]
mod tests {
    use std::{
        env::temp_dir,
        fs::{create_dir_all, read_to_string, remove_dir_all, write},
        path::{Path, PathBuf},
        process::id,
        sync::atomic::{AtomicU64, Ordering::Relaxed},
    };

    use crate::{
        credentials::{load_app_credentials, save_app_credentials},
        errors::{
            QobuzApiError::{self, UnexpectedApiResponseError},
            diagnostics::require,
        },
    };

    static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn unique_test_dir(name: &str) -> Result<PathBuf, QobuzApiError> {
        let counter = TEST_DIR_COUNTER.fetch_add(1, Relaxed);
        let dir = temp_dir().join(format!("qobuz-api-credentials-{name}-{}-{counter}", id()));
        create_dir_all(&dir)?;
        Ok(dir)
    }

    fn cleanup_test_dir(dir: &Path) {
        drop(remove_dir_all(dir));
    }

    fn create_temp_env(contents: &str, name: &str) -> Result<(PathBuf, PathBuf), QobuzApiError> {
        let dir = unique_test_dir(name)?;
        let path = dir.join(".env");
        write(&path, contents)?;
        Ok((dir, path))
    }

    #[test]
    fn load_app_credentials_reads_existing_file() -> Result<(), QobuzApiError> {
        let (dir, path) = create_temp_env(
            "QOBUZ_APP_ID=12345\nQOBUZ_APP_SECRET=secret123\n",
            "load-existing",
        )?;
        let Some((id, secret)) = load_app_credentials(&path)? else {
            return Err(UnexpectedApiResponseError {
                message: "expected Some credentials".into(),
                status: None,
            });
        };
        require(
            id == "12345",
            format!("id mismatch: {id:?} != {:?}", "12345"),
        )?;
        require(
            secret == "secret123",
            format!("secret mismatch: {secret:?} != {:?}", "secret123"),
        )?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn load_app_credentials_returns_none_for_missing_fields() -> Result<(), QobuzApiError> {
        let (dir, path) = create_temp_env("QOBUZ_APP_ID=12345\n", "load-missing")?;
        let result = load_app_credentials(&path)?;
        require(
            result.is_none(),
            format!("expected None when fields missing: {result:?}"),
        )?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn load_app_credentials_returns_none_for_nonexistent_file() -> Result<(), QobuzApiError> {
        let result = load_app_credentials(Path::new("/nonexistent/.env"))?;
        require(
            result.is_none(),
            format!("expected None for nonexistent file: {result:?}"),
        )?;
        Ok(())
    }

    #[test]
    fn save_app_credentials_creates_new_file() -> Result<(), QobuzApiError> {
        let dir = unique_test_dir("save-new")?;
        let path = dir.join(".env");

        save_app_credentials(&path, "app123", "secret456")?;

        let content = read_to_string(&path)?;
        require(
            content.contains("QOBUZ_APP_ID=app123"),
            "missing app_id".into(),
        )?;
        require(
            content.contains("QOBUZ_APP_SECRET=secret456"),
            "missing app_secret".into(),
        )?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn save_app_credentials_updates_existing_values() -> Result<(), QobuzApiError> {
        let (dir, path) = create_temp_env(
            "QOBUZ_APP_ID=old\nQOBUZ_APP_SECRET=oldsecret\n",
            "save-update",
        )?;
        save_app_credentials(&path, "new", "newsecret")?;

        let content = read_to_string(&path)?;
        require(
            content.contains("QOBUZ_APP_ID=new"),
            "should contain new id".into(),
        )?;
        require(
            content.contains("QOBUZ_APP_SECRET=newsecret"),
            "should contain new secret".into(),
        )?;
        require(
            !content.contains("old"),
            "should not contain old values".into(),
        )?;
        cleanup_test_dir(&dir);
        Ok(())
    }

    #[test]
    fn save_app_credentials_replaces_commented_placeholders() -> Result<(), QobuzApiError> {
        let (dir, path) = create_temp_env(
            "# QOBUZ_APP_ID=\n# QOBUZ_APP_SECRET=\nQOBUZ_USER_ID=123\n",
            "save-placeholders",
        )?;
        save_app_credentials(&path, "app_id_val", "secret_val")?;

        let content = read_to_string(&path)?;
        require(
            content.contains("QOBUZ_APP_ID=app_id_val"),
            "should contain app_id".into(),
        )?;
        require(
            content.contains("QOBUZ_APP_SECRET=secret_val"),
            "should contain app_secret".into(),
        )?;
        require(
            !content.contains("# QOBUZ_APP_ID="),
            "should not contain commented placeholder".into(),
        )?;
        require(
            !content.contains("# QOBUZ_APP_SECRET="),
            "should not contain commented placeholder".into(),
        )?;
        require(
            content.contains("QOBUZ_USER_ID=123"),
            "should preserve other lines".into(),
        )?;
        cleanup_test_dir(&dir);
        Ok(())
    }
}
