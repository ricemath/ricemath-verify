using System;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
namespace RiceMath.Verify;

/// <summary>The kind of an error of the C library.</summary>
public enum VerifyErrorKind
{
    /// <summary>The value invalid input of VerifyErrorKind.</summary>
    InvalidInput = 1,
    /// <summary>The value no value of VerifyErrorKind.</summary>
    NoValue = 2,
    /// <summary>The value format of VerifyErrorKind.</summary>
    Format = 3,
    /// <summary>The value io of VerifyErrorKind.</summary>
    Io = 4,
    /// <summary>The value null pointer of VerifyErrorKind.</summary>
    NullPointer = 5,
    /// <summary>The value panic of VerifyErrorKind.</summary>
    Panic = 6,
    /// <summary>The value unknown error of VerifyErrorKind.</summary>
    UnknownError = 7,
}

/// <summary>An error of the C library, with the fields of its error detail.</summary>
public sealed class VerifyException : Exception
{
    /// <summary>The kind of the error.</summary>
    public VerifyErrorKind Kind { get; }
    /// <summary>The one-based position of the argument at fault, or 0.</summary>
    public int Position { get; }
    /// <summary>The expected count, when the library gives it.</summary>
    public ulong? Expected { get; }
    /// <summary>The count found, when the library gives it.</summary>
    public ulong? Found { get; }
    /// <summary>The index, or the line number of a format error, when the library gives it.</summary>
    public ulong? Index { get; }
    /// <summary>The expected value, when the library gives it.</summary>
    public double? ExpectedValue { get; }
    /// <summary>The value found, when the library gives it.</summary>
    public double? FoundValue { get; }
    /// <summary>The name of the argument at fault; empty when none.</summary>
    public string Field { get; }
    /// <summary>The reason, in words.</summary>
    public string Reason { get; }
    internal VerifyException(VerifyErrorKind kind, int position, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue, string field, string reason)
        : base(field.Length == 0 ? $"{kind}: {reason}" : $"{kind}: {field}: {reason}")
    {
        Kind = kind; Position = position; Expected = expected; Found = found; Index = index;
        ExpectedValue = expectedValue; FoundValue = foundValue; Field = field; Reason = reason;
    }
}

internal static unsafe class Fail
{
    internal static VerifyErrorKind KindOf(int rc)
    {
        int k = rc & 255;
        return k is >= 1 and <= 7 ? (VerifyErrorKind)k : VerifyErrorKind.UnknownError;
    }
    internal static void Check(int rc, ref Detail d)
    {
        if (rc == 0) return;
        string field, reason;
        fixed (byte* f = d.Field) field = Str(f, 32);
        fixed (byte* r = d.Reason) reason = Str(r, 128);
        uint set = d.Set;
        throw new VerifyException(KindOf(rc), rc >> 8,
            (set & 1) != 0 ? d.Expected : null, (set & 2) != 0 ? d.Found : null, (set & 4) != 0 ? d.Index : null,
            (set & 8) != 0 ? d.ExpectedValue : null, (set & 16) != 0 ? d.FoundValue : null, field, reason);
    }
    static string Str(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0) n++;
        return Encoding.UTF8.GetString(p, n);
    }
}

internal static class Utf8
{
    internal static byte[] Bytes(string s, out nuint len)
    {
        var b = Encoding.UTF8.GetBytes(s);
        len = (nuint)b.Length;
        return b.Length == 0 ? new byte[1] : b;
    }
}

internal sealed unsafe class WriterState
{
    readonly Writer writer;
    internal ExceptionDispatchInfo? Error;
    internal WriterState(Writer w) { writer = w; }
    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static int Callback(nint ctx, byte* data, nuint len)
    {
        var st = (WriterState)GCHandle.FromIntPtr(ctx).Target!;
        if (st.Error != null) return 1;
        try { st.writer(new ReadOnlySpan<byte>(data, (int)len)); return 0; }
        catch (Exception e) { st.Error = ExceptionDispatchInfo.Capture(e); return 1; }
    }
}

internal static class Loader
{
    internal const string Variable = "RICEMATH_VERIFY_LIB";
    static int installed;
    internal static string FileName =>
        RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "ricemath_verify_capi.dll"
        : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "libricemath_verify_capi.dylib"
        : "libricemath_verify_capi.so";
    static string Rid()
    {
        string os = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "win" : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }
    internal static void Install()
    {
        if (Interlocked.Exchange(ref installed, 1) != 0) return;
        if (nint.Size != 8) throw new PlatformNotSupportedException("RiceMath.Verify needs a 64-bit process");
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }
    static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib) return 0;
        nint handle;
        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out handle)) return handle;
        string packaged = System.IO.Path.Combine(AppContext.BaseDirectory, "runtimes", Rid(), "native", FileName);
        if (System.IO.File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out handle)) return handle;
        if (NativeLibrary.TryLoad(FileName, assembly, path, out handle)) return handle;
        throw new DllNotFoundException($"Cannot load the C library. Set the environment variable {Variable} to the full path of {FileName}, or put {FileName} where the system finds it.");
    }
}
