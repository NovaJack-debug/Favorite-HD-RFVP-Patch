# Favorite HD RFVP Patch

为 FAVORITE 社七款 HD 作品提供**文字、立绘和 CG 高清显示**，支持立绘鉴赏缩放、拖动与旋转、文本回跳、高 DPI 窗口缩放和原版游戏图标。基于 RFVP，由 AI 编写。

支持《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。

[完整更新日志](CHANGELOG.md) · [Ctrl 快进语音处理原理](docs/text-rewind.md)

## 1.10 更新

- 修复《星空的记忆 HD》从 CG 列表右键返回时背景短暂变黑、右键切换差分时画面突然放大的问题。
- 修正《星空的记忆 Eternal Heart HD》全解锁包的窗口动画设置。已解锁的玩家若发现 Esc 菜单或退出确认框没有动画，在 **OPTION** 右上角将「ウィンドウの表示エフェクト」改为「通常」即可，无需重新解锁。

## 文字、立绘与 CG 如何高清显示

播放器以两倍精度绘制动态文字，按原始尺寸读取立绘和 CG，在 **3840×2160** 画布上合成画面，再按窗口或屏幕大小等比显示。这样可以保留高清素材中的发丝、眼睛和衣纹细节。补丁沿用游戏自带的图像，清晰度取决于素材本身及最终显示尺寸。

以《五彩斑斓的世界 HD》为例，实测三张 4K CG 的合成帧与原图逐像素一致。在 2560×1600 屏幕上全屏运行时，实际游戏画面为 2560×1440。[查看立绘与 CG 的实测方法和结果](docs/hd-display.md)

## 1.09 更新

