// Vendored from xattr 0.2.3 (crates.io), unchanged except for this file:
// `libc::ENOATTR` is not defined by current libc on Linux (it was only an
// alias of `ENODATA` there), so spell the errno per target instead of
// depending on a libc version that still shipped the alias.
// Patch applied by the FMeow GPUI port; upstream: https://github.com/Stebalien/xattr

macro_rules! platforms {
    ($($($platform:expr);* => $module:ident),*) => {
        $(
            #[cfg(any($(target_os = $platform),*))]
            #[cfg_attr(not(any($(target_os = $platform),*)), allow(dead_code))]
            mod $module;

            #[cfg(any($(target_os = $platform),*))]
            pub use self::$module::*;

            #[cfg(any($(target_os = $platform),*))]
            pub const ENOATTR: ::libc::c_int = enoattr();
        )*

        #[cfg(all(feature = "unsupported", not(any($($(target_os = $platform),*),*))))]
        #[cfg_attr(any($($(target_os = $platform),*),*), allow(dead_code))]
        mod unsupported;

        #[cfg(all(feature = "unsupported", not(any($($(target_os = $platform),*),*))))]
        pub use self::unsupported::*;
        #[cfg(all(feature = "unsupported", not(any($($(target_os = $platform),*),*))))]
        pub const ENOATTR: ::libc::c_int = 0;


        /// A constant indicating whether or not the target platform is supported.
        ///
        /// To make programmer's lives easier, this library builds on all platforms.
        /// However, all function calls on unsupported platforms will return
        /// `io::Error`s.
        ///
        /// Note: If you would like compilation to simply fail on unsupported platforms,
        /// turn of the `unsupported` feature.
        pub const SUPPORTED_PLATFORM: bool = cfg!(any($($(target_os = $platform),*),*));
    }
}

platforms! {
    "android"; "linux"; "macos" => linux_macos,
    "freebsd"; "netbsd" => bsd
}

/// The platform's "attribute does not exist" errno. Linux and Android spell
/// it `ENODATA`; macOS and the BSDs keep the historical `ENOATTR` name in
/// libc; elsewhere the value is never consulted (upstream returns 0 too).
#[allow(dead_code)]
const fn enoattr() -> ::libc::c_int {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        ::libc::ENODATA
    }
    #[cfg(any(target_os = "macos", target_os = "freebsd", target_os = "netbsd"))]
    {
        ::libc::ENOATTR
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "freebsd",
        target_os = "netbsd"
    )))]
    {
        0
    }
}
