Imports System
Imports System.Globalization
Imports RiceMath.Sections

Module Example
    Sub Main()
        Dim beam = SectionLibrary.Rectangle(100.0, 200.0)
        Console.WriteLine("area: " & beam.Area.ToString("F1", CultureInfo.InvariantCulture))
        Console.WriteLine("ixx: " & beam.Ixx.ToString("F1", CultureInfo.InvariantCulture))
        Console.WriteLine("zxTop: " & beam.ZxTop.ToString("F1", CultureInfo.InvariantCulture))
        Console.WriteLine("zpx: " & beam.Zpx.ToString("F1", CultureInfo.InvariantCulture))
        Try
            SectionLibrary.Rectangle(-100.0, 200.0)
        Catch problem As SectionsException
            Console.WriteLine("kind: " & problem.Kind.ToString())
            Console.WriteLine("field: " & problem.Field)
            Console.WriteLine("reason: " & problem.Reason)
        End Try
    End Sub
End Module
