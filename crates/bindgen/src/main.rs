//! Regenerates the committed Windows bindings: `cargo run -p chisel-bindgen`.

const TAP: &[&str] = &[
    // XAML diagnostics
    "Windows.Win32.IVisualTreeService",
    "Windows.Win32.IVisualTreeService2",
    "Windows.Win32.IVisualTreeService3",
    "Windows.Win32.IVisualTreeServiceCallback2",
    "Windows.Win32.IXamlDiagnostics",
    "IObjectWithSite",
    "IClassFactory",
    // XAML and composition
    "Windows.UI.Xaml.DependencyObject",
    "Windows.UI.Xaml.IDependencyObject2",
    "Windows.UI.Xaml.UIElement",
    "Windows.UI.Xaml.Controls.TextBlock",
    "Windows.UI.Xaml.Controls.Border",
    "Windows.UI.Xaml.Controls.Grid",
    "Windows.UI.Xaml.Controls.Panel",
    "Windows.UI.Xaml.Controls.RowDefinition",
    "Windows.UI.Xaml.Controls.RowDefinitionCollection",
    "Windows.UI.Xaml.GridLength",
    "Windows.UI.Xaml.GridUnitType",
    "Windows.UI.Xaml.Controls.UIElementCollection",
    "Windows.UI.Xaml.VisualStateManager",
    "Windows.UI.Xaml.VisualStateGroup",
    "Windows.UI.Xaml.VisualState",
    "Windows.UI.Xaml.VisualStateChangedEventHandler",
    "Windows.UI.Xaml.VisualStateChangedEventArgs",
    "Windows.UI.Xaml.Media.CompositeTransform",
    "Windows.UI.Xaml.BrushTransition",
    "Windows.UI.Xaml.Media.SolidColorBrush",
    "Windows.UI.Xaml.Input.PointerRoutedEventArgs",
    "Windows.UI.Input.PointerPoint",
    "Windows.UI.Xaml.Media.Brush",
    "Windows.UI.Xaml.Media.FontFamily",
    "Windows.UI.Xaml.Controls.ContentPresenter",
    "Windows.UI.Xaml.Controls.FontIcon",
    "Windows.UI.Xaml.Shapes.Shape",
    "Windows.UI.Xaml.Shapes.Rectangle",
    "Windows.UI.Xaml.Controls.StackPanel",
    "Windows.UI.Xaml.Controls.IStackPanel4",
    "Windows.UI.Xaml.Controls.Orientation",
    "Windows.UI.Xaml.Controls.IControl",
    "Windows.UI.Xaml.Controls.IItemsControl",
    "Windows.UI.Xaml.Controls.ItemCollection",
    "Windows.UI.Xaml.Media.Animation.Storyboard",
    "Windows.UI.Xaml.Media.Animation.Timeline",
    "Windows.UI.Xaml.Media.Animation.TimelineCollection",
    "Windows.UI.Xaml.Media.Animation.FillBehavior",
    "Windows.UI.Xaml.Media.Animation.DoubleAnimation",
    "Windows.UI.Xaml.Media.Animation.DoubleAnimationUsingKeyFrames",
    "Windows.UI.Xaml.Media.Animation.DoubleKeyFrameCollection",
    "Windows.UI.Xaml.Media.Animation.DoubleKeyFrame",
    "Windows.UI.Xaml.Media.Animation.LinearDoubleKeyFrame",
    "Windows.UI.Xaml.Media.Animation.KeyTime",
    "Windows.UI.Xaml.Media.Animation.EasingFunctionBase",
    "Windows.UI.Xaml.Media.Animation.CubicEase",
    "Windows.UI.Xaml.Media.Animation.EasingMode",
    "Windows.UI.Xaml.Duration",
    "Windows.UI.Xaml.DurationType",
    "Windows.UI.Xaml.FrameworkElement",
    "Windows.UI.Xaml.XamlRoot",
    "Windows.UI.Xaml.Automation.AutomationProperties",
    "Windows.UI.Xaml.Media.GeneralTransform",
    "Windows.UI.Xaml.Media.XamlCompositionBrushBase",
    "Windows.UI.Xaml.Media.IXamlCompositionBrushBaseFactory",
    "Windows.UI.Xaml.Media.IXamlCompositionBrushBaseOverrides",
    "Windows.UI.Xaml.Media.VisualTreeHelper",
    "Windows.UI.Composition.Compositor",
    "Windows.UI.Composition.CompositionEffectFactory",
    "Windows.UI.Composition.CompositionEffectBrush",
    "Windows.UI.Composition.CompositionEffectSourceParameter",
    "Windows.UI.Composition.CompositionBackdropBrush",
    "Windows.UI.Composition.CompositionSurfaceBrush",
    "Windows.UI.Xaml.Media.LoadedImageSurface",
    "Windows.UI.Xaml.Media.Imaging.SvgImageSource",
    "Windows.UI.Xaml.Media.Imaging.BitmapImage",
    "Windows.UI.Xaml.Controls.Image",
    "Windows.UI.Composition.CompositionLinearGradientBrush",
    "Windows.UI.Composition.CompositionColorGradientStopCollection",
    "Windows.UI.Xaml.Hosting.ElementCompositionPreview",
    "Windows.UI.Composition.Visual",
    "Windows.UI.Composition.CompositionObject",
    "Windows.UI.Composition.CompositionGradientBrush",
    "Windows.UI.Composition.ICompositor2",
    "Windows.UI.Composition.ICompositor4",
    "Windows.Foundation.IClosable",
    "Windows.UI.Xaml.Media.IXamlCompositionBrushBaseProtected",
    "Windows.Foundation.IPropertyValue",
    "Windows.Foundation.Uri",
    "Windows.Graphics.Effects.IGraphicsEffect",
    "Windows.Graphics.Effects.IGraphicsEffectSource",
    "Windows.Foundation.PropertyValue",
    "Windows.Storage.Streams.InMemoryRandomAccessStream",
    "Windows.Storage.Streams.DataWriter",
    // Icons that grow under the pointer, the bin and the second arrow
    "Windows.UI.Composition.CompositionPropertySet",
    "Windows.UI.Composition.CompositionAnimation",
    "Windows.UI.Composition.ExpressionAnimation",
    "Windows.UI.Composition.KeyFrameAnimation",
    "Windows.UI.Composition.ScalarKeyFrameAnimation",
    "Windows.UI.Xaml.Automation.Peers.AutomationPeer",
    "Windows.UI.Xaml.Automation.Peers.FrameworkElementAutomationPeer",
    "Windows.UI.Xaml.Automation.Provider.IInvokeProvider",
    "Windows.UI.Xaml.Controls.ToolTipService",
    "Windows.UI.Xaml.Controls.Primitives.LayoutInformation",
    "Windows.UI.Xaml.ElementTheme",
    "Windows.UI.Xaml.IFrameworkElement6",
    "Windows.UI.Xaml.Input.TappedRoutedEventArgs",
    "Windows.UI.Xaml.Input.RightTappedRoutedEventArgs",
    // Threads and windows
    "AllowSetForegroundWindow", "GetAncestor", "GetClassNameW", "MonitorFromWindow", "GetMonitorInfoW", "CallWindowProcW", "GetWindowLongPtrW", "GWLP_WNDPROC", "WINDOWPOS", "SystemParametersInfoW",
    "CoInitializeEx", "CoTaskMemFree", "SysFreeString",
    "GetModuleHandleExW", "GetModuleFileNameW", "GetCurrentThreadId", "GetCurrentProcessId",
    "RegisterClassExW", "CreateWindowExW", "DefWindowProcW", "DestroyWindow", "PostMessageW", "SendMessageTimeoutW",
    "ShowWindow", "SetWindowPos", "SetLayeredWindowAttributes", "GetWindowRect", "GetClientRect", "ClientToScreen",
    "FindWindowW", "FindWindowExW", "GetWindowThreadProcessId", "IsWindow", "IsWindowVisible",
    "GetAsyncKeyState", "SetWindowLongPtrW", "GWL_EXSTYLE",
    "LoadCursorW", "RegisterWindowMessageW", "SetForegroundWindow", "SetFocus", "SetTimer", "KillTimer", "GetDpiForWindow",
    "CreateSolidBrush", "OutputDebugStringW", "GetStockObject",
    // Constants
    "S_OK", "E_POINTER", "E_NOTIMPL", "E_FAIL", "E_BOUNDS", "E_INVALIDARG", "CLASS_E_CLASSNOTAVAILABLE", "CLASS_E_NOAGGREGATION",
];

