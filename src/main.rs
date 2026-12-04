use {{crate_name}}::{AppState, router, startup};
use tokio::net::TcpListener;

/// 应用程序入口
async fn app_entrance() -> anyhow::Result<()> {
    let cfg = startup::load_config()?;
    startup::init_log(&cfg.log);
    let pool = startup::connect_database(&cfg.db.dsn, cfg.db.max_conns).await?;
    let addr = cfg.addr.clone();

    let listener = TcpListener::bind(&addr).await?;

    let state = AppState::new_arc(cfg, pool);
    let app = router::new(state);

    tracing::info!("{:?} 服务运行于 http://{addr}", env!("CARGO_BIN_NAME"));
    axum::serve(listener, app).await?;

    Ok(())
}

fn main() -> anyhow::Result<()> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(num_cpus::get())
        .thread_name(env!("CARGO_CRATE_NAME"))
        .enable_all()
        .build()?
        .block_on(app_entrance())
}
