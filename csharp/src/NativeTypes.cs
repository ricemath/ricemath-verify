using System.Runtime.InteropServices;
namespace RiceMath.Verify;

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
internal unsafe struct NativeText { public byte* Data; public nuint Len; }
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeExpect { public int Kind; public byte* Name; public nuint Len; public long Line; }
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeScore { public Tolerance T0; public Tolerance T1; public Tolerance T2; public int Axis; public double Lo; public double Hi; public Case* Cases; public nuint Len; }
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeScoreF32 { public ToleranceF32 T0; public ToleranceF32 T1; public ToleranceF32 T2; public int Axis; public double Lo; public double Hi; public CaseF32* Cases; public nuint Len; }
[StructLayout(LayoutKind.Sequential)]
internal struct NativeHistCase { public double X; public ulong Ulps; public int Present; }
