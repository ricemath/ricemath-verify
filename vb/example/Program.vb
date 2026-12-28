Imports RiceMath.Verify

Module Example
    Sub Main()
        Dim expected As Double = 1.0
        Dim got As Double = 1.0000000000000004
        Console.WriteLine("ULP distance: " & Verify.UlpDistance(expected, got).ToString())
        Console.WriteLine("class of zero: " & Verify.Class(0.0).ToString())
        Console.WriteLine("passes 2 ULPs: " & Verify.Check(Tolerance.FromUlps(2UL), expected, got).ToString())
        Console.WriteLine("passes 1 ULP: " & Verify.Check(Tolerance.FromUlps(1UL), expected, got).ToString())
        Try
            Verify.ErrorBin(2, Nothing)
        Catch e As VerifyException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("argument: " & e.Field & " (number " & e.Position.ToString() & ")")
            Console.WriteLine("reason: " & e.Reason)
        End Try
    End Sub
End Module
