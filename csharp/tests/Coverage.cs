using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.RegularExpressions;
namespace RiceMath.Verify.Tests;

/// <summary>Every function of the C header has a method, or a named reason in csharp/README.md.</summary>
internal static class Coverage
{
    static string Pascal(string name) => string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p.Substring(1)));
    internal static void Run(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_verify.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"\b(rm_verify_[a-z0-9_]+)\(").Select(m => m.Groups[1].Value).Where(n => !n.StartsWith("rm_verify_" + "x_", StringComparison.Ordinal) || true).Distinct().ToList();
        if (names.Count < 60) throw new Exception("too few header functions: " + names.Count);
        var methods = typeof(Verify).GetMethods(BindingFlags.Public | BindingFlags.Static).GroupBy(m => m.Name).ToDictionary(g => g.Key, g => g.ToList());
        int section = readme.IndexOf("## Functions without a method", StringComparison.Ordinal);
        if (section < 0) throw new Exception("README has no section 'Functions without a method'");
        string reasons = readme.Substring(section);
        var missing = new List<string>();
        foreach (var n in names)
        {
            string bare = n.Substring("rm_verify_".Length);
            bool narrow = bare.EndsWith("_f32", StringComparison.Ordinal) && bare != "parse_f32";
            string baseName = Pascal(narrow ? bare.Substring(0, bare.Length - 4) : bare);
            bool bound = methods.TryGetValue(baseName, out var list) && list.Count > 0;
            if (bound && narrow) bound = list!.Any(m => m.GetParameters().Any(p => p.ParameterType.Name.Contains("Single") || p.ParameterType.Name.Contains("F32") || p.ParameterType.GenericTypeArguments.Any(g => g.Name.Contains("Single") || g.Name.Contains("F32"))));
            if (bare == "version") bound = methods.ContainsKey("Version");
            if (!bound && !Regex.IsMatch(reasons, "`" + n + "`[^\\n]*\\S")) missing.Add(n);
        }
        if (missing.Count > 0) throw new Exception("no method and no reason for: " + string.Join(", ", missing));
        foreach (Match m in Regex.Matches(reasons, @"`(rm_verify_[a-z0-9_]+)`"))
            if (!names.Contains(m.Groups[1].Value)) throw new Exception("README names an unknown function " + m.Groups[1].Value);
    }
}
