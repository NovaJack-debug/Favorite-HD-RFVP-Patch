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

## Windows 自动构建

检查和发布流程共用 Rust 缓存。缓存键包括 Windows 架构、GNU 目标、Rust 编译器、基线提交、依赖锁与引擎清单。构建缓存位于临时源码目录之外。编译参数中的路径映射在同一运行器环境下保持稳定。工作流摘要记录缓存命中情况，首次运行需要完整编译。

VM 回归测试通过内存后端收集音频命令，无需 Windows 输出设备。正式播放器继续使用桌面音频后端。测试失败时查看首个失败用例及其输出，工作流会在打包前终止。

## 本地回归

将主包解压到单独的测试目录。指定一份同时包含原版和汉化脚本的安装，测试会将脚本复制到独立的临时目录，不写入游戏目录。

    .\tests\Test-Startup.ps1 -Game $gameDir -PatchPath $extractedFavoriteHD

PatchPath 指向解压出的 Favorite-HD 子目录。测试覆盖脚本缺失、空文件、表边界、语言冲突、仅日文和仅汉化。另在完整游戏副本运行 Start.cmd --check 检查资源索引和目录权限。不要上传游戏资源、存档、日志或本地测试路径。

Steam EH 使用 Memoria-Steam 合包。`$extractedFavoriteHD` 指向合包内的 Favorite-HD 文件夹。第一条检查已安装的版本，第二条还需要同级的 EH-Bili 文件夹。两者均在内存中适配脚本，不启动游戏。

    .\tests\Test-SteamEH.ps1 -Game $ehGameDir -PatchPath $extractedFavoriteHD
    .\tests\Test-SteamEH.ps1 -Game $ehGameDir -PatchPath $extractedFavoriteHD -SteamEHBili

## Steam 两作合包（仅 main）

Steam 合包只保留两作配置，共用一个播放器。启动器通过 `Start-FVP.ps1` 将 EH 请求交给 `Start-EH.ps1`，先校验两个脚本，再读取对应作品的资源。七作常规包不带 Steam 入口或 EH 资源索引。

先验证七作发行包，再在同一输出目录追加 Steam 两作合包和独立补全工具。若已运行带 `-Test` 的 Build-HD，主包验证已经完成。

    .\tools\Package-Steam.ps1 -Output $outputDir

使用本机英文原件、简中脚本和两份解压后的第三方补丁做离线检查。`$steamPatch` 指向单独解压的 Steam 包内的 Favorite-HD 文件夹。测试会检查缓存，并按需调用播放器的无窗口字节码检查模式，不进入游戏。

    .\tests\Test-Steam.ps1 -Game $english -ChineseScript $chinese -PatchPath $steamPatch
    .\tests\Test-SteamCompat.ps1 -Game $english -ChineseScript $chinese -A $schemeOne -B $hdPort012 -PatchPath $steamPatch

第二项检查覆盖先后安装、两版 scn.hcb、英文原件恢复、资源校验和未知脚本拦截。A 指向方案一的 Hoshimemo_HD.hcb 所在目录，B 指向 HD Port 0.1.2 标准版 scn.hcb 所在目录，并保留可选回跳子目录。

## 验证回跳接管

`$patch` 指向解压后的 `Favorite-HD` 目录。用同一版本的普通 HCB 和可选回跳 HCB 进行对照。测试只在临时目录生成说明文件。

    .\tests\Test-RewindRouting.ps1 -PatchPath $patch -Original $plainHcb -Patched $jumpHcb

`Start-FVP.ps1 -Game $game -PrepareOnly` 返回便于比对的普通版视图。追加 `-WithRewindPlan` 返回与正常运行一致的 `Bytes` 和 `Plan`，可分别保存为二进制与无 BOM UTF-8，供本机测试使用。两种模式均不会启动游戏。

在 Windows 的 RFVP 构建目录运行 `cargo test -p rfvp --lib hd_rewind::`。若需检验实际 VM 取指，将 `FVP_TEST_CONTINUE_HCB` 和 `TEST_REWIND_PLAN` 设为上面的两个文件，运行 `cargo test -p rfvp --lib prepared_vm_keeps_script -- --ignored`。要单独验证旧版本回退，将 `TEST_LEGACY_HCB` 指向已知可选版，将 `TEST_LEGACY_TABLE` 指向随包的 `Legacy-Rewind.json`，运行 `cargo test -p rfvp --lib legacy_digest_fallback -- --ignored`。

## 发布

只有 main 维护发行说明和解锁包。先核对 CHANGELOG、VERSION 和七作冒烟测试，同步六个分支的共用文件。发布工作流仅由维护者在 main 手动触发，要求已有与 VERSION 同名且指向该提交的标签，生成草稿供审核。核对七作主包、通关包、Steam 两作合包、独立补全工具四份 ZIP 和 SHA256 校验表，确认附件不含游戏资源、私人配置和存档后再正式发布。
