use crate::agent::AgentConnector;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            other => {
                out.push('%');
                out.push_str(&format!("{other:02X}"));
            }
        }
    }
    out
}

async fn read_smtp_response(reader: &mut BufReader<tokio::net::tcp::ReadHalf<'_>>) -> Result<(u16, String), String> {
    let mut full = String::new();
    let mut code = 0u16;
    loop {
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .await
            .map_err(|e| format!("Error llegint resposta SMTP: {e}"))?;
        if n == 0 {
            return Err("Connexió SMTP tancada inesperadament".into());
        }
        full.push_str(&line);
        if line.len() >= 3 {
            code = line[..3].parse::<u16>().unwrap_or(0);
        }
        if line.len() < 4 || line.as_bytes()[3] == b' ' {
            break;
        }
    }
    Ok((code, full.trim().to_string()))
}

async fn send_smtp_email(endpoint: &str, auth_token: Option<&str>, args: &Value) -> Result<Value, String> {
    let addr = endpoint
        .strip_prefix("smtp://")
        .or_else(|| endpoint.strip_prefix("smtps://"))
        .unwrap_or(endpoint);
    let from = args
        .get("from")
        .and_then(Value::as_str)
        .unwrap_or("bitxu@bitxu.home");
    let to = args
        .get("to")
        .and_then(Value::as_str)
        .ok_or_else(|| "Falta el destinatari 'to' per enviar correu SMTP".to_string())?;
    let subject = args
        .get("subject")
        .and_then(Value::as_str)
        .unwrap_or("Missatge des de Bitxu");
    let body = args
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or("");

    let mut stream = tokio::time::timeout(Duration::from_secs(5), TcpStream::connect(addr))
        .await
        .map_err(|_| format!("Timeout connectant SMTP a {addr}"))?
        .map_err(|e| format!("Error TCP connectant SMTP a {addr}: {e}"))?;
    let (rh, mut wh) = stream.split();
    let mut reader = BufReader::new(rh);

    let (greet_code, greet_msg) = read_smtp_response(&mut reader).await?;
    if greet_code >= 400 {
        return Err(format!("SMTP greeting rebutjat ({greet_code}): {greet_msg}"));
    }

    wh.write_all(b"EHLO bitxu.home\r\n").await.map_err(|e| e.to_string())?;
    let (ehlo_code, _) = read_smtp_response(&mut reader).await?;
    if ehlo_code >= 400 {
        return Err(format!("EHLO SMTP rebutjat ({ehlo_code})"));
    }

    if let Some(tok) = auth_token.filter(|s| !s.trim().is_empty()) {
        // Expects `user:password` or raw token
        let (u, p) = tok.split_once(':').unwrap_or(("bitxu", tok));
        let plain = format!("\0{u}\0{p}");
        let cmd = format!("AUTH PLAIN {}\r\n", STANDARD.encode(plain.as_bytes()));
        wh.write_all(cmd.as_bytes()).await.map_err(|e| e.to_string())?;
        let (auth_code, auth_msg) = read_smtp_response(&mut reader).await?;
        if auth_code >= 400 {
            return Err(format!("AUTH PLAIN SMTP fallit ({auth_code}): {auth_msg}"));
        }
    }

    wh.write_all(format!("MAIL FROM:<{from}>\r\n").as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let (mf_code, mf_msg) = read_smtp_response(&mut reader).await?;
    if mf_code >= 400 {
        return Err(format!("MAIL FROM fallit ({mf_code}): {mf_msg}"));
    }

    wh.write_all(format!("RCPT TO:<{to}>\r\n").as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let (rt_code, rt_msg) = read_smtp_response(&mut reader).await?;
    if rt_code >= 400 {
        return Err(format!("RCPT TO fallit ({rt_code}): {rt_msg}"));
    }

    wh.write_all(b"DATA\r\n").await.map_err(|e| e.to_string())?;
    let (data_code, data_msg) = read_smtp_response(&mut reader).await?;
    if data_code >= 400 {
        return Err(format!("DATA SMTP fallit ({data_code}): {data_msg}"));
    }

    let safe_body = body.replace("\r\n.", "\r\n..");
    let attachments = args.get("attachments").and_then(Value::as_array);
    let msg_payload = if let Some(atts) = attachments.filter(|a| !a.is_empty()) {
        let boundary = "----BitxuMimeBoundary7MA4YWxkTrZu0gW";
        let mut out = format!(
            "From: <{from}>\r\nTo: <{to}>\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"{boundary}\"\r\n\r\n--{boundary}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{safe_body}\r\n"
        );
        for att in atts {
            let filename = att
                .get("filename")
                .and_then(Value::as_str)
                .unwrap_or("attachment.bin");
            let mime = att
                .get("mime_type")
                .and_then(Value::as_str)
                .unwrap_or("application/octet-stream");
            let b64 = if let Some(raw_b64) = att.get("content_base64").and_then(Value::as_str) {
                raw_b64.to_string()
            } else {
                let txt = att.get("content_text").and_then(Value::as_str).unwrap_or("");
                STANDARD.encode(txt.as_bytes())
            };
            out.push_str(&format!(
                "--{boundary}\r\nContent-Type: {mime}; name=\"{filename}\"\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; filename=\"{filename}\"\r\n\r\n{b64}\r\n"
            ));
        }
        out.push_str(&format!("--{boundary}--\r\n.\r\n"));
        out
    } else {
        format!(
            "From: <{from}>\r\nTo: <{to}>\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{safe_body}\r\n.\r\n"
        )
    };
    wh.write_all(msg_payload.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let (done_code, done_msg) = read_smtp_response(&mut reader).await?;
    if done_code >= 400 {
        return Err(format!("Enviament SMTP rebutjat ({done_code}): {done_msg}"));
    }

    let _ = wh.write_all(b"QUIT\r\n").await;
    Ok(json!({
        "sent": true,
        "smtp_server": addr,
        "from": from,
        "to": to,
        "subject": subject,
        "server_reply": done_msg,
    }))
}

pub async fn execute_connector(connector: &AgentConnector, args: &Value) -> Result<Value, String> {
    if connector.status != "paired" && connector.status != "active" {
        return Err(format!(
            "El connector '{}' està en estat '{}' i no s'ha emparellat encara",
            connector.id, connector.status
        ));
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .build()
        .map_err(|e| e.to_string())?;

    match connector.kind.as_str() {
        "data_model_mcp" | "mcp" => {
            let method = args
                .get("method")
                .and_then(Value::as_str)
                .unwrap_or("tools/list");
            let params = args.get("params").cloned().unwrap_or_else(|| json!({}));
            let mut req = client.post(&connector.endpoint).json(&json!({
                "jsonrpc": "2.0",
                "id": "bitxu-agent-1",
                "method": method,
                "params": params,
            }));
            if let Some(ref tok) = connector.auth_token {
                req = req.bearer_auth(tok);
            }
            let resp = req
                .send()
                .await
                .map_err(|e| format!("Error connectant amb MCP '{}': {e}", connector.endpoint))?;
            if !resp.status().is_success() {
                return Err(format!("MCP ha retornat HTTP {}", resp.status()));
            }
            resp.json::<Value>()
                .await
                .map_err(|e| format!("Resposta JSON-RPC MCP invàlida: {e}"))
        }
        "search_engine" => {
            // Llull Search Engine real REST protocol:
            //   Search: GET  {base}/v1/{index}/search?q=...&fuzzy=true
            //   Index:  POST {base}/v1/{index}/index   {"id":"...","action":"INDEX|DELETE","fields":{...}}
            let base = connector.endpoint.trim_end_matches('/');
            let index = args
                .get("index")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("bitxu-global");
            let action = args
                .get("action")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_ascii_uppercase())
                .unwrap_or_default();

            if action == "INDEX" || action == "DELETE" {
                let doc_id = args
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "Falta 'id' per indexar/esborrar a Llull".to_string())?;
                let url = if base.ends_with("/index") {
                    base.to_string()
                } else {
                    format!("{base}/v1/{index}/index")
                };
                let mut payload = json!({
                    "id": doc_id,
                    "action": action,
                });
                if action == "INDEX" {
                    payload["fields"] = args.get("fields").cloned().unwrap_or_else(|| json!({}));
                }
                let mut req = client.post(&url).json(&payload);
                if let Some(ref tok) = connector.auth_token {
                    req = req.bearer_auth(tok);
                }
                let resp = req
                    .send()
                    .await
                    .map_err(|e| format!("Error indexant a Llull '{url}': {e}"))?;
                if !resp.status().is_success() {
                    return Err(format!("Llull index ha retornat HTTP {}", resp.status()));
                }
                let text = resp.text().await.map_err(|e| e.to_string())?;
                Ok(serde_json::from_str::<Value>(&text)
                    .unwrap_or_else(|_| json!({ "ok": true, "index": index, "id": doc_id, "action": action })))
            } else {
                let q = args
                    .get("query")
                    .or_else(|| args.get("q"))
                    .and_then(Value::as_str)
                    .unwrap_or("bitxu");
                let encoded = percent_encode_query(q);
                let url = if base.ends_with("/search") {
                    let sep = if base.contains('?') { '&' } else { '?' };
                    format!("{base}{sep}q={encoded}&fuzzy=true")
                } else {
                    format!("{base}/v1/{index}/search?q={encoded}&fuzzy=true")
                };
                let mut req = client.get(&url);
                if let Some(ref tok) = connector.auth_token {
                    req = req.bearer_auth(tok);
                }
                let resp = req
                    .send()
                    .await
                    .map_err(|e| format!("Error cercant a Llull '{url}': {e}"))?;
                if !resp.status().is_success() {
                    return Err(format!("Llull search ha retornat HTTP {}", resp.status()));
                }
                let text = resp.text().await.map_err(|e| e.to_string())?;
                Ok(serde_json::from_str::<Value>(&text)
                    .unwrap_or_else(|_| json!({ "raw_excerpt": text.chars().take(1000).collect::<String>() })))
            }
        }
        "web_search" => {
            let q = args
                .get("query")
                .or_else(|| args.get("q"))
                .and_then(Value::as_str)
                .unwrap_or("bitxu");
            let encoded = percent_encode_query(q);
            let sep = if connector.endpoint.contains('?') { '&' } else { '?' };
            let suffix = format!("{sep}q={encoded}&format=json");
            let base = connector.endpoint.trim_end_matches('/');
            let url = if base.ends_with("/search") {
                format!("{base}{suffix}")
            } else {
                format!("{base}/search{suffix}")
            };
            let mut req = client.get(&url);
            if let Some(ref tok) = connector.auth_token {
                req = req.bearer_auth(tok);
            }
            let resp = req
                .send()
                .await
                .map_err(|e| format!("Error cercant a '{}': {e}", url))?;
            if !resp.status().is_success() {
                return Err(format!("Cercador ha retornat HTTP {}", resp.status()));
            }
            let text = resp.text().await.map_err(|e| e.to_string())?;
            Ok(serde_json::from_str::<Value>(&text)
                .unwrap_or_else(|_| json!({ "raw_excerpt": text.chars().take(1000).collect::<String>() })))
        }
        "email_smtp" => send_smtp_email(&connector.endpoint, connector.auth_token.as_deref(), args).await,
        "email_jmap" | "jmap_mail" => {
            // Stalwart Mail Server native JMAP API over HTTPS/TLS
            let base = connector.endpoint.trim_end_matches('/');
            let jmap_url = if base.ends_with("/jmap") {
                base.to_string()
            } else {
                format!("{base}/jmap")
            };
            let action = args.get("action").and_then(Value::as_str).unwrap_or("list");
            let account_id = args.get("account_id").and_then(Value::as_str).unwrap_or("default");
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(20);
            let method_calls = match action {
                "send" => {
                    let from = args.get("from").and_then(Value::as_str).unwrap_or("bitxu@bitxu.home");
                    let to = args
                        .get("to")
                        .and_then(Value::as_str)
                        .ok_or_else(|| "Falta el destinatari 'to' per enviar correu JMAP".to_string())?;
                    let subject = args.get("subject").and_then(Value::as_str).unwrap_or("Missatge des de Bitxu");
                    let body_txt = args.get("body").and_then(Value::as_str).unwrap_or("");
                    json!([
                        [
                            "Email/set",
                            {
                                "accountId": account_id,
                                "create": {
                                    "draft1": {
                                        "from": [{ "email": from }],
                                        "to": [{ "email": to }],
                                        "subject": subject,
                                        "textBody": [{ "partId": "1", "type": "text/plain" }],
                                        "bodyValues": { "1": { "value": body_txt } }
                                    }
                                }
                            },
                            "c1"
                        ],
                        [
                            "EmailSubmission/set",
                            {
                                "accountId": account_id,
                                "create": {
                                    "sub1": { "emailId": "#draft1" }
                                }
                            },
                            "c2"
                        ]
                    ])
                }
                _ => json!([
                    [
                        "Email/query",
                        {
                            "accountId": account_id,
                            "sort": [{ "property": "receivedAt", "isAscending": false }],
                            "limit": limit
                        },
                        "q1"
                    ],
                    [
                        "Email/get",
                        {
                            "accountId": account_id,
                            "#ids": { "resultOf": "q1", "name": "Email/query", "path": "/ids" },
                            "properties": ["id", "from", "to", "subject", "receivedAt", "preview", "hasAttachment"]
                        },
                        "g1"
                    ]
                ]),
            };
            let mut req = client.post(&jmap_url).json(&json!({
                "using": ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail", "urn:ietf:params:jmap:submission"],
                "methodCalls": method_calls,
            }));
            if let Some(ref tok) = connector.auth_token {
                req = req.bearer_auth(tok);
            }
            let resp = req
                .send()
                .await
                .map_err(|e| format!("Error connectant JMAP a '{jmap_url}': {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("JMAP ha retornat HTTP {}", resp.status()));
            }
            resp.json::<Value>()
                .await
                .map_err(|e| format!("Resposta JMAP invàlida: {e}"))
        }
        "messaging" => {
            let text = args
                .get("text")
                .or_else(|| args.get("message"))
                .and_then(Value::as_str)
                .unwrap_or("Missatge des de Bitxu");
            let recipient = args
                .get("to")
                .or_else(|| args.get("chat_id"))
                .and_then(Value::as_str)
                .unwrap_or("default");
            if connector.id == "telegram" {
                let url = format!("{}/sendMessage", connector.endpoint.trim_end_matches('/'));
                let resp = client
                    .post(&url)
                    .json(&json!({ "chat_id": recipient, "text": text }))
                    .send()
                    .await
                    .map_err(|e| format!("Error enviant missatge Telegram: {e}"))?;
                if !resp.status().is_success() {
                    return Err(format!("Telegram ha retornat HTTP {}", resp.status()));
                }
                Ok(resp.json::<Value>().await.unwrap_or_else(|_| json!({ "ok": true })))
            } else {
                let url = format!("{}/messages", connector.endpoint.trim_end_matches('/'));
                let mut req = client.post(&url).json(&json!({ "to": recipient, "body": text }));
                if let Some(ref tok) = connector.auth_token {
                    req = req.bearer_auth(tok);
                }
                let resp = req
                    .send()
                    .await
                    .map_err(|e| format!("Error enviant missatge WhatsApp bridge: {e}"))?;
                if !resp.status().is_success() {
                    return Err(format!("WhatsApp bridge ha retornat HTTP {}", resp.status()));
                }
                Ok(resp.json::<Value>().await.unwrap_or_else(|_| json!({ "ok": true })))
            }
        }
        "voice" => {
            let transcript = args
                .get("transcript")
                .and_then(Value::as_str)
                .unwrap_or("Hola");
            let language = args.get("language").and_then(Value::as_str).unwrap_or("ca");
            let url = format!("{}/turn", connector.endpoint.trim_end_matches('/'));
            let resp = client
                .post(&url)
                .json(&json!({ "transcript": transcript, "language": language }))
                .send()
                .await
                .map_err(|e| format!("Error connectant amb voice-agent '{}': {e}", url))?;
            if !resp.status().is_success() {
                return Err(format!("Voice agent ha retornat HTTP {}", resp.status()));
            }
            resp.json::<Value>()
                .await
                .map_err(|e| format!("Resposta voice-agent invàlida: {e}"))
        }
        other => Err(format!("Tipus de connector desconegut: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::{get, post}, Json, Router};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn executes_real_mcp_llull_and_smtp_protocols() {
        // 1. Spin up mock HTTP Patró MCP + Llull search server
        let app = Router::new()
            .route(
                "/mcp",
                post(|Json(body): Json<Value>| async move {
                    Json(json!({
                        "jsonrpc": "2.0",
                        "id": body["id"],
                        "result": { "tools": [{ "name": "patron_list_records" }] }
                    }))
                }),
            )
            .route(
                "/v1/bitxu-global/search",
                get(|| async {
                    Json(json!({
                        "index": "bitxu-global",
                        "total_hits": 1,
                        "hits": [{ "id": "doc-1", "score": 0.99, "fields": { "title": "Guia Bitxu" } }]
                    }))
                }),
            )
            .route(
                "/v1/bitxu-global/index",
                post(|Json(body): Json<Value>| async move {
                    Json(json!({ "ok": true, "id": body["id"], "action": body["action"] }))
                }),
            );
        let http_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let http_addr = http_listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(http_listener, app).await;
        });

        let mcp_conn = AgentConnector {
            id: "patron_mcp".into(),
            kind: "data_model_mcp".into(),
            status: "paired".into(),
            endpoint: format!("http://{http_addr}/mcp"),
            auth_token: None,
        };
        let mcp_out = execute_connector(&mcp_conn, &json!({ "method": "tools/list" }))
            .await
            .unwrap();
        assert_eq!(mcp_out["result"]["tools"][0]["name"], json!("patron_list_records"));

        let llull_conn = AgentConnector {
            id: "llull_search".into(),
            kind: "search_engine".into(),
            status: "paired".into(),
            endpoint: format!("http://{http_addr}"),
            auth_token: Some("llull-test-tok".into()),
        };
        let llull_idx = execute_connector(
            &llull_conn,
            &json!({
                "action": "INDEX",
                "id": "file:llar/inbox/factura.txt",
                "fields": { "title": "factura.txt", "content": "82.40 EUR" }
            }),
        )
        .await
        .unwrap();
        assert_eq!(llull_idx["ok"], json!(true));
        let llull_out = execute_connector(&llull_conn, &json!({ "query": "factura" }))
            .await
            .unwrap();
        assert_eq!(llull_out["index"], json!("bitxu-global"));
        assert_eq!(llull_out["hits"][0]["fields"]["title"], json!("Guia Bitxu"));

        // 2. Spin up real TCP SMTP test server
        let smtp_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let smtp_addr = smtp_listener.local_addr().unwrap();
        let smtp_srv = tokio::spawn(async move {
            let (mut sock, _) = smtp_listener.accept().await.unwrap();
            let (rh, mut wh) = sock.split();
            let mut r = BufReader::new(rh);
            wh.write_all(b"220 bitxu.smtp ESMTP\r\n").await.unwrap();
            let mut in_data = false;
            let mut captured = String::new();
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).await.unwrap() == 0 {
                    break;
                }
                if in_data {
                    if line == ".\r\n" {
                        in_data = false;
                        wh.write_all(b"250 2.0.0 Queued\r\n").await.unwrap();
                    } else {
                        captured.push_str(&line);
                    }
                } else if line.starts_with("EHLO") || line.starts_with("MAIL") || line.starts_with("RCPT") {
                    wh.write_all(b"250 OK\r\n").await.unwrap();
                } else if line.starts_with("DATA") {
                    in_data = true;
                    wh.write_all(b"354 End data with <CR><LF>.<CR><LF>\r\n").await.unwrap();
                } else if line.starts_with("QUIT") {
                    wh.write_all(b"221 Bye\r\n").await.unwrap();
                    break;
                }
            }
            captured
        });

        let smtp_conn = AgentConnector {
            id: "smtp".into(),
            kind: "email_smtp".into(),
            status: "paired".into(),
            endpoint: format!("smtp://{smtp_addr}"),
            auth_token: None,
        };
        let smtp_res = execute_connector(
            &smtp_conn,
            &json!({
                "from": "agent@bitxu.home",
                "to": "eric@bitxu.home",
                "subject": "Informe Bitxu",
                "body": "Tot operatiu."
            }),
        )
        .await
        .unwrap();
        assert_eq!(smtp_res["sent"], json!(true));
        let mail_text = smtp_srv.await.unwrap();
        assert!(mail_text.contains("Subject: Informe Bitxu"));
    }
}
