Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Verify

' Visual Basic calls the assembly RiceMath.Verify. This program replays rows of the oracle tables of
' tests/fixtures through one function of each form of the class: numbers, Single, array, structure,
' and a rejected input. It also checks that each function name on vb/README.md exists in the assembly.
Module Program
    Private Function Bits64(text As String) As Double
        Return BitConverter.UInt64BitsToDouble(ULong.Parse(text.Substring(2), NumberStyles.HexNumber, CultureInfo.InvariantCulture))
    End Function

    Private Function Bits32(text As String) As Single
        Return BitConverter.UInt32BitsToSingle(UInteger.Parse(text.Substring(2), NumberStyles.HexNumber, CultureInfo.InvariantCulture))
    End Function

    Private Function Vec64(text As String) As Double()
        If text = "-" Then Return New Double() {}
        Return text.Split(","c).Select(AddressOf Bits64).ToArray()
    End Function

    Private Function Vec32(text As String) As Single()
        If text = "-" Then Return New Single() {}
        Return text.Split(","c).Select(AddressOf Bits32).ToArray()
    End Function

    Private Function Same(got As Double, expected As String) As Boolean
        If expected = "nan" Then Return Double.IsNaN(got)
        Return BitConverter.DoubleToUInt64Bits(got) = ULong.Parse(expected.Substring(2), NumberStyles.HexNumber, CultureInfo.InvariantCulture)
    End Function

    Private Function Same(got As Single, expected As String) As Boolean
        If expected = "nan" Then Return Single.IsNaN(got)
        Return BitConverter.SingleToUInt32Bits(got) = UInteger.Parse(expected.Substring(2), NumberStyles.HexNumber, CultureInfo.InvariantCulture)
    End Function

    Private Function Show(got As ULong?) As String
        If got.HasValue Then Return got.Value.ToString(CultureInfo.InvariantCulture)
        Return "none"
    End Function

    ' The text a row expects when the function is rejected: kind and field.
    Private Function ErrorText(e As VerifyException) As String
        If e.Kind = VerifyErrorKind.InvalidInput Then Return "InvalidInput:" & e.Field
        Return e.Kind.ToString()
    End Function

    ' Calls one function for one row and checks an exact result. Returns False for a function that is not tested here.
    Private Function Exact(fn As String, single32 As Boolean, arg As String, expected As String) As Boolean
        Dim a() As String = arg.Split(","c)
        Select Case fn
            Case "ulp_distance"
                Dim d As ULong?
                If single32 Then d = Verify.UlpDistance(Bits32(a(0)), Bits32(a(1))) Else d = Verify.UlpDistance(Bits64(a(0)), Bits64(a(1)))
                Require(Show(d) = expected, fn & ": " & Show(d) & " is not " & expected)
            Case "ulp_size"
                If single32 Then
                    Require(Same(Verify.UlpSize(Bits32(a(0))), expected), fn & " Single differs from " & expected)
                Else
                    Require(Same(Verify.UlpSize(Bits64(a(0))), expected), fn & " Double differs from " & expected)
                End If
            Case "abs_error"
                If single32 Then
                    Require(Same(Verify.AbsError(Bits32(a(0)), Bits32(a(1))), expected), fn & " Single differs from " & expected)
                Else
                    Require(Same(Verify.AbsError(Bits64(a(0)), Bits64(a(1))), expected), fn & " Double differs from " & expected)
                End If
            Case "max_abs_error"
                Dim p() As String = arg.Split("|"c)
                Dim at() As String = expected.Split("@"c)
                If single32 Then
                    Dim m As AbsMaximumF32 = Verify.MaxAbsError(Vec32(p(0)), Vec32(p(1)))
                    Require(Same(m.Value, at(0)) AndAlso m.Index = Long.Parse(at(1), CultureInfo.InvariantCulture), fn & " Single differs from " & expected)
                Else
                    Dim m As AbsMaximum = Verify.MaxAbsError(Vec64(p(0)), Vec64(p(1)))
                    Require(Same(m.Value, at(0)) AndAlso m.Index = Long.Parse(at(1), CultureInfo.InvariantCulture), fn & " Double differs from " & expected)
                End If
            Case "error_bin"
                Dim ulps As ULong? = Nothing
                If a(1) <> "none" Then ulps = ULong.Parse(a(1), CultureInfo.InvariantCulture)
                Require(Verify.ErrorBin(Long.Parse(a(0), CultureInfo.InvariantCulture), ulps).ToString(CultureInfo.InvariantCulture) = expected, fn & " differs from " & expected)
            Case Else
                Return False
        End Select
        Return True
    End Function

    ' Calls one function for one row of values.tsv and returns the result as a Double.
    Private Function Measured(fn As String, single32 As Boolean, arg As String, ByRef known As Boolean) As Double
        known = True
        Dim a() As String = arg.Split(","c)
        Select Case fn
            Case "l2_norm"
                If single32 Then Return Verify.L2Norm(Vec32(arg))
                Return Verify.L2Norm(Vec64(arg))
            Case "ulp_error"
                If single32 Then Return Verify.UlpError(Bits64(a(0)), Bits32(a(1)))
                Return Verify.UlpError(Bits64(a(0)), Bits64(a(1)))
            Case "rel_error"
                If single32 Then Return Verify.RelError(Bits32(a(0)), Bits32(a(1)))
                Return Verify.RelError(Bits64(a(0)), Bits64(a(1)))
        End Select
        known = False
        Return 0.0
    End Function

    Private Sub Require(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Unescape(text As String) As String
        Return text.Replace("\t", vbTab).Replace("\n", vbLf).Replace("\\", "\")
    End Function

    ' Replays the rows. Each tested function gives results and rejections that equal the table.
    Private Function Replay(root As String) As Integer
        Dim count As Integer = 0
        Dim rejected As Integer = 0
        For Each file As String In New String() {"exact.tsv", "values.tsv"}
            For Each line As String In System.IO.File.ReadLines(Path.Combine(root, "tests", "fixtures", file))
                If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then Continue For
                Dim r() As String = line.Split(vbTab(0))
                Dim single32 As Boolean = r(1) = "f32"
                Dim arg As String = Unescape(r(2))
                Try
                    If file = "exact.tsv" Then
                        If r(3) = "-" Then
                            If Exact(r(0), single32, arg, Unescape(r(4))) Then count += 1
                        Else
                            Dim tested As Boolean = False
                            Try
                                tested = Exact(r(0), single32, arg, "0")
                                Require(Not tested, "no exception for " & r(3))
                            Catch e As VerifyException
                                Require(ErrorText(e) = r(3), "got " & ErrorText(e) & ", expected " & r(3))
                                count += 1
                                rejected += 1
                            End Try
                        End If
                    ElseIf r(3) = "-" Then
                        Dim known As Boolean
                        Dim y As Double = Measured(r(0), single32, arg, known)
                        If known Then
                            Dim oracle As Double = Double.Parse(r(4), CultureInfo.InvariantCulture)
                            Dim narrow As Boolean = single32 AndAlso r(0) <> "ulp_error"
                            Dim eps As Double = If(narrow, Math.Pow(2, -23), Math.Pow(2, -52))
                            Dim tiny As Double = If(narrow, 1.17549435E-38, 2.2250738585072014E-308)
                            Dim bound As Double = Double.Parse(r(5), CultureInfo.InvariantCulture) * (eps * Math.Abs(oracle) + tiny)
                            Require(Math.Abs(y - oracle) <= bound, y.ToString("R", CultureInfo.InvariantCulture) & " is not " & r(4))
                            count += 1
                        End If
                    End If
                Catch e As Exception When Not TypeOf e Is OperationCanceledException
                    Throw New InvalidOperationException(file & ": " & r(0) & ": " & e.Message, e)
                End Try
            Next
        Next
        Require(rejected > 0, "no rejected row was replayed")
        Return count
    End Function

    ' One input that the library rejects: the exception has the kind and the field.
    Private Sub Rejected()
        Dim caught As Boolean = False
        Try
            Verify.ErrorBin(2, Nothing)
        Catch e As VerifyException
            caught = True
            Require(e.Kind = VerifyErrorKind.InvalidInput, "kind is " & e.Kind.ToString())
            Require(e.Field = "bins", "field is " & e.Field)
            Require(e.Position = 1, "position is " & e.Position.ToString(CultureInfo.InvariantCulture))
        End Try
        Require(caught, "no exception")
        caught = False
        Try
            Verify.UlpSize(Double.PositiveInfinity)
        Catch e As VerifyException
            caught = True
            Require(e.Kind = VerifyErrorKind.InvalidInput AndAlso e.Field = "x", "kind or field is wrong")
        End Try
        Require(caught, "no exception for infinity")
    End Sub

    ' A structure result: the maximum error and its index.
    Private Sub ResultStructure()
        Dim m As AbsMaximum = Verify.MaxAbsError(New Double() {1.0, 2.0, 3.0}, New Double() {1.0, 2.5, 3.0})
        Require(m.Value = 0.5 AndAlso m.Index = 1, "MaxAbsError is " & m.ToString())
        Dim t As Table = Verify.ParseTable("a" & vbTab & "b" & vbLf & "1" & vbTab & "2" & vbLf)
        Require(t.Columns = 2, "ParseTable has " & t.Columns.ToString(CultureInfo.InvariantCulture) & " columns")
    End Sub

    ' Each name under "## Functions" of the page is a method of the class Verify.
    Private Sub PageNames(root As String)
        Dim page As String = System.IO.File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim start As Integer = page.IndexOf(vbLf & "## Functions", StringComparison.Ordinal)
        Require(start >= 0, "the page has no Functions section")
        Dim methods As New HashSet(Of String)(GetType(Verify).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim seen As Integer = 0
        For Each m As Match In Regex.Matches(page.Substring(start), "^### ([a-z0-9_]+)$", RegexOptions.Multiline)
            Dim name As String = String.Concat(m.Groups(1).Value.Split("_"c).Select(Function(w) Char.ToUpperInvariant(w(0)) & w.Substring(1)))
            Require(methods.Contains(name), "the page names " & m.Groups(1).Value & " but the assembly has no " & name)
            seen += 1
        Next
        Require(seen >= 24, "the page has only " & seen.ToString(CultureInfo.InvariantCulture) & " function sections")
    End Sub

    Private Function Root() As String
        Dim dir As New DirectoryInfo(Directory.GetCurrentDirectory())
        While dir IsNot Nothing AndAlso Not System.IO.File.Exists(Path.Combine(dir.FullName, "tests", "fixtures", "MANIFEST"))
            dir = dir.Parent
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("run the tests from the repository")
        Return dir.FullName
    End Function

    Function Main() As Integer
        Dim top As String = Root()
        Dim failed As Integer = 0
        Dim run = Sub(name As String, test As Action)
                      Try
                          test()
                          Console.WriteLine("PASS " & name)
                      Catch e As Exception When Not TypeOf e Is OperationCanceledException
                          failed += 1
                          Console.Error.WriteLine("FAIL " & name & ": " & e.ToString())
                      End Try
                  End Sub
        run("replay", Sub()
                          Dim n As Integer = Replay(top)
                          Require(n >= 200, "too few rows: " & n.ToString(CultureInfo.InvariantCulture))
                          Console.WriteLine("Visual Basic oracle replay: " & n.ToString(CultureInfo.InvariantCulture) & " rows passed")
                      End Sub)
        run("rejected", AddressOf Rejected)
        run("structure", AddressOf ResultStructure)
        run("page-names", Sub() PageNames(top))
        Return If(failed = 0, 0, 1)
    End Function
End Module
