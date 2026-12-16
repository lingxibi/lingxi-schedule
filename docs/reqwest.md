# 从 Python、C 到 Rust，跟着一场比赛学 reqwest

适用本仓库的 Rust 2024、reqwest 0.13.5、Tokio 1 和 Serde。配套代码在 [examples/reqwest_lab.rs](../examples/reqwest_lab.rs)。文中带 `…` 或只展示函数内部的片段用于对照阅读，完整程序直接运行示例即可。

先记住一个定位数据的办法。想看服务器说了什么，打印 `body`。想看一场比赛叫什么，遍历 `matches` 再打印 `m.name`。想关掉程序以后还能读到比赛，就要把数据写到文件或数据库。

## 1. 先跑起来，看数据变三次

在仓库根目录执行以下命令。示例自带一个只接受一次请求的本机 HTTP 服务，每次运行都会重新启动。无需账号、Token 或外部 API。首次编译需要本地已有依赖或能下载依赖。

```bash
cargo run --example reqwest_lab -- ok
```

略去 Cargo 编译信息后，你会看到下面的输出。

```text
1. HTTP 状态 200 OK
2. 正文 [{"id":1,"name":"A vs B","scheduled_at":"2026-12-13T12:00:00Z","league":"Demo"},{"id":2,"name":"C vs D","scheduled_at":null}]
3. 解析出 2 场比赛
#1 A vs B | 2026-12-13T12:00:00Z
#2 C vs D | 待定
```

打开示例，先看 `fetch_matches` 和 `main`，跳过末尾的 `local_server`。跟踪第一场比赛的名字。

```text
服务器发来 HTTP 响应
  │
  ▼  send().await?
res: Response           可以看状态和响应头，正文可能还没收完
  │
  ▼  res.text().await?
body: String            一整段文本，其中包含 "name":"A vs B"
  │
  ▼  serde_json::from_str(&body)?
matches: Vec<Match>     两个有字段的 Rust 值
  │
  ▼  for m in &matches
m: &Match               借用其中一场，用 m.name 读到 A vs B
```

可以做个实验。把示例中循环里的 `println!` 改成 `println!("{m:#?}");` 再运行。原文里的 `league` 消失了，因为示例的 `Match` 只声明了三个字段。Serde 默认忽略没声明的额外字段。**如果你想原样存档，就要在丢掉这些字段之前保存正文。**

## 2. 用 Python 和 C 的经验读 Rust

### 熟悉 Python requests 的话

假设 `url` 指向一个返回比赛数组的接口。先看 Python。

```python
import requests

with requests.Session() as client:
    res = client.get(url, timeout=5)
    res.raise_for_status()
    matches = res.json()
    for m in matches:
        print(m["name"])
```

下面这段 Rust 也能完成相同的核心任务。可以在示例中用它替换原有的 `fetch_matches`，保留原来的 `main` 和 `Match`。替换后会省略正文调试输出。

```rust
async fn fetch_matches(client: &Client, url: &str) -> LabResult<Vec<Match>> {
    let res = client.get(url).send().await?;
    let res = res.error_for_status()?;
    let matches = res.json::<Vec<Match>>().await?;
    Ok(matches)
}
```

| Python requests | Rust reqwest | 关键区别 |
|---|---|---|
| `requests.Session()` | `Client::new()` | 两者可复用连接。reqwest 默认不自动存储 Cookie |
| `client.get(url)` | `client.get(url).send().await?` | Rust 的 `get` 先构造请求 |
| `res.status_code` | `res.status()` | Rust 返回 `StatusCode`，可用 `.as_u16()` 取数字 |
| `res.raise_for_status()` | `res.error_for_status()?` | Rust 成功时交还响应，失败时返回错误 |
| `res.text` | `res.text().await?` | Rust 在这里消耗响应对象 |
| `res.content` | `res.bytes().await?` | 得到正文的字节数据 |
| `res.json()` | `res.json::<Vec<Match>>().await?` | Rust 在解析时就检查目标类型 |
| `m["name"]` | `m.name` | 结构体字段名由编译器检查 |

