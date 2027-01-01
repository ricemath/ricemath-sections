// Console tests: no test package is needed. The exit code is not zero when a test fails.
// Usage: tests <fixture-results.tsv> [<header>] [<readme>]
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.Sections;

if (args.Length == 1 && args[0] == "--missing-lib")
{
    try
    {
        SectionLibrary.Rectangle(1.0, 1.0);
        return 3;
    }
    catch (DllNotFoundException error)
    {
        Console.WriteLine(error.Message);
        return 0;
    }
}

string fixture = args.Length > 0 ? args[0] : "target/csharp-fixture-results.tsv";
string header = args.Length > 1 ? args[1] : "capi/include/ricemath_sections.h";
string readme = args.Length > 2 ? args[2] : "csharp/README.md";
int failures = 0;

void Run(string name, Action test)
{
    try
    {
        test();
        Console.WriteLine("ok   " + name);
    }
    catch (Exception error)
    {
        failures++;
        Console.Error.WriteLine("FAIL " + name + ": " + error);
    }
}

void Require(bool condition, string message)
{
    if (!condition) throw new InvalidOperationException(message);
}

// Functions of the header that cannot be called from C#, each with its reason in the README.
string[] notCallable = [];

// Given each function of the header, when the coverage test runs, then it has a method or a listed reason.
Run("coverage", () =>
{
    string text = File.ReadAllText(header);
    string page = File.ReadAllText(readme);
    var methods = typeof(SectionLibrary).GetMethods(BindingFlags.Public | BindingFlags.Static);
    int count = 0;
    foreach (Match m in Regex.Matches(text, @"(?:int32_t|const char \*)\s*rm_sections_(\w+)\(([^;]*)\);"))
    {
        count++;
        string name = m.Groups[1].Value;
        // The number forms of this language come with their own task.
        if (Regex.IsMatch(name, @"_(ratio|i64)$") && text.Contains("rm_sections_" + Regex.Replace(name, @"_(ratio|i64)$", "") + "(", StringComparison.Ordinal)) continue;
        if (notCallable.Contains(name))
        {
            Require(page.Contains("`rm_sections_" + name + "`"), "no reason for " + name);
            continue;
        }
        bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
        string pascal = string.Concat(Regex.Replace(name, "_f32$", "").Split('_')
            .Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
        int expected = m.Groups[2].Value.Split(',').Select(a => a.Trim())
            .Count(a => a != "void" && !Regex.IsMatch(a, @"\b(out|detail|count|node_count|triangle_count)$"));
        var found = methods.Where(x => x.Name == pascal && x.GetParameters().Length == expected).ToList();
        Require(found.Count > 0, "no method for " + name);
        Require(found.All(x => x.ReturnType != typeof(int)), "a number status leaks: " + name);
        if (f32 && expected > 0 && !name.Contains("regular_polygon", StringComparison.Ordinal) || f32 && expected > 1)
        {
            Require(found.Any(x => x.GetParameters().Any(p => (p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal) || p.ParameterType.ToString().Contains("F32", StringComparison.Ordinal)))),
                "no float overload for " + name);
        }
        Require(page.Contains("`rm_sections_" + name + "`"), "the page does not name " + name);
    }
    Require(count >= 80, "the header was not parsed: " + count);
    Console.WriteLine("     " + count + " C functions");
});

static double Number(string hex) => BitConverter.UInt64BitsToDouble(ulong.Parse(hex, NumberStyles.HexNumber, CultureInfo.InvariantCulture));
static float[] Floats(double[] x) => x.Select(v => (float)v).ToArray();

