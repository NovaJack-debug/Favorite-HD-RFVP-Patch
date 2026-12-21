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
            if (args.Length > 0 && args[0].StartsWith("--steam-", StringComparison.OrdinalIgnoreCase))
                throw new InvalidOperationException("[E214] Steam 本篇和 Eternal Heart 请使用 Memoria-Steam 合包内的 Favorite-HD.exe。");
            string powershell = Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe");
            var start = new ProcessStartInfo(powershell,
                "-NoProfile -ExecutionPolicy Bypass -File \"" + script + "\" \"" + directory + "\" -Gui");
            start.UseShellExecute = false;
            // A caller running PowerShell 7 can pass incompatible modules
            // to Windows PowerShell 5.1, shadowing Get-FileHash and Add-Type.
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
