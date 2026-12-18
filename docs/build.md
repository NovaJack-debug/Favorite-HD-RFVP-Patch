# 从源码构建

在 Windows x64 使用 Git、Windows PowerShell 5.1、.NET Framework 4.x 编译器、稳定版 Rust 和 x86_64-pc-windows-gnu 目标，确保 MinGW-w64 链接器可用。带字体模块的分支另需 Python 和 fontTools。玩家无需安装开发工具。

在仓库根目录准备一个全新的基线副本。Build-HD 验证副本的 Git 提交和干净状态，通过 git archive 导出到独立目录，覆盖本分支 engine，再按需修复四份嵌入字体。构建过程无需游戏文件。

    $rev=(Get-Content .\UPSTREAM -Raw).Trim()
    git clone https://github.com/xmoezzz/rfvp.git ..\rfvp-upstream
    git -C ..\rfvp-upstream checkout --detach $rev
    rustup target add x86_64-pc-windows-gnu
    python -m pip install fonttools
    .\tests\Test-Repository.ps1
    .\tools\Build-HD.ps1 -Upstream ..\rfvp-upstream -Output .\dist -Test

离线环境可将 -Upstream 指向与 tools/upstream.sha256 一致的 RFVP 基线 ZIP。此方式仍需准备好 Rust 依赖缓存。Python 不在 PATH 中时，可通过 -Python 指定解释器。

默认使用 cargo build --release --locked。-Test 额外运行无需游戏资源的 VM 单元测试。若已有同分支对应的 rfvp.exe，可单独执行以下步骤。每次使用空输出目录。打包器从 VERSION 编译启动器，核对 --version，为运行组件生成 files.sha256，并单独记录 ZIP 的 SHA-256。

    .\tools\Package-HD.ps1 -Player $playerPath -Output $outputDir
    .\tests\Test-Package.ps1 -Output $outputDir

## 本地回归

将主包解压到单独的测试目录。指定一份同时包含原版和汉化脚本的安装，测试会将脚本复制到独立的临时目录，不写入游戏目录。

    .\tests\Test-Startup.ps1 -Game $gameDir -PatchPath $extractedFavoriteHD

PatchPath 指向解压出的 Favorite-HD 子目录。测试覆盖脚本缺失、空文件、表边界、语言冲突、仅日文和仅汉化。另在完整游戏副本运行 Start.cmd --check 检查资源索引和目录权限。不要上传游戏资源、存档、日志或本地测试路径。

## 发布

只有 main 维护发行说明和解锁包。先核对 CHANGELOG、VERSION 和七作冒烟测试。发布工作流仅由维护者在 main 手动触发，要求已有与 VERSION 同名且指向该提交的标签，生成草稿供审核。核对两份 ZIP、哈希、来源与兼容说明后再正式发布。
