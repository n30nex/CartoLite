using System;
using System.IO;
using System.Linq;
using CartoLite.Windows;
using Xunit;

namespace CartoLite.Windows.Tests;

public sealed class SettingsTests
{
    [Fact]
    public void CanadaIsPermanentAndCannotBeShadowed()
    {
        var settings = new DesktopSettings();
        Assert.Same(DesktopSettings.Canada, settings.Current);
        Assert.Same(DesktopSettings.Canada, Assert.Single(settings.Servers));
        Assert.Throws<ArgumentException>(() => settings.Remove(settings.Current));
        Assert.Throws<ArgumentException>(() => settings.SaveServer("Edited", "https://elsewhere.example", settings.Current));
        Assert.Throws<ArgumentException>(() => settings.SaveServer("Alias", "https://CARTO.CANADAVERSE.ORG:443/"));
        Assert.Throws<ArgumentException>(() => settings.SaveServer("cartolite canada", "https://elsewhere.example"));
        Assert.Throws<ArgumentException>(() => settings.Select(new ServerProfile("Unlisted", "https://elsewhere.example")));
        Assert.Same(DesktopSettings.Canada, settings.Current);
    }

    [Fact]
    public void EditingAndRemovingTheSelectedServerKeepsSelectionValid()
    {
        var settings = new DesktopSettings();
        var a = settings.SaveServer(" First ", " https://FIRST.example:443/ ");
        Assert.Equal("First", a.Name);
        Assert.Same(DesktopSettings.Canada, settings.Current);
        settings.Select(a);
        Assert.Throws<ArgumentException>(() => settings.SaveServer("Second", "https://first.example"));
        Assert.Throws<ArgumentException>(() => settings.SaveServer("first", "https://second.example"));
        var b = settings.SaveServer("Second", "https://second.example");
        Assert.Throws<ArgumentException>(() => settings.SaveServer("First", b.Origin, a));
        Assert.Same(a, settings.Current);
        var edited = settings.SaveServer("Updated", "http://mesh.local:8080", a);
        Assert.Same(edited, settings.Servers[1]);
        Assert.Same(edited, settings.Current);
        settings.Remove(b);
        Assert.Same(edited, settings.Current);
        settings.Remove(edited);
        Assert.Same(DesktopSettings.Canada, settings.Current);
        Assert.Throws<ArgumentException>(() => settings.Select(edited));
    }

    [Theory]
    [InlineData("https://MESH.example:443/netgraph/", "https://mesh.example")]
    [InlineData("https://mesh.example:8443/terminal", "https://mesh.example:8443")]
    [InlineData("http://localhost:80/", "http://localhost")]
    [InlineData("http://127.0.0.1:8080", "http://127.0.0.1:8080")]
    [InlineData("http://[::1]:8080/", "http://[::1]:8080")]
    [InlineData("http://[fd00::1]/", "http://[fd00::1]")]
    [InlineData("http://tower:8080", "http://tower:8080")]
    [InlineData("http://mesh.local:8080/terminal/", "http://mesh.local:8080")]
    [InlineData("http://mesh.lan", "http://mesh.lan")]
    [InlineData("http://mesh.home.arpa", "http://mesh.home.arpa")]
    [InlineData("http://10.0.0.1", "http://10.0.0.1")]
    [InlineData("http://192.168.1.5", "http://192.168.1.5")]
    [InlineData("http://172.31.1.5", "http://172.31.1.5")]
    [InlineData("http://100.64.0.8", "http://100.64.0.8")]
    [InlineData("http://100.127.1.8", "http://100.127.1.8")]
    public void NormalizesSupportedServerAddresses(string address, string origin)
    {
        var profile = new DesktopSettings().SaveServer("Mesh", address);
        Assert.Equal(origin, profile.Origin);
        Assert.True(DesktopSettings.AllowsNavigation(profile, origin + "/netgraph/?node=synthetic#view"));
        Assert.True(DesktopSettings.AllowsNavigation(profile, origin + "/terminal/"));
    }