static object Invoke(string item, double[] input, bool f32)
{
    switch (item)
    {
        case "polygon": return f32 ? SectionLibrary.Polygon(Floats(input)) : SectionLibrary.Polygon(input);
        case "polygon_plastic": return f32 ? SectionLibrary.PolygonPlastic(Floats(input)) : SectionLibrary.PolygonPlastic(input);
        case "torsion_thin_wall_open_approx":
            return f32 ? SectionLibrary.TorsionThinWallOpenApprox(Floats(input)) : SectionLibrary.TorsionThinWallOpenApprox(input);
        case "torsion_thin_wall_closed":
            return f32 ? SectionLibrary.TorsionThinWallClosed((float)input[0], Floats(input[1..]))
                : SectionLibrary.TorsionThinWallClosed(input[0], input[1..]);
        case "composite":
            if (input.Length % 11 != 0) throw new InvalidOperationException("part framing");
            if (f32)
            {
                var parts = new PartF32[input.Length / 11];
                for (int i = 0; i < parts.Length; i++)
                {
                    int j = i * 11;
                    parts[i] = new PartF32((uint)input[j], Floats(input[(j + 1)..(j + 7)]), (float)input[j + 7], (float)input[j + 8], (float)input[j + 9], (float)input[j + 10]);
                }
                return SectionLibrary.Composite(parts);
            }
            else
            {
                var parts = new Part[input.Length / 11];
                for (int i = 0; i < parts.Length; i++)
                {
                    int j = i * 11;
                    parts[i] = new Part((uint)input[j], input[(j + 1)..(j + 7)], input[j + 7], input[j + 8], input[j + 9], input[j + 10]);
                }
                return SectionLibrary.Composite(parts);
            }
    }
    string pascal = string.Concat(item.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
    var values = new List<object>();
    for (int i = 0; i < input.Length; i++)
    {
        if (item == "regular_polygon" && i == 0) values.Add((uint)input[i]);
        else if (f32) values.Add((float)input[i]);
        else values.Add(input[i]);
    }
    var method = typeof(SectionLibrary).GetMethod(pascal, values.Select(v => v.GetType()).ToArray())
        ?? throw new InvalidOperationException("no method " + pascal);
    try
    {
        return method.Invoke(null, values.ToArray())!;
    }
    catch (TargetInvocationException failure) when (failure.InnerException is SectionsException inner)
    {
        throw inner;
    }
}

static List<double> Flatten(object result)
{
    if (result is double d) return [d];
    if (result is float f) return [f];
    return result.GetType().GetProperties().Select(p => System.Convert.ToDouble(p.GetValue(result), CultureInfo.InvariantCulture)).ToList();
}

// Given the fixture results, when replayed, then each result is bit-for-bit the same.
Run("replay", () =>
{
    int rows = 0;
    bool ended = false;
    var kinds = new HashSet<string>();
    foreach (string line in File.ReadAllLines(fixture))
    {
        Require(!ended, "data after END");
        if (line.StartsWith("END ", StringComparison.Ordinal))
        {
            Require(rows == int.Parse(line[4..], CultureInfo.InvariantCulture), "END count");
            ended = true;
            continue;
        }
        string[] row = line.Split('\t');
        Require(row.Length == 8 && row[0] == "R", "invalid record");
        bool f32 = row[1] == "f32";
        Require(f32 || row[1] == "f64", "invalid precision");
        kinds.Add(row[1] + ":" + row[2]);
        double[] input = row[4] == "-" ? [] : row[4].Split(',').Select(Number).ToArray();
        int status = int.Parse(row[5], CultureInfo.InvariantCulture);
        try
        {
            var values = Flatten(Invoke(row[2], input, f32));
            Require(status == 0, "expected an error: " + line);
            string[] bits = row[6].Split(',');
            Require(values.Count == bits.Length, "result width: " + line);
            for (int i = 0; i < bits.Length; i++)
            {
                double expected = Number(bits[i]);
                bool same = double.IsNaN(values[i]) && double.IsNaN(expected)
                    || BitConverter.DoubleToInt64Bits(values[i]) == BitConverter.DoubleToInt64Bits(expected);
                Require(same, $"{row[1]} {row[2]} {row[3]} field {i}: {values[i]} != {expected}");
            }
        }
        catch (SectionsException error)
        {
            Require(status != 0 && (int)error.Kind == status, "wrong error kind " + line + " " + error.Message);
            if (status == 1 || status == 4) Require(error.Field == row[7], "wrong field " + line);
            Require(row[6] == "-", "error on a success row " + line);
        }
        rows++;
    }
    Require(ended && rows > 1000 && kinds.Count > 50, "replay coverage: " + rows + ", " + kinds.Count);
    Console.WriteLine("     " + rows + " rows, identical bits");
});

// Given input that the library rejects, when a method is called, then an exception names the kind and fields.
Run("errors", () =>
{
    var e = Assert<SectionsException>(() => SectionLibrary.Rectangle(-1.0, 2.0));
    Require(e.Kind == SectionErrorKind.InvalidInput && e.Field == "width", "kind or field");
    Require(e.Reason == "must be finite and greater than 0" && e.ArgumentPosition == 0, "reason or position");
    Require(e.Message.Contains("InvalidInput", StringComparison.Ordinal) && e.Code != 0 && e.Set == 0, "message or code");
    var few = Assert<SectionsException>(() => SectionLibrary.Polygon(ReadOnlySpan<double>.Empty));
    Require(few.Kind == SectionErrorKind.TooFewVertices && (few.Set & 2) != 0 && few.Found == 0, "empty polygon");
    var two = Assert<SectionsException>(() => SectionLibrary.Polygon(new float[] { 0, 0, 1, 1 }));
    Require(two.Kind == SectionErrorKind.TooFewVertices && two.Found == 2, "two vertices");
    var odd = Assert<ArgumentException>(() => SectionLibrary.Polygon(new double[] { 0, 1, 2 }));
    Require(odd.Message.Contains("groups", StringComparison.Ordinal), "odd slice");
    Require(SectionLibrary.Rectangle(2.0, 3.0).Area == 6.0, "the process must continue");
    Require(SectionLibrary.ErrorKind(257) == SectionErrorKind.InvalidInput, "ErrorKind");
    Require(SectionLibrary.ErrorKindName(257) == "invalid_input" && SectionLibrary.StatusName(0) == "ok", "names");
    Require(SectionLibrary.Version().Length > 0, "version");
});

static T Assert<T>(Action action) where T : Exception
{
    try
    {
        action();
    }
    catch (T error)
    {
        return error;
    }
    throw new InvalidOperationException("no " + typeof(T).Name + " was thrown");
}

// Given 4 threads, when each calls the library at the same time, then every result is right.
Run("threads", () =>
{
    var failures = new List<string>();
    var start = new Barrier(4);
    var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
    {
        start.SignalAndWait();
        for (int i = 1; i <= 2000; i++)
        {
            double w = i + t;
            try
            {
                double area = SectionLibrary.Rectangle(w, 2.0).Area;
                if (area != 2.0 * w) lock (failures) failures.Add("area " + area);
                SectionLibrary.Rectangle(-w, 1.0);
                lock (failures) failures.Add("no error");
            }
            catch (SectionsException error) when (error.Field == "width")
            {
            }
        }
    })).ToList();
    threads.ForEach(t => t.Start());
    threads.ForEach(t => t.Join());
    Require(failures.Count == 0, string.Join("; ", failures.Take(3)));
});

