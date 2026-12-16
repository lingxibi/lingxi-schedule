//! cargo run --example reqwest_lab -- ok
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

type LabResult<T> = Result<T, Box<dyn Error>>;

// 这是教学用的精简模型，只描述想读取的字段。
#[derive(Debug, Deserialize, Serialize)]
struct Match {
    id: u64,
    name: String,
    scheduled_at: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct Cache {
    last_updated: u64,
    matches: Vec<Match>,
}

async fn fetch_matches(client: &Client, url: &str) -> LabResult<Vec<Match>> {
    let res = client.get(url).send().await?;
    let status = res.status();
    println!("1. HTTP 状态 {status}");

    let body = res.text().await?;
    println!("2. 正文 {body}");
    if !status.is_success() {
        return Err(format!("HTTP 请求失败 {status}").into());
    }

    let matches: Vec<Match> = serde_json::from_str(&body)?;
    println!("3. 解析出 {} 场比赛", matches.len());
    Ok(matches)
}

#[tokio::main]
async fn main() -> LabResult<()> {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "ok".into());
    let url = local_server(&mode).await?;
    let client = Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()?;
    let matches = fetch_matches(&client, &url).await?;
    for m in &matches {
        let time = m.scheduled_at.as_deref().unwrap_or("待定");
        println!("#{} {} | {}", m.id, m.name, time);
    }

    if mode == "cache" {
        let cache = Cache {
            last_updated: std::time::UNIX_EPOCH.elapsed()?.as_secs(),
            matches,
        };
        let path = std::env::temp_dir().join(format!(
            "reqwest-lab-{}-{}.json",
            std::process::id(),
            cache.last_updated
        ));
        let json = serde_json::to_vec_pretty(&cache)?;
        let mut file = tokio::fs::File::create_new(&path).await?;
        file.write_all(&json).await?;
        file.flush().await?;
        drop(file);
        let bytes = tokio::fs::read(&path).await?;
        let saved: Cache = serde_json::from_slice(&bytes)?;
        println!(
            "4. 从 {} 读回 {} 场比赛",
            path.display(),
            saved.matches.len()
        );
    }
    Ok(())
}

// 以下只负责模拟服务端，实际项目不需要这段。只接收本机的一次 GET。
async fn local_server(mode: &str) -> LabResult<String> {
    let (status, body) = match mode {
        "ok" | "cache" => (
            "200 OK",
            r#"[{"id":1,"name":"A vs B","scheduled_at":"2026-12-13T12:00:00Z","league":"Demo"},{"id":2,"name":"C vs D","scheduled_at":null}]"#,
        ),
        "empty" => ("200 OK", "[]"),
        "http" => ("401 Unauthorized", r#"{"message":"invalid token"}"#),
        "schema" => ("200 OK", r#"[{"id":"one","name":"A vs B"}]"#),
        "broken" => ("200 OK", "["),
        _ => return Err("可用参数为 ok、cache、empty、http、schema、broken".into()),
    };
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await?;
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") && request.len() < 8192 {
            request.push(socket.read_u8().await?);
        }
        let reply = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        socket.write_all(reply.as_bytes()).await
    });
    Ok(format!("http://{addr}/matches"))
}