    [Theory]
    [InlineData("")]
    [InlineData("mesh.example")]
    [InlineData("https://")]
    [InlineData("https://@mesh.example/")]
    [InlineData("https://user:example@mesh.example/")]
    [InlineData("https://mesh.example/other")]
    [InlineData("https://mesh.example/private/../")]
    [InlineData("https://mesh.example//")]
    [InlineData("https://mesh.example/terminal/?node=abc")]
    [InlineData("https://mesh.example/netgraph/#fragment")]
    [InlineData("https://mesh.example:65536/")]
    [InlineData("https://mesh.example:0/")]
    [InlineData("https://mesh.example:/")]
    [InlineData("https://mesh.example\n/")]
    [InlineData("http://mesh.example/")]
    [InlineData("http://100.128.0.1/")]
    [InlineData("http://100.63.0.1/")]
    [InlineData("http://172.32.0.1/")]
    [InlineData("http://mesh.local.example/")]
    [InlineData("file:///C:/data")]
    [InlineData(@"https://mesh.example\elsewhere")]
    public void RejectsUnsafeOrAmbiguousAddresses(string address)
    {
        var settings = new DesktopSettings();
        Assert.Throws<ArgumentException>(() => settings.SaveServer("Example", address));
        Assert.Single(settings.Servers);
    }

    [Theory]
    [InlineData("https://mesh.example:8443")]
    [InlineData("https://mesh.example.elsewhere.example")]
    [InlineData("http://mesh.example")]
    [InlineData("https://@mesh.example/")]
    [InlineData("https://user@mesh.example/")]
    [InlineData("https://mesh.example@elsewhere.example/")]
    [InlineData(@"https://elsewhere.example\@mesh.example")]
    [InlineData("data:text/plain,example")]
    [InlineData("javascript:void(0)")]
    [InlineData("file:///C:/data")]
    [InlineData("about:blank")]
    [InlineData("//mesh.example/")]
    public void NavigationStaysOnTheConfiguredOrigin(string url)
    {
        var server = new DesktopSettings().SaveServer("Mesh", "https://mesh.example");
        Assert.False(DesktopSettings.AllowsNavigation(server, url));
    }

    [Fact]
    public void SettingsRoundTripAndRecoverFromInvalidFiles()
    {
        var folder = Directory.CreateTempSubdirectory();
        try
        {
            var path = Path.Combine(folder.FullName, "viewer", "settings.json");
            var settings = DesktopSettings.Load(path);
            var profile = settings.SaveServer("Local", "http://localhost:8080");
            settings.Select(profile);
            settings.Save(path);
            settings.Width = 1480;
            settings.Height = 920;
            settings.AlwaysOnTop = settings.Maximized = true;
            settings.Save(path);
            var saved = DesktopSettings.Load(path);
            Assert.Equal(profile, saved.Current);
            Assert.Equal(settings.Servers.ToArray(), saved.Servers.ToArray());
            Assert.True(saved.AlwaysOnTop);
            Assert.True(saved.Maximized);
            Assert.Equal(settings.Width, saved.Width);
            Assert.Equal(settings.Height, saved.Height);
            Assert.Empty(folder.GetFiles("*.tmp", SearchOption.AllDirectories));

            File.WriteAllText(path, """
                {"Width":-1, "Height":123456, "Current":"https://other.example", "Servers":[
                    null, {}, {"Name":"Broken","Origin":"https://user:example@other.example"},
                    {"Name":"Valid","Origin":"https://mesh.example"},
                    {"Name":"Duplicate","Origin":"https://mesh.example"}]}
                """);
            var repaired = DesktopSettings.Load(path);
            Assert.Equal("Valid", Assert.Single(repaired.Servers.Skip(1)).Name);
            Assert.Same(DesktopSettings.Canada, repaired.Current);
            Assert.Equal(1280d, repaired.Width);
            Assert.Equal(800d, repaired.Height);
            File.WriteAllText(path, "{");
            Assert.Same(DesktopSettings.Canada, DesktopSettings.Load(path).Current);
            File.WriteAllText(path, new string(' ', 128 * 1024) + """{"Maximized":true}""");
            Assert.False(DesktopSettings.Load(path).Maximized);
        }
        finally
        {
            folder.Delete(recursive: true);
        }
    }

    [Fact]
    public void LimitsServerCountAndLabelLengthWithoutLockingOutEdits()
    {
        var settings = new DesktopSettings();
        foreach (var name in new[] { " ", "Multi\nline", new string('a', 49) })
            Assert.Throws<ArgumentException>(() => settings.SaveServer(name, "https://mesh.example"));
        for (int i = 0; i < 64; i++)
            settings.SaveServer($"Server {i}", $"https://mesh{i}.example");
        Assert.Throws<ArgumentException>(() => settings.SaveServer("Overflow", "https://more.example"));
        var edited = settings.SaveServer("Other", "https://other.example", settings.Servers[1]);
        Assert.Same(edited, settings.Servers[1]);
    }
}
