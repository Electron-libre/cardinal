//! The cache directory of the user, the one rule both binaries read it by (STU-18, BIN-2, UPN-10, SUZ-3), and the
//! cache directory of `cardinal-ui`, which `cardinal tool status-line` writes the usage limits into (STL-3).

use std::ffi::OsString;
use std::path::PathBuf;

/// The cache directory of the user: the value of `XDG_CACHE_HOME` when it is an absolute path, else `$HOME/.cache`
/// (an empty or relative value is ignored, as the XDG base directory specification asks); `None` without either.
#[must_use]
pub fn base() -> Option<PathBuf> {
    base_of(std::env::var_os("XDG_CACHE_HOME"), std::env::var_os("HOME"))
}

/// [`base`] for the values `xdg` of `XDG_CACHE_HOME` and `home` of `HOME`.
fn base_of(xdg: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    xdg.map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home.map(|h| PathBuf::from(h).join(".cache")))
}

/// `<cache>/cardinal-ui`, `<cache>` the cache directory of [`base`] (STU-18); `None` without one.
#[must_use]
pub fn ui_dir() -> Option<PathBuf> {
    Some(base()?.join("cardinal-ui"))
}

/// The usage file of the limits of the Claude plan, one for every project (STL-3).
#[must_use]
pub fn usage_file() -> Option<PathBuf> {
    ui_dir().map(|d| d.join("usage.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: STU-18 (internal: the rule both binaries share, proven by their own tests through the binary too)
    #[test]
    fn the_cache_is_an_absolute_xdg_cache_home_else_that_of_home() {
        let some = |s: &str| Some(OsString::from(s));
        assert_eq!(base_of(some("/x"), some("/h")), Some(PathBuf::from("/x")));
        for ignored in ["", "x", "./x"] {
            assert_eq!(
                base_of(some(ignored), some("/h")),
                Some(PathBuf::from("/h/.cache")),
                "{ignored:?}"
            );
        }
        assert_eq!(base_of(None, some("/h")), Some(PathBuf::from("/h/.cache")));
        assert_eq!(base_of(some("x"), None), None);
        assert_eq!(base_of(None, None), None);
    }
}
