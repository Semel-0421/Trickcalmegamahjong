use server::{
    AppState, app,
    auth::Auth,
    config::Config,
    db::Db,
    secrets::{self, Secrets},
};
use std::sync::{Arc, Mutex};

/// Social login when a provider is configured; otherwise (or on any setup error)
/// the guest game runs without it.
fn build_auth() -> Option<Auth> {
    let path = secrets::default_path();
    let secrets = match Secrets::load_from(&path, |k| std::env::var(k).ok()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("auth: off (secrets: {e})");
            return None;
        }
    };
    let (google, kakao) = (secrets.google_enabled(), secrets.kakao_enabled());
    if !google && !kakao {
        eprintln!("auth: off");
        return None;
    }
    let root = path.parent()?.to_path_buf();
    let setup = || -> Result<Auth, Box<dyn std::error::Error>> {
        let data = root.join("data");
        std::fs::create_dir_all(&data)?;
        let db = Db::open(&data.join("trickcal.db"))?;
        let keys = secrets::load_or_create_keys(&root)?;
        Ok(Auth::new(secrets, keys.hmac, Arc::new(Mutex::new(db))))
    };
    match setup() {
        Ok(auth) => {
            eprintln!("auth: google={google} kakao={kakao}");
            Some(auth)
        }
        Err(e) => {
            eprintln!("auth: off (setup failed: {e})");
            None
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    let mut state = AppState::new(config);
    if let Some(auth) = build_auth() {
        state = state.with_auth(auth);
    }
    axum::serve(listener, app(state)).await?;
    Ok(())
}
