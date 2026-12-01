use server::{
    AppState, app,
    auth::{Auth, ProviderUrls},
    config::Config,
    db::{Db, default_db_path},
    secrets::{Keys, Secrets},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    let mut state = AppState::new(config);
    match open_auth() {
        Ok(auth) => state = state.with_auth(auth),
        Err(error) => eprintln!("accounts disabled, guest play only: {error}"),
    }
    axum::serve(listener, app(state)).await?;
    Ok(())
}

fn open_auth() -> Result<Auth, Box<dyn std::error::Error>> {
    let keys = Keys::load_or_create(&Keys::default_dir())?;
    let db = Db::open(&default_db_path(), keys.hmac)?;
    Ok(Auth::new(
        db,
        Secrets::load_default(),
        ProviderUrls::default(),
    ))
}