Python 的 `requests` 默认会读入正文，通常可多次访问 `res.text` 和 `res.json()`。在 reqwest 里想同时查看文本和解析结果，读一次正文，再对保存下来的文本调用 `serde_json::from_str`。两边的超时语义也有差异，reqwest 的 `timeout` 覆盖连接开始到正文读取完成的整个请求过程。

### 熟悉 C 的话

可以把下面的结构体当作理解所有权的草图。它不代表 Rust 的 ABI 或真实字段顺序，不能用来做强制类型转换。

```c
typedef struct {
    char *data;
    size_t len;
    size_t capacity;
} TextBuffer;

typedef struct {
    Match *data;
    size_t len;
    size_t capacity;
} MatchList;
```

Rust 的 `String` 和 `Vec<Match>` 也管理数据地址、长度和容量。区别在于 Rust 会跟踪谁负责释放数据。字符串是有效 UTF-8，长度按字节计算，末尾无需 C 风格的零字节。

| Rust 写法 | 从 C 的角度理解 | 可以做什么 |
|---|---|---|
| `matches: Vec<Match>` | 持有动态数组的所有者 | 增删元素需要可变绑定，离开作用域自动清理 |
| `matches: &[Match]` | 只读首地址加元素个数 | 借来遍历，不接管释放责任 |
| `m: &Match` | 类似有效的 `const Match *` | 读取一场比赛 |
| `m: &mut Match` | 独占的可写引用 | 借用期间可以修改这场比赛 |
| `Option<String>` | 显式区分有值和无值 | 用模式匹配或默认值处理缺失 |

**为什么找不到保存 JSON 的全局指针？** 在你的 [clients 函数](../src/clients/mod.rs) 里，`body` 拥有文本，`matches` 拥有解析后的比赛。项目模型里的名字是 `String`，解析出的名字拥有自己的数据。可以在解析成功后 `drop(body);`，仍能打印 `matches`。这条结论针对当前模型，借用输入的 `&str` 模型有不同的生命周期约束。

```rust
let matches: Vec<Match> = serde_json::from_str(&body)?;
drop(body); // 主动释放原文，通常可以让 Rust 自动处理
for m in &matches {
    println!("{}", m.name);
}
println!("共 {} 场", matches.len()); // 仍可使用
```

把 `for m in &matches` 改成 `for m in matches` 试试。后者把整个数组交给迭代器，循环结束后再用 `matches.len()` 就会报所有权移动错误。这里用借用就够了，无需复制整个数组。

## 3. 学会自己查 cargo doc

