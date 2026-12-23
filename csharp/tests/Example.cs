using System;
using System.Globalization;
using System.IO;
using System.Linq;
namespace RiceMath.Verify.Tests;

/// <summary>The examples of csharp/README.md: the test runs them and compares the page.</summary>
internal static class Example
{
    // example-begin
    static void Main1()
    {
        double expected = 1.0;
        double got = 1.0000000000000004;
        Console.WriteLine("ULP distance: " + Verify.UlpDistance(expected, got));
        Console.WriteLine("class of zero: " + Verify.Class(0.0));
        Console.WriteLine("passes 2 ULPs: " + Verify.Check(Tolerance.FromUlps(2), expected, got));
        Console.WriteLine("passes 1 ULP: " + Verify.Check(Tolerance.FromUlps(1), expected, got));
    }
    // example-end
    // error-begin
    static void Main2()
    {
        try
        {
            Verify.ErrorBin(2, null);
        }
        catch (VerifyException e)
        {
            Console.WriteLine($"kind: {e.Kind}");
            Console.WriteLine($"argument: {e.Field} (number {e.Position})");
            Console.WriteLine($"reason: {e.Reason}");
        }
    }
    // error-end
    static string Capture(Action a)
    {
        var old = Console.Out; var w = new StringWriter(CultureInfo.InvariantCulture);
        Console.SetOut(w);
        try { a(); } finally { Console.SetOut(old); }
        return w.ToString().Replace("\r\n", "\n", StringComparison.Ordinal);
    }
    internal static string Body(string source, string begin, string end)
    {
        var lines = source.Split('\n').SkipWhile(l => l.Trim() != "// " + begin).Skip(1).TakeWhile(l => l.Trim() != "// " + end).ToArray();
        // lines: method header, braces, body; the body is the lines inside the outer braces
        var inner = lines.Skip(2).Take(lines.Length - 3).Select(l => l.Length >= 8 ? l.Substring(8) : l.Trim());
        return string.Join("\n", inner);
    }
    internal static string Output(string name) => Capture(name == "example" ? Main1 : Main2);
    internal static void Run(string root)
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md")).Replace("\r\n", "\n", StringComparison.Ordinal);
        string source = File.ReadAllText(Path.Combine(root, "csharp", "tests", "Example.cs")).Replace("\r\n", "\n", StringComparison.Ordinal);
        foreach (var (name, begin, end) in new[] { ("example", "example-begin", "example-end"), ("error", "error-begin", "error-end") })
        {
            string body = Body(source, begin, end);
            if (!readme.Contains(body, StringComparison.Ordinal)) throw new Exception("README does not hold the " + name + " code");
            string output = Output(name);
            if (!readme.Contains("```text\n" + output + "```", StringComparison.Ordinal)) throw new Exception("README does not hold the " + name + " output:\n" + output);
        }
    }
}
