# Fisch Wiki Desktop (`v1.2.1 Alpha2`)

非官方多语言 **Roblox Fisch** 桌面离线百科（基于 WebView2），支持 **繁體中文 / 简体中文 / English** 一键切换。

> 下载即用：请前往右侧 **Releases** 页面下载最新的 `FischWiki-1.2.1-Alpha2-all.exe`（Windows，内置全部离线图片资源，约 61 MB）。

## 主要功能

- **纯本地离线运行**：内置 1,657 种鱼类、287 支鱼竿、135 种鱼饵、407 种突变及 24 个百科栏目数据，无需联网即可浏览与检索。
- **本地季节轮换倒计时**：首页 1:1 复刻官方四季倒计时卡片（每季 9 小时 36 分钟 / `34560` 秒，基于 Unix 时间戳纯本地计算，零漂移）；支持悬停查看**本地时区**精确开始/结束时间、点击直达对应季节鱼类筛选、非首页顶栏实时倒计时胶囊与鱼类筛选栏当前季节标记。
- **鱼类图鉴 & 更新历史**：
  - 「常驻 / 限时 / 第二海域 / 全部」分组与稀有度、条件、地点多维筛选。
  - 自动聚合本地 212 个版本记录（`vCats`）与精选补丁说明，为 **1,641 / 1,657 种鱼类（99.0%）** 补齐可站内直跳的首次加入版本与更新历史。
  - 图鉴底部新增 **102 个版本**的鱼类「更新历史」滚动列表（含离线鱼类图标）。
  - 修复在攻略表里点击鱼类/鱼竿/突变图标误开旧版简陋页面的问题。
- **鱼竿图鉴 & 图集 & 更新历史**：
  - 8 维属性说明与切换栏、筛选排序表、控制条宽度可视化预览。
  - 恢复 42 种浅色突变的官方原始色调（移除导致发白的全局 `brightness(1.55)` 滤镜），修复 `Lullaby`、`Precision Rod`、`Remembrance`、`Seasons Rod` 漏色问题。
  - 底部新增官方 **Gallery 图集**（内置 3 张透明底离线 PNG）和 **93 个版本**的鱼竿「更新历史」（含离线鱼竿图标）。
- **鱼饵页面（1:1 还原官方 Wiki）**：
  - 信息框 + 紫色 `Category:Bait` 提示框、可折叠绿/黄/红鱼饵箱价格矩阵。
  - 保留率与效率表（精确来源配色、正白负红，且全部来源链接与 `获取方式` 均可站内跳转）。
  - 6 分页属性切换栏、3 栏「0 偏好鱼类」网格、4 行筛选栏（稀有度 / 箱子 / 来源 / 搜索）与整行稀有度底色可排序大表（修复异域彩虹渐变文字隐身问题）。
  - 底部内置 **53 个版本**的鱼饵「更新历史」。
- **版本历史目录**：收录 Fisch `1.0 – 2.14` 全部主要版本与补丁说明，支持站内精准定位高亮。

## 目录结构

```text
FischWikiDesktop/
├── web/                    # 前端页面与离线数据脚本（不含大型图片包）
│   ├── index.html
│   ├── home.js
│   ├── app.js
│   ├── wiki.css
│   ├── data.js / pages.js / readable.js / ...
│   ├── mark.svg
│   ├── lucide-license.txt
│   └── webview2-license.txt
├── assets/
│   └── rod-gallery/        # 鱼竿图集 3 张离线透明底 PNG
├── tools/
│   ├── repack_exe.js       # 将 web/ 与图集重新打包进 .exe 的 RCDATA 101 资源脚本
│   └── sync_wiki_offline.py # 原包附带的离线抓取脚本（面向旧版 31 目录与明文 JSON 格式 pages.js）
├── RELEASE_NOTES.md        # GitHub Release 发布说明
└── README.md
```

> 为了保持仓库轻量，约 60 MB 的离线图片资源（`img/`、`catch/`、`media/`）与最终 `.exe` 不提交到 Git 历史中，统一通过 **GitHub Releases** 分发。

## 重新打包 `.exe`

如果你修改了 `web/` 下的前端文件，可以使用 `tools/repack_exe.js` 原位回写到基础 `.exe` 中（需要 Node.js）：

```bash
node tools/repack_exe.js <base.exe> FischWiki-custom.exe 42 43
```

## 版权与致谢

- 作者：**@m1LL10N**
- 百科内容改编自 [Fischipedia · Official Fisch Wiki](https://fischipedia.org/wiki/Fisch_Wiki)（[CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)）
- 部分旧版图片来自 [Fisch Wiki](https://fisch.wiki/)（CC BY-SA 4.0）
- 图标库：[Lucide](https://lucide.dev/)（见 [web/lucide-license.txt](web/lucide-license.txt)，ISC License）
- 运行时组件：Microsoft Edge WebView2 Loader（见 [web/webview2-license.txt](web/webview2-license.txt)）
- 本项目为非官方粉丝整理工具，与 Roblox 及 Fisch 官方无隶属关系。