// Given a library that cannot be found, when a method is called, then the message names the variable and the file.
Run("loader message", () =>
{
    var info = new ProcessStartInfo(Environment.ProcessPath!)
    {
        RedirectStandardOutput = true,
        UseShellExecute = false,
    };
    if (!Path.GetFileNameWithoutExtension(Environment.ProcessPath!).Equals("dotnet", StringComparison.Ordinal))
    {
        info.ArgumentList.Add("--missing-lib");
    }
    else
    {
        info.ArgumentList.Add(Assembly.GetEntryAssembly()!.Location);
        info.ArgumentList.Add("--missing-lib");
    }
    info.Environment["RICEMATH_SECTIONS_LIB"] = "/nonexistent/none.so";
    using var process = Process.Start(info)!;
    string output = process.StandardOutput.ReadToEnd();
    process.WaitForExit();
    Require(process.ExitCode == 0, "exit code " + process.ExitCode + " " + output);
    Require(output.Contains("RICEMATH_SECTIONS_LIB", StringComparison.Ordinal) && output.Contains("ricemath_sections_capi", StringComparison.Ordinal), output);
});

static bool Same(double a, double b) => BitConverter.DoubleToInt64Bits(a) == BitConverter.DoubleToInt64Bits(b);

static double[] PlainValues(string function, double[] x) => function switch
{
    "torsion_circle" => [SectionLibrary.TorsionCircle(x[0])],
    "torsion_hollow_circle" => [SectionLibrary.TorsionHollowCircle(x[0], x[1])],
    "torsion_ellipse" => [SectionLibrary.TorsionEllipse(x[0], x[1])],
    "torsion_equilateral_triangle" => [SectionLibrary.TorsionEquilateralTriangle(x[0])],
    "torsion_rectangle" => [SectionLibrary.TorsionRectangle(x[0], x[1])],
    "shift" => ((Func<double[]>)(() => { var m = SectionLibrary.Shift(x[0], x[1], x[2], x[3], x[4], x[5]); return [m.Ixx, m.Iyy, m.Ixy]; }))(),
    "rotate" => ((Func<double[]>)(() => { var m = SectionLibrary.Rotate(x[0], x[1], x[2], x[3]); return [m.Ixx, m.Iyy, m.Ixy]; }))(),
    _ => throw new InvalidOperationException("unknown function " + function),
};

