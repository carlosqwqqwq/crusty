//! Optional C++ frontend support crate for `crusty`.
//! Enable with `--features cxx` (included in default features).

/// Returns `true` if `file_name` has a C++ source or header extension.
pub fn is_cxx_filename(file_name: &str) -> bool {
    file_name.ends_with(".cpp")
        || file_name.ends_with(".cc")
        || file_name.ends_with(".cxx")
        || file_name.ends_with(".C")
        || file_name.ends_with(".hpp")
        || file_name.ends_with(".hh")
        || file_name.ends_with(".hxx")
}

/// Returns `true` if `-x <lang>` selects a C++ language mode.
pub fn is_cxx_lang_flag(lang: &str) -> bool {
    matches!(lang, "c++" | "c++-header")
}

/// C++ standard mode and configuration for future/basic C++ support.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CxxMode {
    pub std_year: u32,
}

impl Default for CxxMode {
    fn default() -> Self {
        Self { std_year: 2017 }
    }
}

impl CxxMode {
    pub fn from_std_name(name: &str) -> Option<Self> {
        match name {
            "c++98" | "gnu++98" | "c++03" | "gnu++03" => Some(Self { std_year: 1997 }),
            "c++11" | "gnu++11" => Some(Self { std_year: 2011 }),
            "c++14" | "gnu++14" => Some(Self { std_year: 2014 }),
            "c++17" | "gnu++17" => Some(Self { std_year: 2017 }),
            "c++20" | "gnu++20" => Some(Self { std_year: 2020 }),
            "c++23" | "gnu++23" => Some(Self { std_year: 2023 }),
            _ => None,
        }
    }

    /// `__cplusplus` macro value for the selected C++ standard.
    pub fn cplusplus_macro(self) -> &'static str {
        match self.std_year {
            1997 => "199711L",
            2011 => "201103L",
            2014 => "201402L",
            2017 => "201703L",
            2020 => "202002L",
            2023 => "202302L",
            _ => "201703L",
        }
    }
}

/// Map standard C++ `<c*>` wrapper headers to their C standard library equivalents.
pub fn map_cxx_std_header(name: &str) -> Option<&'static str> {
    match name {
        "cassert" => Some("assert.h"),
        "cctype" => Some("ctype.h"),
        "cerrno" => Some("errno.h"),
        "cfloat" => Some("float.h"),
        "cinttypes" => Some("inttypes.h"),
        "climits" => Some("limits.h"),
        "clocale" => Some("locale.h"),
        "cmath" => Some("math.h"),
        "csetjmp" => Some("setjmp.h"),
        "csignal" => Some("signal.h"),
        "cstdarg" => Some("stdarg.h"),
        "cstdbool" => Some("stdbool.h"),
        "cstddef" => Some("stddef.h"),
        "cstdint" => Some("stdint.h"),
        "cstdio" => Some("stdio.h"),
        "cstdlib" => Some("stdlib.h"),
        "cstring" => Some("string.h"),
        "ctime" => Some("time.h"),
        "cwchar" => Some("wchar.h"),
        "cwctype" => Some("wctype.h"),
        "cuchar" => Some("uchar.h"),
        "ccomplex" => Some("complex.h"),
        "ctgmath" => Some("tgmath.h"),
        _ => None,
    }
}

