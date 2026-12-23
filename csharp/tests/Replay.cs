using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
namespace RiceMath.Verify.Tests;

/// <summary>Replays the oracle tables of tests/fixtures through the C# methods.</summary>
internal static class Replay
{
    static readonly string[] Classes = { "nan", "-inf", "-normal", "-subnormal", "-zero", "+zero", "+subnormal", "+normal", "+inf" };
    static string Unescape(string s)
    {
        var o = new StringBuilder();
        for (int i = 0; i < s.Length; i++)
        {
            char c = s[i];
            if (c == '\\') { c = s[++i]; c = c switch { 'n' => '\n', 't' => '\t', 'r' => '\r', _ => c }; }
            o.Append(c);
        }
        return o.ToString();
    }
    static double Real(string s)
    {
        ulong bits = ulong.Parse(s.AsSpan(2), NumberStyles.HexNumber, CultureInfo.InvariantCulture);
        return s.Length == 10 ? BitConverter.Int32BitsToSingle((int)bits) : BitConverter.Int64BitsToDouble((long)bits);
    }
    static float Single(string s) => (float)Real(s);
    static double[] Vec64(string s) => s == "-" ? Array.Empty<double>() : s.Split(',').Select(Real).ToArray();
    static float[] Vec32(string s) => s == "-" ? Array.Empty<float>() : s.Split(',').Select(Single).ToArray();
    static Tolerance Tol(string s)
    {
        var t = s.Split(':');
        return t[0] == "ulps" ? Tolerance.FromUlps(ulong.Parse(t[1], CultureInfo.InvariantCulture)) : Tolerance.FromAbsRel(Real(t[1]), Real(t[2]));
    }
    static ToleranceF32 Tol32(string s)
    {
        var t = s.Split(':');
        return t[0] == "ulps" ? ToleranceF32.FromUlps(ulong.Parse(t[1], CultureInfo.InvariantCulture)) : ToleranceF32.FromAbsRel(Single(t[1]), Single(t[2]));
    }
    static AxisKind AxisOf(string s) => s == "linear" ? AxisKind.Linear : AxisKind.Log10;
    static Score MakeScore(string data)
    {
        var parts = data.Split('|'); var axis = parts[1].Split(',');
        var cases = new List<Case>();
        if (parts[2] != "-") foreach (var c in parts[2].Split(',')) { var f = c.Split(':'); cases.Add(new Case(long.Parse(f[0], CultureInfo.InvariantCulture), Real(f[1]), Real(f[2]), Real(f[3]))); }
        return new Score(parts[0].Split(',').Select(Tol).ToArray(), AxisOf(axis[0]), Real(axis[1]), Real(axis[2]), cases.ToArray());
    }
    static ScoreF32 MakeScore32(string data)
    {
        var parts = data.Split('|'); var axis = parts[1].Split(',');
        var cases = new List<CaseF32>();
        if (parts[2] != "-") foreach (var c in parts[2].Split(',')) { var f = c.Split(':'); cases.Add(new CaseF32(long.Parse(f[0], CultureInfo.InvariantCulture), Real(f[1]), Single(f[2]), Single(f[3]))); }
        return new ScoreF32(parts[0].Split(',').Select(Tol32).ToArray(), AxisOf(axis[0]), Real(axis[1]), Real(axis[2]), cases.ToArray());
    }
    static string Text(Action<Writer> run)
    {
        var o = new MemoryStream();
        run(b => o.Write(b));
        return Encoding.UTF8.GetString(o.ToArray());
    }
    static object Call(string f, bool n, string arg)
    {
        var a = arg.Split(',');
        switch (f)
        {
            case "class": return Classes[(int)(n ? Verify.Class(Single(arg)) : Verify.Class(Real(arg)))];
            case "ulp_distance": { var d = n ? Verify.UlpDistance(Single(a[0]), Single(a[1])) : Verify.UlpDistance(Real(a[0]), Real(a[1])); return d.HasValue ? d.Value.ToString(CultureInfo.InvariantCulture) : "none"; }
            case "ulp_size": return n ? (object)Verify.UlpSize(Single(a[0])) : Verify.UlpSize(Real(a[0]));
            case "abs_error": return n ? (object)Verify.AbsError(Single(a[0]), Single(a[1])) : Verify.AbsError(Real(a[0]), Real(a[1]));
            case "rel_error": return n ? (object)Verify.RelError(Single(a[0]), Single(a[1])) : Verify.RelError(Real(a[0]), Real(a[1]));
            case "ulp_error": return n ? (object)Verify.UlpError(Real(a[0]), Single(a[1])) : Verify.UlpError(Real(a[0]), Real(a[1]));
            case "class_match": return n ? (object)Verify.ClassMatch(Single(a[0]), Single(a[1])) : Verify.ClassMatch(Real(a[0]), Real(a[1]));
            case "check": return (n ? Verify.Check(Tol32(a[0]), Single(a[1]), Single(a[2])) : Verify.Check(Tol(a[0]), Real(a[1]), Real(a[2]))) ? "true" : "false";
            case "first_passing":
                {
                    int c = a.Length - 2;
                    long? t = n ? Verify.FirstPassing(a.Take(c).Select(Tol32).ToArray(), Single(a[c]), Single(a[c + 1])) : Verify.FirstPassing(a.Take(c).Select(Tol).ToArray(), Real(a[c]), Real(a[c + 1]));
                    return t.HasValue ? t.Value.ToString(CultureInfo.InvariantCulture) : "none";
                }
            case "x_bin":
                {
                    var b = Verify.XBin(new Axis(AxisOf(a[0]), Real(a[1]), Real(a[2])), long.Parse(a[3], CultureInfo.InvariantCulture), Real(a[4]));
                    return b.Kind switch { XBinKind.Bin => "bin:" + b.Index, XBinKind.Under => "under", XBinKind.Over => "over", _ => "nan" };
                }
            case "error_bin": return Verify.ErrorBin(long.Parse(a[0], CultureInfo.InvariantCulture), a[1] == "none" ? null : ulong.Parse(a[1], CultureInfo.InvariantCulture)).ToString(CultureInfo.InvariantCulture);
            case "parse_f64": return Verify.ParseF64(arg);
            case "parse_f32": return Verify.ParseF32(arg);
            case "parse_expect":
                {
                    var e = Verify.ParseExpect(arg);
                    return e.Kind switch { ExpectKind.Value => "value", ExpectKind.NoValue => "NoValue", ExpectKind.InvalidInput => "InvalidInput:" + e.Name, ExpectKind.Format => "Format:" + e.Line, _ => "Io" };
                }
            case "list": { var items = Verify.List(arg.Substring(2), arg[0]); return items.Length + ":" + string.Join("|", items); }
            case "parse_table": return Verify.ParseTable(arg);
            case "read_file": { var t = Verify.ReadFile(arg); return "bytes=" + Encoding.UTF8.GetByteCount(t) + ";lines=" + t.Count(c => c == '\n'); }
            case "write_repr_f64": return Text(w => Verify.WriteReprF64(w, Real(arg)));
            case "l2_norm": return n ? (object)Verify.L2Norm(Vec32(arg)) : Verify.L2Norm(Vec64(arg));
            case "rel_l2_error": { var p = arg.Split('|'); return n ? (object)Verify.RelL2Error(Vec32(p[0]), Vec32(p[1])) : Verify.RelL2Error(Vec64(p[0]), Vec64(p[1])); }
            case "rel_max_error": { var p = arg.Split('|'); return n ? (object)Verify.RelMaxError(Vec32(p[0]), Vec32(p[1])) : Verify.RelMaxError(Vec64(p[0]), Vec64(p[1])); }
            case "max_abs_error":
                {
                    var p = arg.Split('|');
                    return n ? (object)Verify.MaxAbsError(Vec32(p[0]), Vec32(p[1])) : Verify.MaxAbsError(Vec64(p[0]), Vec64(p[1]));
                }
            case "write_summary": return Text(w => { if (n) Verify.WriteSummary(w, MakeScore32(arg)); else Verify.WriteSummary(w, MakeScore(arg)); });
            case "write_markdown":
                {
                    int at = arg.IndexOf('|'); string title = arg.Substring(0, at), rest = arg.Substring(at + 1);
                    return Text(w => { if (n) Verify.WriteMarkdown(w, title, MakeScore32(rest)); else Verify.WriteMarkdown(w, title, MakeScore(rest)); });
                }
            default: throw new InvalidOperationException("unhandled fixture function " + f);
        }
    }
    static void Equal(object got, string expected)
    {
        switch (got)
        {
            case Table t:
                if (!expected.StartsWith($"columns={t.Columns};header={t.Header};records={t.Records}", StringComparison.Ordinal)) throw new Exception(got + " != " + expected);
                return;
            case AbsMaximum m: Equal(m.Value, expected.Split('@')[0]); if (m.Index != long.Parse(expected.Split('@')[1], CultureInfo.InvariantCulture)) throw new Exception(m + " != " + expected); return;
            case AbsMaximumF32 m: Equal(m.Value, expected.Split('@')[0]); if (m.Index != long.Parse(expected.Split('@')[1], CultureInfo.InvariantCulture)) throw new Exception(m + " != " + expected); return;
            case double v:
                if (expected == "nan" ? double.IsNaN(v) : BitConverter.DoubleToInt64Bits(v) == (long)ulong.Parse(expected.AsSpan(2), NumberStyles.HexNumber, CultureInfo.InvariantCulture)) return;
                break;
            case float v:
                if (expected == "nan" ? float.IsNaN(v) : BitConverter.SingleToInt32Bits(v) == (int)uint.Parse(expected.AsSpan(2), NumberStyles.HexNumber, CultureInfo.InvariantCulture)) return;
                break;
            case bool b: if ((b ? "1" : "0") == expected || (b ? "true" : "false") == expected) return; break;
            default: if (got.ToString() == expected) return; break;
        }
        throw new Exception(got + " != " + expected);
    }
    static string ErrorText(VerifyException e) => e.Kind switch
    {
        VerifyErrorKind.InvalidInput => "InvalidInput:" + e.Field,
        VerifyErrorKind.NoValue => "NoValue",
        VerifyErrorKind.Format => "Format:" + e.Index,
        VerifyErrorKind.Io => "Io",
        _ => e.Kind.ToString(),
    };
    /// <summary>Runs every row of the two tables; returns the number of rows.</summary>
    internal static int Run(string root, int part = 0, int parts = 1)
    {
        int count = 0;
        foreach (var file in new[] { "exact.tsv", "values.tsv" })
        {
            int lineNumber = 0;
            foreach (var line in File.ReadLines(Path.Combine(root, "tests", "fixtures", file)))
            {
                lineNumber++;
                if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal)) continue;
                if ((lineNumber % parts) != part) continue;
                var r = line.Split('\t');
                try
                {
                    bool n = r[1] == "f32";
                    string arg = Unescape(r[2]);
                    object got;
                    try { got = Call(r[0], n, arg); }
                    catch (VerifyException e) { if (ErrorText(e) != r[3]) throw new Exception(ErrorText(e) + " != " + r[3]); count++; continue; }
                    if (r[3] != "-") throw new Exception("expected failure " + r[3]);
                    if (file == "exact.tsv") Equal(got, Unescape(r[4]));
                    else
                    {
                        double y = Convert.ToDouble(got, CultureInfo.InvariantCulture), oracle = double.Parse(r[4], CultureInfo.InvariantCulture);
                        bool narrow = n && r[0] != "ulp_error";
                        double bound = double.Parse(r[5], CultureInfo.InvariantCulture) * ((narrow ? Math.Pow(2, -23) : Math.Pow(2, -52)) * Math.Abs(oracle) + (narrow ? 1.17549435E-38 : 2.2250738585072014E-308));
                        if (!(Math.Abs(y - oracle) <= bound)) throw new Exception($"{y} != {oracle} bound {bound}");
                        if (r[6] != "-")
                        {
                            double x = double.Parse(r[6], CultureInfo.InvariantCulture);
                            if (!(Math.Abs(y - x) <= bound + Math.Abs(x - oracle))) throw new Exception("route X");
                        }
                    }
                    count++;
                }
                catch (Exception e) when (e is not OperationCanceledException) { throw new Exception($"{file}:{lineNumber} {r[0]}: {e.Message}", e); }
            }
        }
        return count;
    }
}
