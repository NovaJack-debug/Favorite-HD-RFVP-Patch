# Favorite HD RFVP Patch

FAVORITE 七款 HD 作品的 Windows x64 补丁。支持文字、立绘和 CG 高清显示，提供阅读设置、官方立绘鉴赏操作、文本回跳和高 DPI 窗口适配。基于 RFVP，由 AI 编写。

支持《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。

## 下载与安装

**[下载最新正式版 · Windows x64](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/latest)** · [使用说明](使用说明.md) · [更新日志](CHANGELOG.md)

[中文故障反馈](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=bug.md) · [中文改进建议](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=feature.md)

### Steam《星空的记忆》本篇

玩官中只需下载文件名含 **Memoria-Steam** 的 ZIP。无需七作主包、补全工具或第三方补丁。

1. 若 Steam 里装的是简中版，先将游戏目录的 `Memoria.hcb` 复制到游戏目录外备份。再把 Steam 游戏语言改成英语，等高清资源下载完成。
2. 完整解压补丁。1.12 起可直接双击 **Steam-Setup.cmd**。按提示定位游戏，导入备份的 `Memoria.hcb`。
3. 复制设置窗口生成的整行启动选项，粘贴到 Steam 库 → 右键游戏 → 属性 → 通用 → 启动选项。以后从 Steam 库启动。

**旧包没有 Steam-Setup.cmd 时**，在文件资源管理器中打开含 `Favorite-HD.exe` 的补丁目录，点地址栏，输入 `cmd` 并回车。在弹出的命令提示符中输入 `Favorite-HD.exe --steam-setup` 并回车。`--steam-setup` 是参数，文件夹里只需找 `Favorite-HD.exe`。独立目录安装时还需指定游戏路径，详见 [Steam 官中安装说明](docs/steam.md)。

