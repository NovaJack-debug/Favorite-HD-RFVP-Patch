@echo off
setlocal DisableDelayedExpansion
chcp 65001 >nul
echo Steam 星空的记忆 Eternal Heart
echo 在 Steam 库右键游戏，打开「属性」→「通用」→「启动选项」，复制下面对应的一整行。
echo.
echo 英文原版、官方补丁英文版或已覆盖安装的汉化版
echo "%~dp0Favorite-HD.exe" --steam-eh %%command%%
echo.
echo 仅当 B 站汉化单独解压到启动器旁的 EH-Bili 文件夹时
echo "%~dp0Favorite-HD.exe" --steam-eh-bili %%command%%
echo.
echo 保留路径两侧的引号和 %%command%%，从 Steam 启动即可。本窗口不会修改游戏文件。
pause
