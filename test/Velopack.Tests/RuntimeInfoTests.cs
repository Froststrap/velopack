using System.Text.RegularExpressions;
using System.Runtime.InteropServices;
using Velopack.Util;

namespace Velopack.Tests;

public class RuntimeInfoTests
{
    [Fact]
    public void NugetVersionMatchesCargoToml()
    {
        // the one version for C# and Rust is [workspace.package] version in the root Cargo.toml
        var cargoToml = File.ReadAllText(Path.Combine(PathHelper.GetProjectDir(), "Cargo.toml"));
        var match = Regex.Match(cargoToml, "(?m)^version\\s*=\\s*\"([^\"]+)\"");
        Assert.True(match.Success, "no version line in Cargo.toml");
        Assert.Equal(match.Groups[1].Value, VelopackRuntimeInfo.VelopackNugetVersion.ToString());
    }

    [Fact]
    public void PlatformIsCorrect()
    {
#if NETFRAMEWORK
        Assert.True(VelopackRuntimeInfo.IsWindows);
        Assert.Equal(RuntimeOs.Windows, VelopackRuntimeInfo.SystemOs);
#else
        if (RuntimeInformation.IsOSPlatform(OSPlatform.Windows)) {
            Assert.True(VelopackRuntimeInfo.IsWindows);
            Assert.Equal(RuntimeOs.Windows, VelopackRuntimeInfo.SystemOs);
        } else if (RuntimeInformation.IsOSPlatform(OSPlatform.Linux)) {
            Assert.True(VelopackRuntimeInfo.IsLinux);
            Assert.Equal(RuntimeOs.Linux, VelopackRuntimeInfo.SystemOs);
        } else if (RuntimeInformation.IsOSPlatform(OSPlatform.OSX)) {
            Assert.True(VelopackRuntimeInfo.IsOSX);
            Assert.Equal(RuntimeOs.OSX, VelopackRuntimeInfo.SystemOs);
        } else {
            throw new PlatformNotSupportedException();
        }
#endif
    }

    [Theory]
    [InlineData("linux-x64", RuntimeOs.Linux, RuntimeCpu.x64)]
    [InlineData("linux-arm64", RuntimeOs.Linux, RuntimeCpu.arm64)]
    [InlineData("linux-arm", RuntimeOs.Linux, RuntimeCpu.arm)]
    [InlineData("win-x86", RuntimeOs.Windows, RuntimeCpu.x86)]
    [InlineData("osx-arm64", RuntimeOs.OSX, RuntimeCpu.arm64)]
    public void RidParsesArchitecture(string input, RuntimeOs os, RuntimeCpu cpu)
    {
        var rid = RID.Parse(input);
        Assert.Equal(os, rid.BaseRID);
        Assert.Equal(cpu, rid.Architecture);
        Assert.Equal(input, rid.ToString());
    }
}
