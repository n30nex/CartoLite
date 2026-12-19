using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net;
using System.Text.Json;

namespace CartoLite.Windows;

public sealed record ServerProfile(string Name, string Origin);

public sealed class DesktopSettings
{
    public static readonly ServerProfile Canada = new("CartoLite Canada", "https://carto.canadaverse.org");
    private const int MaxServers = 64;
    private readonly List<ServerProfile> servers = [Canada];

    public DesktopSettings() => Servers = servers.AsReadOnly();

    public IReadOnlyList<ServerProfile> Servers { get; }
    public ServerProfile Current { get; private set; } = Canada;
    public double Width { get; set; } = 1280;
    public double Height { get; set; } = 800;
    public bool Maximized { get; set; }
    public bool AlwaysOnTop { get; set; }

    public void Select(ServerProfile server)
    {
        var index = servers.IndexOf(server);
        if (index < 0) throw new ArgumentException("Choose a saved server.");
        Current = servers[index];
    }

    private int EditableIndex(ServerProfile server)
    {
        int index = servers.IndexOf(server);
        if (index <= 0) throw new ArgumentException("Choose a saved Worldwide server to change.");
        return index;
    }

    public ServerProfile SaveServer(string name, string address, ServerProfile? editing = null)
    {
        int index = editing is null ? servers.Count : EditableIndex(editing);
        if (index > MaxServers) throw new ArgumentException("Remove a saved server before adding another.");
        name = name?.Trim() ?? "";
        if (name.Length is < 1 or > 48 || name.Any(char.IsControl))
            throw new ArgumentException("Enter a server name of 1 to 48 characters.");
        if (!TryOrigin(address?.Trim(), true, out var origin))
            throw new ArgumentException("Enter the server’s HTTPS address without a path or credentials. HTTP is available for local servers.");

        foreach (var other in servers)
        {
            if (other == editing) continue;
            if (other.Origin == origin) throw new ArgumentException("This server address is already saved.");
            if (other.Name.Equals(name, StringComparison.OrdinalIgnoreCase))
                throw new ArgumentException("Choose a different name for this server.");
        }

        var saved = new ServerProfile(name, origin);
        if (editing is null) servers.Add(saved);
        else servers[index] = saved;
        if (Current == editing) Current = saved;
        return saved;
    }

    public void Remove(ServerProfile server)
    {
        servers.RemoveAt(EditableIndex(server));
        if (Current == server) Current = Canada;
    }

    public static bool AllowsNavigation(ServerProfile server, string uri) =>
        TryOrigin(uri, false, out var origin) && origin == server.Origin;

    // Keep server settings origin-only. Check the original input before Uri can
    // canonicalize paths like /folder/.. back to the root or drop empty userinfo.
    private static bool TryOrigin(string? input, bool rootOnly, out string origin)
    {
        origin = "";
        if (string.IsNullOrEmpty(input) || input.Length > (rootOnly ? 512 : 16384) ||
            input.Contains('\\') || input.Any(char.IsControl) ||
            !Uri.TryCreate(input, UriKind.Absolute, out var uri) ||
            (uri.Scheme != "https" && uri.Scheme != "http") ||
            !input.StartsWith(uri.Scheme + "://", StringComparison.OrdinalIgnoreCase) ||
            uri.UserInfo.Length != 0 || uri.Port < 1 ||
            uri.HostNameType is not (UriHostNameType.Dns or UriHostNameType.IPv4 or UriHostNameType.IPv6))
            return false;

        int start = uri.Scheme.Length + 3;
        int end = input.IndexOfAny(['/', '?', '#'], start);
        if (end < 0) end = input.Length;
        if (rootOnly && input[end..] is not ("" or "/" or "/netgraph" or "/netgraph/" or "/terminal" or "/terminal/"))
            return false;
        var authority = input[start..end];
        if (authority.Length == 0 || authority.EndsWith(':') || authority.Contains('@') ||
            authority.Contains('%') || authority.Any(char.IsWhiteSpace)) return false;

        string host;
        try { host = uri.IdnHost.ToLowerInvariant(); }
        catch (UriFormatException) { return false; }
        if (host.Length is 0 or > 253 || host.EndsWith('.')) return false;
        if (uri.Scheme == "http" && !IsLocal(host)) return false;
        if (uri.HostNameType == UriHostNameType.IPv6) host = "[" + host + "]";
        origin = uri.Scheme + "://" + host + (uri.IsDefaultPort ? "" : ":" + uri.Port);
        return true;
    }

    private static bool IsLocal(string host)
    {
        if (!IPAddress.TryParse(host, out var address))
            return !host.Contains('.') || host.EndsWith(".localhost", StringComparison.Ordinal) ||
                   host.EndsWith(".local", StringComparison.Ordinal) || host.EndsWith(".lan", StringComparison.Ordinal) ||
                   host.EndsWith(".home.arpa", StringComparison.Ordinal);

        if (address.IsIPv4MappedToIPv6) address = address.MapToIPv4();
        if (IPAddress.IsLoopback(address)) return true;
        byte[] bytes = address.GetAddressBytes();
        if (bytes.Length == 16) return address.IsIPv6LinkLocal || (bytes[0] & 0xfe) == 0xfc;
        return bytes[0] == 10 || (bytes[0] == 100 && bytes[1] is >= 64 and <= 127) ||
               (bytes[0] == 172 && bytes[1] is >= 16 and <= 31) ||
               (bytes[0] == 192 && bytes[1] == 168) || (bytes[0] == 169 && bytes[1] == 254);
    }

    // Save only the chosen origin and custom servers. The built-in server
    // always comes from the application, never from a settings file.
    private sealed record Snapshot(ServerProfile?[]? Servers, string? Current, double Width,
                                   double Height, bool Maximized, bool AlwaysOnTop);

    public static DesktopSettings Load(string file)
    {
        var result = new DesktopSettings();
        try
        {
            using var stream = new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.Read | FileShare.Delete);
            if (stream.Length > 128 * 1024) return result;
            var data = JsonSerializer.Deserialize<Snapshot>(stream);
            if (data is null) return result;
            foreach (var server in (data.Servers ?? []).Take(MaxServers))
            {
                if (server is null) continue;
                try { result.SaveServer(server.Name, server.Origin); }
                catch (ArgumentException) { /* Skip damaged or duplicate entries. */ }
            }
            result.Current = result.servers.FirstOrDefault(s => s.Origin == data.Current) ?? Canada;
            if (data.Width is >= 480 and <= 16384) result.Width = data.Width;
            if (data.Height is >= 320 and <= 16384) result.Height = data.Height;
            result.Maximized = data.Maximized;
            result.AlwaysOnTop = data.AlwaysOnTop;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or JsonException)
        {
            return new DesktopSettings();
        }
        return result;
    }

    public void Save(string file)
    {
        string path = Path.GetFullPath(file);
        Directory.CreateDirectory(Path.GetDirectoryName(path)!);
        string temporary = path + "." + Guid.NewGuid().ToString("N") + ".tmp";
        var data = new Snapshot(servers.Skip(1).ToArray(), Current.Origin, Width, Height, Maximized, AlwaysOnTop);
        try
        {
            using (var stream = new FileStream(temporary, FileMode.CreateNew, FileAccess.Write, FileShare.None))
            {
                JsonSerializer.Serialize(stream, data);
                stream.Flush(flushToDisk: true);
            }
            File.Move(temporary, path, overwrite: true);
        }
        finally
        {
            File.Delete(temporary);
        }
    }
}
