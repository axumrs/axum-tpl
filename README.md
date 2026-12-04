# AXUM 项目模版

使用方法：

```bash
cargo generate --git https://github.com/axumrs/axum-tpl
```

示例：

```
➜  /tmp cargo generate --git https://github.com/axumrs/axum-tpl
💡 tip: a new interactive UI is coming. Try it early:
     cargo generate --try-new-ui

🤷   Project Name: hello-world
🔸   Destination: /tmp/hello-world
🔸   project-name: hello-world
✔ 🤷   是否开启 rust-embed 支持？ · yes
✔ 🤷   是否开启 uuid(v7) 支持？ · yes
✔ 🤷   是否开启 chrono 支持？ · yes
✔ 🤷   是否开启 json 支持？ · yes
[001/016]   Done: .gitignore                                                                                            [002/016]   Done: Cargo.lock                                                                                            [003/016]   Done: Cargo.toml                                                                                            [004/016]   Done: LICENSE                                                                                               [005/016]   Done: README.md                                                                                             [006/016]   Done: assets/.gitkeep                                                                                       [007/016]   Done: assets                                                                                                [008/016]   Done: src/asset.rs                                                                                          [009/016]   Done: src/config.rs                                                                                         [010/016]   Done: src/error.rs                                                                                          [011/016]   Done: src/lib.rs                                                                                            [012/016]   Done: src/main.rs                                                                                           [013/016]   Done: src/router.rs                                                                                         [014/016]   Done: src/startup.rs                                                                                        [015/016]   Done: src/state.rs                                                                                          [016/016]   Done: src
🔸   Moving generated files into: /tmp/hello-world
🔸   Formatting the generated files
🔸   Initializing a fresh Git repository
✨   Done! New project created /tmp/hello-world
```

## 配置

支持 TOML 文件（`config.toml`）、`.env` 文件和直接给出环境变量来配置。选择其中一种就行。创建项目之后，你可以直接修改 `.env.example` 或者 `config.example.toml` 文件名即可，记得把配置改成你实际配置。 