- 修复《星空的记忆 HD》大窗口播放 OP 时右侧和底部被裁切、小窗口画面未铺满的问题。七作统一使用脚本画布尺寸绘制影片，最后随窗口缩放。
- 使用原版存档的玩家可通过 [FVP 存档转换器 1.00](https://github.com/NovaJack-debug/FVP-Save-Bridge/releases/tag/1.00) 单独导出进度和剧情槽位。已经在用 RFVP 存档的玩家无需重新转换。

## 1.08 更新

- 在游戏内按 **Alt + ↑ / ↓** 调整字号，范围 60%～150%，每次 5%。按 **Alt + 主键盘 0** 恢复 100%。姓名、正文和 LOG 跟随设置，长姓名和长段落会按可用空间临时缩小。
- 默认开启自适应阴影。每个普通字按文本框与背景合成后的亮度调整阴影，边缘采用平滑滤波。按 **Alt + S** 切换原始样式、固定增强和自适应阴影。
- 各作独立保存阅读设置。升级保留 Favorite-HD-Data，已有 RFVP 存档和回跳记录可继续使用。已解锁无需重装。

[阅读设置与实现原理](docs/adaptive-text.md)

## 下载与使用

从 [1.10 Release](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/tag/1.10) 下载主补丁 **Favorite-HD-RFVP-1.10-Windows-x64.zip**。将 **Favorite-HD.exe、Start.cmd 和 Favorite-HD 文件夹** 一起解压到游戏的 HCB 文件旁，双击 **Favorite-HD.exe** 或 **Start.cmd** 即可运行。发行版无需 Python。

播放器直接读取游戏资源，在内存中适配脚本。补丁进度保存在游戏目录的 `Favorite-HD-Data`。卸载时退出游戏，移除上述两个启动文件和 `Favorite-HD` 文件夹即可。保留 `Favorite-HD-Data` 可供以后继续使用。

操作细节见[使用说明](使用说明.md)。官方鉴赏内滚轮缩放、中键拖动、Q/E 旋转、Home 复位。LOG 点击台词回跳，F7 打开快照列表。

## 《五彩斑斓的世界 HD》实机对照

以下截图来自同一套中文游戏资源。点击图片可看原始分辨率。

### 真红的立绘鉴赏

在官方 ALBUM → BUSTSHOT MODE 中，原版默认显示近景。补丁使用普通距离的身体和配套表情。滚轮以指针为中心缩放，按住中键拖动。将鼠标放在旋转中心，按 **Q** 逆时针或 **E** 顺时针旋转，每次 5°。长按可连续旋转，**Home** 恢复位置、大小和角度。

| 原版 · 默认近景 | RFVP · 默认距离 |
| --- | --- |
| ![原版真红](docs/iroseka/original-gallery.png) | ![补丁版真红](docs/iroseka/patched-gallery.png) |
| **滚轮缩小，查看全身** | **中键向左拖动，菜单留在原位** |
| ![缩小后的真红](docs/iroseka/zoom.png) | ![向左移动后的真红](docs/iroseka/drag.png) |

**1.03 实拍**　隐藏菜单后，将真红旋转到横向。背景保持水平。

![旋转真红立绘](docs/iroseka/rotate.png)

### F7 文本回跳与高清文字

原版 LOG 可以查看台词。补丁可点击 LOG 正文回跳，也可按 F7 选择快照。这里选择第 6 条「如雪一般的纯白，」，下排右图是跳回后的实际画面。两张正文图均为 1920×1080，建议打开原图按 100% 比较笔画。背景随时间变化。

| 原版 · LOG | RFVP · F7 快照列表 |
| --- | --- |
| ![原版历史记录](docs/iroseka/native-log.png) | ![F7 菜单](docs/iroseka/f7.png) |
| **原版正文** | **RFVP 回跳后 · 高清正文** |
| ![原版文字](docs/iroseka/nat14.png) | ![高清文字](docs/iroseka/jumped.png) |

**1.03 明亮背景实测**　上方为 1.02 的回跳对照。下图为 1.03 的开场对白，保留浅金色描边，并在外侧加入暗边与阴影。

![白云背景上的台词](docs/iroseka/contrast.png)

### 自由调整窗口

上方原版鉴赏画面为 1920×1080。下图将补丁窗口拖到 1024×768，真红和菜单保持比例，上下各留 96 像素黑边。黑边不响应点击和滚轮。F6 恢复默认窗口，F11 切换全屏。

![1024×768 窗口中的真红](docs/iroseka/window.png)

## 存档兼容性

原版手动存档不能直接在 RFVP 读取。可用 [FVP 存档转换器 1.00](https://github.com/NovaJack-debug/FVP-Save-Bridge/releases/tag/1.00) 尝试恢复剧情，转换前请备份。已有原版通关进度时，可在首次启动前按[使用说明](使用说明.md#存档与卸载)导入全局进度。导入不会转换手动槽位或补建历史快照。原版和补丁各自保存进度。

## 分支与技术文档

main 和 Release 提供三合一版本。[adaptive-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/adaptive-text) 记录自适应文字实现。其他源码分支为 [gallery-zoom](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/gallery-zoom)、[hd-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/hd-text)、[text-rewind](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/text-rewind)、[window-icons](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/window-icons)。

- [高清显示、全屏分辨率与鉴赏过渡](docs/hd-display.md)
- [立绘鉴赏缩放、拖动与旋转的实现原理](docs/gallery-zoom.md)
- [高清文字与系统字体的实现原理](docs/hd-text.md)
- [LOG、F7 与跨启动文本回跳的实现原理](docs/text-rewind.md)
- [窗口缩放、黑边过滤与任务栏图标的实现原理](docs/window-icons.md)
- [OP 音轨与视频图层](docs/op-audio.md)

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

- [FVP 存档转换器](https://github.com/NovaJack-debug/FVP-Save-Bridge)
- [樱花萌放高清补丁](https://github.com/NovaJack-debug/Sakura-1440p-patch)
- [FVP 文本回跳补丁](https://github.com/NovaJack-debug/fvp-text-jump)

[返回 FVP 补丁项目导航](https://github.com/NovaJack-debug/FVP-Project-Hub)

