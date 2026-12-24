using System;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Sections;

/// <summary>Finds the C library: the environment variable, then the package, then the system search.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_SECTIONS_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_sections_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_sections_capi.dylib"
        : "libricemath_sections_capi.so";

#pragma warning disable CA2255 // A library must set its resolver before the first call.
    [ModuleInitializer]
    internal static void Install()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

#pragma warning restore CA2255

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib) return IntPtr.Zero;
        string? given = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(given))
        {
            if (NativeLibrary.TryLoad(given, out IntPtr handle)) return handle;
            throw Missing($"{Variable} is set to \"{given}\", which cannot be loaded");
        }
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string cpu = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        string[] rids = { RuntimeInformation.RuntimeIdentifier, os + "-" + cpu };
        string home = Path.GetDirectoryName(assembly.Location) ?? ".";
        var folders = new System.Collections.Generic.List<string>();
        foreach (string rid in rids)
        {
            folders.Add(Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native"));
            folders.Add(Path.Combine(home, "runtimes", rid, "native"));
        }
        folders.Add(AppContext.BaseDirectory);
        foreach (string folder in folders)
        {
            string file = Path.Combine(folder, FileName);
            if (File.Exists(file) && NativeLibrary.TryLoad(file, out IntPtr handle)) return handle;
        }
        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system)) return system;
        throw Missing("no library was found in the package or on the system search path");
    }

    private static DllNotFoundException Missing(string why) =>
        new($"{why}. Set the environment variable {Variable} to the full path of {FileName}.");
}
