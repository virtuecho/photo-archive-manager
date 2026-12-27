<img src="resources/icons/AppIcon.png" width="96" alt="Photo Archive Manager">

# Photo Archive Manager

**[English](README.md) | 简体中文**

Photo Archive Manager 是一款离线桌面应用，可整理、检查、备份照片并制作加密归档。整理和复制时，原始文件会保留在原处，供你检查处理结果。

## 使用流程

1. 选择照片文件夹并查看扫描结果。
2. 整理文件、检查元数据或重复项，并制作经过校验的备份。
3. 准备长期保存时，创建加密归档。

照片始终留在本机。程序会校验副本和归档，保留目标位置的已有文件。恢复归档时请重新输入密码。

首次启动时，界面默认使用英语。在程序顶部选择 **English** 或 **中文** 即可立即切换；语言选择会保存，并在下次启动时继续使用。

长列表每页显示 25 项，可翻页或直接输入页码。复制和完整性校验会汇总成功数量，单独列出异常，方便逐项处理。

任务完成后，结果留在原页。可在页面末尾继续，也可直接切换阶段。切换会保留本次结果，重复检查的排除项立即生效。保存审核清单可在重启后恢复路径、哈希和排除决定。“更多操作”提供清空结果和退出应用。

并排预览会在居中的双栏视图中展示照片。悬停可查看完整路径，按 Esc、点击关闭或点击背景即可回到原来的审核位置。

来源选择支持拖入多个文件和目录。元数据检查可直接读取拖入的文件，拖入目录则只选中该目录。重复检查支持拖入一个目录。在分类、校验、备份和归档中，拖入一个目录后，点击对应按钮指定用途，再启动任务。

在左侧栏选择阶段，窄窗口使用顶部“阶段”菜单。Mac 可按 Command + 数字 1 至 8，Windows 可按 Ctrl + 数字 1 至 8 切换阶段。用 Aa 菜单调整本次运行的界面大小。进度、暂停和取消始终位于底栏。

在元数据检查中，可搜索文件名，或按“待处理”“已接受”“读取错误”筛选。接受警告后，待处理和已接受的数量同步变化。可在“已接受”中撤销。决定仅在本次运行中有效，原文件保持不变。

## 安装发布包

请按电脑型号选择 ZIP。在 Mac 的“关于本机”中查看芯片，Apple 芯片选 arm64，Intel 处理器选 x86_64。解压后把 **Photo Archive Manager.app** 拖到“应用程序”。Windows x86_64 用户请完整解压文件夹，再打开 `photo-archive-manager.exe`。

macOS 预览版已临时签名，尚未通过 Apple 公证。如果提示无法验证开发者，请阅读 [Apple 的说明](https://support.apple.com/zh-cn/102445)。如果提示“已损坏”，请先停止打开，对照发布页的 `SHA256SUMS.txt` 核对 ZIP 的摘要。若不一致，请重新下载。若仍有提示，请反馈文件名和 macOS 版本。

## 获取构建产物

在 Apple Silicon Mac 上运行 `./scripts/build-releases.sh`，即可构建可用的平台目标，并将带版本号的 ZIP 写入 `target/Releases/`。macOS ZIP 内含 `.app` 应用包。每个 ZIP 文件名都会标明平台和 CPU 架构。

请查看[构建与发布说明](docs/release.zh-CN.md)，了解前置条件、完整文件名、产物位置和当前验证范围。

## 更多信息

- [技术设计与流程图](docs/technical-design.zh-CN.md)
- [实施状态](docs/implementation-status.zh-CN.md)
- [构建与发布说明](docs/release.zh-CN.md)
- [干净设备验收清单](docs/acceptance-checklist.zh-CN.md)
- [第三方组件与许可](resources/THIRD_PARTY_NOTICES.zh-CN.md)
