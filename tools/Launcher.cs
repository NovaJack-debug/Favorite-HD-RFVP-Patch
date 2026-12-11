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
            Console.WriteLine("1.00");
            return 0;
        }
        try
        {
            string root = AppDomain.CurrentDomain.BaseDirectory;
            string directory;
            if (args.Length == 0)
            {
                using (var dialog = new FolderBrowserDialog())
                {
                    dialog.Description = "选择包含游戏 HCB 文件的原游戏目录";
                    dialog.ShowNewFolderButton = false;
                    if (dialog.ShowDialog() != DialogResult.OK) return 0;
                    directory = dialog.SelectedPath;
                }
            }
            else if (args.Length == 1) directory = args[0];
            else throw new ArgumentException("请选择一个游戏目录。");
            string script = Path.Combine(root, "Start-FVP.ps1");
            if (!File.Exists(script)) throw new FileNotFoundException("请先完整解压补丁包。", script);
            string powershell = Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe");
            // A final dot keeps a Windows root's trailing backslash away from the closing quote.
            string game = Path.Combine(Path.GetFullPath(directory), ".");
            var start = new ProcessStartInfo(powershell,
                "-NoProfile -ExecutionPolicy Bypass -File \"" + script + "\" \"" + game + "\"");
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
