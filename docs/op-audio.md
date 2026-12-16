# OP 音轨与视频图层

## 播放路径

七作的 OP 脚本向 Movie 传入路径和 nil。通用实现将 nil 映射到 LayerNoAudio，视频仍随图层绘制，但不会创建音频流。改用模态播放会改变脚本运行方式。

1.04 在 `engine/crates/rfvp/src/subsystem/components/syscalls/movie.rs` 的 movie_play 中选择 LayerWithAudio。播放器保留原视频图层和脚本控制流程，同时将音频管理器交给视频解码器。脚本仍可轮询 MovieState，并通过 MovieStop 停止播放。

## 视频图层尺寸

七作使用桌面启动路径。在 `AppBuilder::with_vfs` 识别脚本后，将 `Parser::get_screen_size()` 传给 `VideoManager::set_scene_size`。解码纹理和影片图元 4094 均使用脚本画布坐标，最后由渲染器统一缩放到窗口。窗口尺寸和 DPI 不参与影片图层尺寸计算。

回归时分别从转换档和 RFVP 原生档进入《星空的记忆 HD》OP。模拟 1280×720、1920×1080、2560×1600 窗口，检查影片图元从 (0, 0) 开始，图元与纹理均为 1920×1080。比较不同窗口下同一帧的完整 RGBA 数据，确认四边内容一致。

## 范围与验证

- Windows GPU 版本在脚本识别后检查视频路径，统一斜杠、相对路径前缀和 ASCII 大小写。
- movie/01.wmv 和 movie/02.wmv 可使用带音轨的图层。已识别的 HD 游戏还接受 movei/01.wmv 和 movei/02.wmv，这是白永汉化脚本实际使用的目录名。
- 原有非 nil 调用继续使用模态播放。meffect/001.wmv 等普通特效维持原有行为。opening_paths_exclude_effects 测试覆盖路径边界。
- 回归范围为星空两作和五彩三部曲各一段、白永本篇两段、Finale 一段。白永汉化视频的双语字幕随画面一起解码。

新增作品时先确认脚本是否另播 BGM，再决定是否需要启用视频音轨，避免同一首曲子播放两次。
