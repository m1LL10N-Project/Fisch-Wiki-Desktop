# Fisch Wiki Desktop (`v1.2.1 Alpha4`)

非官方多语言 **Roblox Fisch** 桌面离线百科（基于 WebView2），支持 **繁體中文 / 简体中文 / English** 一键切换。

> 下载即用：请前往右侧 **Releases** 页面下载最新的 `FischWiki-1.2.1-Alpha4-Latest.exe`（Windows 64 位，内置完整离线高清资源，约 `64.63 MB`）。

## 主要功能

- **纯本地离线运行**：内置 **1,657** 种鱼类、**292** 支鱼竿（含全部 5 支 `v2.15` 新竿）、**14** 支鱼叉、**135** 种鱼饵、**407** 种突变及 **24** 个百科栏目，无需联网即可浏览与检索。
- **292 支鱼竿 1:1 对齐官方 Wiki + 本地全高清图**：
  - 新增 `rodWikiAll.js` 离线数据包，无损补齐全部 292 支鱼竿的抛线距离（`292/292`）、菜单/浮标配色（`290/292`）、视觉特效（`203`）、引语（`292/292`）、多段概览、图鉴提示（`279`）、多状态控制条预览（`18` 支 + `▶ / ◀` 双向箭头 + GPU 中心展开动画与 `↻` 重播按钮）、带版本号分组着色推荐附魔（`256` 支）、玩法说明（`58`）、趣闻（`72`）与更新历史（`292/292`，修复 `rate changed` 等写法共 185 处可跳转突变链接）。
  - 全部 **292** 支鱼竿图标已升级为**本地官方最高清晰度透明 WebP**（最高 `520px`，自动裁切透明边距），并在 `.rodPicWrap` 居中容器内按原比例清晰呈现。
  - **鱼竿精通 / Mastery**：覆盖全部 **59** 支含精通系统的鱼竿与 **126** 张 `96px` 离线奖励图标。
- **游戏版本 `2.16`（2.16.0 小型更新）与 `2.15`（冰封熔炉）完整数据**：收录 `2.16.0`（9 个词缀附魔、商店皮肤 `Pengwimpy`、温暖鱼竿列表、`Hades' Soul-Scythe` 数值同步等）及 `2.15.3.1 – 2.15.0` 全部补丁，版本历史范围扩展至 `1.0 – 2.16`，支持 `verLinkify` 离线直跳。
- **全面中文化润色**：覆盖全部 292 支鱼竿推荐附魔与替补遗物提示、18 支多状态控制条条件、279 条图鉴提示，修复常见机翻错译（`Hades' Soul-Scythe` / `Astraeus Serenade` / `Tryhard Rod` / 精通任务 `fish` 等）与 `2.16` 词缀中文标签。
- **主题系统 & 统一设置弹窗**：顶栏单一 `⚙ 设置` 入口整合「语言切换」「8 套精选暗色预设主题」「自定义主题工作室」与「自定义壁纸（IndexedDB 离线持久化 + 一键根据壁纸取色）」。
- **平滑 UI 动画与动效**：单层 GPU 合成双栏入场、首页与列表轻量错峰延迟、折叠详情平滑下拉、跳转高亮两拍脉冲，无 `backdrop-filter` / `content-visibility` / 交互悬停位移，完整兼容 `prefers-reduced-motion`。
- **GitHub Releases 自动更新检查**：在「软件更新日志」页支持手动检查更新与每日静默自动检测，内置重试与 `ungh.cc` 只读兜底。
- **鱼类图鉴、鱼饵页、鱼叉页与本地季节倒计时**：完整保留 1,641 种鱼类更新历史、1:1 鱼饵页、14 支高清鱼叉与制作配方框（9 种材料全链路跳转）及 9 小时 36 分本地季节轮换倒计时。

## 目录结构

```text
FischWikiDesktop/
├── web/                    # 前端页面与离线数据脚本（不含大型图片包）
│   ├── index.html
│   ├── home.js
│   ├── app.js
│   ├── wiki.css
│   ├── data.js / pages.js / readable.js / versionsData.js / wikiDetails.js
│   ├── rodMasteryData.js   # 59 支鱼竿精通数据
│   ├── rodWikiAll.js       # 292 支鱼竿官方 Wiki 详情数据
│   ├── mutation.js / mutationData.js / zhDict.js
│   ├── mark.svg
│   ├── lucide-license.txt
│   └── webview2-license.txt
├── assets/
│   └── rod-gallery/        # 鱼竿图集 3 张离线透明底 PNG
├── tools/
│   ├── repack_exe.js       # 轻量原位回写 RCDATA 101 脚本
│   ├── repack_hd_rods.js   # 标准 PE32+ .rsrc 扩展打包脚本（重定位 VS_VERSION_INFO 与 .reloc）
│   └── sync_wiki_offline.py # 离线抓取脚本（面向旧版格式）
├── RELEASE_NOTES.md        # GitHub Release 发布说明
└── README.md
```

> 为了保持仓库轻量，离线图片资源（`img/`、`catch/`、`media/`）与最终 `.exe` 不提交到 Git 历史中，统一通过 **GitHub Releases** 分发。

## 重新打包 `.exe`

修改 `web/` 下的前端文件后，可用 `tools/repack_hd_rods.js`（支持自动扩展 `.rsrc` 节区）或 `tools/repack_exe.js`（原位回写）重新打包（需要 Node.js）。

## 版权与致谢

- 作者：**@m1LL10N**
- 仓库：[m1LL10N-Project/Fisch-Wiki-Desktop](https://github.com/m1LL10N-Project/Fisch-Wiki-Desktop)
- 百科内容改编自 [Fischipedia · Official Fisch Wiki](https://fischipedia.org/wiki/Fisch_Wiki)（[CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)）
- 部分旧版图片来自 [Fisch Wiki](https://fisch.wiki/)（CC BY-SA 4.0）
- 图标库：[Lucide](https://lucide.dev/)（见 [web/lucide-license.txt](web/lucide-license.txt)，ISC License）
- 运行时组件：Microsoft Edge WebView2 Loader（见 [web/webview2-license.txt](web/webview2-license.txt)）
- 本项目为非官方粉丝整理工具，与 Roblox 及 Fisch 官方无隶属关系。
