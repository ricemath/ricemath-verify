using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
namespace RiceMath.Verify;

/// <summary>The functions of the ricemath accuracy scoring library.</summary>
public static unsafe partial class Verify
{
    static ReadOnlySpan<T> Nz<T>(ReadOnlySpan<T> s) where T : unmanaged => s.IsEmpty ? new T[1].AsSpan(0, 0) : s;
    static Verify() { Loader.Install(); }
    /// <summary>The environment variable that names the C library file.</summary>
    public const string LibraryVariable = Loader.Variable;
    /// <summary>The file name of the C library on this system.</summary>
    public static string LibraryFileName => Loader.FileName;
    /// <summary>The version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? "";
    /// <summary>Parses a number with the grammar of the core (double).</summary>
    public static double ParseF64(string text)
    {
        var b = Utf8.Bytes(text, out nuint n); var d = new Detail(); int rc; double o;
        fixed (byte* p = b) rc = Native.ParseF64(p, n, out o, ref d);
        Fail.Check(rc, ref d); return o;
    }
    /// <summary>Parses a number with the grammar of the core (float).</summary>
    public static float ParseF32(string text)
    {
        var b = Utf8.Bytes(text, out nuint n); var d = new Detail(); int rc; float o;
        fixed (byte* p = b) rc = Native.ParseF32(p, n, out o, ref d);
        Fail.Check(rc, ref d); return o;
    }
    /// <summary>Parses an expectation token.</summary>
    public static Expect ParseExpect(string text)
    {
        var b = Utf8.Bytes(text, out nuint n); var d = new Detail(); int rc; Expect r = default;
        fixed (byte* p = b)
        {
            rc = Native.ParseExpect(p, n, out NativeExpect e, ref d);
            if (rc == 0) r = new Expect((ExpectKind)e.Kind, e.Name == null ? null : Encoding.UTF8.GetString(e.Name, (int)e.Len), e.Line);
        }
        Fail.Check(rc, ref d); return r;
    }
    /// <summary>Splits a text at a separator (a comma or a semicolon).</summary>
    public static string[] List(string text, Rune separator)
    {
        var b = Utf8.Bytes(text, out nuint n); var d = new Detail(); int rc; string[] r = Array.Empty<string>();
        var buf = new NativeText[(int)n + 1];
        fixed (byte* p = b)
        fixed (NativeText* bp = buf)
        {
            rc = Native.List(p, n, (uint)separator.Value, bp, (nuint)buf.Length, out nuint count, ref d);
            if (rc == 0)
            {
                r = new string[(int)count];
                for (int i = 0; i < r.Length; i++) r[i] = Encoding.UTF8.GetString(buf[i].Data, (int)buf[i].Len);
            }
        }
        Fail.Check(rc, ref d); return r;
    }
    /// <summary>Splits a text at a separator character.</summary>
    public static string[] List(string text, char separator) => List(text, new Rune(separator));
    /// <summary>Finds the input bin of x.</summary>
    public static XBinResult XBin(Axis axis, long bins, double x) { var d = new Detail(); Fail.Check(Native.XBin(in axis, (nuint)bins, x, out XBinResult o, ref d), ref d); return o; }
    /// <summary>Finds the error bin of an ULP distance (null for no distance).</summary>
    public static long ErrorBin(long bins, ulong? ulps) { var d = new Detail(); Fail.Check(Native.ErrorBin((nuint)bins, ulps ?? 0, ulps.HasValue ? 1 : 0, out nuint o, ref d), ref d); return (long)o; }
    static NativeHistCase[] Native4(ReadOnlySpan<HistCase> cases)
    {
        var r = new NativeHistCase[cases.Length];
        for (int i = 0; i < r.Length; i++) r[i] = new NativeHistCase { X = cases[i].X, Ulps = cases[i].Ulps ?? 0, Present = cases[i].Ulps.HasValue ? 1 : 0 };
        return r;
    }
    /// <summary>Builds two 4 by 8 histograms, adds the second into the first and returns 35 counts: 32 cells row by row, then under, over and NaN.</summary>
    public static ulong[] MergeHistograms(Axis axis, ReadOnlySpan<HistCase> cases, Axis from, ReadOnlySpan<HistCase> fromCases)
    {
        var d = new Detail(); var a = Native4(cases); var b = Native4(fromCases); var o = new ulong[35];
        int rc;
        fixed (ulong* p = o) rc = Native.MergeHistograms(in axis, Nz<NativeHistCase>(a), (nuint)a.Length, in from, Nz<NativeHistCase>(b), (nuint)b.Length, p, ref d);
        Fail.Check(rc, ref d); return o;
    }
    /// <summary>Builds a 4 by 8 histogram and returns the saturating total of all counts.</summary>
    public static ulong HistogramTotal(Axis axis, ReadOnlySpan<HistCase> cases) { var d = new Detail(); var a = Native4(cases); Fail.Check(Native.HistogramTotal(in axis, Nz<NativeHistCase>(a), (nuint)a.Length, out ulong o, ref d), ref d); return o; }
    /// <summary>Builds a 4 by 8 histogram and returns the first error bin at rank max(1, ceil(num * n / den)), or null.</summary>
    public static long? ErrorQuantile(Axis axis, ReadOnlySpan<HistCase> cases, ulong num, ulong den) { var d = new Detail(); var a = Native4(cases); Fail.Check(Native.ErrorQuantile(in axis, Nz<NativeHistCase>(a), (nuint)a.Length, num, den, out NativeTier o, ref d), ref d); return o.Present != 0 ? o.Value : null; }
    /// <summary>Checks a text table and counts its columns, header and records.</summary>
    public static Table ParseTable(string text)
    {
        var b = Utf8.Bytes(text, out nuint n); var d = new Detail(); int rc; Table o;
        fixed (byte* p = b) rc = Native.ParseTable(p, n, out o, ref d);
        Fail.Check(rc, ref d); return o;
    }
    /// <summary>Reads a UTF-8 text file through the C library.</summary>
    public static string ReadFile(string path)
    {
        var pb = Utf8.Bytes(path, out nuint pn);
        long size = File.Exists(path) ? new FileInfo(path).Length : 0;
        nuint capacity = (nuint)size + 16;
        while (true)
        {
            var buf = new byte[capacity]; var d = new Detail(); int rc; nuint n;
            fixed (byte* pp = pb)
            fixed (byte* bp = buf) rc = Native.ReadFile(pp, pn, bp, capacity, out n, ref d);
            if (rc == 0) return Encoding.UTF8.GetString(buf, 0, (int)n);
            if (Fail.KindOf(rc) != VerifyErrorKind.InvalidInput || capacity >= (1u << 30)) Fail.Check(rc, ref d);
            capacity *= 4;
        }
    }
    /// <summary>Writes a number as Python repr text through the writer (double).</summary>
    public static long WriteReprF64(Writer writer, double x)
    {
        var st = new WriterState(writer); var h = GCHandle.Alloc(st);
        try { var d = new Detail(); int rc = Native.WriteReprF64(&WriterState.Callback, GCHandle.ToIntPtr(h), x, out nuint n, ref d); st.Error?.Throw(); Fail.Check(rc, ref d); return (long)n; }
        finally { h.Free(); }
    }
    /// <summary>Writes a number as Python repr text through the writer (float).</summary>
    public static long WriteReprF32(Writer writer, float x)
    {
        var st = new WriterState(writer); var h = GCHandle.Alloc(st);
        try { var d = new Detail(); int rc = Native.WriteReprF32(&WriterState.Callback, GCHandle.ToIntPtr(h), x, out nuint n, ref d); st.Error?.Throw(); Fail.Check(rc, ref d); return (long)n; }
        finally { h.Free(); }
    }

