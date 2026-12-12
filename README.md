# window-icons · RFVP 窗口与原版图标

该分支独立实现五部 FAVORITE HD 作品的窗口缩放与图标显示。[实现原理及测试步骤](docs/window-icons.md) · [完整补丁](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/tag/1.02)

- 拖动边框自由缩放，F6 恢复 1920×1080 客户区并居中。桌面空间不足时自动等比缩小，无需设置高 DPI 替代。F11 切换全屏并保留自定义窗口大小。
- 缩放保持游戏内部渲染分辨率。非 16∶9 窗口的黑边不响应点击和滚轮。
- 标题栏和任务栏使用对应游戏的图标，请保留原版 EXE 和文件名。
## 构建当前分支

在 Windows x64 准备 Rust 和 RFVP 的原生构建依赖，取得 [RFVP 基线源码](https://github.com/xmoezzz/rfvp/tree/1f0c2795f26e3a7d705980f7de2a8891a513281c)，将本分支 engine 目录的内容覆盖到构建副本根目录。

在引擎构建副本根目录运行 `cargo build --release --locked -p rfvp --bin rfvp --target x86_64-pc-windows-gnu`。在游戏目录下新建 Favorite-HD 文件夹，将产出的 rfvp.exe 命名为 FVP-Player.exe 放入其中，并放入本分支根目录的所有 PS1 文件。把 Start.cmd 和编译生成的 Favorite-HD.exe 放到 HCB 旁。图形启动器可用 Windows 自带的 .NET Framework C# 编译器构建。

```bat
"%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /codepage:65001 /out:Favorite-HD.exe tools\Launcher.cs
```

项目使用 [MPL-2.0](LICENSE)，第三方组件保留 [licenses](licenses) 中的原许可。

## 致谢

- [RFVP](https://github.com/xmoezzz/rfvp) 提供 FVP 虚拟机和渲染引擎。

- [LLVM-MinGW](https://github.com/mstorsjo/llvm-mingw) 提供 Windows x64 发行版使用的链接工具链。
- [ShinkiEMU](https://github.com/Project-Shinkirou/ShinkiEMU) 提供引擎继承的兼容资料。

## 友情链接

- [樱花萌放高清补丁](https://github.com/NovaJack-debug/Sakura-1440p-patch)
- [FVP 文本回跳补丁](https://github.com/NovaJack-debug/fvp-text-jump)

[返回 FVP 补丁项目导航](https://github.com/NovaJack-debug/FVP-Project-Hub)

