# Phi-TKC

![Phi-TKC 标志](arts/phi-tklogo.png)

**将 Phigros 谱面渲染成视频。** 导入谱面后即可预览，调整画面、音频和编码设置，再导出玩法录像、节奏解析视频或用于剪辑的素材。可以在本机操作，也可以让另一台电脑完成渲染。

[![下载 Phi-TKC](https://img.shields.io/badge/Download-Latest_Release-blue?style=for-the-badge)](https://github.com/CMDBookDevelope/Phi-TKC/releases/latest)

[中文使用手册](https://cmdbookdevelope.github.io/phi-tkc/) · [版本变更](https://cmdbookdevelope.github.io/phi-tkc/#/changelog) · [功能亮点](#功能亮点) · [快速开始](#快速开始) · [远程渲染](#远程渲染) · [命令行](#命令行) · [源码构建](#源码构建)

## 功能亮点

- **谱面预览与批量渲染**。导入 `.pez` 等谱面包，预览后可保存渲染预设、提交任务并查看进度。兼容含小数 `linkgroup` 的 RPE 谱面，也能渲染噪域（`blockAreaList`）和受支持的谱面着色器。
- **桌面与 iPad 工作台**。窗口足够宽时，可用分类转轮切换渲染设置，同时查看谱面封面和信息。支持鼠标滚轮、键盘或触摸操作，窄屏使用紧凑布局。
- **玩法画面与节奏解析**。可调整流速、音符大小、手序拆分、噪域与游戏 UI 的叠放顺序。节奏解析可在输出画面下方添加同步时间线，显示 BPM、节拍线和所选音符类型。没有 BPM 列表时可尝试从音频估算，时间线流速可独立调整。
- **视频与音频导出**。可选 H.264、HEVC、AV1 和 ProRes MOV。HDR 支持 Rec.2100 PQ / HLG 及分层亮度设置，也可使用带 Alpha 的 ProRes 配置导出透明素材。支持 LPCM 和 ALAC 的桌面渲染器可将无损音轨写入 MOV，移动端可连接支持这两种编码的远程服务器。8K、HDR、Alpha 和硬件编码各有平台、驱动及设备限制。
- **玻璃外观**。在客户端和 WebUI 的设置中，可分别调整玻璃透明度（模糊倍率）与玻璃染色强度。两项范围均为 `0–3`，默认 `1`。
- **图形与编码加速**。桌面可使用 Vulkan 渲染。Windows 和 Linux 上的 Vulkan ProRes 编码取决于 FFmpeg、驱动和设备探测结果，Apple 平台使用原生媒体管线。桌面可运行 `Phi-TKC --encoder-diagnostics` 查看本机编码能力。
- **本地渲染与诊断**。受支持的移动设备可使用本机原生渲染或连接远程渲染器，并通过系统相册或分享功能处理导出结果。桌面会保存应用设置，桌面和移动端均提供本机崩溃诊断。移动端可分享最近一次崩溃的日志。
- **无头与远程渲染**。在 Linux 无图形会话环境中也可以通过 CLI 渲染。桌面 HTTP 服务提供 WebUI，浏览器可配置任务、查看进度、在线预览及下载成片。

## 快速开始

1. 从发布页选择与系统和架构匹配的版本。桌面 CI 提供 Windows x64、Linux x64 和 Apple Silicon macOS 构建。移动 CI 提供 Android arm64 APK 和需要自行签名的 iOS / iPadOS IPA。每个版本的实际产物以发布页为准。
2. 启动 Phi-TKC，导入谱面包并核对谱面信息。
3. 在渲染设置中选择画幅、帧率和画面效果。可先预览谱面，再提交渲染。
4. 在任务页查看进度。完成后打开本机文件或下载远程结果。

本地预览和导出时，打开「谱面着色器」即可应用谱包根目录 `extra.json` 中的特效。默认开启，旧预设保留原来的禁用状态。噪域独立开关。SDR 下如需让计分和连击避开局部特效，请开启「UI显示在噪域上层」。全局特效仍可作用于这些元素。命令行可用 `--no-effect` 跳过特效，用 `--ui-above-ba` 将 UI 放在噪域上层。

常规诊断日志默认关闭。需要排查故障时，可在设置中管理日志。移动端启动时若检测到上一次崩溃，也可从提示中导出诊断日志。

## 远程渲染

在桌面应用的「设置 → 渲染服务器」启动服务，也可以通过命令行启动。

```bash
# 默认监听本机，启动日志会显示生成的令牌
Phi-TKC server

# 在可信局域网开放服务
Phi-TKC server --host 0.0.0.0 --port 6787
```

同一局域网的浏览器打开 `http://<电脑IP>:6787/`，在登录页输入访问令牌。移动 App 可在「设置 → 远程渲染器」填写相同的地址和令牌，退出 App 后需重新输入。

WebUI 在宽屏 Windows 浏览器使用带参数轮盘的桌面布局，在 Android 浏览器使用适合触控的横向分类栏。可在网页选择输出、游戏 UI、画面效果和节奏解析等参数，提交前可用的编码选项以服务端检测结果为准。

自定义令牌可通过 `PHI_TKC_SERVER_TOKEN` 或桌面应用的服务器设置指定，须为 8–256 个不含空格的可打印 ASCII 字符。留空时会生成 16 位随机令牌并写入启动日志。可在 WebUI 的「设置 → 服务器」修改本次运行的令牌，修改后其他浏览器会话会失效。 用 `Phi-TKC server --disable-token-change` 启动可禁用网页端的令牌修改。普通 HTTP 仅适合可信网络，跨网络访问请使用 VPN 或 HTTPS 反向代理。

### HTTP API

API 客户端使用 `Authorization: Bearer <令牌>`，浏览器使用登录会话。

| 路由 | 用途 |
| --- | --- |
| `GET /` | WebUI，必要时跳转 `/login` |
| `GET /render`（WebSocket） | WebUI 任务进度推送 |
| `GET /api/status` | 服务端状态 |
| `GET /api/capabilities` | 服务端渲染与编码能力 |
| `GET /api/jobs` | 查询任务列表 |
| `POST /api/render` | 通过 `multipart/form-data` 上传并提交渲染 |
| `GET /api/jobs/{id}` | 查询单个任务 |
| `GET /api/jobs/{id}/download` | 下载成片 |
| `POST /api/jobs/{id}/cancel` | 取消任务 |

服务每次运行一个渲染任务，最多接纳两个上传或待处理任务，忙时返回 `503`。单次上传合计不超过 256 MiB，谱面 ZIP 不超过 128 MiB。成片最多保留一小时，也可能因 12 条任务上限或 2 GiB 结果配额提前回收。停止服务会清理本次临时文件。

远程背景视频限独立 MP4/MOV 或 WebM/MKV 文件。远程任务拒绝播放列表和用户上传的自定义 GPU 着色器。

## 命令行

带 `-i` 参数直接运行桌面程序即可进入无头渲染。每个进程处理一个任务，批量自动化可由外部脚本调度进程。运行 `Phi-TKC --help` 可查看当前构建的完整选项。

```bash
# 输出 1080p60 视频，保留结算界面
Phi-TKC -i song.pez -o song.mp4 -r 1920x1080 -f 60 --result

# 只显示分数和连击，背景压暗 50%
Phi-TKC -i song.pez --dim 50 --ui score,combo

# 追加节奏解析底栏，解析 Tap 和 Hold
Phi-TKC -i song.pez --rhythm-analysis --rhythm-notes tap,hold

# 使用 CPU 编码，固定码率 8 Mbps
Phi-TKC -i song.pez -e cpu --no-hw-accel --bitrate-control CBR -b 8000k
```

| 用途 | 常用选项 |
| --- | --- |
| 输入与输出 | `-i/--input` 必填，`-o/--output` 默认 `output.mp4` |
| 画幅与质量 | `-r/--resolution` 默认 `1920x1440`，`-f/--fps` 默认 `30`，`-c/--crf` 默认 `20` |
| 场景与 HUD | `--load`、`-R/--result`、`--ending`、`--ui`、`--hide-ui`、`--ui-above-ba` |
| 播放和节奏 | `-s/--speed`、`--hand-split`、`--rhythm-analysis`、`--rhythm-auto-bpm`、`--rhythm-notes`、`--rhythm-speed` |
| 编码与音频 | `--codec`、`-e/--encoder`、`--format`、`--bitrate-control`、`--audio-format`、`--target-audio` |

## 源码构建

Phi-TKC 使用 Vue 3、Vuetify 3 与 Tauri 2。CI 使用 Node.js 22、pnpm 和各目标平台指定的 Rust 工具链。请按目标平台安装 Tauri 系统依赖，并根据工作流设置 FFmpeg 静态库路径 `PRPR_AVC_LIBS`。

[桌面 CI](.github/workflows/desktop.yml) · [移动 CI](.github/workflows/mobile.yml) · [Tauri 环境要求](https://v2.tauri.app/start/prerequisites/)

```bash
git clone https://github.com/CMDBookDevelope/Phi-TKC.git
cd Phi-TKC
pnpm install --frozen-lockfile
pnpm type-check
pnpm tauri dev
pnpm tauri build
```

Vue 前端位于 `src/`，Rust 入口和渲染服务位于 `src-tauri/src/`，打包和平台验证脚本位于 `scripts/`。

## 致谢与许可

- Phi-TKC 分叉自 [Winamin/Phi-TK](https://github.com/Winamin/Phi-TK)。独立无头命令行和渲染核心分别维护在 [Phi-TK-cli](https://github.com/CMDBookDevelope/Phi-TK-cli) 和 [Phi-TKC-render-lib](https://github.com/CMDBookDevelope/Phi-TKC-render-lib)。图形框架见 [prpr-macroquad](https://github.com/CMDBookDevelope/prpr-macroquad) 和 [prpr-miniquad](https://github.com/CMDBookDevelope/prpr-miniquad)。
- 游玩中的噪域（BA / `blockAreaList`）渲染样式与效果逻辑参考并适配自 [Phira-Pro/Phira-Pro](https://github.com/Phira-Pro/Phira-Pro/tree/3572792895ed4bff00b8cfe32860a74b5be70552)，基准源码版本为 [`3572792`](https://github.com/Phira-Pro/Phira-Pro/commit/3572792895ed4bff00b8cfe32860a74b5be70552)。该项目采用 GPL-3.0-only；其完整许可见上游仓库。
- 本项目采用 GNU GPL v3，详见 [LICENSE](LICENSE)。部分代码由 AI 辅助编写或修改。
