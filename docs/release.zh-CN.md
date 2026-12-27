# 构建与发布说明

**[English](release.md) | 简体中文**

本文介绍如何重新构建当前平台包以及产物位置。所有平台完成干净设备验收前，这些产物都属于开发构建。

## 一条命令构建

在 Apple Silicon Mac 上运行以下命令。主机需要安装 macOS arm64、macOS Intel 和 Windows x86_64 的 Rust target、MinGW-w64，以及 Python 3.11 或更高版本：

```sh
./scripts/build-releases.sh
```

脚本会依次执行各平台构建入口。三个优化构建共用一次格式检查和锁定依赖的主机测试，单独执行某个平台的构建脚本时仍会运行这些检查，之后创建 `.app` 应用包和 ZIP。macOS arm64 构建入口要求 Apple Silicon macOS 主机；Windows 为交叉编译，仍须在 Windows 上验证。

## 固定产物位置

编译二进制文件会写入以下 Cargo target 路径：

| 平台 | 二进制文件路径 |
| --- | --- |
| macOS Apple Silicon | `target/aarch64-apple-darwin/release/photo-archive-manager` |
| macOS Intel | `target/x86_64-apple-darwin/release/photo-archive-manager` |
| Windows x86_64 | `target/x86_64-pc-windows-gnu/release/photo-archive-manager.exe` |

所有分发 ZIP 和 SHA-256 清单都会写入同一个目录：`target/Releases/`。ZIP 文件名包含应用版本、平台和架构：

```text
PhotoArchiveManager-0.1.3-macOS-AppleSilicon-arm64.zip
PhotoArchiveManager-0.1.3-macOS-Intel-x86_64.zip
PhotoArchiveManager-0.1.3-Windows-x86_64.zip
SHA256SUMS.txt
```

版本号读取自 `Cargo.toml`，因此文件名会随源码版本变化。执行打包步骤会替换生成的 `target/Releases/` 目录。ZIP 条目按排序写入并使用固定时间戳，使打包元数据稳定；但这本身不保证不同工具链编译出的二进制逐字节相同。

## 包内内容

- 每个 macOS ZIP 都包含 `Photo Archive Manager.app`。应用包内含 `Contents/MacOS/` 下的可执行文件、`Info.plist`，以及放在 `Contents/Resources/Documentation/` 下的中英双语用户文档和技术文档。
- Windows ZIP 包含 x86_64 GUI 程序、中英双语文档，以及 Windows ExifTool/Perl 许可证文本。
- 每个包都包含中英双语的 `PACKAGE-INFO.txt`，说明平台和当前验收状态。根目录的 `SHA256SUMS.txt` 列出每个 ZIP 的摘要。

打包时对完整应用做临时签名并验证资源完整性。临时签名无法证明开发者身份，下载后仍可能被系统拦截。公开分发还需 Developer ID 签名与公证。Gatekeeper 行为、干净系统启动、完整工作流程和分发验收均未完成。Windows 可执行文件由 macOS 交叉编译，尚未完成 Windows 实机验收。请将这些产物视为开发构建。

## 按平台单独构建

如需单独重新构建某个平台，可使用：

```sh
./scripts/build-macos-arm64.sh
./scripts/build-macos-x86_64.sh
./scripts/build-windows-x86_64.sh
```

三个 target 二进制文件均准备好后，运行 `python3 scripts/package-releases.py` 重新生成全部平台 ZIP。此命令需要三个二进制文件和发布文档都存在。

macOS ExifTool payload 会按固定 SHA-256 校验。编译参数会重映射仓库与 Cargo 缓存位置。Windows 构建会校验上游 ExifTool ZIP，并检查最终 PE 的 GUI 子系统和运行时 DLL 导入。程序使用进程内 Rust 7z 实现；支持的内置工作流程不需要在 `PATH` 安装 ExifTool、Perl 或 7-Zip。

## 当前验证限制

- macOS arm64：已在构建主机上运行原生窗口和文件选择器；干净 Mac 上的完整离线验收仍待完成。
- macOS Intel：应用和 ExifTool payload 已通过 Rosetta 冒烟检查，但尚无 Intel Mac 或干净设备全流程验收。
- Windows x86_64：GUI 程序和内嵌 ExifTool 包已交叉编译并静态检查；Windows 运行和离线验收仍待完成。
- 真实设备 HEIC/HEIF 样本、Developer ID 签名、公证、Finder 启动和 Gatekeeper 分发检查仍待完成。
- 归档 writer 会先创建完整的临时 7z 流，再切分成多个卷。临时磁盘用量可能接近最终归档的两倍；隔离还原校验还需要容纳一份还原内容的额外空间。

在宣称产物可以分发前，请按[干净设备验收清单](acceptance-checklist.zh-CN.md)逐项检查。

## macOS 正式分发

当前脚本只做临时签名。本机能启动、`codesign --verify --strict` 通过，都不能证明下载后能通过 Gatekeeper。下载用户请先看 [Mac 打开提示处理方法](../README.zh-CN.md)。

1. 通过 Apple Developer Program 获取 **Developer ID Application** 证书，在构建机钥匙串中安装证书及对应私钥。用 `security find-identity -v -p codesigning` 确认可用。按 [Apple 公证指南](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow) 用 `xcrun notarytool store-credentials` 将公证凭据保存到钥匙串。请勿将凭据提交到仓库。
2. 运行构建脚本后，在独立发布目录中复制两个 macOS 平台文件夹。分别对每个最终的 .app 用 `codesign` 指定上述身份、`--force --options runtime --timestamp`，再用 `codesign --verify --strict --verbose=2` 验证。检查内置 ExifTool 运行时的签名和执行情况，确保启用强化运行时后仍能读取照片与视频。
3. 用 `ditto -c -k --keepParent` 为每个已签名的 .app 制作提交用 ZIP。用 `xcrun notarytool submit <ZIP> --keychain-profile <配置名称> --wait` 提交。仅在状态为 `Accepted` 后继续。若被拒绝，用 `xcrun notarytool log` 查看原因并修复后重新提交。
4. 对原已签名的 .app 运行 `xcrun stapler staple` 和 `xcrun stapler validate`，再将含该应用和文档的平台文件夹重新压成发布 ZIP。不要再次运行 `scripts/package-releases.py`，它会重建应用并改用临时签名。发布说明中的签名状态应与实际产物一致，需在签名前更新包内说明。
5. 解压最终 ZIP，对 .app 执行 `spctl --assess --type execute -vv`。另在干净的 Mac 上用浏览器下载并通过 Finder 启动，测试元数据检查。最后在仅含本次发布包的目录中运行 `shasum -a 256 *.zip > SHA256SUMS.txt`。保留旧版本原始摘要。