    /// <summary>Classifies a number (the C function rm_verify_class).</summary>
    public static FloatClass Class(double x) { var d = new Detail(); Fail.Check(Native.Class(x, out int o, ref d), ref d); return (FloatClass)o; }
    /// <summary>True when both numbers have the same class.</summary>
    public static bool ClassMatch(double expected, double got) { var d = new Detail(); Fail.Check(Native.ClassMatch(expected, got, out int o, ref d), ref d); return o != 0; }
    /// <summary>Absolute error in the input units.</summary>
    public static double AbsError(double expected, double got) { var d = new Detail(); Fail.Check(Native.AbsError(expected, got, out double o, ref d), ref d); return o; }
    /// <summary>Relative error, without a unit.</summary>
    public static double RelError(double expected, double got) { var d = new Detail(); Fail.Check(Native.RelError(expected, got, out double o, ref d), ref d); return o; }
    /// <summary>Smallest absolute bound that passes.</summary>
    public static double MinAbs(double expected, double got) { var d = new Detail(); Fail.Check(Native.MinAbs(expected, got, out double o, ref d), ref d); return o; }
    /// <summary>Smallest relative bound that passes.</summary>
    public static double MinRel(double expected, double got) { var d = new Detail(); Fail.Check(Native.MinRel(expected, got, out double o, ref d), ref d); return o; }
    /// <summary>Spacing of the numbers next to x, in the input units.</summary>
    public static double UlpSize(double x) { var d = new Detail(); Fail.Check(Native.UlpSize(x, out double o, ref d), ref d); return o; }
    /// <summary>Distance in ULPs, or null when there is none.</summary>
    public static ulong? UlpDistance(double a, double b) { var d = new Detail(); Fail.Check(Native.UlpDistance(a, b, out ulong o, out int p, ref d), ref d); return p != 0 ? o : null; }
    /// <summary>Absolute error in fractional ULPs. The oracle is always double.</summary>
    public static double UlpError(double oracle, double got) { var d = new Detail(); Fail.Check(Native.UlpError(oracle, got, out double o, ref d), ref d); return o; }
    /// <summary>Signed error in fractional ULPs. The oracle is always double.</summary>
    public static double SignedUlpError(double oracle, double got) { var d = new Detail(); Fail.Check(Native.SignedUlpError(oracle, got, out double o, ref d), ref d); return o; }
    /// <summary>Largest fractional ULP error and its first index.</summary>
    public static UlpMaximum MaxUlpError(ReadOnlySpan<double> oracle, ReadOnlySpan<double> got) { var d = new Detail(); Fail.Check(Native.MaxUlpError(Nz(oracle), (nuint)oracle.Length, Nz(got), (nuint)got.Length, out UlpMaximum o, ref d), ref d); return o; }
    /// <summary>Euclidean norm.</summary>
    public static double L2Norm(ReadOnlySpan<double> x) { var d = new Detail(); Fail.Check(Native.L2Norm(Nz(x), (nuint)x.Length, out double o, ref d), ref d); return o; }
    /// <summary>Sum of absolute values.</summary>
    public static double L1Norm(ReadOnlySpan<double> x) { var d = new Detail(); Fail.Check(Native.L1Norm(Nz(x), (nuint)x.Length, out double o, ref d), ref d); return o; }
    /// <summary>Relative error in the 2-norm.</summary>
    public static double RelL2Error(ReadOnlySpan<double> expected, ReadOnlySpan<double> got) { var d = new Detail(); Fail.Check(Native.RelL2Error(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out double o, ref d), ref d); return o; }
    /// <summary>Largest relative error of one element.</summary>
    public static double RelMaxError(ReadOnlySpan<double> expected, ReadOnlySpan<double> got) { var d = new Detail(); Fail.Check(Native.RelMaxError(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out double o, ref d), ref d); return o; }
    /// <summary>Relative error in the 1-norm.</summary>
    public static double RelL1Error(ReadOnlySpan<double> expected, ReadOnlySpan<double> got) { var d = new Detail(); Fail.Check(Native.RelL1Error(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out double o, ref d), ref d); return o; }
    /// <summary>Largest absolute error and its first index.</summary>
    public static AbsMaximum MaxAbsError(ReadOnlySpan<double> expected, ReadOnlySpan<double> got) { var d = new Detail(); Fail.Check(Native.MaxAbsError(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out AbsMaximum o, ref d), ref d); return o; }
    /// <summary>Largest ULP distance and its first index.</summary>
    public static DistanceMaximum MaxUlpDistance(ReadOnlySpan<double> expected, ReadOnlySpan<double> got) { var d = new Detail(); Fail.Check(Native.MaxUlpDistance(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out DistanceMaximum o, ref d), ref d); return o; }
    /// <summary>Fits log2 errors to log2 sizes.</summary>
    public static Growth GrowthFit(ReadOnlySpan<double> sizes, ReadOnlySpan<double> errors) { var d = new Detail(); Fail.Check(Native.GrowthFit(Nz(sizes), (nuint)sizes.Length, Nz(errors), (nuint)errors.Length, out Growth o, ref d), ref d); return o; }
    /// <summary>True when got passes the tolerance.</summary>
    public static bool Check(Tolerance tolerance, double expected, double got) { var d = new Detail(); Fail.Check(Native.Check(in tolerance, expected, got, out int o, ref d), ref d); return o != 0; }
    /// <summary>Index of the first tier that passes, or null.</summary>
    public static long? FirstPassing(ReadOnlySpan<Tolerance> tiers, double expected, double got) { var d = new Detail(); Fail.Check(Native.FirstPassing(Nz(tiers), (nuint)tiers.Length, expected, got, out NativeTier o, ref d), ref d); return o.Present != 0 ? o.Value : null; }
    /// <summary>Writes the summary of a score through the writer; returns the byte count.</summary>
    public static long WriteSummary(Writer writer, Score score)
    {
        var s = score.ToNative(out var keep);
        var st = new WriterState(writer); var h = GCHandle.Alloc(st);
        try
        {
            var d = new Detail();
            int rc;
            nuint n;
            fixed (Case* p = keep) { s.Cases = p; rc = Native.WriteSummary(&WriterState.Callback, GCHandle.ToIntPtr(h), in s, out n, ref d); }
            st.Error?.Throw();
            Fail.Check(rc, ref d);
            return (long)n;
        }
        finally { h.Free(); }
    }
    /// <summary>Writes a markdown report of a score through the writer; returns the byte count.</summary>
    public static long WriteMarkdown(Writer writer, string title, Score score)
    {
        var s = score.ToNative(out var keep);
        var tb = Utf8.Bytes(title, out nuint tn);
        var st = new WriterState(writer); var h = GCHandle.Alloc(st);
        try
        {
            var d = new Detail();
            int rc;
            nuint n;
            fixed (Case* p = keep)
            fixed (byte* tp = tb) { s.Cases = p; rc = Native.WriteMarkdown(&WriterState.Callback, GCHandle.ToIntPtr(h), tp, tn, in s, out n, ref d); }
            st.Error?.Throw();
            Fail.Check(rc, ref d);
            return (long)n;
        }
        finally { h.Free(); }
    }

