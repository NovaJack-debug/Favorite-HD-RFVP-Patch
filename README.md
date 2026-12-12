# Favorite HD RFVP Patch

基于 RFVP 为 FAVORITE 社 HD 作品实现立绘鉴赏缩放与拖动、高清文字和文本回跳，支持高 DPI 窗口缩放和原版游戏图标。兼容《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》。本项目由 AI 编写。

## 下载与使用

从 [1.02 Release](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/tag/1.02) 下载 Windows x64 压缩包。将 **Favorite-HD.exe、Start.cmd 和 Favorite-HD 文件夹** 一起解压到游戏的 HCB 文件旁，双击 **Favorite-HD.exe** 或 **Start.cmd** 即可运行。发行版无需 Python。

播放器直接读取游戏资源，在内存中适配脚本。补丁进度保存在游戏目录的 `Favorite-HD-Data`。卸载时退出游戏，移除上述两个启动文件和 `Favorite-HD` 文件夹即可。保留 `Favorite-HD-Data` 可供以后继续使用。

操作细节见[使用说明](使用说明.md)。官方鉴赏内滚轮缩放、中键拖动、Home 复位。LOG 点击台词回跳，F7 打开快照列表。

## 1.02 更新

- 拖动边框自由缩放，F6 恢复 1920×1080 客户区并居中。桌面空间不足时自动等比缩小，无需设置高 DPI 替代。F11 切换全屏并保留自定义窗口大小。
- 缩放保持游戏内部渲染分辨率。非 16∶9 窗口的黑边不响应点击和滚轮。
- 标题栏和任务栏使用对应游戏的图标，请保留原版 EXE 和文件名。
- 修复 Windows PowerShell 5.1 下部分已安装旧版回跳补丁的 EH 脚本无法启用 LOG 回跳和 F7 的问题。

## 分支与技术文档

main 和 Release 提供三合一版本。独立源码分支为 [gallery-zoom](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/gallery-zoom)、[hd-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/hd-text)、[text-rewind](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/text-rewind)、[window-icons](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/window-icons)。

- [立绘鉴赏缩放与拖动的实现原理](docs/gallery-zoom.md)
- [高清文字与系统字体的实现原理](docs/hd-text.md)
- [LOG、F7 与跨启动文本回跳的实现原理](docs/text-rewind.md)
- [窗口缩放、黑边过滤与任务栏图标的实现原理](docs/window-icons.md)

## 构建当前分支

在 Windows x64 准备 Rust 和 RFVP 的原生构建依赖，取得 [RFVP 基线源码](https://github.com/xmoezzz/rfvp/tree/1f0c2795f26e3a7d705980f7de2a8891a513281c)，将本分支 engine 目录的内容覆盖到构建副本根目录。

先在自己的 Python 环境安装 fontTools，然后从补丁源码根目录运行以下命令。两个路径分别指向基线原字体和构建副本中的对应目录。

```text
python fix-fonts.py --source 原字体目录 构建副本/crates/rfvp/src/subsystem/resources/fonts
```

在引擎构建副本根目录运行 `cargo build --release --locked -p rfvp --bin rfvp --target x86_64-pc-windows-gnu`。在游戏目录下新建 Favorite-HD 文件夹，将产出的 rfvp.exe 命名为 FVP-Player.exe 放入其中，并放入本分支根目录的所有 PS1、JSON、NVSG 和 CS 文件。把 Start.cmd 和编译生成的 Favorite-HD.exe 放到 HCB 旁。图形启动器可用 Windows 自带的 .NET Framework C# 编译器构建。

```bat
"%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /codepage:65001 /out:Favorite-HD.exe tools\Launcher.cs
```

项目使用 [MPL-2.0](LICENSE)，第三方组件保留 [licenses](licenses) 中的原许可。

## 致谢

- [RFVP](https://github.com/xmoezzz/rfvp) 提供 FVP 虚拟机和渲染引擎。
- [fontTools](https://github.com/fonttools/fonttools) 用于检查及修复构建时嵌入的字体。
- [LLVM-MinGW](https://github.com/mstorsjo/llvm-mingw) 提供 Windows x64 发行版使用的链接工具链。
- [ShinkiEMU](https://github.com/Project-Shinkirou/ShinkiEMU) 提供引擎继承的兼容资料。

## 友情链接

- [樱花萌放高清补丁](https://github.com/NovaJack-debug/Sakura-1440p-patch)
- [FVP 文本回跳补丁](https://github.com/NovaJack-debug/fvp-text-jump)

[返回 FVP 补丁项目导航](https://github.com/NovaJack-debug/FVP-Project-Hub)

