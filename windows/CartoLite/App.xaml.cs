using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;

namespace CartoLite.Windows;

public partial class App : Application
{
    [DllImport("dwmapi.dll")]
    private static extern int DwmSetWindowAttribute(IntPtr window, int attribute, ref int value, int size);

    internal static void DarkCaption(Window window)
    {
        // Older Windows builds ignore unsupported caption attributes.
        int useDark = 1;
        DwmSetWindowAttribute(new WindowInteropHelper(window).Handle, 20, ref useDark, sizeof(int));
    }
}
