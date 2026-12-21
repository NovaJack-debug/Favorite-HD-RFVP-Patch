# Favorite HD · 文本回跳（text-rewind）

通过 LOG 正文和 F7 快照列表回到已读台词。保留跨启动的存档历史。

[下载最新正式版 · Windows x64](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/latest) · [主线与实机截图](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch) · [全部分支](docs/branches.md)

[中文故障反馈](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=bug.md) · [中文改进建议](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=feature.md)

这是可独立构建的功能参考分支。玩家请下载主线整合包。专题构建仅供验证，测试前请使用独立游戏副本。

支持《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。

## 实现与移植

主要入口为 hd_rewind.rs、rewind.rs、rewind_archive.rs、rewind_store.rs、rewind_picker.rs 和 subsystem/save_state.rs。

1.13 起先按指令关系定位对白、等待、历史写入与 LOG 点击，再核对已知布局。支持验证第三版兼容说明并在 VM 内跳过重复的回跳代码。详见[回跳机制](docs/technical/text-rewind.md)。保留 RFVJ、RFJ2 和旧存档读取路径。

只可回到已捕获且尚未回收的记录。不会为导入的原版进度自动补建历史。

## 验证方法

点击 LOG 正文，按 F7 回跳，交替保存 902 和 905 并重启读档。检查历史独立、语音匹配与旧档载入。

共用启动器支持汉化脚本单独启动。日文模式仍需原版 HCB。用 `Start.cmd --check` 检查安装，反馈前请遮盖日志中的个人路径。

## 开发文档

[文本回跳](docs/technical/text-rewind.md) · [启动检查与错误码](docs/troubleshooting/startup.md)

[构建和测试](docs/build.md) · [分支维护](docs/branches.md) · [MPL-2.0](LICENSE) · [第三方许可](licenses)

基于 [RFVP](https://github.com/xmoezzz/rfvp)，本项目由 AI 编写。
