# LOG、F7 与跨启动文本回跳

hd_rewind.rs 按五部 HCB 的指令特征识别对白开始、等待、写入历史和 LOG 点击位置。到达等待点时捕获 VM、场景、镜头运动、渐变和历史状态；对白提前提交时补录最近一句。点击 LOG 正文时读取脚本选中的行及其历史序号。头像与喇叭走各自图元的命中检测。恢复时同时还原镜头坐标及运动进度，无姓名行返回空姓名以隐藏头像。

F7 从当前会话保留的快照建立列表。快照按内容边界分块后用 zlib 压缩，相邻记录复用相同块。会话的压缩预算为 32 MiB。手动存档的历史在游戏目录的 Favorite-HD-Data/rewind-history 下保存，所有槽位共用 256 MiB。索引关联存档摘要，磁盘块按压缩内容的 SHA-256 命名，多个槽位可引用同一块。读档时校验关联，覆盖槽位时更新引用并回收无引用块。

核心源码在 engine/crates/rfvp/src 的 hd_rewind.rs、sakura_rewind.rs、sakura_rewind_archive.rs、sakura_rewind_store.rs 和 rewind_picker.rs。

