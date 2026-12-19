using System.Diagnostics;
using System.IO;
using System.Security.Cryptography;
using System.Text;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using System.Windows.Media.Imaging;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;

namespace CartoLite.Windows;

public partial class MainWindow : Window
{
    private static readonly string Data = File.Exists(Path.Combine(AppContext.BaseDirectory, "portable.flag"))
        ? Path.Combine(AppContext.BaseDirectory, "Data")
        : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "CartoLite");
    private static readonly string FileName = Path.Combine(Data, "settings.json");
    private readonly DesktopSettings settings = DesktopSettings.Load(FileName);
    private readonly DispatcherTimer deadline = new() { Interval = TimeSpan.FromSeconds(40) };
    private WebView2? surface;
    private WindowState? beforeFocus;
    private ulong navigation;
    private bool ready;
    private bool closing;
    private bool warned;

    public MainWindow()
    {
        InitializeComponent();
        Icon = BitmapFrame.Create(new Uri("pack://application:,,,/CartoLite.ico"));
        Width = Math.Min(settings.Width, SystemParameters.WorkArea.Width);
        Height = Math.Min(settings.Height, SystemParameters.WorkArea.Height);
        if (settings.Maximized) WindowState = WindowState.Maximized;
        Topmost = settings.AlwaysOnTop;
        UpdatePin();
        SourceInitialized += (_, _) => App.DarkCaption(this);
        Loaded += (_, _) => Connect();
        deadline.Tick += (_, _) => Fail("Connection timed out", "Check the server address and network, or choose another server.");
        Closed += (_, _) =>
        {
            closing = true;
            Disconnect();
            Persist();
        };
    }

    private void Persist()
    {
        if (beforeFocus == null && RestoreBounds.Width > 0 && RestoreBounds.Height > 0)
        {
            settings.Width = RestoreBounds.Width;
            settings.Height = RestoreBounds.Height;
        }
        var state = beforeFocus ?? WindowState;
        if (state != WindowState.Minimized) settings.Maximized = state == WindowState.Maximized;
        settings.AlwaysOnTop = Topmost;
        try { settings.Save(FileName); }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            if (warned) return;
            warned = true;
            MessageBox.Show("CartoLite could not save your changes. Check that the data folder is writable.\n\n" + Data,
                "Settings unavailable", MessageBoxButton.OK, MessageBoxImage.Warning);
        }
    }

    private void Choose(object sender, RoutedEventArgs e)
    {
        var previous = settings.Current;
        var dialog = new ServersWindow(settings) { Owner = this };
        bool open = dialog.ShowDialog() == true;
        if (closing) return;
        Persist();
        if (settings.Current != previous || (open && !ready)) Connect();
    }

    private void Disconnect()
    {
        deadline.Stop();
        ready = Back.IsEnabled = false;
        var old = surface;
        surface = null;
        Surface.Children.Clear();
        old?.Dispose();
    }

    private void Loading()
    {
        ready = false;
        Title = "Connecting · CartoLite";
        Headline.Text = "Opening " + settings.Current.Name;
        Detail.Text = settings.Current.Origin;
        Recovery.Visibility = Visibility.Collapsed;
        Progress.Visibility = Notice.Visibility = Visibility.Visible;
        deadline.Stop();
        deadline.Start();
    }

    private void Fail(string title, string hint, bool runtime = false)
    {
        Disconnect();
        Title = title + " · CartoLite";
        Headline.Text = title;
        Detail.Text = hint;
        Progress.Visibility = Visibility.Collapsed;
        Runtime.Visibility = runtime ? Visibility.Visible : Visibility.Collapsed;
        Recovery.Visibility = Notice.Visibility = Visibility.Visible;
    }

    private async void Connect()
    {
        if (closing) return;
        Disconnect();
        var server = settings.Current;
        Profile.Text = server.Name;
        Origin.Text = server.Origin;
        Servers.ToolTip = server.Origin + "\nChoose or add a server (Ctrl+L)";
        Loading();
        var view = new WebView2 { DefaultBackgroundColor = System.Drawing.Color.FromArgb(9, 20, 31) };
        surface = view;
        // Keep the HWND attached while initializing. Hide it until navigation completes.
        Surface.Children.Add(view);
        view.Visibility = Visibility.Hidden;
        try
        {
            string id = Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(server.Origin)))[..24];
            string folder = Path.Combine(Data, "WebView2", id);
            Directory.CreateDirectory(folder);
            var environment = await CoreWebView2Environment.CreateAsync(userDataFolder: folder);
            if (surface != view) return;
            await view.EnsureCoreWebView2Async(environment);
            if (surface != view) return;
            Configure(view, server);
            view.CoreWebView2.Navigate(server.Origin + "/");
        }
        catch (WebView2RuntimeNotFoundException)
        {
            if (surface == view) Fail("WebView2 is required", "Install the Microsoft Edge WebView2 Evergreen Runtime, then retry.", true);
        }
        catch (Exception)
        {
            if (surface == view) Fail("Couldn’t start the viewer", "Check the WebView2 installation and write access to the data folder. You can also open this server in your browser.", true);
        }
    }

    private void Configure(WebView2 view, ServerProfile server)
    {
        var web = view.CoreWebView2;
        var options = web.Settings;
        options.AreHostObjectsAllowed = false;
        options.IsWebMessageEnabled = false;
        options.AreDevToolsEnabled = false;
        options.IsPasswordAutosaveEnabled = false;
        options.IsGeneralAutofillEnabled = false;
        options.IsStatusBarEnabled = false;
        options.AreDefaultContextMenusEnabled = false;
        options.AreDefaultScriptDialogsEnabled = false;
        web.PermissionRequested += (_, e) => e.State = CoreWebView2PermissionState.Deny;
        web.LaunchingExternalUriScheme += (_, e) => e.Cancel = true;
        web.DownloadStarting += (_, e) => { e.Cancel = true; e.Handled = true; };
        web.NewWindowRequested += (_, e) =>
        {
            e.Handled = true;
            if (e.IsUserInitiated) ConfirmLink(view, e.Uri);
        };
        web.NavigationStarting += (_, e) =>
        {
            if (surface != view || !DesktopSettings.AllowsNavigation(server, e.Uri))
            {
                e.Cancel = true;
                if (surface == view && e.IsUserInitiated && !e.IsRedirected) ConfirmLink(view, e.Uri);
                if (surface == view && !ready)
                    DispatchFor(view, () => Fail("Server redirected", "Add the final CartoLite server address directly to open it here."));
                return;
            }
            navigation = e.NavigationId;
            Loading();
            view.Visibility = Visibility.Hidden;
        };
        web.NavigationCompleted += (_, e) =>
        {
            if (view != surface || navigation != e.NavigationId) return;
            var completed = e.NavigationId;
            deadline.Stop();
            if (!e.IsSuccess || e.HttpStatusCode >= 400)
            {
                string reason = e.HttpStatusCode >= 400 ? $"HTTP {e.HttpStatusCode}. " : "";
                DispatchFor(view, () =>
                {
                    if (completed == navigation)
                        Fail("Can’t reach " + server.Name, reason + "Check your connection and server address, then retry.");
                });
                return;
            }
            ready = true;
            Title = server.Name + " · CartoLite";
            Notice.Visibility = Visibility.Collapsed;
            view.Visibility = Visibility.Visible;
            Back.IsEnabled = web.CanGoBack;
            if (IsActive) view.Focus();
        };
        web.HistoryChanged += (_, _) => { if (surface == view) Back.IsEnabled = web.CanGoBack; };
        web.ProcessFailed += (_, e) =>
        {
            if (e.ProcessFailedKind is CoreWebView2ProcessFailedKind.BrowserProcessExited or CoreWebView2ProcessFailedKind.RenderProcessExited)
                DispatchFor(view, () => Fail("The viewer stopped", "Retry to reopen this server with your saved settings."));
        };
    }

    // WebView2 must return from callbacks before destroying a control or showing a modal dialog.
    private void DispatchFor(WebView2 view, Action action) =>
        Dispatcher.InvokeAsync(() => { if (view == surface) action(); });

    private void ConfirmLink(WebView2 view, string url)
    {
        if (!Uri.TryCreate(url, UriKind.Absolute, out var uri) || uri.Scheme != "https" || uri.UserInfo.Length != 0) return;
        DispatchFor(view, () =>
        {
            if (MessageBox.Show(this, $"Open {uri.IdnHost} in your default browser?", "External link",
                    MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.No) == MessageBoxResult.Yes)
                Launch(uri.AbsoluteUri);
        });
    }

    private void Launch(string url)
    {
        try { Process.Start(new ProcessStartInfo(url) { UseShellExecute = true }); }
        catch (Exception) { MessageBox.Show(this, "Check your default web browser settings.", "Couldn’t open browser"); }
    }

    private void DownloadRuntime(object sender, RoutedEventArgs e) =>
        Launch("https://developer.microsoft.com/microsoft-edge/webview2/#download-section");

    private void Browser(object sender, RoutedEventArgs e)
    {
        string? url = ready ? surface?.Source?.AbsoluteUri : null;
        Launch(url != null && DesktopSettings.AllowsNavigation(settings.Current, url) ? url : settings.Current.Origin);
    }

    private void GoBack(object sender, RoutedEventArgs e)
    {
        if (surface?.CoreWebView2?.CanGoBack == true) surface.CoreWebView2.GoBack();
    }

    private void Reload(object sender, RoutedEventArgs e)
    {
        if (ready && surface != null) surface.Reload();
        else Connect();
    }

    private void TogglePin(object sender, RoutedEventArgs e)
    {
        Topmost = !Topmost;
        UpdatePin();
    }

    private void UpdatePin()
    {
        Pin.Content = Topmost ? "\uE77A" : "\uE718";
        Pin.Foreground = (Brush)FindResource(Topmost ? "Mint" : "Paper");
        Pin.ToolTip = Topmost ? "Stop keeping on top" : "Keep on top";
        AutomationProperties.SetName(Pin, (string)Pin.ToolTip);
    }

    private void ToggleFull(object sender, RoutedEventArgs e)
    {
        if (beforeFocus == null)
        {
            Persist();
            beforeFocus = WindowState;
            WindowState = WindowState.Normal;
            WindowStyle = WindowStyle.None;
            ResizeMode = ResizeMode.NoResize;
            WindowState = WindowState.Maximized;
            Toolbar.Visibility = Visibility.Collapsed;
            ExitFocus.Visibility = Visibility.Visible;
        }
        else
        {
            WindowState = WindowState.Normal;
            ResizeMode = ResizeMode.CanResize;
            WindowStyle = WindowStyle.SingleBorderWindow;
            WindowState = beforeFocus.Value;
            beforeFocus = null;
            Toolbar.Visibility = Visibility.Visible;
            ExitFocus.Visibility = Visibility.Collapsed;
        }
    }

    private void Shortcut(object sender, KeyEventArgs e)
    {
        var key = e.Key == Key.System ? e.SystemKey : e.Key;
        RoutedEventHandler? action = (Keyboard.Modifiers, key) switch
        {
            (ModifierKeys.Control, Key.L) => Choose,
            (ModifierKeys.Control, Key.R) or (ModifierKeys.None, Key.F5) => Reload,
            (ModifierKeys.Alt, Key.Left) => GoBack,
            (ModifierKeys.None, Key.F11) => ToggleFull,
            (ModifierKeys.None, Key.Escape) when beforeFocus != null => ToggleFull,
            _ => null
        };
        if (action == null) return;
        e.Handled = true;
        if (!e.IsRepeat) Dispatcher.InvokeAsync(() => { if (IsEnabled && !closing) action(this, e); });
    }
}
