# Favorite HD RFVP Patch

基于 RFVP 为 FAVORITE 社 HD 作品实现立绘鉴赏缩放、拖动与旋转、高清文字和文本回跳，支持高 DPI 窗口缩放和原版游戏图标。兼容《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。本项目由 AI 编写。

## 1.06 更新

- 七作的回跳快照改为后台分块压缩。刚读过的台词尚未压完时，LOG 和 F7 可直接从内存恢复。队列达到 40 MiB 或 128 个任务时，当前快照改为同步压缩。
- CONTINUE 的 AUTO SAVE（退出自动存档）和 QUICK SAVE（快速存档）分别保留回跳历史。重新启动后读入对应存档，即可恢复保存时的 F7 列表和 LOG 回跳点。旧存档未记录的历史无法补建。
- 每部游戏的手动、自动和快速存档共享 256 MiB 历史空间及重复压缩块。会话内的压缩快照预算仍为 32 MiB。
- [七作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.06/Favorite-HD-Unlock-7-1.06.zip) 内容未变，已解锁无需重复安装。

## 1.05 更新

- 修复七作 LOG 和 F7 回跳串音。回到无配音的男主台词或旁白时，不再自动重播上一句语音。已有历史无需转换，点击头像或喇叭仍可手动重听。
- 统一《星辰恋曲的白色永恒 HD》和 Finale HD 的正文与 LOG 额外字距。正文放不下时仅缩小当前页字号，下一页恢复正常。
- [七作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.05/Favorite-HD-Unlock-7-1.05.zip) 为可选附件，内容与 1.04 相同。已解锁的玩家无需重复安装。

## 1.04 更新

- 新增《星辰恋曲的白色永恒 HD》和《星辰恋曲的白色永恒 Finale HD》，支持原版及对应 CHB 汉化脚本、高清文字、LOG 与 F7 回跳、窗口缩放和原版图标。
- 修复七作 OP 播放时画面正常却没有声音的问题。保留原脚本的演出时序及跳过操作。
- 白永本篇的官方鉴赏改用 117 组普通距离立绘。Finale 自带 4 组普通版，两作目录同级时可从本篇读取另外 96 组。剩余 42 组缺少对应普通版，保留近景。未找到本篇时，Finale 仍可独立运行。
- [七作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.04/Favorite-HD-Unlock-7-1.04.zip) 单独提供，正常游玩无需安装。

分开安装时可按[使用说明](使用说明.md)指定本篇目录。

## 下载与使用

从 [1.06 Release](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/tag/1.06) 下载主补丁 **Favorite-HD-RFVP-1.06-Windows-x64.zip**。将 **Favorite-HD.exe、Start.cmd 和 Favorite-HD 文件夹** 一起解压到游戏的 HCB 文件旁，双击 **Favorite-HD.exe** 或 **Start.cmd** 即可运行。发行版无需 Python。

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

原版手动存档不能直接在 RFVP 读取。已有原版通关进度时，可在首次启动前按[使用说明](使用说明.md#存档与卸载)导入全局进度。导入不会转换手动槽位或补建历史快照。原版和补丁各自保存进度。

## 1.03 更新

- 略微放大带描边的正文，在浅色字形周围增加细暗边与右下阴影，改善白云等明亮背景上的可读性。保留原有字距与换行规则。
- 在官方立绘鉴赏中按 Q / E 围绕鼠标旋转人物。背景和菜单保持原位。
- [五作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.03/Favorite-HD-Unlock-5-1.03.zip) 单独下载，正常游玩无需安装。退出游戏后，将 Unlock-HD.cmd 和 Unlock-HD 文件夹解压到游戏 HCB 旁。运行 Unlock-HD.cmd，选 1 备份并安装，选 2 恢复。
- 解锁包替换 RFVP 全局进度，包括已读记录和部分设置。手动档、回跳历史和原版存档保留。部分作品的 OP 条目可能仍需在补丁内播放一次。[使用说明](unlock/说明.txt)

## 1.02 更新

- 拖动边框自由缩放，F6 恢复 1920×1080 客户区并居中。桌面空间不足时自动等比缩小，无需设置高 DPI 替代。F11 切换全屏并保留自定义窗口大小。
- 缩放保持游戏内部渲染分辨率。非 16∶9 窗口的黑边不响应点击和滚轮。
- 标题栏和任务栏使用对应游戏的图标，请保留原版 EXE 和文件名。
- 修复 Windows PowerShell 5.1 下部分已安装旧版回跳补丁的 EH 脚本无法启用 LOG 回跳和 F7 的问题。

## 分支与技术文档

main 和 Release 提供三合一版本。独立源码分支为 [gallery-zoom](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/gallery-zoom)、[hd-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/hd-text)、[text-rewind](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/text-rewind)、[window-icons](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/window-icons)。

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

- [樱花萌放高清补丁](https://github.com/NovaJack-debug/Sakura-1440p-patch)
- [FVP 文本回跳补丁](https://github.com/NovaJack-debug/fvp-text-jump)

[返回 FVP 补丁项目导航](https://github.com/NovaJack-debug/FVP-Project-Hub)

