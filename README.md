# Fisch Wiki Desktop (`v1.2.1 Alpha5`)

非官方多语言 **Roblox Fisch** 桌面离线百科（纯 Rust 单进程 + WebView2），支持 **繁體中文 / 简体中文 / English** 一键切换。

> 下载即用：请前往右侧 **Releases** 页面下载最新的 `FischWiki-1.2.1-Alpha5-Rust.exe`（Windows 64 位，免 .NET 运行时，内置完整离线高清资源，约 `87.48 MB`，热启动约 `1.7 s`）。

## 主要功能

- **纯 Rust 统一单进程桌面版 + 零闪烁启动卡片**：
  - 零第三方 crate 依赖重写 Win32 + GDI+ + WebView2 统一单进程壳，内嵌全部 **3,825** 个离线资源与高清标题栏／任务栏小鱼图标。
  - 逐像素抗锯齿 `UpdateLayeredWindow` 居中启动卡片，支持悬浮光尘、双层同心涟漪、循环斜向扫光、真双色渐变呼吸外框、全静态 GDI+ 资源缓存与 `dt` 帧率无关步进；启动全程零黑框闪现，首页真实渲染完成后平滑淡入。
  - **实时主题与深浅色同步**：通过 WebView2 桥接同步主题配色与深／浅色模式到启动卡片及 Windows 系统标题栏（已修复 Windows 10 22H2 切换深浅色标题栏不同步变色，兼容 Win11 标题栏着色）。
  - **自动清理旧缓存**：启动后在后台静默清理过期 `r_*` 及遗留旧版缓存目录，严格保护 `Profile` 用户配置与活跃版本目录；`256 KB` 缓冲解压冷启动提速约 `14.7%`。
- **纯本地离线运行**：内置 **1,657** 种鱼类、**292** 支鱼竿（含全部 5 支 `v2.15` 新竿）、**14** 支鱼叉、**135** 种鱼饵、**407** 种突变、**357** 艘船只、完整地点与 **24** 个百科栏目，无需联网即可浏览与检索。
- **292 支鱼竿、地点、船只、鱼叉枪与天气 1:1 对齐官方 Wiki**：
  - 鱼竿详情完整补齐抛线距离、配色、特效、引语、多段概览、图鉴提示、多状态控制条（含 GPU 中心展开与 `↻` 重播按钮）、推荐附魔、精通（59 支）与更新历史，全部采用本地透明高清 WebP 图标。
  - **天气栏目 1:1 还原官方 Wiki**：新增 `weatherWikiHtml.js`（`121.9 KB`）与 `weatherWikiZh.js`（114 段无损正文 + 204 条术语），补齐 99 张 2× 高清图标、15 段暗色音频、主宰天气、星界异象、环境修正、小型修正事件与实时动态季节条。
  - **鱼价计算器升级**：下拉列表顶部实时显示总数（`1,847` 种鱼 / `410` 种突变），支持滚动加载更多与点击分批浏览。
- **游戏版本 `2.16` 与 `2.15` 完整数据**：收录 `2.16.0`（9 个词缀附魔、商店皮肤 `Pengwimpy`、温暖鱼竿列表、`Hades' Soul-Scythe` 数值同步等）及 `2.15.3.1 – 2.15.0` 全部补丁，支持 `verLinkify` 离线直跳。
- **15 款精选主题 + 深／浅色模式 + 动态主题效果**：
  - 顶栏「设置」左侧新增一键**深色／浅色模式**切换按钮，采用 **View Transitions API 圆形扩散揭幕**（`520ms cubic-bezier(.4,0,.2,1)`）。
  - 主题工作室升级 **`5 × 3` 对称网格 15 款预设**（新增极地极光、流金深渊、亚特兰蒂斯、火山熔核、月夜潮汐、珊瑚礁境、幽冥黑曜），全部通过 **WCAG 自动对比度校准**（浅色 ≥ AA、深色 ≥ AAA），并修复浅色模式下版本 `2.15 / 2.16` 卡片按钮与日光四季面板适配。
  - 新增底层流动极光氛围层（`#fwThemeAura`）、顶栏双色流光束、选中主题卡呼吸描边、点击波纹与预览扫光，支持自定义配色、圆角、字体大小、透明度和本地壁纸（IndexedDB 持久化 + 一键根据壁纸取色）。
