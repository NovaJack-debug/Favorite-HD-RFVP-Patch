# OP 音轨与视频图层

## 播放路径

七作的 OP 脚本向 Movie 传入路径和 nil。通用实现将 nil 映射到 LayerNoAudio，视频仍随图层绘制，但不会创建音频流。改用模态播放会改变脚本运行方式。

1.04 在 `engine/crates/rfvp/src/subsystem/components/syscalls/movie.rs` 的 movie_play 中选择 LayerWithAudio。播放器保留原视频图层和脚本控制流程，同时将音频管理器交给视频解码器。脚本仍可轮询 MovieState，并通过 MovieStop 停止播放。

## 范围与验证

- Windows GPU 版本在脚本识别后检查视频路径，统一斜杠、相对路径前缀和 ASCII 大小写。
- movie/01.wmv 和 movie/02.wmv 可使用带音轨的图层。已识别的 HD 游戏还接受 movei/01.wmv 和 movei/02.wmv，这是白永汉化脚本实际使用的目录名。
- 原有非 nil 调用继续使用模态播放。meffect/001.wmv 等普通特效维持原有行为。opening_paths_exclude_effects 测试覆盖路径边界。
- 回归范围为星空两作和五彩三部曲各一段、白永本篇两段、Finale 一段。白永汉化视频的双语字幕随画面一起解码。

新增作品时先确认脚本是否另播 BGM，再决定是否需要启用视频音轨，避免同一首曲子播放两次。
