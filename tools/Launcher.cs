using System;
using System.Diagnostics;
using System.IO;
using System.Windows.Forms;

internal static class Launcher
{
    [STAThread]
    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--version")
        {
            Console.WriteLine("1.04");
            return 0;
        }
        try
        {
            string root = AppDomain.CurrentDomain.BaseDirectory;
            string script = Path.Combine(root, "Favorite-HD", "Start-FVP.ps1");
            if (!File.Exists(script)) throw new FileNotFoundException("请将完整补丁解压到游戏目录。", script);
            string directory = Path.Combine(root, ".");
            string powershell = Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe");
            var start = new ProcessStartInfo(powershell,
                "-NoProfile -ExecutionPolicy Bypass -File \"" + script + "\" \"" + directory + "\"");
            start.UseShellExecute = false;
            start.WorkingDirectory = root;
            using (var child = Process.Start(start))
            {
                child.WaitForExit();
                if (child.ExitCode != 0) throw new InvalidOperationException("启动失败。请用 Start.cmd 查看错误详情。");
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

