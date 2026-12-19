mod abi;

use serde_json::{json, Value};
use std::{
    sync::{
        mpsc::{self, Receiver, TryRecvError},
        Mutex,
    },
    time::Instant,
};
type Reply = Result<Value, String>;
struct Job {
    id: String,
    start: Instant,
    rx: Receiver<Reply>,
}
static JOB: Mutex<Option<Job>> = Mutex::new(None);
fn dispatch(op: &str, p: &Value) -> Reply {
    let mut slot = JOB.lock().map_err(|_| "worker unavailable")?;
    if op == "poll" {
        let job = slot
            .as_ref()
            .filter(|j| p["request"] == j.id)
            .ok_or("unknown request")?;
        let result = match job.rx.try_recv() {
            Ok(v) => v.map(|v| json!({"done":true,"value":v})),
            Err(TryRecvError::Empty) if job.start.elapsed().as_secs() < 600 => {
                return Ok(json!({"done":false}))
            }
            _ => Err("worker interrupted or timed out".into()),
        };
        *slot = None;
        return result;
    }
    if slot
        .as_ref()
        .is_some_and(|j| j.start.elapsed().as_secs() < 600)
    {
        return Err("busy".into());
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        .to_string();
    let (tx, rx) = mpsc::channel();
    let op = op.to_owned();
    let p = p.clone();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = tx.send(perform(&op, &p).map_err(|e| e.to_string()));
        })
        .map_err(|_| "cannot spawn worker")?;
    *slot = Some(Job {
        id: id.clone(),
        rx,
        start: Instant::now(),
    });
    Ok(json!({"request":id}))
}
type Outcome<T = Value> = Result<T, Box<dyn std::error::Error>>;

fn post(url: &str, payload: &Value, auth: Option<&str>) -> Outcome {
    let builder = ureq::Agent::config_builder();
    #[cfg(target_os = "macos")]
    let builder = builder.tls_config(
        ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::NativeTls)
            .build(),
    );
    let agent: ureq::Agent = builder
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .build()
        .into();
    let mut request = agent.post(url).header("Content-Type", "application/json");
    if let Some(secret) = auth {
        request = request.header("Authorization", format!("Bearer {secret}"));
    }
    let mut response = request
        .send(serde_json::to_vec(payload)?)
        .map_err(|_| "service unavailable")?;
    if !response.status().is_success() {
        return Err("unexpected service response".into());
    }
    let data = response
        .body_mut()
        .with_config()
        .limit(65536)
        .read_to_vec()
        .map_err(|_| "invalid response")?;
    Ok(serde_json::from_slice(&data).map_err(|_| "invalid response")?)
}

static DEST: Mutex<Option<String>> = Mutex::new(None);
fn endpoint(dsn: &str) -> Outcome<String> {
    let (key, rest) = dsn
        .strip_prefix("https://")
        .and_then(|s| s.split_once('@'))
        .ok_or("invalid DSN")?;
    let (host, id) = rest.split_once('/').ok_or("invalid DSN")?;
    if key.is_empty()
        || !key.bytes().all(|b| b.is_ascii_alphanumeric())
        || id.is_empty()
        || !id.bytes().all(|b| b.is_ascii_digit())
        || !host
            .split('.')
            .all(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    {
        return Err("invalid DSN".into());
    }
    Ok(format!(
        "https://{host}/api/{id}/store/?sentry_version=7&sentry_key={key}"
    ))
}
fn perform(op: &str, p: &Value) -> Outcome {
    let mut slot = DEST.lock().map_err(|_| "reporting unavailable")?;
    match op {
        "enable" => {
            *slot = Some(endpoint(p["dsn"].as_str().ok_or("missing DSN")?)?);
            Ok(json!(true))
        }
        "disable" => {
            *slot = None;
            Ok(json!(true))
        }
        "capture" => {
            let url = slot.clone().ok_or("reporting disabled")?;
            drop(slot);
            let file = p["file"]
                .as_str()
                .and_then(|v| v.rsplit(['/', '\\']).next())
                .ok_or("missing file")?;
            let kind = p["type"].as_str().ok_or("missing type")?;
            let line = p["line"].as_u64().ok_or("missing line")?;
            let id = uuid::Uuid::new_v4().simple().to_string();
            let reply = post(
                &url,
                &json!({"event_id":id,"platform":"php","level":"error","message":format!("PHP {kind} at {file}:{line}")}),
                None,
            )?;
            if reply["id"] != id {
                return Err("delivery not confirmed".into());
            }
            Ok(json!(id))
        }
        _ => Err("unknown operation".into()),
    }
}
#[test]
fn opt_in() {
    assert!(perform("capture", &json!({})).is_err());
    assert!(endpoint("https://key@host/3?x").is_err());
    assert!(endpoint("https://key@example.com/123")
        .unwrap()
        .starts_with("https://example.com/api/123/store/"));
}
