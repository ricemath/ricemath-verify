using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using RiceMath.Verify;

namespace RiceMath.Verify.Tests;

/// <summary>Compares the histogram functions with tests/data/histogram_merge.tsv.</summary>
internal static class Histograms
{
    static HistCase[] Cases(string text) => text == "-" ? Array.Empty<HistCase>() : text.Split(',').Select(item =>
    {
        int at = item.IndexOf(':');
        string x = item.Substring(0, at), d = item.Substring(at + 1);
        return new HistCase(x == "nan" ? double.NaN : double.Parse(x, CultureInfo.InvariantCulture), d == "none" ? null : ulong.Parse(d, CultureInfo.InvariantCulture));
    }).ToArray();
    internal static int Run(string root)
    {
        int rows = 0, errors = 0;
        foreach (var line in File.ReadLines(Path.Combine(root, "tests", "data", "histogram_merge.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal)) continue;
            var f = line.Split('\t');
            int bar = f[2].IndexOf('|');
            string a = bar < 0 ? f[2] : f[2].Substring(0, bar), b = bar < 0 ? "" : f[2].Substring(bar + 1);
            var axis = new Axis(AxisKind.Linear, 0.0, 4.0);
            var from = new Axis(AxisKind.Linear, 0.0, f[3] == "-" ? 4.0 : 8.0);
            try
            {
                string got;
                switch (f[0])
                {
                    case "merge_histograms": got = string.Join(",", Verify.MergeHistograms(axis, Cases(a), from, Cases(b))); break;
                    case "histogram_total": got = Verify.HistogramTotal(axis, Cases(a)).ToString(CultureInfo.InvariantCulture); break;
                    case "error_quantile":
                        int slash = b.IndexOf('/');
                        got = Verify.ErrorQuantile(axis, Cases(a), ulong.Parse(b.Substring(0, slash), CultureInfo.InvariantCulture), ulong.Parse(b.Substring(slash + 1), CultureInfo.InvariantCulture))?.ToString(CultureInfo.InvariantCulture) ?? "none";
                        break;
                    default: throw new Exception("unknown function " + f[0]);
                }
                if (f[3] != "-") throw new Exception("expected failure " + f[3] + " for " + line);
                if (got != f[4]) throw new Exception(got + " != " + f[4] + " for " + line);
            }
            catch (VerifyException e)
            {
                if (f[3] == "-") throw;
                string token = e.Kind == VerifyErrorKind.InvalidInput ? "InvalidInput:" + e.Field : e.Kind.ToString();
                if (token != f[3]) throw new Exception(token + " != " + f[3] + " for " + line);
                errors++;
            }
            rows++;
        }
        if (rows != 38 || errors != 4) throw new Exception("rows " + rows + " errors " + errors);
        return rows;
    }
}
