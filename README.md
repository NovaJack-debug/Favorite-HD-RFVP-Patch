# Favorite HD · 高清渲染（hd-text）

文字、立绘与 CG 共用两倍宽高的合成画布，支持系统字体和缺字回退。

[下载最新正式版 · Windows x64](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/latest) · [主线与实机截图](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch) · [全部分支](docs/branches.md)

[中文故障反馈](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=bug.md) · [中文改进建议](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=feature.md)

这是可独立构建的功能参考分支。玩家请下载主线整合包。专题构建仅供验证，测试前请使用独立游戏副本。

支持《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。

## 实现与移植

主要入口为 app.rs 的 desired_render_target_backing_size、text_render_scale 和 subsystem/resources/text_manager.rs。

先核对脚本坐标和合成尺寸，再接入字形栅格化、字体清单和缺字回退。保持纹理按原始尺寸上传，最终输出时再适配屏幕。

不改写素材，不补绘低分辨率图片。字号快捷键和逐字阴影见 adaptive-text。

## 验证方法

在 2560×1600 屏幕检查画面区域为 2560×1440。比较白云背景文字、发丝和字体菜单。

共用启动器支持汉化脚本单独启动。日文模式仍需原版 HCB。用 `Start.cmd --check` 检查安装，反馈前请遮盖日志中的个人路径。

## 开发文档

[高清渲染](docs/technical/hd-text.md) · [立绘与 CG 实测](docs/technical/hd-display.md) · [启动检查与错误码](docs/troubleshooting/startup.md)

[构建和测试](docs/build.md) · [分支维护](docs/branches.md) · [MPL-2.0](LICENSE) · [第三方许可](licenses)

基于 [RFVP](https://github.com/xmoezzz/rfvp)，本项目由 AI 编写。
