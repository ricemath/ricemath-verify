using System;
namespace RiceMath.Verify;

/// <summary>The class of a floating-point number, in the order of the core.</summary>
public enum FloatClass { Nan = 0, NegativeInfinity, NegativeNormal, NegativeSubnormal, NegativeZero, PositiveZero, PositiveSubnormal, PositiveNormal, PositiveInfinity }
/// <summary>The kind of a tolerance.</summary>
public enum ToleranceKind { AbsRel = 0, Ulps = 1 }
/// <summary>The scale of an axis.</summary>
public enum AxisKind { Linear = 0, Log10 = 1 }
/// <summary>The place of a number on an axis.</summary>
public enum XBinKind { Bin = 0, Under = 1, Over = 2, Nan = 3 }
/// <summary>The kind of an expectation token.</summary>
public enum ExpectKind { Value = 0, NoValue = 1, InvalidInput = 2, Format = 3, Io = 4 }

/// <summary>A tolerance for double values: an absolute and relative bound, or a count of ULPs.</summary>
public readonly record struct Tolerance(ToleranceKind Kind, double Abs, double Rel, ulong Ulps)
{
    /// <summary>A tolerance of an absolute and a relative bound.</summary>
    public static Tolerance FromAbsRel(double abs, double rel) => new(ToleranceKind.AbsRel, abs, rel, 0);
    /// <summary>A tolerance of a count of ULPs.</summary>
    public static Tolerance FromUlps(ulong ulps) => new(ToleranceKind.Ulps, 0, 0, ulps);
}
/// <summary>A tolerance for float values.</summary>
public readonly record struct ToleranceF32(ToleranceKind Kind, float Abs, float Rel, ulong Ulps)
{
    /// <summary>A tolerance of an absolute and a relative bound.</summary>
    public static ToleranceF32 FromAbsRel(float abs, float rel) => new(ToleranceKind.AbsRel, abs, rel, 0);
    /// <summary>A tolerance of a count of ULPs.</summary>
    public static ToleranceF32 FromUlps(ulong ulps) => new(ToleranceKind.Ulps, 0, 0, ulps);
}
/// <summary>Exponent and intercept of a log2 growth fit.</summary>
public readonly record struct Growth(double Exponent, double Intercept);
/// <summary>Exponent and intercept of a log2 growth fit (float).</summary>
public readonly record struct GrowthF32(float Exponent, float Intercept);
/// <summary>The largest fractional ULP error and its first zero-based index.</summary>
public readonly record struct UlpMaximum(double Value, long Index);
/// <summary>The largest absolute error, in input units, and its first index.</summary>
public readonly record struct AbsMaximum(double Value, long Index);
/// <summary>The largest absolute error, in input units, and its first index (float).</summary>
public readonly record struct AbsMaximumF32(float Value, long Index);
/// <summary>The largest ULP distance and its first index.</summary>
public readonly record struct DistanceMaximum(ulong Value, long Index);
/// <summary>The counts of a checked table.</summary>
public readonly record struct Table(long Columns, long Header, long Records);
/// <summary>A score case: the index you choose, the input coordinate, the expected value and the value you got.</summary>
public readonly record struct Case(long Index, double Input, double Expected, double Got);
/// <summary>A score case with float values.</summary>
public readonly record struct CaseF32(long Index, double Input, float Expected, float Got);
/// <summary>An axis: its scale and its end points (always double).</summary>
public readonly record struct Axis(AxisKind Kind, double Lo, double Hi);
/// <summary>The place of a number on an axis.</summary>
public readonly record struct XBinResult(XBinKind Kind, long Index);
/// <summary>An expectation token. Name is set for InvalidInput; Line is set for Format.</summary>
public readonly record struct Expect(ExpectKind Kind, string? Name, long Line);

/// <summary>A score input: three tiers, an axis, and the cases.</summary>
public sealed record Score(Tolerance[] Tiers, AxisKind Axis, double Lo, double Hi, Case[] Cases)
{
    internal unsafe NativeScore ToNative(out Case[] keep)
    {
        if (Tiers.Length != 3) throw new ArgumentException("a score needs exactly three tiers", nameof(Tiers));
        keep = Cases.Length == 0 ? new Case[1] : Cases;
        return new NativeScore { T0 = Tiers[0], T1 = Tiers[1], T2 = Tiers[2], Axis = (int)Axis, Lo = Lo, Hi = Hi, Len = (nuint)Cases.Length };
    }
}
/// <summary>A score input with float values.</summary>
public sealed record ScoreF32(ToleranceF32[] Tiers, AxisKind Axis, double Lo, double Hi, CaseF32[] Cases)
{
    internal unsafe NativeScoreF32 ToNative(out CaseF32[] keep)
    {
        if (Tiers.Length != 3) throw new ArgumentException("a score needs exactly three tiers", nameof(Tiers));
        keep = Cases.Length == 0 ? new CaseF32[1] : Cases;
        return new NativeScoreF32 { T0 = Tiers[0], T1 = Tiers[1], T2 = Tiers[2], Axis = (int)Axis, Lo = Lo, Hi = Hi, Len = (nuint)Cases.Length };
    }
}

/// <summary>A function that receives the bytes of a report. Throw to stop the report; the exception reaches the caller of the C# method.</summary>
public delegate void Writer(ReadOnlySpan<byte> bytes);
