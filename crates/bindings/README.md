# webview2-com-sys
This crate implements unsafe Rust bindings for the [WebView2](https://aka.ms/webview2) COM APIs using the [Windows](https://github.com/microsoft/windows-rs) crate.

## License
The bindings are licensed under the MIT license. The WebView2 loader libraries in the `arm64`, `x64` and `x86` folders come from the [Microsoft.Web.WebView2](https://www.nuget.org/packages/Microsoft.Web.WebView2) NuGet package and are licensed by Microsoft under [LICENSE-WebView2-SDK.txt](./LICENSE-WebView2-SDK.txt). On `*-pc-windows-msvc` targets the static loader is linked into your executable, so include that license with your application's third-party notices.

## Getting Started
This crate has a friendlier wrapper in [webview2-com](https://crates.io/crates/webview2-com).
