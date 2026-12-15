//! Tests for `web`.

use crate::{
    credentials::web::{
        capitalize_first_letter, extract_app_id_from_bundle, extract_app_secret_from_bundle,
        extract_bundle_url,
    },
    errors::QobuzApiError::CredentialsError,
};

fn exercise_extract_bundle_url_finds_js_url() -> Option<()> {
    let html = r#"<script src="/resources/8.1.0-b019/bundle.js"></script>"#;
    let res_1 = extract_bundle_url(html);
    assert!(res_1.is_ok(), "extract_bundle_url must succeed: {res_1:?}");
    let Ok(url) = res_1 else {
        return None;
    };
    assert!(
        url == "https://play.qobuz.com/resources/8.1.0-b019/bundle.js",
        "{}",
        format!("unexpected bundle url: {url:?}")
    );
    Some(())
}

fn exercise_extract_app_id_from_bundle_finds_production_config() -> Option<()> {
    let js = r#"integration:{api:{appId:"123",appSecret:"abc"}},production:{api:{appId:"798273057",appSecret:"05a4851e74ee47fda346f50cfdfc4f09"},braze:f}"#;
    let res_1 = extract_app_id_from_bundle(js);
    assert!(
        res_1.is_ok(),
        "extract_app_id_from_bundle must succeed: {res_1:?}"
    );
    let Ok(id) = res_1 else {
        return None;
    };
    assert!(
        id == "798273057",
        "{}",
        format!("unexpected app id: {id:?}")
    );
    Some(())
}

fn exercise_extract_app_secret_from_bundle_decodes_base64() -> Option<()> {
    let js = concat!(
        r#"):e.initialSeed("#,
        r#""YW","#,
        r#"window.utimezone.mytz)"#,
        r#"other:"x",name:"/Mytz","#,
        r#"info:"Jj","#,
        r#"extras:"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA""#,
    );
    let res_1 = extract_app_secret_from_bundle(js);
    assert!(
        res_1.is_ok(),
        "extract_app_secret_from_bundle must succeed: {res_1:?}"
    );
    let Ok(secret) = res_1 else {
        return None;
    };
    assert!(
        secret == "abc",
        "{}",
        format!("unexpected app secret: {secret:?}")
    );
    Some(())
}

#[test]
fn extract_bundle_url_finds_js_url() {
    assert!(
        exercise_extract_bundle_url_finds_js_url().is_some(),
        "extract_bundle_url_finds_js_url must verify"
    );
}

#[test]
fn extract_bundle_url_fails_on_missing_url() {
    let html = "<html>No scripts here</html>";
    let result = extract_bundle_url(html);
    assert!(result.is_err(), "{}", format!("expected Err: {result:?}"));
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "extract_bundle_url_fails_on_missing_url expected error missing"
    );
    let Some(error) = res_1 else {
        return;
    };
    assert!(
        matches!(error, CredentialsError { .. }),
        "unexpected error variant: {error:?}"
    );
}

#[test]
fn extract_app_id_from_bundle_finds_production_config() {
    assert!(
        exercise_extract_app_id_from_bundle_finds_production_config().is_some(),
        "extract_app_id_from_bundle_finds_production_config must verify"
    );
}

#[test]
fn extract_app_id_from_bundle_fails_on_missing_config() {
    let js = r#"integration:{api:{appId:"123",appSecret:"abc"}}"#;
    let result = extract_app_id_from_bundle(js);
    assert!(result.is_err(), "{}", format!("expected Err: {result:?}"));
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "extract_app_id_from_bundle_fails_on_missing_config expected error missing"
    );
    let Some(error) = res_1 else {
        return;
    };
    assert!(
        matches!(error, CredentialsError { .. }),
        "unexpected error variant: {error:?}"
    );
}

#[test]
fn extract_app_secret_from_bundle_decodes_base64() {
    assert!(
        exercise_extract_app_secret_from_bundle_decodes_base64().is_some(),
        "extract_app_secret_from_bundle_decodes_base64 must verify"
    );
}

#[test]
fn extract_app_secret_from_bundle_fails_on_missing_seed() {
    let js = "no initial seed here";
    let result = extract_app_secret_from_bundle(js);
    assert!(result.is_err(), "{}", format!("expected Err: {result:?}"));
    let res_1 = result.err();
    assert!(
        res_1.is_some(),
        "extract_app_secret_from_bundle_fails_on_missing_seed expected error missing"
    );
    let Some(error) = res_1 else {
        return;
    };
    assert!(
        matches!(error, CredentialsError { .. }),
        "unexpected error variant: {error:?}"
    );
}

#[test]
fn capitalize_first_letter_works() {
    let capitalized = capitalize_first_letter("hello");
    assert!(
        capitalized == "Hello",
        "{}",
        format!("unexpected capitalization: {capitalized:?}")
    );
    let capitalized = capitalize_first_letter("Hello");
    assert!(
        capitalized == "Hello",
        "{}",
        format!("unexpected capitalization: {capitalized:?}")
    );
    let capitalized = capitalize_first_letter("h");
    assert!(
        capitalized == "H",
        "{}",
        format!("unexpected capitalization: {capitalized:?}")
    );
    let capitalized = capitalize_first_letter("");
    assert!(
        capitalized.is_empty(),
        "{}",
        format!("expected empty string: {capitalized:?}")
    );
    let capitalized = capitalize_first_letter("europeparis");
    assert!(
        capitalized == "Europeparis",
        "{}",
        format!("unexpected capitalization: {capitalized:?}")
    );
}
