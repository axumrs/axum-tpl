use {{crate_name}}::{AppState, router, startup, cpu};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

/// 应用程序入口
async fn run() -> anyhow::Result<()> {
    let cfg = startup::load_config()?;
    startup::init_log();
    {% if use_db -%}
    let pool = startup::connect_database(&cfg.db.dsn, cfg.db.max_conns).await?;
    {%- endif %}
    let addr = cfg.addr.clone();
    let listener = TcpListener::bind(&addr).await?;
    {% if use_db -%}
    let state = AppState::new_arc(cfg, pool);
    {%- else -%}
    let state = AppState::new_arc(cfg);
    {%- endif %}

    let token = CancellationToken::new();
    let web_token = token.clone();
    let greeting_token = token.clone();

    // WEB 服务
    let mut web_handle = tokio::spawn(async move {
        {% if use_embed -%}
        let app = router::new(state).fallback({{crate_name}}::asset::static_handler);
        {%- else -%}
        let app = router::new(state);
        {%- endif %}
        tracing::info!("{:?} 服务运行于 http://{addr}", env!("CARGO_BIN_NAME"));
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                web_token.cancelled().await;
            })
            .await
    });

    // 用于测试的服务
    let mut greeting_handle = tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(3));
        loop {
            tokio::select! {
                _ = greeting_token.cancelled() => {
                    tracing::info!("GREETING 服务收到退出信号");
                    break;
                }
                _ = interval.tick() => {
                    tracing::info!("Hello, world!");
                }
            }
        }
    });

    let mut web_res = None;

    tokio::select! {
        res = &mut web_handle => {
            tracing::info!("WEB 服务已停止");
            token.cancel();
            web_res = Some(res);
        }
        _ = &mut greeting_handle => {
            tracing::info!("GREETING 服务已停止");
            token.cancel();
        }
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("接收到 Ctrl+C 信号，停止所有服务");
            token.cancel();
        }
    }

    // 等待未完成的任务收尾
    if web_res.is_none() {
        web_res = Some(web_handle.await);
    }
    let _ = greeting_handle.await;

    // 转换并传播 WEB 服务结果
    if let Some(res) = web_res {
        match res {
            Ok(Ok(())) => {}
            Ok(Err(err)) => return Err(err.into()),
            Err(join_err) => return Err(join_err.into()),
        }
    }

    Ok(())
}

fn main() -> anyhow::Result<()> {
    let workers = cpu::resolve_worker_threads(&["APP_WORKER_THREADS", "WORKER_THREADS"]);
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(workers)
        .thread_name(env!("CARGO_CRATE_NAME"))
        .enable_all()
        .build()?
        .block_on(run())
}