- **流畅 GPU 动效与帧率深度优化**：
  - 移除强制同步重排（`void offsetWidth`），改为 `requestAnimationFrame` 调度；消除常驻 `box-shadow` 与 `drop-shadow` 连续重绘，全面采用 `translate3d` / `opacity` GPU 合成、`contain: layout style` 与 `overscroll-behavior: contain`。
  - 地点与船只约 `16.0 MB` 离线详情数据包改为后台闲置预载＋按需加载，首屏同步 JS 体积骤降 **68%**（`23.7 MB → 7.7 MB`）；`wiki.css` 非阻塞 preload + 内联 `mark.svg` 实现首帧秒现。
  - 完整兼容 `prefers-reduced-motion: reduce`，无 `backdrop-filter` / `content-visibility` / 卡片悬停位移。
- **GitHub Releases 自动更新检查**：在「软件更新日志」页支持手动检查更新与每日静默自动检测，内置重试与 `ungh.cc` 只读兜底。

## 目录结构

```text
FischWikiDesktop/
├── rust/                     # 纯 Rust 单进程桌面壳（零第三方依赖）
│   ├── Cargo.toml / Cargo.lock
│   ├── pack_rust_bundle.js   # 将离线图鉴打包附加为独立单文件 EXE（FWRSBND1）
│   ├── assets/
│   │   └── fish_logo_256.png # 内嵌图标与启动卡片徽章
│   └── src/
│       ├── main.rs           # 单实例、主窗口、启动卡片与生命周期调度
│       ├── splash.rs         # GDI+ + UpdateLayeredWindow 启动卡片与资源全缓存
│       ├── webview.rs        # 动态加载 WebView2Loader.dll + 原生 COM + 主题同步桥
│       ├── bundle.rs         # 内嵌离线包检测／解压与后台自动清理旧缓存
│       └── win32.rs          # Win32 / DWM（Win10/11 标题栏深浅色即时重绘） / GDI+ 绑定
├── web/                      # 最新前端核心文件（不含大型图片包）
│   ├── index.html
│   ├── app.js
│   └── wiki.css
└── README.md
```

> 为了保持仓库轻量，离线图片/音频资源（`img/`、`catch/`、`media/`）与最终 `.exe` 不提交到 Git 历史中，统一通过 **GitHub Releases** 分发。

## 编译与重新打包 `.exe`

1. 安装 `stable-x86_64-pc-windows-gnu`（minimal profile，自带链接器，无需安装 VS Build Tools）：

```powershell
rustup-init.exe --default-host x86_64-pc-windows-gnu --default-toolchain stable --profile minimal -y
```

2. 编译 Rust 壳（输出约 `360 KB`）：

```powershell
cd rust
cargo build --release
```

3. 打包为独立单文件 `.exe`（需要 Node.js 与本机 `%LOCALAPPDATA%\FischWikiDesktop\bx` 离线图鉴资源）：

```powershell
node pack_rust_bundle.js
```

## 版权与致谢

- 作者：**@m1LL10N**
- 仓库：[m1LL10N-Project/Fisch-Wiki-Desktop](https://github.com/m1LL10N-Project/Fisch-Wiki-Desktop)
- 百科内容改编自 [Fischipedia · Official Fisch Wiki](https://fischipedia.org/wiki/Fisch_Wiki)（[CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)）
- 部分旧版图片来自 [Fisch Wiki](https://fisch.wiki/)（CC BY-SA 4.0）
- 图标库：[Lucide](https://lucide.dev/)（ISC License）
- 运行时组件：Microsoft Edge WebView2 Loader
- 本项目为非官方粉丝整理工具，与 Roblox 及 Fisch 官方无隶属关系。