const CORE: &[&str] = &[
    "CreateNamedPipeW", "ConnectNamedPipe", "CreateFileW", "ReadFile", "WriteFile", "CloseHandle",
    "CreateEventW", "GetOverlappedResult", "GetLastError",
    // Monitors
    "EnumDisplayMonitors", "GetMonitorInfoW", "MONITORINFOEXW", "EnumDisplayDevicesW",
    "ERROR_PIPE_CONNECTED", "ERROR_IO_PENDING", "ERROR_PIPE_BUSY",
];

const HOST: &[&str] = &[
    "LoadLibraryExW", "GetProcAddress", "SetProcessDpiAwarenessContext", "FindWindowExW", "GetWindowThreadProcessId", "OpenProcess", "QueryFullProcessImageNameW",
    "WaitForSingleObject", "CloseHandle", "CoInitializeEx", "ShellExecuteW", "CreateEventW", "SetEvent",
    "AttachConsole", "FreeConsole", "MessageBoxW", "RegSetKeyValueW", "RegGetValueW", "RegDeleteKeyValueW",
    "Shell_NotifyIconW", "NIM_ADD", "NIM_MODIFY", "NIM_DELETE", "NIF_MESSAGE", "NIF_ICON", "NIF_TIP", "NIF_INFO",
    "GetModuleHandleW", "RegisterClassW", "RegisterWindowMessageW", "CreateWindowExW", "DefWindowProcW", "PostMessageW",
    "GetMessageW", "DispatchMessageW", "LoadIconW", "GetCursorPos", "SetForegroundWindow",
    "CreatePopupMenu", "AppendMenuW", "TrackPopupMenu", "DestroyMenu", "MF_STRING", "MF_CHECKED", "MF_SEPARATOR",
    "TPM_RETURNCMD", "TPM_RIGHTBUTTON", "TPM_BOTTOMALIGN",
    // The search window runs in a container of its own, with other names for its pipes
    "OpenProcessToken", "GetTokenInformation", "TokenAppContainerSid", "TOKEN_APPCONTAINER_INFORMATION", "ConvertSidToStringSidW", "ProcessIdToSessionId", "LocalFree",
    // Icons of apps, for the preview of the Start menu
    "SHCreateItemFromParsingName", "IShellItem", "IEnumShellItems", "IShellItemImageFactory", "BHID_EnumItems", "SIGDN_NORMALDISPLAY",
    "SIGDN_PARENTRELATIVEPARSING", "SIIGBF_ICONONLY", "GetDIBits", "GetObjectW", "BITMAP", "CreateCompatibleDC", "DeleteDC", "DeleteObject", "CoTaskMemFree",
    // The genie effect
    "SetWinEventHook", "UnhookWinEvent", "EnumWindows", "GetWindowPlacement", "SystemParametersInfoW", "MonitorFromRect", "GetMonitorInfoW", "GetSystemMetrics",
    "SM_XVIRTUALSCREEN", "SM_YVIRTUALSCREEN", "SM_CXVIRTUALSCREEN", "SM_CYVIRTUALSCREEN", "GetWindowLongPtrW", "GWL_STYLE", "IsWindow", "IsWindowVisible", "IsIconic",
    "SetTimer", "KillTimer", "GetTickCount", "GetCurrentThreadId", "PostThreadMessageW", "ShowWindow", "SW_HIDE", "SetWindowPos", "HWND_TOPMOST", "SWP_NOACTIVATE", "SWP_SHOWWINDOW", "DestroyWindow",
    "WS_POPUP", "WS_EX_NOREDIRECTIONBITMAP", "WS_EX_LAYERED", "WS_EX_TRANSPARENT", "WS_EX_TOOLWINDOW", "WS_EX_NOACTIVATE", "WS_EX_TOPMOST",
    "DwmSetWindowAttribute", "DwmGetWindowAttribute", "DWMWA_TRANSITIONS_FORCEDISABLED", "DWMWA_EXTENDED_FRAME_BOUNDS", "DwmFlush",
    "DwmUnregisterThumbnail", "HTHUMBNAIL", "DWM_THUMBNAIL_PROPERTIES",
    "DCompositionCreateDevice2", "IDCompositionDevice2", "IDCompositionDesktopDevice", "IDCompositionVisual", "IDCompositionTarget", "IDCompositionVisual2", "IDCompositionMatrixTransform3D", "DCOMPOSITION_BORDER_MODE_HARD",
    "DWM_TNP_RECTDESTINATION", "DWM_TNP_RECTSOURCE", "DWM_TNP_OPACITY", "DWM_TNP_VISIBLE",
    // Opening windows with it, and the programs that are left alone
    "CoCreateInstance", "GetForegroundWindow", "GetWindow", "GW_OWNER", "GetWindowTextW", "GetClassNameW", "DWMWA_CLOAKED", "RegOpenKeyExW", "RegEnumKeyExW", "RegCloseKey",
    "GetFileVersionInfoSizeW", "GetFileVersionInfoW", "VerQueryValueW", "FindWindowW", "SW_RESTORE", "MonitorFromWindow",
    // The window of the editor
    "LoadCursorW", "CreateSolidBrush", "TranslateMessage", "PostQuitMessage", "GetClientRect", "GetDpiForSystem", "GetSystemMetricsForDpi", "SM_CYSIZEFRAME", "SM_CXPADDEDBORDER",
    "MINMAXINFO", "WS_OVERLAPPEDWINDOW", "SW_MAXIMIZE", "SW_MINIMIZE", "SW_SHOWNORMAL", "SWP_FRAMECHANGED", "SWP_NOMOVE", "SWP_NOSIZE", "SWP_NOZORDER", "DWMWA_USE_IMMERSIVE_DARK_MODE",
    // Windows that fill the screen and back
    "IsZoomed", "GetGUIThreadInfo", "GUITHREADINFO", "IDCompositionRectangleClip", "GetDpiForWindow",
    "IDCompositionEffectGroup", "GetDC", "ReleaseDC", "BitBlt", "SRCCOPY", "CreateCompatibleBitmap", "SelectObject", "UpdateLayeredWindow", "ULW_OPAQUE", "DWMWA_CLOAK", "SW_SHOWNOACTIVATE",
    // The bin
    "PrivateExtractIconsW", "GetIconInfo", "ICONINFO", "DestroyIcon",
    "SHChangeNotifyRegister", "SHChangeNotifyEntry", "GetWindowRect", "SHChangeNotifyDeregister", "SHParseDisplayName", "SHEmptyRecycleBinW", "SHQueryRecycleBinW", "SHQUERYRBINFO", "MF_GRAYED",
    // Updates
    "WinHttpOpen", "WinHttpConnect", "WinHttpOpenRequest", "WinHttpSendRequest", "WinHttpReceiveResponse", "WinHttpQueryHeaders",
    "WinHttpReadData", "WinHttpCloseHandle", "WinHttpSetTimeouts", "WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY", "WINHTTP_FLAG_SECURE",
    "WINHTTP_QUERY_STATUS_CODE", "WINHTTP_QUERY_FLAG_NUMBER", "BCryptHash", "BCRYPT_SHA256_ALG_HANDLE",
];

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_owned();
    let out = |c: &str| root.join(c).join("src/bindings.rs").to_string_lossy().into_owned();
    windows_bindgen::builder()
        .filters(TAP)
        .implements([
            "Windows.Win32.IObjectWithSite",
            "Windows.Win32.IClassFactory",
            "Windows.Win32.IVisualTreeServiceCallback2",
            "Windows.UI.Xaml.Media.IXamlCompositionBrushBaseOverrides",
            "Windows.Graphics.Effects.IGraphicsEffect",
            "Windows.Graphics.Effects.IGraphicsEffectSource",
        ])
        .compose("Windows.UI.Xaml.Media.XamlCompositionBrushBase")
        .output(&out("tap"))
        .write();
    windows_bindgen::builder().filters(CORE).output(&out("core")).write();
    windows_bindgen::builder().filters(HOST).output(&out("host")).write();
}
