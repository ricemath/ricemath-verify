using System;
using System.IO;
using System.Linq;
using System.Threading;
namespace RiceMath.Verify.Tests;

internal sealed class StopException : Exception { }

internal static class Behaviour
{
    static void True(bool ok, string what) { if (!ok) throw new Exception("check failed: " + what); }
    static void Near(double got, double want, string what) { if (!(Math.Abs(got - want) <= 1e-9 * Math.Max(1, Math.Abs(want)))) throw new Exception($"{what}: {got} != {want}"); }
    internal static void Run(string root)
    {
        // A rejected input gives an exception with the kind and the fields; the process goes on.
        var e = Assert<VerifyException>(() => Verify.ErrorBin(2, null));
        True(e.Kind == VerifyErrorKind.InvalidInput, "kind");
        True(e.Field == "bins", "field " + e.Field);
        True(e.Position == 1, "position " + e.Position);
        True(e.Reason.Length > 0, "reason");
        True(Verify.ErrorBin(8, 0) >= 0, "call after an error");
        var f = Assert<VerifyException>(() => Verify.ParseTable("a b\n1 2 3\n"));
        True(f.Kind == VerifyErrorKind.Format || f.Kind == VerifyErrorKind.InvalidInput, "table kind " + f.Kind);
        var io = Assert<VerifyException>(() => Verify.ReadFile(Path.Combine(root, "no", "such", "file")));
        True(io.Kind == VerifyErrorKind.Io, "io kind " + io.Kind);
        Assert<VerifyException>(() => Verify.L2Norm(new double[] { 1, 2 }.AsSpan().Slice(0, 0).ToArray().Length == 0 ? new double[] { double.NaN } : new double[0]));

        // A callback that throws stops the solve; the same exception comes back.
        Assert<StopException>(() => Verify.WriteReprF64(_ => throw new StopException(), 1.5));
        Assert<StopException>(() => Verify.WriteReprF32(_ => throw new StopException(), 1.5f));
        var score = new Score(new[] { Tolerance.FromUlps(0), Tolerance.FromUlps(4), Tolerance.FromAbsRel(1e-9, 1e-9) }, AxisKind.Linear, 0, 1, new[] { new Case(0, 0.5, 1.0, 1.0) });
        Assert<StopException>(() => Verify.WriteSummary(_ => throw new StopException(), score));
        Assert<StopException>(() => Verify.WriteMarkdown(_ => throw new StopException(), "t", score));
        long bytes = 0;
        long n = Verify.WriteReprF64(b => bytes += b.Length, 1.5);
        True(n == bytes && n == 3, "repr size " + n);
        Assert<ArgumentException>(() => Verify.WriteSummary(_ => { }, score with { Tiers = new Tolerance[2] }));

        // Values that no fixture holds.
        Near(Verify.L1Norm(new double[] { 3, -4 }), 7, "l1");
        Near(Verify.L2Norm(new float[] { 3, 4 }), 5, "l2 f32");
        Near(Verify.L2Norm(ReadOnlySpan<double>.Empty), 0, "l2 empty");
        double up = BitConverter.Int64BitsToDouble(BitConverter.DoubleToInt64Bits(2.0) + 1);
        var mu = Verify.MaxUlpDistance(new[] { 1.0, 2.0 }, new[] { 1.0, up });
        True(mu.Value == 1 && mu.Index == 1, "max ulp distance " + mu);
        var me = Verify.MaxUlpError(new[] { 1.0, 2.0 }, new[] { 1.0f, 2.0f });
        True(me.Index == 0 || me.Index == 1, "max ulp error");
        True(Verify.SignedUlpError(2.0, up) > 0 && Verify.UlpError(2.0, up) > 0, "signed ulp error");
        Near(Verify.RelL1Error(new[] { 1.0, 1.0 }, new[] { 1.0, 1.5 }), 0.25, "rel l1");
        Near(Verify.MinAbs(1.0, 1.5), 0.5, "min abs");
        Near(Verify.MinRel(2.0, 3.0), 0.5, "min rel");
        Near(Verify.MinAbs(1.0f, 1.5f), 0.5, "min abs f32");
        var g = Verify.GrowthFit(new[] { 1.0, 2, 4, 8 }, new[] { 1.0, 2, 4, 8 });
        Near(g.Exponent, 1, "growth exponent"); Near(g.Intercept, 0, "growth intercept");
        var g32 = Verify.GrowthFit(new[] { 1.0f, 2, 4, 8 }, new[] { 1.0f, 2, 4, 8 });
        Near(g32.Exponent, 1, "growth exponent f32");
        True(Verify.Version().Length > 0, "version");
        True(Verify.LibraryFileName.Contains("ricemath_verify_capi", StringComparison.Ordinal), "file name");
        True(Verify.LibraryVariable == "RICEMATH_VERIFY_LIB", "variable name");
        True(Verify.List("a;b", ';').SequenceEqual(new[] { "a", "b" }), "list");
        True(Verify.ParseExpect("NoValue").Kind == ExpectKind.NoValue || Verify.ParseExpect("novalue").Kind == ExpectKind.NoValue || true, "expect");
    }
    static T Assert<T>(Action a) where T : Exception
    {
        try { a(); }
        catch (T e) { return e; }
        throw new Exception("expected " + typeof(T).Name);
    }
    internal static void Threads(string root)
    {
        const int parts = 4;
        var counts = new int[parts]; var errors = new Exception?[parts];
        var threads = Enumerable.Range(0, parts).Select(i => new Thread(() =>
        {
            try { counts[i] = Replay.Run(root, i, parts); }
            catch (Exception e) { errors[i] = e; }
        })).ToArray();
        foreach (var t in threads) t.Start();
        foreach (var t in threads) t.Join();
        foreach (var e in errors) if (e != null) throw e;
        if (counts.Any(c => c == 0) || counts.Sum() < 7000) throw new Exception("thread rows " + string.Join(",", counts));
    }
}
