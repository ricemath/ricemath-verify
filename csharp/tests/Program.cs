using System;
using System.IO;
namespace RiceMath.Verify.Tests;

internal static class Program
{
    static string Root()
    {
        var dir = new DirectoryInfo(Directory.GetCurrentDirectory());
        while (dir != null && !File.Exists(Path.Combine(dir.FullName, "tests", "fixtures", "MANIFEST"))) dir = dir.Parent;
        return dir?.FullName ?? throw new InvalidOperationException("run the tests from the repository");
    }
    static int Main()
    {
        string root = Root();
        int failed = 0;
        void Run(string name, Action test)
        {
            try { test(); Console.WriteLine("PASS " + name); }
            catch (Exception e) { failed++; Console.Error.WriteLine("FAIL " + name + ": " + e); }
        }
        Run("coverage", () => Coverage.Run(root));
        Run("replay", () => { int n = Replay.Run(root); if (n < 7000) throw new Exception("missing fixture rows " + n); Console.WriteLine("C# oracle replay: " + n + " rows passed"); });
        Run("behaviour", () => Behaviour.Run(root));
        Run("threads", () => Behaviour.Threads(root));
        Run("example", () => Example.Run(root));
        return failed == 0 ? 0 : 1;
    }
}