在项目根目录运行以下命令。[Cargo 官方手册](https://doc.rust-lang.org/cargo/commands/cargo-doc.html) 说明了这些选项。

```bash
cargo doc --locked -p reqwest --no-deps --open
cargo tree -e features -i reqwest
```

第一条只生成选中包的文档并在浏览器中打开。没有桌面环境时去掉 `--open`，打开 `target/doc/reqwest/index.html`。第二条显示哪些依赖启用了 reqwest 的哪些功能。锁文件决定版本，feature 决定哪些可选方法能用。

建议按这个顺序查阅 [reqwest 0.13.5 官方文档](https://docs.rs/reqwest/0.13.5/reqwest/)。

1. 在 [Client](https://docs.rs/reqwest/0.13.5/reqwest/struct.Client.html#method.get) 搜索 `get`，看右边的返回类型。
2. 点进 [RequestBuilder](https://docs.rs/reqwest/0.13.5/reqwest/struct.RequestBuilder.html#method.send)，找到 `send`。看 `Future` 的 `Output` 里写了什么。
3. 点进 [Response](https://docs.rs/reqwest/0.13.5/reqwest/struct.Response.html)，比较 `status`、`text`、`json` 的第一个参数。
4. 点进 [Error](https://docs.rs/reqwest/0.13.5/reqwest/struct.Error.html)，看 `is_timeout`、`is_connect`、`is_decode` 和 `without_url`。

把签名里暂时用不到的泛型约束省略，会看到这样的轮廓。

```rust
// Client
fn get(&self, url: ...) -> RequestBuilder

// RequestBuilder
fn send(self) -> impl Future<Output = Result<Response, reqwest::Error>>

// Response
fn status(&self) -> StatusCode
fn error_for_status(self) -> Result<Self, reqwest::Error>
async fn text(self) -> Result<String, reqwest::Error>
async fn json<T: DeserializeOwned>(self) -> Result<T, reqwest::Error>
```

读签名时只问三件事。

- **原变量还能用吗？** `&self` 表示借用，`self` 表示按值接收。这里的响应不能复制，交出去后原变量不能再用。`Self` 表示当前类型。
- **要等吗？** 见到 `async fn` 或返回 `Future`，用 `.await` 获取完成后的值。等待期间 Tokio 可以运行其他就绪任务。`.await` 本身不会自动启动另一条线程。
- **会失败吗？** 得到 `Result<T, E>` 后，使用 `?` 取出成功值，失败时提前返回。外层函数需要能接收或转换这个错误。

例如 `send().await?` 其实是三步。

```rust
let future = client.get(url).send();
let result = future.await;
let res = result?;
```

示例中的 `LabResult<T>` 是 `Result<T, Box<dyn std::error::Error>>` 的别名，用来让教学代码方便地返回不同错误。项目里的 `Apperror` 会进一步记录是哪个游戏、哪个阶段失败，见第 7 节。

## 4. 自己组装 HTTP 请求

想象要给本机测试服务发送这样一条请求。

```http
GET /matches?game=lol&page=2 HTTP/1.1
Host: 127.0.0.1:8080
Accept: application/json
```

路径指向资源，问号后是查询参数，空行前是请求头。构造它时可以先不发送，直接检查结果。以下代码可放到示例的 `main` 中创建 `client` 之后。

```rust
let mut demo_url = reqwest::Url::parse("http://127.0.0.1:8080/matches")?;
demo_url.query_pairs_mut()
    .append_pair("game", "lol")
    .append_pair("page", "2");

let request = client.get(demo_url)
    .header("Accept", "application/json")
    .build()?;
println!("{} {}", request.method(), request.url());
```

这里 `.build()?` 只构造 `Request`。如果服务真的在该地址运行，可用 `client.execute(request).await?` 发出它。示例自带服务使用随机端口，此处的 8080 仅用于演示构造。不要把真实凭证放进调试输出。

### 为什么网上的 .query() 在我这里找不到？

本仓库显式启用了 `json`，当前依赖图没有启用 `query` 或 `form`。reqwest 0.13.5 的 [query](https://docs.rs/reqwest/0.13.5/reqwest/struct.RequestBuilder.html#method.query) 和 [form](https://docs.rs/reqwest/0.13.5/reqwest/struct.RequestBuilder.html#method.form) 都有独立的 feature。上面的 `Url` 写法可以直接用。若想使用两种快捷方法，可将已有依赖行改成下面这样，避免重复添加依赖键。

```toml
reqwest = { version = "0.13.5", features = ["json", "query", "form"] }
```

```rust
let req = client.get(url).query(&[("game", "lol"), ("page", "2")]);
```

使用参数编码工具可以正确处理空格、中文和 `&`。游戏名如果在路径里，例如 `/lol/matches`，应当先 `trim()` 并验证它是支持的游戏标识，查询参数和路径段是两个不同位置。

### POST 的 .json() 和 GET 后的 .json() 为什么同名？

下面示例只构建一个虚构的订阅请求，不会修改任何服务器数据。

```rust
let payload = serde_json::json!({"game": "lol", "notify": true});
let request = client.post("https://example.com/subscriptions")
    .json(&payload)
    .build()?;
assert_eq!(request.method(), reqwest::Method::POST);
```

| 调用位置 | 方向 | 数据变化 |
|---|---|---|
| `client.post(url).json(&payload)` | 发出去 | Rust 数据 → JSON 请求正文，要求 `Serialize` |
| `res.json::<Vec<Match>>().await?` | 收进来 | JSON 响应正文 → Rust 数据，要求 `DeserializeOwned` |

看点号左边的类型就能分清。前者属于 [RequestBuilder::json](https://docs.rs/reqwest/0.13.5/reqwest/struct.RequestBuilder.html#method.json)，后者属于 [Response::json](https://docs.rs/reqwest/0.13.5/reqwest/struct.Response.html#method.json)。

### 客户端复用、超时和凭证

```rust
let client = reqwest::Client::builder()
    .connect_timeout(std::time::Duration::from_secs(3))
    .timeout(std::time::Duration::from_secs(15))
    .build()?;
```

连接超时限制连接阶段，总超时也包含正文读取。这里的秒数只是示例。把客户端放在调用者中，向多个请求函数传 `&client`，就能复用内部连接池。连接池保存可复用的连接，刷新比赛仍需要重新获取数据。详见 [ClientBuilder](https://docs.rs/reqwest/0.13.5/reqwest/struct.ClientBuilder.html#method.timeout)。

真实接口按服务端规定认证。若支持 Bearer 认证，可从环境变量读取后调用 `client.get(url).bearer_auth(token)`。项目当前把 Token 写进 URL，打印请求地址或带 URL 的错误可能暴露它。可在记录 reqwest 错误前调用 `e.without_url()`。本指南不使用源码中的凭证。

## 5. 读响应时，先决定要保留什么

| 需求 | 写法 | 得到什么 |
|---|---|---|
| 看状态、响应头 | `res.status()`、`res.headers()` | 仍可以继续读正文 |
| 排查 JSON 字段 | `let body = res.text().await?;` | 可打印、可多次解析的文本 |
| 直接拿到比赛列表 | `res.json::<MatchList>().await?` | 已解析的列表 |
| 保存正文的字节内容 | `let data = res.bytes().await?;` | 可写文件或交给 `serde_json::from_slice` 的字节 |
| 分块处理较大响应 | `while let Some(chunk) = res.chunk().await? { … }` | 逐块取数据，需 `let mut res` |

`text`、`bytes`、`json` 都会读取完整正文。网络分块和 JSON 元素边界没有固定关系，一个块可能只包含半个名字。大文件下载可逐块写入文件，不要把每块都当成完整 JSON。

### 一个典型的编译错误

```rust
let body = res.text().await?;
let matches = res.json::<Vec<Match>>().await?; // E0382，res 已经移动
```

修改成下面的写法，保留文本并重复利用。

```rust
let body = res.text().await?;
println!("{body}"); // 仅用于不含敏感信息的调试数据
let matches: Vec<Match> = serde_json::from_str(&body)?;
```

如果你只想要比赛数据，可以省略 `body`。不过这会改变错误类型。直接使用 `res.json()` 时解析错误也是 `reqwest::Error`，可用 `is_decode()` 判断。使用 [serde_json::from_str](https://docs.rs/serde_json/latest/serde_json/fn.from_str.html) 时解析错误是 `serde_json::Error`，适合项目已有的 `Apperror::JsonError`。

## 6. JSON 怎样变成可以打印的比赛？

先看返回的最外层符号。

```json
[
  {"id": 1, "name": "A vs B", "scheduled_at": "2026-12-13T12:00:00Z"},
  {"id": 2, "name": "C vs D", "scheduled_at": null}
]
```

最外层是数组，对应 `Vec<T>`。每个元素都是对象，对应一个结构体。下面是示例模型。

```rust
#[derive(Debug, serde::Deserialize, serde::Serialize)]
struct Match {
    id: u64,
    name: String,
    scheduled_at: Option<String>,
}
```

- `Debug` 支持 `println!("{m:#?}")`，便于看结构。
- `Deserialize` 支持把 JSON 读进 Rust。
- `Serialize` 支持把 Rust 值写回 JSON。
- `Option<String>` 表示有时间时是 `Some(String)`，字段缺失或为 `null` 时是 `None`。收到数字仍会报类型错误。

### 直接在你的项目里打印比赛

在 [src/clients/mod.rs](../src/clients/mod.rs#L45) 中，找到解析成功后的 `println!`，可以将原来的两行打印换成下面的片段，保留最后的 `Ok(())`。

```rust
println!("{} 共 {} 场", game.trim(), matches.len());
if matches.is_empty() {
    println!("本次没有返回比赛");
}
for m in &matches {
    let time = m.scheduled_at.as_deref().unwrap_or("待定");
    println!("#{} | {} | {} | {}", m.id, m.name, m.status, time);
}
```

这里的 `as_deref()` 将 `Option<String>` 借成 `Option<&str>`，随后 `unwrap_or("待定")` 在没有时间时提供默认值。不会从借来的比赛里移走字符串。末尾的 `Z` 表示 UTC，代码按原文打印，没有换算时区。若只想显示前三场，将循环头换成 `for m in matches.iter().take(3)`，即使只有一场也能工作。

如果还不清楚接口返回的字段，调试时可以先用动态类型，像 Python 一样探索数据。

```rust
let value: serde_json::Value = serde_json::from_str(&body)?;
if let Some(first) = value.as_array().and_then(|items| items.first()) {
    println!("{}", serde_json::to_string_pretty(first)?);
}
```

`as_array()` 在根节点是数组时返回 `Some`，`and_then` 只在上一步有值时尝试取第一项。确认结构后再定义模型。项目的 [Match](../src/models/matchs.rs) 比教学模型要求更多字段，直接把示例里的精简 JSON 交给项目模型会触发缺字段错误。

## 7. 分清网络失败、HTTP 失败和解析失败

逐个运行下面的命令。后三个失败场景会按设计返回非零退出码。

```bash
cargo run --example reqwest_lab -- empty
cargo run --example reqwest_lab -- http
cargo run --example reqwest_lab -- schema
cargo run --example reqwest_lab -- broken
```

| 现象 | 执行到了哪一步 | 优先检查 |
|---|---|---|
| 连第 1 行状态都没打印 | 还没拿到响应 | 本机监听权限、地址、连接、超时 |
| `empty` 打印 0 场 | 成功解析 `[]` | 查询条件、日期、分页 |
| `http` 打印 401 | 收到 HTTP 错误响应 | 身份凭证。错误对象不能当作比赛数组解析 |
| `schema` 提示 `expected u64` | JSON 合法，字段类型不匹配 | 示例返回 `"id":"one"`，模型需要数字 |
| `broken` 提示 `EOF while parsing a list` | 正文只有一个左方括号 | 检查正文是否完整 |

### 为什么有时拿到 Ok 还是 401？

`send().await` 成功说明拿到了响应。HTTP 状态表达服务端对请求的处理结果。最短的常用写法是下面这样。

```rust
let res = client.get(url).send().await?.error_for_status()?;
```

[error_for_status](https://docs.rs/reqwest/0.13.5/reqwest/struct.Response.html#method.error_for_status) 会把 4xx 和 5xx 转成错误。项目的 `!status.is_success()` 拒绝所有非 2xx 响应，范围更广。需要查看错误正文时，像示例一样先保存状态再读取正文。对于真实接口，要限制调试输出并移除敏感信息。即使是 204 成功响应，空正文也无法直接解析成 JSON 数组。

### 读懂项目里的 map_err 和问号

把 [项目的错误定义](../src/models/error.rs) 放在旁边。下面两段在项目函数中实现相同的错误处理，任选一种。

```rust
let res = match client.get(url).send().await {
    Ok(response) => response,
    Err(source) => {
        return Err(Apperror::ClientFalied {
            game: game.clone(),
            source: source.without_url(),
        });
    }
};
```

```rust
let res = client.get(url).send().await
    .map_err(|source| Apperror::ClientFalied {
        game: game.clone(),
        source: source.without_url(),
    })?;
```

`map_err` 只在失败时运行闭包，给底层错误加上游戏名。`?` 决定是否提前退出函数，退出时会通过 `From` 做必要的错误转换。这里沿用仓库现有拼写 `ClientFalied`。与 C 函数返回错误码后立即检查的写法很接近，Rust 的 `Result` 同时描述成功值和错误值。

## 8. 从内存走到磁盘，再读回来

运行下面的命令。

```bash
cargo run --example reqwest_lab -- cache
```

程序会在系统临时目录新建一个 JSON 文件，关闭文件后重新读取，并打印路径和比赛数量。用编辑器打开该路径，观察最外层。文件保留在临时目录方便检查，系统可能清理它。

```json
{
  "last_updated": 1797165950,
  "matches": [
    {"id": 1, "name": "A vs B", "scheduled_at": "2026-12-13T12:00:00Z"},
    {"id": 2, "name": "C vs D", "scheduled_at": null}
  ]
}
```

时间戳为演示值，实际运行时取 Unix 秒。这个文件最外层是对象，里面的 `matches` 才是数组。

| 阶段 | 根节点 | 对应项目类型 |
|---|---|---|
| 接口原文 | `[...]` | `MatchList`，即 `Vec<Match>` |
| 带更新时间的缓存 | `{"last_updated": ..., "matches": [...]}` | `GameCache` |

[项目的 read_json](../src/json/mod.rs#L10) 从进程工作目录下的 `src/json/{游戏名}.json` 读取 `GameCache`。当前 [clients()](../src/clients/mod.rs) 最终返回 `Ok(())`，既没有把列表交给调用者，也没有把它写入文件。仅仅定义一个 `GameCache` 结构体不会创建文件。示例缓存使用精简字段，不能直接替代项目缓存。

### 用项目自己的模型练习缓存往返

下面的函数可放进使用项目模型的模块，参数 `matches` 来自真实项目的解析结果。练习时先只在内存中验证格式，避免覆盖任何现有缓存。

```rust
use crate::models::{GameCache, MatchList};

fn cache_round_trip(matches: MatchList) -> Result<GameCache, Box<dyn std::error::Error>> {
    let cache = GameCache {
        last_updated: std::time::UNIX_EPOCH.elapsed()?.as_secs(),
        matches,
    };
    let bytes = serde_json::to_vec_pretty(&cache)?;
    let restored: GameCache = serde_json::from_slice(&bytes)?;
    assert_eq!(restored.matches.len(), cache.matches.len());
    Ok(restored)
}
```

这里的 `matches` 被移动进 `cache.matches`，没有复制整个数组。若要写到磁盘，在生成 `bytes` 后增加下面这行即可。此片段使用固定教学文件名，重复执行会覆盖同名文件。

```rust
std::fs::write("demo-game-cache.json", &bytes)?;
```

要接入项目读取逻辑，需使用同一工作目录和约定的文件名，例如 `src/json/lol.json`。同步文件读写会占用当前线程，异步程序可以参考示例中的 `tokio::fs`。正式刷新缓存时，先把完整新数据写入同目录临时文件，成功后再替换旧文件，避免一次写入中断破坏可用缓存。

另一个容易混淆的地方是本仓库的 `lib.rs` 和 `main.rs` 都声明了 `models`。跨模块传递比赛时要统一类型来源。例如二进制统一引用 `lingxi_schedule::models`，避免把分别编译的两个 `Match` 当作同一个类型。

## 9. 自测

1. 收到 200，正文为 `[]`。循环打印几行比赛？如何安全地查看第一场？
2. 想先打印 JSON 再解析，应该调用几次 `res.text()`？
3. 为什么 `for m in matches` 之后无法把 `matches` 放进缓存？
4. 把示例的 `scheduled_at` 改成 `String`，第二场比赛会出现什么问题？
5. 要让 TUI 在请求函数结束后仍能显示比赛，需要永久存盘吗？

<details>
<summary>展开查看答案</summary>

1. 零行。用 `matches.first()` 得到 `None`，避免直接访问下标 0。
2. 一次。打印 `body` 后再用 `serde_json::from_str(&body)`。
3. 迭代器取得了所有权。改用 `for m in &matches`。
4. `null` 无法解析为字符串，整个数组解析失败。用 `Option<String>` 表达可缺失的时间。
5. 无需存盘。让请求函数返回 `Result<MatchList, Apperror>`，最后写 `Ok(matches)`，由 TUI 持有列表。需要跨进程重启保留时再存盘。

</details>

下次读到长链式调用时，从左到右标出每一步的返回类型。只要能解释 `RequestBuilder → Future → Result<Response, Error> → Response → String → Vec<Match>`，就能自己判断在哪一步打印、在哪里处理错误，以及该把哪个值交给 UI。
