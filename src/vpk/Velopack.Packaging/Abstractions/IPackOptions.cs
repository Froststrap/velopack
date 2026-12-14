using Velopack.Packaging.Compression;

namespace Velopack.Packaging.Abstractions;

public interface IPackOptions : INugetPackCommand, IPlatformOptions
{
    string Channel { get; set; }
    /// <summary>File name prefix for created assets (installers, portable bundles, packages). Defaults to PackId.</summary>
    string OutputName { get; set; }
    /// <summary>Extra channel names to also write a releases feed for (full packages only), e.g. while renaming a channel.</summary>
    string[] ChannelAliases { get; set; }
    DeltaMode DeltaMode { get; set; }
    string EntryExecutableName { get; set; }
    string Icon { get; set; }
    string Exclude { get; set; }
    bool NoDefaultExclude { get; set; }
    bool NoPortable { get; set; }
    bool NoInst { get; set; }
}