static UncertainOutput[] UncertainOutputs(string function, Measured[] x) => function switch
{
    "torsion_circle" => [SectionLibrary.TorsionCircle(x[0])],
    "torsion_hollow_circle" => [SectionLibrary.TorsionHollowCircle(x[0], x[1])],
    "torsion_ellipse" => [SectionLibrary.TorsionEllipse(x[0], x[1])],
    "torsion_equilateral_triangle" => [SectionLibrary.TorsionEquilateralTriangle(x[0])],
    "torsion_rectangle" => [SectionLibrary.TorsionRectangle(x[0], x[1])],
    "shift" => ((Func<UncertainOutput[]>)(() => { var m = SectionLibrary.Shift(x[0], x[1], x[2], x[3], x[4], x[5]); return [m.Ixx, m.Iyy, m.Ixy]; }))(),
    "rotate" => ((Func<UncertainOutput[]>)(() => { var m = SectionLibrary.Rotate(x[0], x[1], x[2], x[3]); return [m.Ixx, m.Iyy, m.Ixy]; }))(),
    _ => throw new InvalidOperationException("unknown function " + function),
};

static bool Near(double a, double b) => Math.Abs(a - b) <= 1e-12 * Math.Max(1.0, Math.Max(Math.Abs(a), Math.Abs(b)));

// Given plain calls with double and float arguments, when they are compiled and run, then no overload is ambiguous and the type is unchanged.
Run("plain calls stay unambiguous", () =>
{
    double d = SectionLibrary.TorsionRectangle(6.0, 4.0);
    float f = SectionLibrary.TorsionRectangle(6.0f, 4.0f);
    double c = SectionLibrary.TorsionCircle(10.0);
    float cf = SectionLibrary.TorsionCircle(10.0f);
    Moments md = SectionLibrary.Shift(5.0, 2.0, 0.5, 3.0, 1.0, 2.0);
    MomentsF32 mf = SectionLibrary.Shift(5.0f, 2.0f, 0.5f, 3.0f, 1.0f, 2.0f);
    Moments rd = SectionLibrary.Rotate(5.0, 2.0, 0.5, 0.3);
    MomentsF32 rf = SectionLibrary.Rotate(5.0f, 2.0f, 0.5f, 0.3f);
    Require(d > 0 && f > 0 && c > 0 && cf > 0 && md.Ixx > 0 && mf.Ixx > 0 && rd.Ixx > 0 && rf.Ixx > 0, "plain results");
    // The uncertain value has the same bits as the plain value.
    Require(Same(SectionLibrary.TorsionRectangle(new Measured(6.0, 0.1), new Measured(4.0, 0.1)).Value, d), "bits");
    Require(Same(SectionLibrary.TorsionCircle(Measured.Exact(10.0)).Value, c), "bits circle");
});