    /// <summary>Classifies a number (the C function rm_verify_class).</summary>
    public static FloatClass Class(float x) { var d = new Detail(); Fail.Check(Native.ClassF32(x, out int o, ref d), ref d); return (FloatClass)o; }
    /// <summary>True when both numbers have the same class.</summary>
    public static bool ClassMatch(float expected, float got) { var d = new Detail(); Fail.Check(Native.ClassMatchF32(expected, got, out int o, ref d), ref d); return o != 0; }
    /// <summary>Absolute error in the input units.</summary>
    public static float AbsError(float expected, float got) { var d = new Detail(); Fail.Check(Native.AbsErrorF32(expected, got, out float o, ref d), ref d); return o; }
    /// <summary>Relative error, without a unit.</summary>
    public static float RelError(float expected, float got) { var d = new Detail(); Fail.Check(Native.RelErrorF32(expected, got, out float o, ref d), ref d); return o; }
    /// <summary>Smallest absolute bound that passes.</summary>
    public static float MinAbs(float expected, float got) { var d = new Detail(); Fail.Check(Native.MinAbsF32(expected, got, out float o, ref d), ref d); return o; }
    /// <summary>Smallest relative bound that passes.</summary>
    public static float MinRel(float expected, float got) { var d = new Detail(); Fail.Check(Native.MinRelF32(expected, got, out float o, ref d), ref d); return o; }
    /// <summary>Spacing of the numbers next to x, in the input units.</summary>
    public static float UlpSize(float x) { var d = new Detail(); Fail.Check(Native.UlpSizeF32(x, out float o, ref d), ref d); return o; }
    /// <summary>Distance in ULPs, or null when there is none.</summary>
    public static ulong? UlpDistance(float a, float b) { var d = new Detail(); Fail.Check(Native.UlpDistanceF32(a, b, out ulong o, out int p, ref d), ref d); return p != 0 ? o : null; }
    /// <summary>Absolute error in fractional ULPs. The oracle is always double.</summary>
    public static double UlpError(double oracle, float got) { var d = new Detail(); Fail.Check(Native.UlpErrorF32(oracle, got, out double o, ref d), ref d); return o; }
    /// <summary>Signed error in fractional ULPs. The oracle is always double.</summary>
    public static double SignedUlpError(double oracle, float got) { var d = new Detail(); Fail.Check(Native.SignedUlpErrorF32(oracle, got, out double o, ref d), ref d); return o; }
    /// <summary>Largest fractional ULP error and its first index.</summary>
    public static UlpMaximum MaxUlpError(ReadOnlySpan<double> oracle, ReadOnlySpan<float> got) { var d = new Detail(); Fail.Check(Native.MaxUlpErrorF32(Nz(oracle), (nuint)oracle.Length, Nz(got), (nuint)got.Length, out UlpMaximum o, ref d), ref d); return o; }
    /// <summary>Euclidean norm.</summary>
    public static float L2Norm(ReadOnlySpan<float> x) { var d = new Detail(); Fail.Check(Native.L2NormF32(Nz(x), (nuint)x.Length, out float o, ref d), ref d); return o; }
    /// <summary>Sum of absolute values.</summary>
    public static float L1Norm(ReadOnlySpan<float> x) { var d = new Detail(); Fail.Check(Native.L1NormF32(Nz(x), (nuint)x.Length, out float o, ref d), ref d); return o; }
    /// <summary>Relative error in the 2-norm.</summary>
    public static float RelL2Error(ReadOnlySpan<float> expected, ReadOnlySpan<float> got) { var d = new Detail(); Fail.Check(Native.RelL2ErrorF32(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out float o, ref d), ref d); return o; }
    /// <summary>Largest relative error of one element.</summary>
    public static float RelMaxError(ReadOnlySpan<float> expected, ReadOnlySpan<float> got) { var d = new Detail(); Fail.Check(Native.RelMaxErrorF32(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out float o, ref d), ref d); return o; }
    /// <summary>Relative error in the 1-norm.</summary>
    public static float RelL1Error(ReadOnlySpan<float> expected, ReadOnlySpan<float> got) { var d = new Detail(); Fail.Check(Native.RelL1ErrorF32(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out float o, ref d), ref d); return o; }
    /// <summary>Largest absolute error and its first index.</summary>
    public static AbsMaximumF32 MaxAbsError(ReadOnlySpan<float> expected, ReadOnlySpan<float> got) { var d = new Detail(); Fail.Check(Native.MaxAbsErrorF32(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out AbsMaximumF32 o, ref d), ref d); return o; }
    /// <summary>Largest ULP distance and its first index.</summary>
    public static DistanceMaximum MaxUlpDistance(ReadOnlySpan<float> expected, ReadOnlySpan<float> got) { var d = new Detail(); Fail.Check(Native.MaxUlpDistanceF32(Nz(expected), (nuint)expected.Length, Nz(got), (nuint)got.Length, out DistanceMaximum o, ref d), ref d); return o; }
    /// <summary>Fits log2 errors to log2 sizes.</summary>
    public static GrowthF32 GrowthFit(ReadOnlySpan<float> sizes, ReadOnlySpan<float> errors) { var d = new Detail(); Fail.Check(Native.GrowthFitF32(Nz(sizes), (nuint)sizes.Length, Nz(errors), (nuint)errors.Length, out GrowthF32 o, ref d), ref d); return o; }
    /// <summary>True when got passes the tolerance.</summary>
    public static bool Check(ToleranceF32 tolerance, float expected, float got) { var d = new Detail(); Fail.Check(Native.CheckF32(in tolerance, expected, got, out int o, ref d), ref d); return o != 0; }
    /// <summary>Index of the first tier that passes, or null.</summary>
    public static long? FirstPassing(ReadOnlySpan<ToleranceF32> tiers, float expected, float got) { var d = new Detail(); Fail.Check(Native.FirstPassingF32(Nz(tiers), (nuint)tiers.Length, expected, got, out NativeTier o, ref d), ref d); return o.Present != 0 ? o.Value : null; }
    /// <summary>Writes the summary of a score through the writer; returns the byte count.</summary>
    public static long WriteSummary(Writer writer, ScoreF32 score)
    {
        var s = score.ToNative(out var keep);
        var st = new WriterState(writer); var h = GCHandle.Alloc(st);
        try
        {
            var d = new Detail();
            int rc;
            nuint n;
            fixed (CaseF32* p = keep) { s.Cases = p; rc = Native.WriteSummaryF32(&WriterState.Callback, GCHandle.ToIntPtr(h), in s, out n, ref d); }
            st.Error?.Throw();
            Fail.Check(rc, ref d);
            return (long)n;
        }
        finally { h.Free(); }
    }
    /// <summary>Writes a markdown report of a score through the writer; returns the byte count.</summary>
    public static long WriteMarkdown(Writer writer, string title, ScoreF32 score)
    {
        var s = score.ToNative(out var keep);
        var tb = Utf8.Bytes(title, out nuint tn);
        var st = new WriterState(writer); var h = GCHandle.Alloc(st);
        try
        {
            var d = new Detail();
            int rc;
            nuint n;
            fixed (CaseF32* p = keep)
            fixed (byte* tp = tb) { s.Cases = p; rc = Native.WriteMarkdownF32(&WriterState.Callback, GCHandle.ToIntPtr(h), tp, tn, in s, out n, ref d); }
            st.Error?.Throw();
            Fail.Check(rc, ref d);
            return (long)n;
        }
        finally { h.Free(); }
    }
}
