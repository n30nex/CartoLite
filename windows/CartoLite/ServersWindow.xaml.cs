using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace CartoLite.Windows;

public partial class ServersWindow : Window
{
    private readonly DesktopSettings settings;
    private ServerProfile? editing;

    public ServersWindow(DesktopSettings settings)
    {
        this.settings = settings;
        InitializeComponent();
        SourceInitialized += (_, _) => App.DarkCaption(this);
        Saved.ItemsSource = settings.Servers;
        Saved.SelectedItem = settings.Current;
        Loaded += (_, _) => FocusSelection();
    }

    private void FocusSelection()
    {
        Saved.ScrollIntoView(Saved.SelectedItem);
        Saved.UpdateLayout();
        (Saved.ItemContainerGenerator.ContainerFromItem(Saved.SelectedItem) as ListBoxItem)?.Focus();
    }

    private void Selected(object sender, SelectionChangedEventArgs e) =>
        EditButton.IsEnabled = RemoveButton.IsEnabled = Saved.SelectedIndex > 0;

    private void OpenSelected(object sender, RoutedEventArgs e)
    {
        if (sender == Saved && ItemsControl.ContainerFromElement(Saved, e.OriginalSource as DependencyObject) is null) return;
        if (Saved.SelectedItem is not ServerProfile server) return;
        settings.Select(server);
        DialogResult = true;
    }

    private void Add(object sender, RoutedEventArgs e) => ShowEditor(null);
    private void Edit(object sender, RoutedEventArgs e) => ShowEditor(Saved.SelectedItem as ServerProfile);

    private void ShowEditor(ServerProfile? profile)
    {
        editing = profile;
        Heading.Text = profile == null ? "Add a Worldwide server" : "Edit server";
        ServerName.Text = profile?.Name ?? "";
        Address.Text = profile?.Origin ?? "";
        Validation.Text = "";
        Picker.Visibility = Visibility.Collapsed;
        Editor.Visibility = Visibility.Visible;
        ServerName.Focus();
    }

    private void CancelEdit(object sender, RoutedEventArgs e)
    {
        Editor.Visibility = Visibility.Collapsed;
        Picker.Visibility = Visibility.Visible;
        FocusSelection();
    }

    protected override void OnPreviewKeyDown(KeyEventArgs e)
    {
        if (e.Key == Key.Escape && Editor.IsVisible)
        {
            e.Handled = true;
            CancelEdit(this, e);
        }
        base.OnPreviewKeyDown(e);
    }

    private void Save(object sender, RoutedEventArgs e)
    {
        try
        {
            var server = settings.SaveServer(ServerName.Text, Address.Text, editing);
            settings.Select(server);
            DialogResult = true;
        }
        catch (ArgumentException error)
        {
            Validation.Text = error.Message;
        }
    }

    private void Remove(object sender, RoutedEventArgs e)
    {
        if (Saved.SelectedItem is not ServerProfile server || server == DesktopSettings.Canada) return;
        if (MessageBox.Show(this, $"Remove {server.Name} from saved servers? Its web preferences will stay on this device.",
                "Remove server", MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.No) != MessageBoxResult.Yes) return;
        settings.Remove(server);
        Saved.Items.Refresh();
        Saved.SelectedItem = settings.Current;
        FocusSelection();
    }
}