**还要装 [B 站正月和小陨石Moon-Mare的补丁方案一](https://space.bilibili.com/350821240) 或 [GitHub（小黑盒冬日的旅人）的方案](https://github.com/Madao-1639/Hoshizora_no_Memoria_CN_HD_Port)** 请先在英文原版上运行一次新版设置，看到「英文原件缓存完整」后再装第三方补丁。仅解压不会缓存。已装第三方补丁请看 [安装顺序与原件恢复](docs/steam.md#与第三方补丁共存)。可选的 **Memoria-Extra-Tools** 使用独立目录和存档，入口为该包里的 `Setup.cmd`。

### 七作常规版

1. 七作常规版下载 Favorite-HD-RFVP 主包。需要全解锁时再下载同版 Unlock 包。
2. 将 **Favorite-HD.exe、Start.cmd 和 Favorite-HD 文件夹** 一起解压到游戏主目录。
3. 双击 **Favorite-HD.exe**。播放器读取原有游戏资源，在内存中适配脚本。发行版无需 Python。

升级时保留 **Favorite-HD-Data**，其中有存档、阅读设置和回跳历史。卸载只需移除上述三个补丁项目。已解锁无需重复安装。

## 核心功能

- **高清显示**　以 1920×1080 脚本坐标排版，在 3840×2160 画布上合成文字、立绘与 CG。最终输出取决于窗口和屏幕，例如 2560×1600 全屏的有效画面是 2560×1440。保留原图细节，低分辨率素材不会自动补绘。[查看像素对照](docs/technical/hd-display.md)
- **阅读设置**　字号可在 60%～150% 之间调节，姓名、正文、LOG 联动。默认按背景亮度逐字调整阴影。
- **官方立绘鉴赏**　可围绕指针缩放和旋转人物，拖动时保留背景与菜单位置。
- **文本回跳**　点击 LOG 正文或从 F7 选择快照。手动档和两个 CONTINUE 槽位可分别保留历史。
- **窗口与图标**　等比显示，过滤黑边输入，可从原游戏程序读取窗口图标。

<!-- screenshots:start -->
## 实机对照

《五彩斑斓的世界 HD》　以下截图来自同一套中文游戏资源。点击图片可看原始分辨率。

### 真红的立绘鉴赏

在官方 ALBUM → BUSTSHOT MODE 中，原版默认显示近景。补丁使用普通距离的身体和配套表情。滚轮以指针为中心缩放，按住中键拖动。将鼠标放在旋转中心，按 **Q** 逆时针或 **E** 顺时针旋转，每次 5°。长按可连续旋转，**Home** 恢复位置、大小和角度。

| 原版 · 默认近景 | RFVP · 默认距离 |
| --- | --- |
| ![原版真红](docs/images/iroseka/original-gallery.png) | ![补丁版真红](docs/images/iroseka/patched-gallery.png) |
| **滚轮缩小，查看全身** | **中键向左拖动，菜单留在原位** |
| ![缩小后的真红](docs/images/iroseka/zoom.png) | ![向左移动后的真红](docs/images/iroseka/drag.png) |

隐藏菜单后，将真红旋转到横向。背景保持水平。

![旋转真红立绘](docs/images/iroseka/rotate.png)

### F7 文本回跳与高清文字

原版 LOG 可以查看台词。补丁可点击 LOG 正文回跳，也可按 F7 选择快照。这里选择第 6 条「如雪一般的纯白，」，下排右图是跳回后的实际画面。两张正文图均为 1920×1080，建议打开原图按 100% 比较笔画。背景随时间变化。

| 原版 · LOG | RFVP · F7 快照列表 |
| --- | --- |
| ![原版历史记录](docs/images/iroseka/native-log.png) | ![F7 菜单](docs/images/iroseka/f7.png) |
| **原版正文** | **RFVP 回跳后 · 高清正文** |
| ![原版文字](docs/images/iroseka/nat14.png) | ![高清文字](docs/images/iroseka/jumped.png) |

下图为明亮背景上的开场对白，保留浅金色描边，并在外侧加入暗边与阴影。

![白云背景上的台词](docs/images/iroseka/contrast.png)

### 自由调整窗口

上方原版鉴赏画面为 1920×1080。下图将补丁窗口拖到 1024×768，真红和菜单保持比例，上下各留 96 像素黑边。黑边不响应点击和滚轮。F6 恢复默认窗口，F11 切换全屏。

![1024×768 窗口中的真红](docs/images/iroseka/window.png)
<!-- screenshots:end -->

## 快捷键

| 场景 | 操作 |
| --- | --- |
| 阅读 | Alt + ↑ / ↓ 调节字号，Alt + 主键盘 0 复位，Alt + S 切换阴影 |
| 官方立绘鉴赏 | 滚轮缩放，中键拖动，Q / E 旋转，Home 复位 |
| 回跳 | 点击 LOG 正文，或按 F7 打开快照列表 |
| 窗口 | F6 恢复默认窗口，F11 切换全屏 |

## 兼容与排查

**测试版功能**　本分支支持单独使用匹配的汉化脚本，日文模式仍需原版 HCB。已发布版本的功能以对应发行说明为准。配套测试包可运行 `Start.cmd --check` 检查安装。[脚本名、日志和错误码](docs/troubleshooting/startup.md)

《星空的记忆 Eternal Heart HD》Esc 菜单或退出确认框缺少动画时，请在 OPTION 右上角将「ウィンドウの表示エフェクト」改为「通常」。

原版手动存档不能直接在 RFVP 读取。可用 [FVP 存档转换器 1.00](https://github.com/NovaJack-debug/FVP-Save-Bridge/releases/tag/1.00) 尝试恢复剧情，转换前请备份。已有原版通关进度时，可在首次启动前按[使用说明](使用说明.md#存档与卸载)导入全局进度。导入不会转换手动槽位或补建历史快照。原版和补丁各自保存进度。

## 开发与移植

主线负责整合与发行。五个独立参考分支分别维护[hd-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/hd-text)、[adaptive-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/adaptive-text)、[gallery-zoom](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/gallery-zoom)、[text-rewind](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/text-rewind)、[window-icons](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/window-icons)。启动检查是六个分支的共用功能。

[构建和测试](docs/build.md) · [分支维护](docs/branches.md) · [技术文档索引](docs/README.md) · [MPL-2.0](LICENSE) · [第三方许可](licenses)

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
