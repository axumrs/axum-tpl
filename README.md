# AXUM 项目模版

基于 axum（0.8）+ sqlx（0.9，PostgreSQL）+ tokio 的 Rust Web 服务端模板，基于 Rust Edition 2024，由 cargo-generate 生成。

## 使用方法

```bash
cargo generate --git https://github.com/axumrs/axum-tpl
```

你也可以通过 `--name 你的项目名` 来传递项目的名字，比如：

```bash
# 本例中，项目名为 my_app
cargo generate --git https://github.com/axumrs/axum-tpl --name my_app
```

> 提示：创建完项目之后，记得运行目录清理脚本，比如在 Linux 中运行 `bash cleanup.sh`

## 模板特性与交互选项

生成项目时可通过 `cargo-generate` 按需开启或关闭以下特性：

- `use_db`：是否使用数据库（sqlx + PostgreSQL）。

- `use_embed`：是否启用 `rust-embed` 与 `mime_guess` 静态资源嵌入（对应 `src/asset.rs`）。

- `use_uuid`：是否启用 `uuid`（`v7`、`serde`）及 `sqlx` 的 `uuid` feature。

- `use_chrono`：是否启用 `chrono`（`serde`）及 `sqlx` 的 `chrono` feature。

- `use_json`：是否启用 `serde_json` 及 `sqlx` 的 `json` feature。

- `use_askama`：是否启用 `askama` 模板引擎（对应 `templates/` 目录）。

## 目录结构

```
├── Cargo.toml
├── cargo-generate.toml
├── .cargo-generate-hooks/
│   └── post_generate.rhai
└── src/
    ├── main.rs      # Tokio 多线程运行时构建、任务编排与 Ctrl+C 优雅关机
    ├── lib.rs       # 模块声明、重导出与 Result 别名
    ├── startup.rs   # 配置加载、日志初始化、数据库连接池创建
    ├── config.rs    # 配置的数据结构与加载优先级逻辑
    ├── cpu.rs       # 环境变量覆盖 + Linux cgroup 配额 + 逻辑核心数探测
    ├── state.rs     # AppState 与 ArcAppState 共享状态定义
    ├── router.rs    # Axum 路由装配
    ├── error.rs     # 统一错误类型与 IntoResponse 实现
    └── asset.rs     # 内嵌静态资源处理器（use_embed 控制）
```

## 快速开始

### 配置

直接复制 `.env.example` 到 `.env` 文件，然后根据需要修改配置；或者复制 `config.example.toml` 到 `config.toml` 文件，然后根据需要修改。或者，直接在启动应用时，通过 Shell 直接传递环境变量。

`.env` 和 `config.toml` 二选一，如果 `config.toml` 存在，那它会覆盖 `.env` 中的配置或者通过 Shello 直接传递的环境变量。

### 日志级别

直接通过 `RUST_LOG` 环境变量控制，如果没有提供，会回退到 `info,你的项目名称=debug`。如果你要定义日志级别，以下示例配置供你参考：

```
# 假设项目名是 my_app
RUST_LOG=info,my_app=debug,sqlx=warn cargo run
```

### 线程数

为了高效利用容器、VPS等环境的真实 CPU 算力，我们创建 tokio 运行时，指定了线程数。你可以通过 `APP_WORKER_THREADS` 或 `WORKER_THREADS` 环境变量来指定。如果没有指定，我们会：

1. 在 Linux 下尝试读取 cgroup v2（`/sys/fs/cgroup/cpu.max`）或 cgroup v1 配额并向上取整
2. 如果上一步无法获取正确的值（或者不是在 Linux 服务器里运行），回退到 `std::thread::available_parallelism()`（至少为 `1`）

> 通常不需要指定，只是预留了手动指定的途径，以便于调优

### 支持优雅关机

我们为 axum 实现了优雅关机，为了便于演示，里面还有一个用于演示的任务，实际开发中，你可以把该演示任务删除，只保留 web 服务即可。

## 特别说明

- `.cargo-generate-hooks`：由 cargo-generate 在生成项目阶段执行 hooks 时使用。为减少生成过程中的额外交互确认，脚本中未强制自动删除该目录；生成后的项目不会受其影响，如需保持目录整洁可安全地删除。
- `cleanup.*`：用于清理生成的项目，因为本模板内置了一些功能，如果你关闭了某些功能，而那些功能所需要的目录、文件还存在，通过这个脚本就可以进行快速清理
    - `cleanup.sh`：用于在 Linux/WSL/Mac 环境中使用：`bash cleanup.sh`
    - `cleanup.ps1`：用于在 Windows 环境中使用

## 使用示例

```
cargo generate --git https://github.com/axumrs/axum-tpl --name my_app
💡 tip: a new interactive UI is coming. Try it early:
     cargo generate --try-new-ui

🔸   Destination: /tmp/my_app
🔸   project-name: my_app
✔ 🤷   是否启用数据库(sqlx+PostgreSQL)？ · yes
✔ 🤷   是否开启 rust-embed 支持？ · yes
✔ 🤷   是否开启 uuid(v7) 支持？ · yes
✔ 🤷   是否开启 chrono 支持？ · yes
✔ 🤷   是否开启 json 支持？ · yes
✔ 🤷   是否使用 askama 模版引擎 · yes
```