# 官方立绘鉴赏的缩放、拖动与旋转

## 进入与退出

脚本在图像槽 2503 绑定 a_bus_s1。gpu_prim.rs 识别这个标记后切换 PortraitView 的活动状态。《星辰恋曲》本篇和 Finale 已自带此标记，直接读取 graph_bs 立绘。EH 的适配脚本在官方入口补上标记，五彩三部曲把近景身体和表情换成同角色的普通距离资源。进入或离开鉴赏时清空变换和拖动状态。

## 星辰恋曲的距离参数与资源匹配

Adapt-AstralGallery.ps1 验证两作各自的 14 参数绘制函数和 10 个官方鉴赏调用点。全部通过后，仅在这些位置把第 5 个实参从 0 改成 1。脚本由此选用无 L 后缀的身体和表情，剧情调用点保持原值。

Finale 由启动器定位本篇目录，播放器按需挂载其中的 graph_bs.bin。先检查本地普通版，其次检查本篇同名的身体和表情是否齐全，并比较两作 L 版身体和表情的压缩长度。匹配时为缺少的普通版建立资源别名，无法匹配时指回本地 L 版。原始资源包和 HCB 均不写入。图像路径保留 graph_bs 前缀供视图变换识别。

在两份游戏目录分别命名为 main、finale 的测试环境下，将 FVP_ASTRAL_TEST 指向父目录，运行 astral_album_pairs 测试。它在 GBK、Shift-JIS 两种编码下分别检查有无本篇时的 142 组身体和表情数据及帧数。

## 输入与坐标

app.rs 把鼠标位置换算为游戏坐标。滚轮每格将比例乘以 1.18，限制在 12.5% 到 400%。中键拖动累加游戏坐标差。Q 逆时针、E 顺时针，每次 5°，长按使用系统按键重复。鼠标须位于画面内。Home 将比例恢复为 1，角度和偏移清零。

## 旋转中心为何不会漂移

在屏幕坐标中，Y 轴向下，正角度对应顺时针。设 p 为当前鼠标位置，t 为偏移，R 为这一步的旋转，缩放倍率变化为 k。旋转时使用以下更新式，缩放时将 R 换成 k 倍单位矩阵。

```text
t' = p + R × (t − p)
M' = T(t') × Rz(θ + Δθ) × S(scale) × M
```

原先落在 p 的点经过变换仍位于 p。旋转角按 72 个整数步取模，每帧从步数计算旋转矩阵，避免反复累乘模型矩阵。身体和表情都使用同一个变换。只对 graph_bs/ 下的立绘左乘矩阵，背景和菜单保留原矩阵。

实现见 [portrait_view.rs](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/blob/gallery-zoom/engine/crates/rfvp/src/rendering/portrait_view.rs)。单元测试 portrait_view_rotation 检查先缩放和平移再旋转 90°、反向旋转、固定点、背景隔离、复位和退出重进。

## 移植与验收

核心文件位于 engine/crates/rfvp/src，主要入口为 rendering/portrait_view.rs、rendering/gpu_prim.rs、subsystem/resources/vfs.rs 和 scripts/adapters 的鉴赏适配器。

逐作确认入口标记和指令签名。只给身体及配套表情应用同一变换。退出时清理视图，Finale 另查本篇资源。

**验收**　滚轮缩放，中键拖动，Q / E 旋转，Home 复位。右键退出再进入，确认视角复位。切换 CG 差分时检查过渡。

**限制**　不在剧情或 CG 鉴赏里启用立绘操作。缺少普通距离素材时沿用游戏自带近景。
