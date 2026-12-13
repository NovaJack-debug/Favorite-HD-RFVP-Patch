# Favorite HD RFVP Patch

基于 RFVP 为 FAVORITE 社 HD 作品实现高清文字与系统字体。兼容《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。本项目由 AI 编写。

## 下载与使用

1.05 统一白永两作正文与 LOG 额外字距，长段落按页调整字号。

从 [1.05 Release](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/tag/1.05) 下载 Windows x64 压缩包。将 **Favorite-HD.exe、Start.cmd 和 Favorite-HD 文件夹** 一起解压到游戏的 HCB 文件旁，双击 **Favorite-HD.exe** 或 **Start.cmd** 即可运行。发行版无需 Python。

播放器直接读取游戏资源，在内存中适配脚本。补丁进度保存在游戏目录的 `Favorite-HD-Data`。卸载时退出游戏，移除上述两个启动文件和 `Favorite-HD` 文件夹即可。保留 `Favorite-HD-Data` 可供以后继续使用。

1.03 略微放大带描边的正文，并为浅色字形增加暗边和右下阴影。逻辑字距和换行规则保持不变。

## 分支与技术文档

main 和 Release 提供三合一版本。独立源码分支为 [gallery-zoom](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/gallery-zoom)、[hd-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/hd-text)、[text-rewind](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/text-rewind)。

- [高清文字与系统字体的实现原理](docs/hd-text.md)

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
