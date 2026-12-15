//! Tests for `credentials`.

use std::{
    env::temp_dir,
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    path::{Path, PathBuf},
    process::id,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

use crate::{
    credentials::{load_app_credentials, save_app_credentials},
    errors::QobuzApiError::{self, UnexpectedApiResponseError},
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

fn load_required_credentials(path: &Path) -> Result<(String, String), QobuzApiError> {
    let Some(credentials) = load_app_credentials(path)? else {
        return Err(UnexpectedApiResponseError {
            message: "expected Some credentials".into(),
            status: None,
        });
    };
    Ok(credentials)
}

fn save_and_read_credentials(path: &Path, app_id: &str, app_secret: &str) -> Option<String> {
    let res_1 = save_app_credentials(path, app_id, app_secret);
    assert!(
        res_1.is_ok(),
        "save_app_credentials must succeed: {res_1:?}"
    );
    let res_2 = read_to_string(path);
    assert!(res_2.is_ok(), "read_to_string must succeed: {res_2:?}");
    let Ok(content) = res_2 else {
        return None;
    };
    Some(content)
}

fn exercise_load_app_credentials_reads_existing_file() -> Option<()> {
    let res_1 = create_temp_env(
        "QOBUZ_APP_ID=12345\nQOBUZ_APP_SECRET=secret123\n",
        "load-existing",
    );
    assert!(res_1.is_ok(), "create_temp_env must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let res_2 = load_required_credentials(&path);
    assert!(
        res_2.is_ok(),
        "load_required_credentials must succeed: {res_2:?}"
    );
    let Ok((id, secret)) = res_2 else {
        return None;
    };
    assert!(
        id == "12345",
        "{}",
        format!("id mismatch: {id:?} != {:?}", "12345")
    );
    assert!(
        secret == "secret123",
        "{}",
        format!("secret mismatch: {secret:?} != {:?}", "secret123")
    );
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_load_app_credentials_returns_none_for_missing_fields() -> Option<()> {
    let res_1 = create_temp_env("QOBUZ_APP_ID=12345\n", "load-missing");
    assert!(res_1.is_ok(), "create_temp_env must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let res_2 = load_app_credentials(&path);
    assert!(
        res_2.is_ok(),
        "load_app_credentials must succeed: {res_2:?}"
    );
    let Ok(result) = res_2 else {
        return None;
    };
    assert!(
        result.is_none(),
        "{}",
        format!("expected None when fields missing: {result:?}")
    );
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_load_app_credentials_returns_none_for_nonexistent_file() -> Option<()> {
    let res_1 = load_app_credentials(Path::new("/nonexistent/.env"));
    assert!(
        res_1.is_ok(),
        "load_app_credentials must succeed: {res_1:?}"
    );
    let Ok(result) = res_1 else {
        return None;
    };
    assert!(
        result.is_none(),
        "{}",
        format!("expected None for nonexistent file: {result:?}")
    );
    Some(())
}

fn exercise_save_app_credentials_creates_new_file() -> Option<()> {
    let res_1 = unique_test_dir("save-new");
    assert!(res_1.is_ok(), "unique_test_dir must succeed: {res_1:?}");
    let Ok(dir) = res_1 else {
        return None;
    };
    let path = dir.join(".env");

    let content = save_and_read_credentials(&path, "app123", "secret456")?;
    assert!(
        content.contains("QOBUZ_APP_ID=app123"),
        "{}",
        "missing app_id"
    );
    assert!(
        content.contains("QOBUZ_APP_SECRET=secret456"),
        "{}",
        "missing app_secret"
    );
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_save_app_credentials_updates_existing_values() -> Option<()> {
    let res_1 = create_temp_env(
        "QOBUZ_APP_ID=old\nQOBUZ_APP_SECRET=oldsecret\n",
        "save-update",
    );
    assert!(res_1.is_ok(), "create_temp_env must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let content = save_and_read_credentials(&path, "new", "newsecret")?;
    assert!(
        content.contains("QOBUZ_APP_ID=new"),
        "{}",
        "should contain new id"
    );
    assert!(
        content.contains("QOBUZ_APP_SECRET=newsecret"),
        "{}",
        "should contain new secret"
    );
    assert!(
        !content.contains("old"),
        "{}",
        "should not contain old values"
    );
    cleanup_test_dir(&dir);
    Some(())
}

fn exercise_save_app_credentials_replaces_commented_placeholders() -> Option<()> {
    let res_1 = create_temp_env(
        "# QOBUZ_APP_ID=\n# QOBUZ_APP_SECRET=\nQOBUZ_USER_ID=123\n",
        "save-placeholders",
    );
    assert!(res_1.is_ok(), "create_temp_env must succeed: {res_1:?}");
    let Ok((dir, path)) = res_1 else {
        return None;
    };
    let content = save_and_read_credentials(&path, "app_id_val", "secret_val")?;
    assert!(
        content.contains("QOBUZ_APP_ID=app_id_val"),
        "{}",
        "should contain app_id"
    );
    assert!(
        content.contains("QOBUZ_APP_SECRET=secret_val"),
        "{}",
        "should contain app_secret"
    );
    assert!(
        !content.contains("# QOBUZ_APP_ID="),
        "{}",
        "should not contain commented placeholder"
    );
    assert!(
        !content.contains("# QOBUZ_APP_SECRET="),
        "{}",
        "should not contain commented placeholder"
    );
    assert!(
        content.contains("QOBUZ_USER_ID=123"),
        "{}",
        "should preserve other lines"
    );
    cleanup_test_dir(&dir);
    Some(())
}

#[test]
fn load_app_credentials_reads_existing_file() {
    assert!(
        exercise_load_app_credentials_reads_existing_file().is_some(),
        "load_app_credentials_reads_existing_file must verify"
    );
}

#[test]
fn load_app_credentials_returns_none_for_missing_fields() {
    assert!(
        exercise_load_app_credentials_returns_none_for_missing_fields().is_some(),
        "load_app_credentials_returns_none_for_missing_fields must verify"
    );
}

#[test]
fn load_app_credentials_returns_none_for_nonexistent_file() {
    assert!(
        exercise_load_app_credentials_returns_none_for_nonexistent_file().is_some(),
        "load_app_credentials_returns_none_for_nonexistent_file must verify"
    );
}

#[test]
fn save_app_credentials_creates_new_file() {
    assert!(
        exercise_save_app_credentials_creates_new_file().is_some(),
        "save_app_credentials_creates_new_file must verify"
    );
}

#[test]
fn save_app_credentials_updates_existing_values() {
    assert!(
        exercise_save_app_credentials_updates_existing_values().is_some(),
        "save_app_credentials_updates_existing_values must verify"
    );
}

#[test]
fn save_app_credentials_replaces_commented_placeholders() {
    assert!(
        exercise_save_app_credentials_replaces_commented_placeholders().is_some(),
        "save_app_credentials_replaces_commented_placeholders must verify"
    );
}