/// Built-in self-contained C++ standard library headers for `crusty`'s C++ subset
/// (`namespace std`, `extern "C"`, references, `constexpr`, `new`/`delete`).
pub fn builtin_cxx_header(name: &str) -> Option<&'static str> {
    match name {
        "new" => Some(
            r#"#ifndef _CRUSTY_CXX_NEW
#define _CRUSTY_CXX_NEW
#include <cstddef>
namespace std {
struct nothrow_t {};
static const nothrow_t nothrow = {};
}
#endif
"#,
        ),
        "type_traits" => Some(
            r#"#ifndef _CRUSTY_CXX_TYPE_TRAITS
#define _CRUSTY_CXX_TYPE_TRAITS
namespace std {
struct true_type { static constexpr bool value = true; };
struct false_type { static constexpr bool value = false; };
typedef decltype(nullptr) nullptr_t;
}
#endif
"#,
        ),
        "utility" => Some(
            r#"#ifndef _CRUSTY_CXX_UTILITY
#define _CRUSTY_CXX_UTILITY
namespace std {
inline void swap(int &a, int &b) { int __t = a; a = b; b = __t; }
inline void swap_long(long &a, long &b) { long __t = a; a = b; b = __t; }
}
#endif
"#,
        ),
        "algorithm" => Some(
            r#"#ifndef _CRUSTY_CXX_ALGORITHM
#define _CRUSTY_CXX_ALGORITHM
#include <cstdlib>
namespace std {
inline long min(long a, long b) { return a < b ? a : b; }
inline long max(long a, long b) { return a > b ? a : b; }
inline long clamp(long v, long lo, long hi) { return v < lo ? lo : (v > hi ? hi : v); }
}
#endif
"#,
        ),
        "memory" => Some(
            r#"#ifndef _CRUSTY_CXX_MEMORY
#define _CRUSTY_CXX_MEMORY
#include <cstdlib>
namespace std {
inline void *addressof_ptr(void *p) { return p; }
struct unique_ptr_raw {
    void *ptr;
};
inline unique_ptr_raw make_unique_raw(size_t sz) {
    unique_ptr_raw u;
    u.ptr = malloc(sz ? sz : 1);
    return u;
}
inline void free_unique_raw(unique_ptr_raw *u) {
    if (u && u->ptr) { free(u->ptr); u->ptr = 0; }
}
}
#endif
"#,
        ),
        "string" => Some(
            r#"#ifndef _CRUSTY_CXX_STRING
#define _CRUSTY_CXX_STRING
#include <cstdlib>
#include <cstring>
namespace std {
struct string {
    char *data;
    size_t len;
    size_t cap;
};
inline string string_from(const char *s) {
    string out;
    size_t n = s ? strlen(s) : 0;
    out.cap = n + 16;
    out.data = (char *)malloc(out.cap);
    if (s && n) memcpy(out.data, s, n);
    out.data[n] = '\0';
    out.len = n;
    return out;
}
inline const char *string_cstr(const string *s) {
    return (s && s->data) ? s->data : "";
}
inline void string_push(string *s, const char *suffix) {
    if (!s || !suffix) return;
    size_t add = strlen(suffix);
    if (s->len + add + 1 > s->cap) {
        size_t ncap = (s->len + add + 1) * 2;
        s->data = (char *)realloc(s->data, ncap);
        s->cap = ncap;
    }
    memcpy(s->data + s->len, suffix, add);
    s->len += add;
    s->data[s->len] = '\0';
}
inline void string_free(string *s) {
    if (s && s->data) { free(s->data); s->data = 0; s->len = 0; s->cap = 0; }
}
}
#endif
"#,
        ),
        "vector" => Some(
            r#"#ifndef _CRUSTY_CXX_VECTOR
#define _CRUSTY_CXX_VECTOR
#include <cstdlib>
#include <cstring>
namespace std {
struct vector_raw {
    unsigned char *data;
    size_t len;
    size_t cap;
    size_t elem_sz;
};
inline vector_raw vector_create(size_t elem_sz) {
    vector_raw v;
    v.data = 0;
    v.len = 0;
    v.cap = 0;
    v.elem_sz = elem_sz ? elem_sz : 1;
    return v;
}
inline void vector_push_bytes(vector_raw *v, const void *elem) {
    if (v->len == v->cap) {
        size_t ncap = v->cap ? v->cap * 2 : 8;
        v->data = (unsigned char *)realloc(v->data, ncap * v->elem_sz);
        v->cap = ncap;
    }
    memcpy(v->data + v->len * v->elem_sz, elem, v->elem_sz);
    v->len += 1;
}
inline void *vector_at(const vector_raw *v, size_t idx) {
    return (void *)(v->data + idx * v->elem_sz);
}
inline void vector_free(vector_raw *v) {
    if (v && v->data) { free(v->data); v->data = 0; v->len = 0; v->cap = 0; }
}
}
#endif
"#,
        ),
        "iostream" => Some(
            r#"#ifndef _CRUSTY_CXX_IOSTREAM
#define _CRUSTY_CXX_IOSTREAM
#include <cstdio>
namespace std {
struct ostream { FILE *fp; };
static ostream cout = { 0 };
static ostream cerr = { 0 };
static const char endl = '\n';
inline void println(const char *s) { puts(s ? s : ""); }
}
#endif
"#,
        ),
        _ => None,
    }
}

/// Discovers system `libstdc++` include directories (e.g. `/usr/include/c++/16`) if installed.
pub fn system_cxx_include_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs = Vec::new();
    let root = std::path::Path::new("/usr/include/c++");
    if let Ok(rd) = std::fs::read_dir(root) {
        let mut vers: Vec<std::path::PathBuf> = rd
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.is_dir())
            .collect();
        vers.sort();
        if let Some(latest) = vers.pop() {
            dirs.push(latest.clone());
            if let Ok(sub) = std::fs::read_dir(&latest) {
                for e in sub.flatten() {
                    let p = e.path();
                    if p.is_dir()
                        && p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.contains("linux-gnu"))
                    {
                        dirs.push(p);
                    }
                }
            }
        }
    }
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cxx_extensions_and_modes() {
        assert!(is_cxx_filename("foo.cpp"));
        assert!(is_cxx_filename("bar.cc"));
        assert!(is_cxx_filename("baz.cxx"));
        assert!(!is_cxx_filename("main.c"));
        assert!(is_cxx_lang_flag("c++"));
        let m20 = CxxMode::from_std_name("c++20").unwrap();
        assert_eq!(m20.cplusplus_macro(), "202002L");
        assert_eq!(map_cxx_std_header("cstdio"), Some("stdio.h"));
        assert!(builtin_cxx_header("vector").is_some());
        assert!(builtin_cxx_header("iostream").is_some());
        assert!(builtin_cxx_header("string").is_some());
        assert!(builtin_cxx_header("memory").is_some());
        assert!(builtin_cxx_header("algorithm").is_some());
    }
}
