' Console tests: no test package is needed. The exit code is not zero when a test fails.
' Usage: tests <fixture-results.tsv> <uncertain-reference.tsv> <readme> <header>
Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Sections

Module Tests
    Dim failures As Integer = 0

    Sub Require(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok   " & name)
        Catch problem As Exception
            failures += 1
            Console.Error.WriteLine("FAIL " & name & ": " & problem.ToString())
        End Try
    End Sub

    Function Number(hex As String) As Double
        Return BitConverter.UInt64BitsToDouble(ULong.Parse(hex, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
    End Function

    Function Same(a As Double, b As Double) As Boolean
        Return (Double.IsNaN(a) AndAlso Double.IsNaN(b)) OrElse BitConverter.DoubleToInt64Bits(a) = BitConverter.DoubleToInt64Bits(b)
    End Function

    Function Near(a As Double, b As Double) As Boolean
        Return Math.Abs(a - b) <= 1.0E-12 * Math.Max(1.0, Math.Max(Math.Abs(a), Math.Abs(b)))
    End Function

    ' All public numeric properties of a result, in order.
    Function Flatten(result As Object) As List(Of Double)
        If TypeOf result Is Double Then Return New List(Of Double) From {CDbl(result)}
        If TypeOf result Is Single Then Return New List(Of Double) From {CDbl(CSng(result))}
        Return result.GetType().GetProperties().Select(
            Function(p) Convert.ToDouble(p.GetValue(result), CultureInfo.InvariantCulture)).ToList()
    End Function

    ' One call of each form of the C# class. The name is the item name of the replay data.
    Function Invoke(item As String, x As Double(), f32 As Boolean) As Object
        Dim s As Single() = x.Select(Function(v) CSng(v)).ToArray()
        Select Case item
            Case "torsion_circle"
                If f32 Then Return SectionLibrary.TorsionCircle(s(0))
                Return SectionLibrary.TorsionCircle(x(0))
            Case "rectangle"
                If f32 Then Return SectionLibrary.Rectangle(s(0), s(1))
                Return SectionLibrary.Rectangle(x(0), x(1))
            Case "polygon"
                If f32 Then Return SectionLibrary.Polygon(s)
                Return SectionLibrary.Polygon(x)
            Case "shift"
                If f32 Then Return SectionLibrary.Shift(s(0), s(1), s(2), s(3), s(4), s(5))
                Return SectionLibrary.Shift(x(0), x(1), x(2), x(3), x(4), x(5))
        End Select
        Throw New InvalidOperationException("unknown item " & item)
    End Function

    Function Plain(item As String, x As Double()) As Double()
        Select Case item
            Case "torsion_circle" : Return {SectionLibrary.TorsionCircle(x(0))}
            Case "torsion_hollow_circle" : Return {SectionLibrary.TorsionHollowCircle(x(0), x(1))}
            Case "torsion_ellipse" : Return {SectionLibrary.TorsionEllipse(x(0), x(1))}
            Case "torsion_equilateral_triangle" : Return {SectionLibrary.TorsionEquilateralTriangle(x(0))}
            Case "torsion_rectangle" : Return {SectionLibrary.TorsionRectangle(x(0), x(1))}
        End Select
        Throw New InvalidOperationException("unknown item " & item)
    End Function

    Function Uncertain(item As String, m As Measured()) As UncertainOutput
        Select Case item
            Case "torsion_circle" : Return SectionLibrary.TorsionCircle(m(0))
            Case "torsion_hollow_circle" : Return SectionLibrary.TorsionHollowCircle(m(0), m(1))
            Case "torsion_ellipse" : Return SectionLibrary.TorsionEllipse(m(0), m(1))
            Case "torsion_equilateral_triangle" : Return SectionLibrary.TorsionEquilateralTriangle(m(0))
            Case "torsion_rectangle" : Return SectionLibrary.TorsionRectangle(m(0), m(1))
        End Select
        Throw New InvalidOperationException("unknown item " & item)
    End Function

    Function Main(args As String()) As Integer
        Dim fixture As String = If(args.Length > 0, args(0), "target/vb/fixture-results.tsv")
        Dim reference As String = If(args.Length > 1, args(1), "tests/data/uncertain_reference.tsv")
        Dim readme As String = If(args.Length > 2, args(2), "vb/README.md")
        Dim header As String = If(args.Length > 3, args(3), "capi/include/ricemath_sections.h")

        ' Given recorded results, when Visual Basic calls one function of each form, then each result has the same bits.
        Run("replay: numbers, Single, array and structure",
            Sub()
                Dim items As String() = {"torsion_circle", "rectangle", "polygon", "shift"}
                Dim rows As Integer = 0
                Dim errorRows As Integer = 0
                For Each line As String In File.ReadAllLines(fixture)
                    If line.StartsWith("END ", StringComparison.Ordinal) Then Continue For
                    Dim row As String() = line.Split(ControlChars.Tab)
                    Require(row.Length = 8 AndAlso row(0) = "R", "invalid record")
                    If Not items.Contains(row(2)) Then Continue For
                    Dim f32 As Boolean = row(1) = "f32"
                    Dim x As Double() = If(row(4) = "-", New Double() {}, row(4).Split(","c).Select(AddressOf Number).ToArray())
                    Dim status As Integer = Integer.Parse(row(5), CultureInfo.InvariantCulture)
                    Try
                        Dim values As List(Of Double) = Flatten(Invoke(row(2), x, f32))
                        Require(status = 0, "an error was expected: " & line)
                        Dim bits As String() = row(6).Split(","c)
                        Require(values.Count = bits.Length, "result width: " & line)
                        For i As Integer = 0 To bits.Length - 1
                            Require(Same(values(i), Number(bits(i))), row(1) & " " & row(2) & " " & row(3) & " field " & i.ToString(CultureInfo.InvariantCulture))
                        Next
                    Catch problem As SectionsException
                        Require(status <> 0 AndAlso CInt(problem.Kind) = status, "wrong error kind " & line)
                        errorRows += 1
                    End Try
                    rows += 1
                Next
                Require(rows >= 8 AndAlso errorRows >= 1, "replay coverage: " & rows.ToString(CultureInfo.InvariantCulture))
                Console.WriteLine("     " & rows.ToString(CultureInfo.InvariantCulture) & " rows, identical bits")
            End Sub)

        ' Given a rejected input, when Visual Basic calls the function, then the program catches an exception with the kind and the field.
        Run("rejected input",
            Sub()
                Dim caught As SectionsException = Nothing
                Try
                    SectionLibrary.Rectangle(-1.0, 2.0)
                Catch problem As SectionsException
                    caught = problem
                End Try
                Require(caught IsNot Nothing, "no exception")
                Require(caught.Kind = SectionErrorKind.InvalidInput AndAlso caught.Field = "width", "kind or field")
                Require(caught.Reason = "must be finite and greater than 0", "reason")
                Require(SectionLibrary.Rectangle(2.0, 3.0).Area = 6.0, "the process must continue")
            End Sub)

        ' Given measured numbers, when Visual Basic calls the uncertain overload, then value, standard deviation and gradient agree.
        Run("uncertain replay",
            Sub()
                Dim rows As Integer = 0
                For Each line As String In File.ReadAllLines(reference)
                    If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Length = 0 Then Continue For
                    Dim col As String() = line.Split(ControlChars.Tab)
                    If col(1) <> "j" Then Continue For
                    Dim x As Double() = col(2).Split(","c).Select(Function(s) Double.Parse(s, CultureInfo.InvariantCulture)).ToArray()
                    Dim g As Double() = col(3).Split(","c).Select(Function(s) Double.Parse(s, CultureInfo.InvariantCulture)).ToArray()
                    Dim u As Double() = x.Select(Function(v, i) 0.001 * (i + 1)).ToArray()
                    Dim m As Measured() = x.Select(Function(v, i) New Measured(v, u(i))).ToArray()
                    Dim result As UncertainOutput = Uncertain(col(0), m)
                    Require(Same(result.Value, Plain(col(0), x)(0)), "value bits " & col(0))
                    Require(result.Gradient.Count = g.Length, "gradient length")
                    For i As Integer = 0 To g.Length - 1
                        Require(Near(result.Gradient(i), g(i)), "gradient " & col(0) & " " & col(2))
                    Next
                    If result.Warnings.Count = 0 Then
                        Dim variance As Double = 0.0
                        For i As Integer = 0 To g.Length - 1
                            variance += g(i) * g(i) * u(i) * u(i)
                        Next
                        Require(Near(result.StdDev, Math.Sqrt(variance)), "std_dev " & col(0) & " " & col(2))
                    End If
                    rows += 1
                Next
                Require(rows >= 10, "rows " & rows.ToString(CultureInfo.InvariantCulture))
            End Sub)

        ' Given a function name on the page, when the assembly is searched, then the method exists.
        Run("page names exist in the assembly",
            Sub()
                Dim page As String = File.ReadAllText(readme)
                Dim methods As HashSet(Of String) = New HashSet(Of String)(
                    GetType(SectionLibrary).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(x) x.Name))
                Dim count As Integer = 0
                For Each found As Match In Regex.Matches(page, "^`SectionLibrary\.(\w+)\(", RegexOptions.Multiline)
                    Require(methods.Contains(found.Groups(1).Value), "no method " & found.Groups(1).Value)
                    count += 1
                Next
                Require(count >= 40, "the page names too few functions: " & count.ToString(CultureInfo.InvariantCulture))
                Require(File.Exists(header), "no header")
            End Sub)

        Console.WriteLine(If(failures = 0, "ALL PASSED", failures.ToString(CultureInfo.InvariantCulture) & " FAILED"))
        Return If(failures = 0, 0, 1)
    End Function
End Module
