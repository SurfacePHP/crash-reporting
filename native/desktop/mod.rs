mod abi;
mod settings;
mod transport;

use serde_json::{json, Value};
use std::sync::Mutex;
use transport::{Outcome, Session};

const PLUGIN: &str = "crash_reporting";
static DEST: Mutex<Option<String>> = Mutex::new(None);

#[no_mangle]
pub extern "C" fn surface_plugin_shutdown() {
    *DEST.lock().unwrap_or_else(|e| e.into_inner()) = None;
    transport::shutdown();
}

fn endpoint(dsn: &str) -> Outcome<String> {
    let (key, rest) = dsn
        .strip_prefix("https://")
        .and_then(|s| s.split_once('@'))
        .ok_or("invalid DSN")?;
    let (authority, id) = rest.split_once('/').ok_or("invalid DSN")?;
    let host = match authority.split_once(':') {
        Some((host, port))
            if !port.starts_with('0')
                && port.bytes().all(|b| b.is_ascii_digit())
                && matches!(port.parse::<u16>(), Ok(1..)) =>
        {
            host
        }
        Some(_) => return Err("invalid DSN".into()),
        None => authority,
    };
    if dsn.len() > 2048
        || key.is_empty()
        || !key.bytes().all(|b| b.is_ascii_alphanumeric())
        || id.is_empty()
        || !id.bytes().all(|b| b.is_ascii_digit())
        || host.len() > 253
        || !host.split('.').all(|v| {
            !v.is_empty()
                && v.len() <= 63
                && !v.starts_with('-')
                && !v.ends_with('-')
                && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err("invalid DSN".into());
    }
    Ok(format!(
        "https://{authority}/api/{id}/store/?sentry_version=7&sentry_key={key}"
    ))
}

fn dispatch(op: &str, p: &Value) -> Result<Value, String> {
    match op {
        "enable" => {
            let dest =
                endpoint(p["dsn"].as_str().ok_or("missing DSN")?).map_err(|e| e.to_string())?;
            let mut slot = DEST.lock().map_err(|_| "reporting unavailable")?;
            if slot.as_ref().is_some_and(|previous| *previous != dest) {
                return Err("disable reporting before changing DSN".into());
            }
            *slot = Some(dest);
            Ok(json!(true))
        }
        "disable" => {
            surface_plugin_shutdown();
            Ok(json!(true))
        }
        "capture" | "poll" => transport::dispatch(op, p),
        _ => Err("unknown operation".into()),
    }
}

fn perform(op: &str, p: &Value, session: &Session) -> Outcome {
    if op != "capture" {
        return Err("unknown operation".into());
    }
    let url = DEST
        .lock()
        .map_err(|_| "reporting unavailable")?
        .clone()
        .ok_or("reporting disabled")?;
    let file = p["file"]
        .as_str()
        .and_then(|v| v.rsplit(['/', '\\']).next())
        .filter(|v| !v.is_empty() && v.len() <= 1024 && !v.chars().any(char::is_control))
        .ok_or("invalid file")?;
    let kind = p["type"]
        .as_str()
        .filter(|v| !v.is_empty() && v.len() <= 1024 && !v.chars().any(char::is_control))
        .ok_or("invalid type")?;
    let line = p["line"].as_u64().ok_or("missing line")?;
    let id = uuid::Uuid::new_v4().simple().to_string();
    let reply = session.post(
        &url,
        &json!({"event_id":id,"platform":"php","level":"error","message":format!("PHP {kind} at {file}:{line}")}),
        None,
    )?;
    if reply["id"] != id {
        return Err("delivery not confirmed".into());
    }
    Ok(json!(id))
}

#[test]
fn opt_in() {
    assert!(DEST.lock().unwrap().is_none());
    for bad in [
        "https://key@host/3?x",
        "https://a@-host/1",
        "https://k@a:0/1",
        "https://a@b:70000/1",
        "https://key@host:22:33/1",
    ] {
        assert!(endpoint(bad).is_err());
    }
    assert!(endpoint("https://key@example.com/123")
        .unwrap()
        .starts_with("https://example.com/api/123/store/"));
    assert!(endpoint("https://key@127.0.0.1:8443/123")
        .unwrap()
        .starts_with("https://127.0.0.1:8443/api/123/store/"));
}