// Given the reference table, when the overloads run, then Value, StdDev and gradient agree with it.
Run("uncertain replay", () =>
{
    string path = args.Length > 3 ? args[3] : "tests/data/uncertain_reference.tsv";
    int rows = 0;
    foreach (string line in File.ReadAllLines(path))
    {
        if (line.StartsWith('#') || line.Length == 0) continue;
        string[] col = line.Split('\t');
        double[] x = col[2].Split(',').Select(s => double.Parse(s, CultureInfo.InvariantCulture)).ToArray();
        double[] g = col[3].Split(',').Select(s => double.Parse(s, CultureInfo.InvariantCulture)).ToArray();
        int index = Array.IndexOf(new[] { "j", "ixx", "iyy", "ixy" }, col[1]);
        Require(index >= 0, "output " + col[1]);
        int o = col[0].StartsWith("torsion", StringComparison.Ordinal) ? 0 : index - 1;
        double[] u = x.Select((_, i) => 0.001 * (i + 1)).ToArray();
        Measured[] m = x.Select((v, i) => new Measured(v, u[i])).ToArray();
        UncertainOutput result = UncertainOutputs(col[0], m)[o];
        Require(Same(result.Value, PlainValues(col[0], x)[o]), "value bits " + col[0] + " " + col[2]);
        Require(result.Gradient.Count == g.Length, "gradient length");
        for (int i = 0; i < g.Length; i++) Require(Near(result.Gradient[i], g[i]), $"gradient {col[0]} {col[2]} [{i}]: {result.Gradient[i]} vs {g[i]}");
        if (result.Warnings.Count == 0)
        {
            double variance = 0.0;
            for (int i = 0; i < g.Length; i++) variance += g[i] * g[i] * u[i] * u[i];
            Require(Near(result.StdDev, Math.Sqrt(variance)), "std_dev " + col[0] + " " + col[2]);
        }
        UncertainOutput exact = UncertainOutputs(col[0], x.Select(Measured.Exact).ToArray())[o];
        Require(exact.StdDev == 0.0 && exact.Gradient.Count == g.Length, "exact inputs");
        rows++;
    }
    Require(rows >= 20, "rows " + rows);
});

// Given a bad std_dev, a bad correlation and a warning, when the overloads run, then the binding reports them.
Run("uncertain errors and warnings", () =>
{
    foreach (double bad in new[] { -0.1, double.PositiveInfinity, double.NaN })
    {
        var error = Assert<SectionsException>(() => SectionLibrary.TorsionCircle(new Measured(10.0, bad)));
        Require(error.Kind == SectionErrorKind.BadStdDev && error.Field == "std_dev" && error.Message.Contains("std_dev", StringComparison.Ordinal), error.Message);
    }
    var range = Assert<SectionsException>(() => SectionLibrary.TorsionCircle(new Measured(-1.0, 0.1)));
    Require(range.Kind == SectionErrorKind.InvalidInput, "nominal outside range is the plain error");
    var corr = Assert<SectionsException>(() => SectionLibrary.TorsionRectanglePropagate([6.0, 4.0], [0.1, 0.1], [1.0, 0.5, 0.2, 1.0]));
    Require(corr.Kind == SectionErrorKind.BadCorrelation, "correlation " + corr.Kind);
    UncertainOutput near = SectionLibrary.TorsionHollowCircle(new Measured(10.0, 0.1), new Measured(4.9, 0.1));
    Require(near.IsAvailable && near.Warnings.Count == 1 && near.Warnings[0].Contains("thickness", StringComparison.Ordinal), "warning");
    Require(near.ToString().Contains("WARNING", StringComparison.Ordinal), "ToString shows the warning");
    var linked = SectionLibrary.TorsionRectanglePropagate([6.0, 4.0], [0.1, 0.1], [1.0, 0.8, 0.8, 1.0])[0];
    var free = SectionLibrary.TorsionRectanglePropagate([6.0, 4.0], [0.1, 0.1])[0];
    Require(linked.StdDev > free.StdDev && Same(linked.Value, free.Value), "linked inputs");
});

// Given the README example, when it runs, then its output is equal to the page.
Run("readme uncertain example", () =>
{
    string page = File.ReadAllText(readme);
    int section = page.IndexOf("\n## Numbers with an uncertainty\n", StringComparison.Ordinal);
    Require(section > page.IndexOf("\n## Example\n", StringComparison.Ordinal), "section order");
    int start = page.IndexOf("```text", section, StringComparison.Ordinal);
    int end = page.IndexOf("```", start + 7, StringComparison.Ordinal);
    string expected = page[(start + 7)..end].Trim().ReplaceLineEndings("\n");
    var plain = SectionLibrary.TorsionRectangle(6.0, 4.0);
    var uncertain = SectionLibrary.TorsionRectangle(new Measured(6.0, 0.1), new Measured(4.0, 0.1));
    var near = SectionLibrary.TorsionHollowCircle(new Measured(10.0, 0.1), new Measured(4.9, 0.1));
    string actual = string.Join("\n", $"plain: {plain.ToString("R", CultureInfo.InvariantCulture)}", uncertain.ToString(), near.ToString());
    Require(actual == expected, "page:\n" + expected + "\nactual:\n" + actual);
});

Console.WriteLine(failures == 0 ? "ALL PASSED" : failures + " FAILED");
return failures == 0 ? 0 : 1;
