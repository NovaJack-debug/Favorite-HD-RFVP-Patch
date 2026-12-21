using System;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Windows.Forms;

internal static class Launcher
{
    [STAThread]
    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--version")
        {
            Console.WriteLine(BuildInfo.Version);
            return 0;
        }
        try
        {
            string root = AppDomain.CurrentDomain.BaseDirectory;
            string script = Path.Combine(root, "Favorite-HD", "Start-FVP.ps1");
            if (!File.Exists(script)) throw new FileNotFoundException(
                "[E301] 找不到启动脚本。请将完整主补丁解压到游戏目录。\n" + script);
            string versionPath = Path.Combine(root, "Favorite-HD", "VERSION");
            if (!File.Exists(versionPath) || File.ReadAllText(versionPath).Trim() != BuildInfo.Version)
                throw new InvalidOperationException("[E304] 启动器与补丁版本不一致。请重新解压完整主包。");
            string directory = Path.Combine(root, ".");
            bool setup = args.Length > 0 && args[0] == "--steam-setup";
            bool port = args.Length > 0 && args[0] == "--steam-port";
            bool detachedEH = args.Length > 0 && args[0] == "--steam-eh-bili";
            bool steamEH = detachedEH || (args.Length > 0 && args[0] == "--steam-eh");
            // Steam expands %command% to its original game command. Only use
            // the path to locate the game. Never execute or relay its arguments.
            int index = (setup || port || steamEH) ? 1 : 0;
            string game = args.Length > index ? args[index] : null;
            if (setup && String.IsNullOrWhiteSpace(game) &&
                (!File.Exists(Path.Combine(root, "Hoshimemo_HD.hcb")) ||
                 (!File.Exists(Path.Combine(root, "Memoria.exe")) &&
                  !File.Exists(Path.Combine(root, "HoshiMemo_HD.exe")))))
            {
                using (var picker = new OpenFileDialog())
                {
                    picker.Title = "选择 Steam《星空的记忆》本篇目录中的 Memoria.exe 或 HoshiMemo_HD.exe";
                    picker.Filter = "星空的记忆 Steam 本篇|Memoria.exe;HoshiMemo_HD.exe";
                    picker.RestoreDirectory = true;
                    if (picker.ShowDialog() != DialogResult.OK) return 0;
                    game = picker.FileName;
                }
            }
            if (steamEH)
            {
                if (!String.IsNullOrWhiteSpace(game))
                {
                    if (!Path.IsPathRooted(game) || !File.Exists(game) ||
                        !String.Equals(Path.GetFileName(game), "HoshimemoEH_HD.exe", StringComparison.OrdinalIgnoreCase))
                        throw new InvalidOperationException("[E214] 请选择 Steam 版 EH 的 HoshimemoEH_HD.exe。");
                    directory = Path.GetDirectoryName(Path.GetFullPath(game));
                }
                if (!File.Exists(Path.Combine(directory, "HoshimemoEH_HD.hcb")))
                    throw new InvalidOperationException("[E214] 未找到 Steam EH 脚本。请按 Steam-EH.cmd 的提示设置启动选项。");
            }
            else if (!String.IsNullOrWhiteSpace(game) && (setup || Path.IsPathRooted(game)))
            {
                string exe = Path.GetFileName(game);
                if ((!String.Equals(exe, "Memoria.exe", StringComparison.OrdinalIgnoreCase) &&
                     !String.Equals(exe, "HoshiMemo_HD.exe", StringComparison.OrdinalIgnoreCase)) ||
                    !File.Exists(game))
                    throw new InvalidOperationException("[E214] 请确认 Steam 启动选项和本篇程序路径。");
                directory = Path.GetDirectoryName(Path.GetFullPath(game));
                if (!File.Exists(Path.Combine(directory, "Hoshimemo_HD.hcb")))
                    throw new InvalidOperationException("[E214] 未找到 Steam 本篇 Hoshimemo_HD.hcb。");
            }
            string powershell = Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe");
            var start = new ProcessStartInfo(powershell,
                "-NoProfile -STA -ExecutionPolicy Bypass -File \"" + script + "\" \"" + directory + "\" -Gui" +
                (setup ? " -SteamSetup" : port ? " -SteamPort" :
                 detachedEH ? " -SteamEHBili" : steamEH ? " -SteamEH" : ""));
            start.UseShellExecute = false;
            // Avoid loading PowerShell 7 modules in Windows PowerShell 5.1.
            start.EnvironmentVariables["PSModulePath"] =
                Path.Combine(Path.GetDirectoryName(powershell), "Modules");
            start.CreateNoWindow = true;
            start.RedirectStandardError = true;
            start.StandardErrorEncoding = Encoding.UTF8;
            start.WorkingDirectory = root;
            using (var child = Process.Start(start))
            {
                string detail = child.StandardError.ReadToEnd().Trim();
                child.WaitForExit();
                if (child.ExitCode != 0)
                {
                    if (!detail.StartsWith("[E"))
                        detail = "[E500] 启动脚本执行失败。请确认 PowerShell 可用，并检查补丁是否完整。\n"
                            + script + "\n" + detail;
                    throw new InvalidOperationException(detail);
                }
            }
            return 0;
        }
        catch (Exception error)
        {
            MessageBox.Show(error.Message, "Favorite HD RFVP Patch", MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
    }
}
