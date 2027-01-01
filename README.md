# Fisch Wiki Desktop v1.2.1 Alpha5 (Rust) 源码包

纯 Rust（零第三方 crate 依赖）Win32 + GDI+ + WebView2 统一单进程桌面壳 + 最新前端核心源码。

## 目录结构
- `rust/`
  - `Cargo.toml` / `Cargo.lock`：Release 构建配置（`opt-level = "s"`、LTO、strip，零外部 crate）
  - `src/main.rs`：单实例、主窗口、启动卡片与生命周期调度
  - `src/splash.rs`：GDI+ + `UpdateLayeredWindow` 逐像素抗锯齿居中卡片（悬浮光尘、双层涟漪、循环扫光、真双色渐变外框、资源全缓存）
  - `src/webview.rs`：动态加载 `WebView2Loader.dll` + 原生 COM 封装 + 实时主题／深浅色同步桥
  - `src/bundle.rs`：`FWRSBND1` 内嵌离线包检测／解压与后台自动清理旧缓存
  - `src/win32.rs`：精简 Win32 / DWM（含 Win10 22H2 标题栏深浅色即时重绘） / GDI+ 动态绑定
  - `assets/fish_logo_256.png`：内嵌图标与启动徽章
  - `pack_rust_bundle.js`：将本地离线图鉴资源打包附加为独立单文件 EXE
- `web/`
  - `index.html` / `app.js` / `wiki.css`：最新 v1.2.1 Alpha5 前端核心（含 15 款主题、WCAG 自动对比度、流动极光氛围层、浅色模式修复与更新日志）

## 编译方式
1. 安装 `stable-x86_64-pc-windows-gnu`（minimal profile，自带链接器，无需 VS Build Tools）：
   ```powershell
   rustup-init.exe --default-host x86_64-pc-windows-gnu --default-toolchain stable --profile minimal -y
   ```
2. 编译 Rust 壳（输出约 360 KB）：
   ```powershell
   cd rust
   cargo build --release
   ```
3. 打包独立单文件 EXE（需本机存在 `%LOCALAPPDATA%\FischWikiDesktop\bx` 离线图鉴资源）：
   ```powershell
   node pack_rust_bundle.js
   ```
