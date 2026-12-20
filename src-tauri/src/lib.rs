use serde_json::{json, Value};

fn base(url: &str) -> String {
    url.trim_end_matches('/').to_string()
}

async fn http_error(res: reqwest::Response) -> String {
    let code = res.status();
    let body = res.text().await.unwrap_or_default();
    format!("HTTP {} {}", code, body)
}

#[tauri::command]
async fn create_session(url: String) -> Result<String, String> {
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{}/api/session", base(&url)))
        .json(&json!({}))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(http_error(res).await);
    }
    let v: Value = res.json().await.map_err(|e| e.to_string())?;
    v.get("id")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "response tanpa id".into())
}

#[tauri::command]
async fn send_prompt(url: String, session: String, text: String) -> Result<(), String> {
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{}/api/session/{}/prompt", base(&url), session))
        .json(&json!({ "text": text }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(http_error(res).await);
    }
    Ok(())
}

#[tauri::command]
async fn read_messages(url: String, session: String) -> Result<String, String> {
    let client = reqwest::Client::new();
    let res = client
        .get(format!("{}/api/session/{}/message", base(&url), session))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(http_error(res).await);
    }
    let v: Value = res.json().await.map_err(|e| e.to_string())?;
    let mut out = String::new();
    if let Some(items) = v.as_array() {
        for m in items {
            let role = m
                .get("role")
                .and_then(Value::as_str)
                .or_else(|| {
                    m.get("info")
                        .and_then(|i| i.get("role"))
                        .and_then(Value::as_str)
                })
                .unwrap_or("");
            if role != "assistant" {
                continue;
            }
            if let Some(parts) = m.get("parts").and_then(Value::as_array) {
                for p in parts {
                    if let Some(t) = p.get("text").and_then(Value::as_str) {
                        out.push_str(t);
                        out.push('\n');
                    }
                }
            }
        }
    }
    Ok(out)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            create_session,
            send_prompt,
            read_messages
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
