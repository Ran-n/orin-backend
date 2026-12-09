// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 16:33:03.706738
//+ Revised: 	2026/11/29 22:38:40.900472
// -----------------------------------------------------------------------------

//! A scratch database, a fake clock, and requests to the router without a socket.

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use chrono::{DateTime, TimeDelta, Utc};
use http_body_util::BodyExt;
use orin_backend::server;
use orin_backend_accounts::Clock;
use orin_backend_database::Database;
use serde_json::{Value, json};
use sqlx::{Connection, PgConnection};
use tower::ServiceExt;

const ADMIN_URL: &str = "ORIN_BACKEND_TEST_DATABASE_URL";

/// A database of its own, dropped with the value.
pub struct ScratchDb {
    admin: String,
    name: String,
    pub url: String,
}

impl ScratchDb {
    pub async fn new() -> Self {
        let admin = std::env::var(ADMIN_URL).unwrap_or_else(|_| {
            panic!("set {ADMIN_URL} to a PostgreSQL URL whose user may create databases")
        });
        let name = format!("orin_test_{}", hex(&random()));
        let mut connection = PgConnection::connect(&admin)
            .await
            .expect("the test server");
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}")))
            .execute(&mut connection)
            .await
            .expect("a scratch database");
        connection
            .close()
            .await
            .expect("closing the admin connection");
        let base = admin.rsplit_once('/').expect("a URL with a database").0;
        let url = format!("{base}/{name}");
        Self { admin, name, url }
    }
}

impl Drop for ScratchDb {
    fn drop(&mut self) {
        let (admin, name) = (self.admin.clone(), self.name.clone());
        let dropped = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async {
                let mut connection = PgConnection::connect(&admin).await?;
                let sql = format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)");
                sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                    .execute(&mut connection)
                    .await?;
                connection.close().await
            })
        });
        if let Err(error) = dropped.join().expect("the drop thread") {
            eprintln!("scratch database {} was not dropped: {error}", self.name);
        }
    }
}

fn random() -> [u8; 8] {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let counter = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    (u64::try_from(nanos % u128::from(u64::MAX)).unwrap() ^ counter.rotate_left(32)).to_le_bytes()
}

static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A clock the test moves by hand.
pub struct FakeClock(Mutex<DateTime<Utc>>);

impl FakeClock {
    pub fn advance(&self, by: TimeDelta) {
        *self.0.lock().unwrap() += by;
    }
}

impl Clock for FakeClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// The service on a scratch database.
pub struct Service {
    pub db: ScratchDb,
    pub database: Database,
    pub clock: Arc<FakeClock>,
    router: Router,
}

/// An answer: status, headers, and the body as JSON (`null` when empty).
pub struct Answer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
    /// The body as sent, for answers that aren't JSON.
    pub bytes: Vec<u8>,
}

impl Service {
    pub async fn start() -> Self {
        Self::with_max_accounts(1_000).await
    }

    pub async fn with_max_accounts(max_accounts: i64) -> Self {
        let db = ScratchDb::new().await;
        let database = Database::connect(&db.url).unwrap();
        database.migrate().await.unwrap();
        let start = DateTime::<Utc>::from_timestamp(1_800_000_000, 0).unwrap();
        let clock = Arc::new(FakeClock(Mutex::new(start)));
        let state = orin_backend::state(database.clone(), max_accounts, clock.clone()).unwrap();
        Self {
            db,
            database,
            clock,
            router: server::router(state),
        }
    }

    /// A request to `path`, from the address `203.0.113.1` unless [`Call::from`] says otherwise.
    pub fn call(&self, method: Method, path: &str) -> Call<'_> {
        let request = Request::builder().method(method).uri(path);
        Call {
            router: &self.router,
            request,
            body: Body::empty(),
            address: "203.0.113.1".into(),
        }
    }

    /// `GET path` as the session `token`.
    pub async fn get(&self, path: &str, token: &str) -> Answer {
        self.call(Method::GET, path).token(token).send().await
    }

    /// Changes the password of the session `token`'s account.
    pub async fn change_password(&self, token: &str, current: &str) -> Answer {
        let body = json!({"current_password": current, "new_password": NEW_PASSWORD});
        let call = self.call(Method::PUT, "/v1/account/password");
        call.token(token).json(body).send().await
    }

    /// Registers `username` with a good password; returns the token and the recovery code.
    pub async fn register(&self, username: &str) -> (String, String) {
        let answer = self
            .call(Method::POST, "/v1/accounts")
            .json(credentials(username))
            .send()
            .await;
        assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.body);
        let text = |key: &str| answer.body[key].as_str().unwrap().to_owned();
        (text("token"), text("recovery_code"))
    }

    pub async fn sign_in(&self, username: &str, password: &str) -> Answer {
        let body = json!({"username": username, "password": password, "device_name": "Laptop"});
        self.call(Method::POST, "/v1/sessions")
            .json(body)
            .send()
            .await
    }

    /// How many rows `table` holds.
    pub async fn rows(&self, table: &str) -> i64 {
        let mut connection = PgConnection::connect(&self.db.url).await.unwrap();
        let sql = format!("SELECT count(*) FROM {table}");
        let count = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&mut connection)
            .await
            .unwrap();
        connection.close().await.unwrap();
        count
    }
}

/// A request being built.
pub struct Call<'a> {
    router: &'a Router,
    request: axum::http::request::Builder,
    body: Body,
    address: String,
}

impl Call<'_> {
    pub fn token(mut self, token: &str) -> Self {
        self.request = self
            .request
            .header("authorization", format!("Bearer {token}"));
        self
    }

    pub fn json(mut self, body: Value) -> Self {
        self.request = self.request.header("content-type", "application/json");
        self.body = Body::from(body.to_string());
        self
    }

    /// A raw body of `content_type`, such as a picture.
    pub fn bytes(mut self, content_type: &str, body: Vec<u8>) -> Self {
        self.request = self.request.header("content-type", content_type);
        self.body = Body::from(body);
        self
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.request = self.request.header(name, value);
        self
    }

    /// From `address`, as the tunnel's `CF-Connecting-IP` names it.
    pub fn from(mut self, address: &str) -> Self {
        address.clone_into(&mut self.address);
        self
    }

    pub async fn send(self) -> Answer {
        let request = self
            .request
            .header("cf-connecting-ip", self.address)
            .body(self.body)
            .unwrap();
        answer(self.router.clone().oneshot(request).await.unwrap()).await
    }
}

pub const PASSWORD: &str = "correct horse battery";
pub const NEW_PASSWORD: &str = "a brand new password";

/// The token a sign-in answered with.
pub fn token_of(answer: &Answer) -> String {
    answer.body["token"].as_str().unwrap().to_owned()
}

pub fn credentials(username: &str) -> Value {
    json!({"username": username, "password": PASSWORD, "device_name": "Laptop"})
}

pub async fn answer(response: axum::response::Response) -> Answer {
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();
    let json = headers
        .get("content-type")
        .is_some_and(|kind| kind.as_bytes().starts_with(b"application/json"));
    let body = if json {
        serde_json::from_slice(&bytes).unwrap()
    } else {
        Value::Null
    };
    Answer {
        status,
        headers,
        body,
        bytes,
    }
}

/// A real PNG of `width` x `height`.
pub fn png_of(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    let pixels = vec![90; usize::try_from(width * height).unwrap()];
    writer.write_image_data(&pixels).unwrap();
    writer.finish().unwrap();
    bytes
}

/// The error code of an error answer.
pub fn code(answer: &Answer) -> &str {
    answer.body["error"]["code"].as_str().unwrap_or("")
}
