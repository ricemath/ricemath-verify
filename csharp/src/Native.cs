using System;
using System.Runtime.InteropServices;
namespace RiceMath.Verify;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_verify_capi";
    [StructLayout(LayoutKind.Sequential)]
    internal unsafe struct Detail
    {
        public int Code;
        public uint Set;
        public ulong Expected;
        public ulong Found;
        public ulong Index;
        public double ExpectedValue;
        public double FoundValue;
        public fixed byte Field[32];
        public fixed byte Reason[128];
    }
    [StructLayout(LayoutKind.Sequential)]
    internal struct NativeTier { public long Value; public int Present; }
    [StructLayout(LayoutKind.Sequential)]
    internal struct NativeText { public byte* Data; public nuint Len; }
    [StructLayout(LayoutKind.Sequential)]
    internal struct NativeExpect { public int Kind; public byte* Name; public nuint Len; public long Line; }
    [StructLayout(LayoutKind.Sequential)]
    internal struct NativeScore { public Tolerance T0; public Tolerance T1; public Tolerance T2; public int Axis; public double Lo; public double Hi; public Case* Cases; public nuint Len; }
    [StructLayout(LayoutKind.Sequential)]
    internal struct NativeScoreF32 { public ToleranceF32 T0; public ToleranceF32 T1; public ToleranceF32 T2; public int Axis; public double Lo; public double Hi; public CaseF32* Cases; public nuint Len; }
    [LibraryImport(Lib, EntryPoint = "rm_verify_parse_f64")] internal static partial int ParseF64(byte* text, nuint len, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_parse_f32")] internal static partial int ParseF32(byte* text, nuint len, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_parse_expect")] internal static partial int ParseExpect(byte* text, nuint len, out NativeExpect o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_list")] internal static partial int List(byte* text, nuint len, uint separator, NativeText* buffer, nuint capacity, out nuint n, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_write_repr_f64")] internal static partial int WriteReprF64(delegate* unmanaged[Cdecl]<nint, byte*, nuint, int> w, nint ctx, double x, out nuint n, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_write_repr_f32")] internal static partial int WriteReprF32(delegate* unmanaged[Cdecl]<nint, byte*, nuint, int> w, nint ctx, float x, out nuint n, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_x_bin")] internal static partial int XBin(in Axis axis, nuint bins, double x, out XBinResult o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_error_bin")] internal static partial int ErrorBin(nuint bins, ulong ulps, int present, out nuint o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_parse_table")] internal static partial int ParseTable(byte* text, nuint len, out Table o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_read_file")] internal static partial int ReadFile(byte* path, nuint len, byte* buffer, nuint capacity, out nuint n, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_version")] internal static partial nint Version();

    [LibraryImport(Lib, EntryPoint = "rm_verify_class")] internal static partial int Class(double x, out int o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_class_match")] internal static partial int ClassMatch(double a, double b, out int o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_abs_error")] internal static partial int AbsError(double a, double b, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_rel_error")] internal static partial int RelError(double a, double b, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_min_abs")] internal static partial int MinAbs(double a, double b, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_min_rel")] internal static partial int MinRel(double a, double b, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_ulp_size")] internal static partial int UlpSize(double x, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_ulp_distance")] internal static partial int UlpDistance(double a, double b, out ulong o, out int present, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_ulp_error")] internal static partial int UlpError(double a, double b, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_signed_ulp_error")] internal static partial int SignedUlpError(double a, double b, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_max_ulp_error")] internal static partial int MaxUlpError(ReadOnlySpan<double> a, nuint an, ReadOnlySpan<double> b, nuint bn, out UlpMaximum o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_l2_norm")] internal static partial int L2Norm(ReadOnlySpan<double> x, nuint n, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_l1_norm")] internal static partial int L1Norm(ReadOnlySpan<double> x, nuint n, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_rel_l2_error")] internal static partial int RelL2Error(ReadOnlySpan<double> a, nuint an, ReadOnlySpan<double> b, nuint bn, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_rel_max_error")] internal static partial int RelMaxError(ReadOnlySpan<double> a, nuint an, ReadOnlySpan<double> b, nuint bn, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_rel_l1_error")] internal static partial int RelL1Error(ReadOnlySpan<double> a, nuint an, ReadOnlySpan<double> b, nuint bn, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_max_abs_error")] internal static partial int MaxAbsError(ReadOnlySpan<double> a, nuint an, ReadOnlySpan<double> b, nuint bn, out AbsMaximum o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_max_ulp_distance")] internal static partial int MaxUlpDistance(ReadOnlySpan<double> a, nuint an, ReadOnlySpan<double> b, nuint bn, out DistanceMaximum o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_growth_fit")] internal static partial int GrowthFit(ReadOnlySpan<double> a, nuint an, ReadOnlySpan<double> b, nuint bn, out Growth o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_check")] internal static partial int Check(in Tolerance t, double a, double b, out int o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_first_passing")] internal static partial int FirstPassing(ReadOnlySpan<Tolerance> t, nuint n, double a, double b, out NativeTier o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_write_summary")] internal static partial int WriteSummary(delegate* unmanaged[Cdecl]<nint, byte*, nuint, int> w, nint ctx, in NativeScore s, out nuint n, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_write_markdown")] internal static partial int WriteMarkdown(delegate* unmanaged[Cdecl]<nint, byte*, nuint, int> w, nint ctx, byte* title, nuint tn, in NativeScore s, out nuint n, ref Detail d);

    [LibraryImport(Lib, EntryPoint = "rm_verify_class_f32")] internal static partial int ClassF32(float x, out int o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_class_match_f32")] internal static partial int ClassMatchF32(float a, float b, out int o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_abs_error_f32")] internal static partial int AbsErrorF32(float a, float b, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_rel_error_f32")] internal static partial int RelErrorF32(float a, float b, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_min_abs_f32")] internal static partial int MinAbsF32(float a, float b, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_min_rel_f32")] internal static partial int MinRelF32(float a, float b, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_ulp_size_f32")] internal static partial int UlpSizeF32(float x, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_ulp_distance_f32")] internal static partial int UlpDistanceF32(float a, float b, out ulong o, out int present, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_ulp_error_f32")] internal static partial int UlpErrorF32(double a, float b, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_signed_ulp_error_f32")] internal static partial int SignedUlpErrorF32(double a, float b, out double o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_max_ulp_error_f32")] internal static partial int MaxUlpErrorF32(ReadOnlySpan<double> a, nuint an, ReadOnlySpan<float> b, nuint bn, out UlpMaximum o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_l2_norm_f32")] internal static partial int L2NormF32(ReadOnlySpan<float> x, nuint n, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_l1_norm_f32")] internal static partial int L1NormF32(ReadOnlySpan<float> x, nuint n, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_rel_l2_error_f32")] internal static partial int RelL2ErrorF32(ReadOnlySpan<float> a, nuint an, ReadOnlySpan<float> b, nuint bn, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_rel_max_error_f32")] internal static partial int RelMaxErrorF32(ReadOnlySpan<float> a, nuint an, ReadOnlySpan<float> b, nuint bn, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_rel_l1_error_f32")] internal static partial int RelL1ErrorF32(ReadOnlySpan<float> a, nuint an, ReadOnlySpan<float> b, nuint bn, out float o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_max_abs_error_f32")] internal static partial int MaxAbsErrorF32(ReadOnlySpan<float> a, nuint an, ReadOnlySpan<float> b, nuint bn, out AbsMaximumF32 o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_max_ulp_distance_f32")] internal static partial int MaxUlpDistanceF32(ReadOnlySpan<float> a, nuint an, ReadOnlySpan<float> b, nuint bn, out DistanceMaximum o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_growth_fit_f32")] internal static partial int GrowthFitF32(ReadOnlySpan<float> a, nuint an, ReadOnlySpan<float> b, nuint bn, out GrowthF32 o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_check_f32")] internal static partial int CheckF32(in ToleranceF32 t, float a, float b, out int o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_first_passing_f32")] internal static partial int FirstPassingF32(ReadOnlySpan<ToleranceF32> t, nuint n, float a, float b, out NativeTier o, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_write_summary_f32")] internal static partial int WriteSummaryF32(delegate* unmanaged[Cdecl]<nint, byte*, nuint, int> w, nint ctx, in NativeScoreF32 s, out nuint n, ref Detail d);
    [LibraryImport(Lib, EntryPoint = "rm_verify_write_markdown_f32")] internal static partial int WriteMarkdownF32(delegate* unmanaged[Cdecl]<nint, byte*, nuint, int> w, nint ctx, byte* title, nuint tn, in NativeScoreF32 s, out nuint n, ref Detail d);
}
