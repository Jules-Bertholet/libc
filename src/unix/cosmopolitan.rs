// basic type definitions

pub type c_char = i8;
pub type c_long = i64;
pub type c_ulong = u64;
pub type char16_t = u16;
pub type char32_t = u32;
pub type wchar_t = i32;

pub type wint_t = ::c_uint;
pub type errno_t = ::c_int;

s! {
    pub struct axdx_t {
        pub ax: ::intptr_t,
        pub dx: ::intptr_t,
    }
}

// errnos

// These are `const`s on other platforms,
// but on Cosmopolitan their values can vary
extern "C" {
    pub static ENOSYS: ::c_long;
    pub static EPERM: ::c_long;
    pub static ENOENT: ::c_long;
    pub static ESRCH: ::c_long;
    pub static EINTR: ::c_long;
    pub static EIO: ::c_long;
    pub static ENXIO: ::c_long;
    pub static E2BIG: ::c_long;
    pub static ENOEXEC: ::c_long;
    pub static EBADF: ::c_long;
    pub static ECHILD: ::c_long;
    pub static EAGAIN: ::c_long;
    pub static ENOMEM: ::c_long;
    pub static EACCES: ::c_long;
    pub static EFAULT: ::c_long;
    pub static ENOTBLK: ::c_long;
    pub static EBUSY: ::c_long;
    pub static EEXIST: ::c_long;
    pub static EXDEV: ::c_long;
    pub static ENODEV: ::c_long;
    pub static ENOTDIR: ::c_long;
    pub static EISDIR: ::c_long;
    pub static EINVAL: ::c_long;
    pub static ENFILE: ::c_long;
    pub static EMFILE: ::c_long;
    pub static ENOTTY: ::c_long;
    pub static ETXTBSY: ::c_long;
    pub static EFBIG: ::c_long;
    pub static ENOSPC: ::c_long;
    pub static EDQUOT: ::c_long;
    pub static ESPIPE: ::c_long;
    pub static EROFS: ::c_long;
    pub static EMLINK: ::c_long;
    pub static EPIPE: ::c_long;
    pub static EDOM: ::c_long;
    pub static ERANGE: ::c_long;
    pub static EDEADLK: ::c_long;
    pub static ENAMETOOLONG: ::c_long;
    pub static ENOLCK: ::c_long;
    pub static ENOTEMPTY: ::c_long;
    pub static ELOOP: ::c_long;
    pub static ENOMSG: ::c_long;
    pub static EIDRM: ::c_long;
    pub static ETIME: ::c_long;
    pub static EPROTO: ::c_long;
    pub static EOVERFLOW: ::c_long;
    pub static EILSEQ: ::c_long;
    pub static EUSERS: ::c_long;
    pub static ENOTSOCK: ::c_long;
    pub static EDESTADDRREQ: ::c_long;
    pub static EMSGSIZE: ::c_long;
    pub static EPROTOTYPE: ::c_long;
    pub static ENOPROTOOPT: ::c_long;
    pub static EPROTONOSUPPORT: ::c_long;
    pub static ESOCKTNOSUPPORT: ::c_long;
    pub static ENOTSUP: ::c_long;
    pub static EOPNOTSUPP: ::c_long;
    pub static EPFNOSUPPORT: ::c_long;
    pub static EAFNOSUPPORT: ::c_long;
    pub static EADDRINUSE: ::c_long;
    pub static EADDRNOTAVAIL: ::c_long;
    pub static ENETDOWN: ::c_long;
    pub static ENETUNREACH: ::c_long;
    pub static ENETRESET: ::c_long;
    pub static ECONNABORTED: ::c_long;
    pub static ECONNRESET: ::c_long;
    pub static ENOBUFS: ::c_long;
    pub static EISCONN: ::c_long;
    pub static ENOTCONN: ::c_long;
    pub static ESHUTDOWN: ::c_long;
    pub static ETOOMANYREFS: ::c_long;
    pub static ETIMEDOUT: ::c_long;
    pub static ECONNREFUSED: ::c_long;
    pub static EHOSTDOWN: ::c_long;
    pub static EHOSTUNREACH: ::c_long;
    pub static EALREADY: ::c_long;
    pub static EINPROGRESS: ::c_long;
    pub static ESTALE: ::c_long;
    pub static EREMOTE: ::c_long;
    pub static EBADMSG: ::c_long;
    pub static ECANCELED: ::c_long;
    pub static EOWNERDEAD: ::c_long;
    pub static ENOTRECOVERABLE: ::c_long;
    pub static ENONET: ::c_long;
    pub static ERESTART: ::c_long;
    pub static ENOSR: ::c_long;
    pub static ENOSTR: ::c_long;
    pub static ENODATA: ::c_long;
    pub static EMULTIHOP: ::c_long;
    pub static ENOLINK: ::c_long;
    pub static ENOMEDIUM: ::c_long;
    pub static EMEDIUMTYPE: ::c_long;
    pub static EFTYPE: ::c_long;

    pub static EAUTH: ::c_long;
    pub static EBADARCH: ::c_long;
    pub static EBADEXEC: ::c_long;
    pub static EBADMACHO: ::c_long;
    pub static EBADRPC: ::c_long;
    pub static EDEVERR: ::c_long;
    pub static ENEEDAUTH: ::c_long;
    pub static ENOATTR: ::c_long;
    pub static ENOPOLICY: ::c_long;
    pub static EPROCLIM: ::c_long;
    pub static EPROCUNAVAIL: ::c_long;
    pub static EPROGMISMATCH: ::c_long;
    pub static EPROGUNAVAIL: ::c_long;
    pub static EPWROFF: ::c_long;
    pub static ERPCMISMATCH: ::c_long;
    pub static ESHLIBVERS: ::c_long;

    pub static EADV: ::c_long;
    pub static EBADE: ::c_long;
    pub static EBADFD: ::c_long;
    pub static EBADR: ::c_long;
    pub static EBADRQC: ::c_long;
    pub static EBADSLT: ::c_long;
    pub static ECHRNG: ::c_long;
    pub static ECOMM: ::c_long;
    pub static EDOTDOT: ::c_long;
    pub static EHWPOISON: ::c_long;
    pub static EISNAM: ::c_long;
    pub static EKEYEXPIRED: ::c_long;
    pub static EKEYREJECTED: ::c_long;
    pub static EKEYREVOKED: ::c_long;
    pub static EL2HLT: ::c_long;
    pub static EL2NSYNC: ::c_long;
    pub static EL3HLT: ::c_long;
    pub static EL3RST: ::c_long;
    pub static ELIBACC: ::c_long;
    pub static ELIBBAD: ::c_long;
    pub static ELIBEXEC: ::c_long;
    pub static ELIBMAX: ::c_long;
    pub static ELIBSCN: ::c_long;
    pub static ELNRNG: ::c_long;
    pub static ENAVAIL: ::c_long;
    pub static ENOANO: ::c_long;
    pub static ENOCSI: ::c_long;
    pub static ENOKEY: ::c_long;
    pub static ENOPKG: ::c_long;
    pub static ENOTNAM: ::c_long;
    pub static ENOTUNIQ: ::c_long;
    pub static EREMCHG: ::c_long;
    pub static EREMOTEIO: ::c_long;
    pub static ERFKILL: ::c_long;
    pub static ESRMNT: ::c_long;
    pub static ESTRPIPE: ::c_long;
    pub static EUCLEAN: ::c_long;
    pub static EUNATCH: ::c_long;
    pub static EXFULL: ::c_long;

    pub static mut __errno: ::errno_t;

    pub fn __errno_location() -> *mut ::c_int;
}

/*extern "C" {
    //sys_futex

    pub fn _timespec_gt(x: ::timespec, y: ::timespec) -> bool;
    pub fn _timespec_add(x: ::timespec, y: ::timespec) -> ::timespec;
    pub fn _timespec_sub(x: ::timespec, y: ::timespec) -> ::timespec;
}*/

// strings

extern "C" {
    pub static kHexToInt: [i8; 256];
    //gperf_downcase
    pub static kToLower: [u8; 256];
    pub static kToUpper: [u8; 256];
    //kBase36
    pub static kCp437: [u16; 256];

    pub fn isascii(c: ::c_int) -> ::c_int;
    pub fn isspace(c: ::c_int) -> ::c_int;
    pub fn isalpha(c: ::c_int) -> ::c_int;
    pub fn isdigit(c: ::c_int) -> ::c_int;
    pub fn isalnum(c: ::c_int) -> ::c_int;
    pub fn isxdigit(c: ::c_int) -> ::c_int;
    pub fn isprint(c: ::c_int) -> ::c_int;
    pub fn islower(c: ::c_int) -> ::c_int;
    pub fn isupper(c: ::c_int) -> ::c_int;
    pub fn isblank(c: ::c_int) -> ::c_int;
    pub fn iscntrl(c: ::c_int) -> ::c_int;
    pub fn isgraph(c: ::c_int) -> ::c_int;
    pub fn tolower(c: ::c_int) -> ::c_int;
    pub fn ispunct(c: ::c_int) -> ::c_int;
    pub fn toupper(c: ::c_int) -> ::c_int;
    pub fn hextoint(c: ::c_int) -> ::c_int;
    pub fn cescapec(c: ::c_int) -> ::c_int;
}

extern "C" {
    pub fn iswalnum(c: ::wint_t) -> ::c_int;
    pub fn iswalpha(c: ::wint_t) -> ::c_int;
    pub fn iswblank(c: ::wint_t) -> ::c_int;
    pub fn iswcntrl(c: ::wint_t) -> ::c_int;
    pub fn iswdigit(c: ::wint_t) -> ::c_int;
    pub fn iswgraph(c: ::wint_t) -> ::c_int;
    pub fn iswlower(c: ::wint_t) -> ::c_int;
    pub fn iswspace(c: ::wint_t) -> ::c_int;
    pub fn iswupper(c: ::wint_t) -> ::c_int;
    pub fn iswxdigit(c: ::wint_t) -> ::c_int;
    pub fn iswpunct(c: ::wint_t) -> ::c_int;
    pub fn iswprint(c: ::wint_t) -> ::c_int;
    pub fn iswseparator(c: ::wint_t) -> ::c_int;
    pub fn towlower(c: ::wint_t) -> ::wint_t;
    pub fn towupper(c: ::wint_t) -> ::wint_t;
}

extern "C" {
    pub fn bzero(p: *mut ::c_void, n: ::size_t);
    pub fn mempcpy(dst: *mut ::c_void, src: *const ::c_void, n: ::size_t) -> *mut ::c_void;
    pub fn memccpy(
        dst: *mut ::c_void,
        src: *const ::c_void,
        c: ::c_int,
        n: ::size_t,
    ) -> *mut ::c_void;
    pub fn bcopy(src: *const ::c_void, dest: *mut ::c_void, n: ::size_t);
    pub fn explicit_bzero(rdi: *mut ::c_void, rsi: ::size_t);

    pub fn bcmp(a: *const ::c_void, b: *const ::c_void, n: ::size_t) -> ::c_int;
    pub fn timingsafe_bcmp(a: *const ::c_void, b: *const ::c_void, n: ::size_t) -> ::c_int;
    pub fn timingsafe_memcmp(a: *const ::c_void, b: *const ::c_void, n: ::size_t) -> ::c_int;

    pub fn strnlen_s(s: *const ::c_char, n: ::size_t) -> ::size_t;
    pub fn index(s: *const ::c_char, c: ::c_int) -> *mut ::c_char;
    pub fn strchrnul(rdi: *const ::c_char, esi: ::c_int) -> *mut ::c_char;
    pub fn rawmemchr(rdi: *const ::c_void, esi: ::c_int) -> *mut ::c_void;
    pub fn strlen16(s: *const ::char16_t) -> ::size_t;
    pub fn strnlen16(s: *const ::char16_t, n: ::size_t) -> ::size_t;
    pub fn strnlen16_s(s: *const ::char16_t, n: ::size_t) -> ::size_t;
    pub fn strchr16(rdi: *const ::char16_t, esi: ::c_int) -> *mut ::char16_t;
    pub fn memchr16(rdi: *const ::c_void, esi: ::c_int, rdx: ::size_t) -> *mut ::c_void;
    pub fn strchrnul16(rsi: *const ::char16_t, esi: ::c_int) -> *mut ::char16_t;
    pub fn rawmemchr16(rsi: *const ::c_void, esi: ::c_int) -> *mut ::c_void;
    pub fn wcsnlen(rdi: *const ::wchar_t, rsi: ::size_t) -> ::size_t;
    pub fn wcsnlen_s(rdi: *const ::wchar_t, rsi: ::size_t) -> ::size_t;
    pub fn wcschr(rdi: *const ::c_int, esi: ::c_int) -> *mut ::c_int;
    pub fn wcschrnul(rdi: *const ::wchar_t, esi: ::wchar_t) -> *mut ::wchar_t;
    pub fn strstr16(haystack: *const ::char16_t, needle: *const ::char16_t) -> *mut ::char16_t;
    pub fn wcsstr(haystack: *const ::wchar_t, needle: *const ::wchar_t) -> *mut ::wchar_t;
    pub fn rawwmemchr(rdi: *const ::c_void, esi: ::wchar_t) -> *mut ::c_void;
    pub fn strcmp16(l: *const ::char16_t, r: *const ::char16_t) -> ::c_int;
    pub fn strncmp16(a: *const ::char16_t, b: *const ::char16_t, n: ::size_t) -> ::c_int;
    pub fn wcscmp(a: *const ::c_int, b: *const ::c_int) -> ::c_int;
    pub fn wcsncmp(a: *const ::c_int, b: *const ::c_int, n: ::size_t) -> ::c_int;
    pub fn wmemcmp(a: *const ::c_int, b: *const ::c_int, n: ::size_t) -> ::c_int;
    pub fn memcasecmp(p: *const ::c_void, q: *const ::c_void, n: ::size_t) -> ::c_int;
    pub fn strcasecmp16(l: *const ::char16_t, r: *const ::char16_t) -> ::c_int;
    pub fn wcscasecmp(a: *const ::wchar_t, b: *const ::wchar_t) -> ::c_int;
    pub fn strncasecmp16(s1: *const ::char16_t, s2: *const ::char16_t, n: ::size_t) -> ::c_int;
    pub fn wcsncasecmp(a: *const ::wchar_t, b: *const ::wchar_t, n: ::size_t) -> ::c_int;
    pub fn strrchr16(s: *const ::char16_t, c: ::c_int) -> *mut ::char16_t;
    pub fn memrchr16(s: *const ::c_void, c: ::c_int, n: ::size_t) -> *mut ::c_void;
    pub fn wcsrchr(s: *const ::wchar_t, c: ::c_int) -> *mut ::wchar_t;
    pub fn wmemrchr(s: *const ::c_void, c: ::wchar_t, n: ::size_t) -> *mut ::c_void;
    pub fn strpbrk16(s: *const ::char16_t, accept: *const ::char16_t) -> *mut ::char16_t;
    pub fn wcspbrk(s: *const ::wchar_t, accept: *const ::wchar_t) -> *mut ::wchar_t;
    pub fn strspn16(s: *const ::char16_t, accept: *const ::char16_t) -> ::size_t;
    pub fn wcsspn(s: *const ::wchar_t, accept: *const ::wchar_t) -> ::size_t;
    pub fn strcspn16(s: *const ::char16_t, reject: *const ::char16_t) -> ::size_t;
    pub fn wcscspn(s: *const ::wchar_t, reject: *const ::wchar_t) -> ::size_t;
    pub fn memfrob(buf: *mut ::c_void, size: ::size_t) -> *mut ::c_void;
    pub fn strsep(r#str: *mut *mut ::c_char, delim: *const ::c_char) -> *mut ::c_char;
    // strcmpzbw
    // strcasecmpzbw
    pub fn strcat16(d: *mut ::char16_t, s: *const ::char16_t) -> *mut ::char16_t;
    pub fn wcscat(d: *mut ::wchar_t, s: *const ::wchar_t) -> *mut ::wchar_t;
    pub fn strlcpy(d: *mut ::c_char, arg2: *const ::c_char, arg3: ::c_ulong) -> ::c_ulong;
    pub fn strlcat(dest: *mut ::c_char, src: *const ::c_char, size: ::c_ulong) -> ::c_ulong;
    pub fn strcpy16(dest: *mut ::char16_t, src: *const ::char16_t) -> *mut ::char16_t;
    pub fn wcscpy(d: *mut ::wchar_t, s: *const ::wchar_t) -> *mut ::wchar_t;
    pub fn strncat16(d: *mut ::char16_t, s: *const ::char16_t, arg3: ::size_t) -> *mut ::char16_t;
    pub fn wcsncat(d: *mut ::wchar_t, s: *const ::wchar_t, n: ::size_t) -> *mut ::wchar_t;
    pub fn wcstok(
        s: *mut ::wchar_t,
        sep: *const ::wchar_t,
        state: *mut *mut ::wchar_t,
    ) -> *mut ::wchar_t;
    //pub fn wstrtrunc(arg1: *mut u16) -> *mut ::c_char;
    //pub fn wstrntrunc(arg1: *mut u16, arg2: ::size_t) -> *mut ::c_char;
    pub fn startswith(s: *const ::c_char, prefix: *const ::c_char) -> bool;
    pub fn startswithi(s: *const ::c_char, prefix: *const ::c_char) -> bool;
    pub fn startswith16(s: *const ::char16_t, prefix: *const ::char16_t) -> bool;
    pub fn wcsstartswith(s: *const ::wchar_t, prefix: *const ::wchar_t) -> bool;
    pub fn endswith(s: *const ::c_char, suffix: *const ::c_char) -> bool;
    pub fn endswith16(s: *const ::char16_t, suffix: *const ::char16_t) -> bool;
    pub fn wcsendswith(s: *const ::wchar_t, suffix: *const ::wchar_t) -> bool;
    pub fn IndexDoubleNulString(s: *const ::c_char, i: ::c_uint) -> *const ::c_char;
    pub fn strverscmp(l0: *const ::c_char, r0: *const ::c_char) -> ::c_int;
    pub fn wmemset(p: *mut ::wchar_t, c: ::wchar_t, n: ::size_t) -> *mut ::wchar_t;
    pub fn memset16(p: *mut ::char16_t, c: ::char16_t, n: ::size_t) -> *mut ::char16_t;
    pub fn wmemcpy(dest: *mut ::c_int, src: *const ::c_int, count: ::size_t) -> *mut ::c_int;
    pub fn wmempcpy(dest: *mut ::wchar_t, src: *const ::wchar_t, count: ::size_t)
        -> *mut ::wchar_t;
    pub fn wmemmove(dest: *mut ::c_int, src: *const ::c_int, count: ::size_t) -> *mut ::c_int;
    // tinymemccpy
    pub fn a64l(s: *const ::c_char) -> ::c_long;
    pub fn l64a(x: *const ::c_long) -> ::c_char;

    pub fn strntolower(s: *mut ::c_char, n: ::size_t) -> *mut ::c_char;
    pub fn strtolower(s: *mut ::c_char) -> *mut ::c_char;
    pub fn strntoupper(s: *mut ::c_char, n: ::size_t) -> *mut ::c_char;
    pub fn strtoupper(s: *mut ::c_char) -> *mut ::c_char;
    /*
    pub fn _chomp(line: *mut ::c_char) -> *mut ::c_char;
    pub fn _chomp16(line: *mut ::char16_t) -> *mut ::char16_t;
    pub fn _wchomp(line: *mut ::wchar_t) -> *mut ::wchar_t;
    pub fn _istext(data: *const ::c_void, size: ::size_t) -> bool;
    pub fn _isutf8(data: *const ::c_void, size: ::size_t) -> bool;
    pub fn _escapedos(
        buffer: *mut ::char16_t,
        buflen: ::c_uint,
        unquoted: *const ::char16_t,
        len: ::c_uint,
    ) -> bool;
    */
}

pub type mbstate_t = ::c_uint;

extern "C" {
    pub fn tprecode8to16(dst: *mut ::char16_t, dstsize: ::size_t, src: *const ::c_char)
        -> ::axdx_t;
    pub fn tprecode16to8(dst: *mut ::c_char, dstsize: ::size_t, src: *const ::char16_t)
        -> ::axdx_t;
    pub fn strcmp8to16(s1: *const ::c_char, s2: *const ::char16_t) -> ::c_int;
    pub fn strncmp8to16(s1: *const ::c_char, s2: *const ::char16_t, n: ::size_t) -> ::c_int;
    pub fn strcasecmp8to16(s1: *const ::c_char, s2: *const ::char16_t) -> ::c_int;
    pub fn strncasecmp8to16(s1: *const ::c_char, s2: *const ::char16_t, n: ::size_t) -> ::c_int;
    pub fn strcmp16to8(s1: *const ::char16_t, s2: *const ::c_char) -> ::c_int;
    pub fn strncmp16to8(s1: *const ::char16_t, s2: *const ::c_char, n: ::size_t) -> ::c_int;
    pub fn strcasecmp16to8(s1: *const ::char16_t, s2: *const ::c_char) -> ::c_int;
    pub fn strncasecmp16to8(s1: *const ::char16_t, s2: *const ::c_char, n: ::size_t) -> ::c_int;
    pub fn wcsncpy(d: *mut ::wchar_t, s: *const ::wchar_t, n: ::size_t) -> *mut ::wchar_t;
    pub fn mbrtowc(
        wc: *mut ::wchar_t,
        src: *const ::c_char,
        n: ::size_t,
        st: *mut ::mbstate_t,
    ) -> ::size_t;
    pub fn mbsrtowcs(
        ws: *mut ::wchar_t,
        src: *mut *const ::c_char,
        wn: ::size_t,
        st: *mut ::mbstate_t,
    ) -> ::size_t;
    pub fn wcrtomb(s: *mut ::c_char, wc: ::wchar_t, st: *mut ::mbstate_t) -> ::size_t;
    pub fn c32rtomb(s: *mut ::c_char, c: ::char32_t, t: *mut ::mbstate_t) -> ::size_t;
    pub fn mbrtoc32(
        pc32: *mut ::char32_t,
        s: *const ::c_char,
        n: ::size_t,
        ps: *mut ::mbstate_t,
    ) -> ::size_t;
    pub fn c16rtomb(s: *mut ::c_char, c16: char16_t, ps: *mut ::mbstate_t) -> ::size_t;
    pub fn mbrtoc16(
        pc16: *mut char16_t,
        s: *const ::c_char,
        n: ::size_t,
        ps: *mut ::mbstate_t,
    ) -> ::size_t;
    pub fn mbrlen(s: *const ::c_char, n: ::size_t, t: *mut ::mbstate_t) -> ::size_t;
    pub fn mbsnrtowcs(
        wcs: *mut ::wchar_t,
        src: *mut *const ::c_char,
        n: ::size_t,
        wn: ::size_t,
        st: *mut ::mbstate_t,
    ) -> ::size_t;
    pub fn wcsnrtombs(
        dst: *mut ::c_char,
        wcs: *mut *const ::wchar_t,
        wn: ::size_t,
        n: ::size_t,
        st: *mut ::mbstate_t,
    ) -> ::size_t;
    pub fn wcsrtombs(
        s: *mut ::c_char,
        ws: *mut *const ::wchar_t,
        n: ::size_t,
        st: *mut ::mbstate_t,
    ) -> ::size_t;
    pub fn mbsinit(t: *const ::mbstate_t) -> ::c_int;
    pub fn mblen(s: *const ::c_char, n: ::size_t) -> ::c_int;
    pub fn wctomb(s: *mut ::c_char, wc: ::wchar_t) -> ::c_int;
    pub fn wctob(c: ::wint_t) -> ::c_int;
    pub fn btowc(c: ::c_int) -> ::wint_t;
}

extern "C" {
    pub fn strclen(s: *const ::c_char) -> ::size_t;
    pub fn strnclen(s: *const ::c_char, n: ::size_t) -> ::size_t;
    pub fn strclen16(s: *const ::char16_t) -> ::size_t;
    pub fn strnclen16(p: *const ::char16_t, n: ::size_t) -> ::size_t;
}

pub type wctype_t = ::c_uint;
extern "C" {
    pub fn wctype(s: *const ::c_char) -> ::wctype_t;
    pub fn iswctype(c: ::wctype_t) -> ::c_int;
}

pub type wctrans_t = *const ::c_int;
extern "C" {
    pub fn wctrans(s: *const ::c_char) -> ::wctrans_t;
    pub fn towctrans(c: ::wint_t, t: ::wctrans_t) -> ::wint_t;
}

extern "C" {
    pub fn strerrno(x: ::c_int) -> *mut ::c_char;
    pub fn strerdoc(x: ::c_int) -> *mut ::c_char;
    pub fn strerror_r(err: ::c_int, buf: *mut ::c_char, size: ::size_t) -> ::c_int;
    pub fn strerror_wr(err: ::c_int, winerr: u32, buf: *mut ::c_char, size: ::size_t) -> ::c_int;
}

// algorithms

extern "C" {
    pub fn bsearch_r(
        key: *const ::c_void,
        base: *const ::c_void,
        nmeb: ::size_t,
        size: ::size_t,
        cmp: ::Option<
            unsafe extern "C" fn(
                a: *const ::c_void,
                b: *const ::c_void,
                arg: *mut ::c_void,
            ) -> ::c_int,
        >,
        arg: *mut ::c_void,
    ) -> *mut ::c_void;
    pub fn djbsort(a: *mut i32, n: ::size_t);
    pub fn qsort_r(
        base: *mut ::c_void,
        count: ::size_t,
        width: ::size_t,
        cmp: ::Option<
            unsafe extern "C" fn(
                arg1: *const ::c_void,
                arg2: *const ::c_void,
                arg3: *mut ::c_void,
            ) -> ::c_int,
        >,
        arg: *mut ::c_void,
    );
    pub fn tarjan(
        vertex_count: ::c_int,
        edges: *const [::c_int; 2],
        edge_count: ::c_int,
        out_sorted: *mut ::c_int,
        out_opt_components: *mut ::c_int,
        out_opt_componentcount: *mut ::c_int,
    ) -> ::c_int;
}

extern "C" {
    pub fn replacestr(
        s: *const ::c_char,
        needle: *const ::c_char,
        replacement: *const ::c_char,
    ) -> *mut ::c_char;
    /*pub fn replacestr16(
        arg1: *const char16_t,
        arg2: *const char16_t,
        arg3: *const char16_t,
    ) -> *mut char16_t;
    pub fn replacewcs(
        arg1: *const wchar_t,
        arg2: *const wchar_t,
        arg3: *const wchar_t,
    ) -> *mut wchar_t;*/

    /*
    concatstr
    concatstr16
    concatwcs
     */
}

extern "C" {
    pub fn cmpsb(rdi: *const ::c_void, rsi: *const ::c_void) -> ::c_int;
    pub fn cmpub(rdi: *const ::c_void, rsi: *const ::c_void) -> ::c_int;
    pub fn cmpsw(rdi: *const ::c_void, rsi: *const ::c_void) -> ::c_int;
    pub fn cmpuq(rdi: *const ::c_void, rsi: *const ::c_void) -> ::c_int;
}

// signals

extern "C" {
    pub fn sigqueue(id: ::c_int, sig: ::c_int, value: ::sigval) -> ::c_int;
}

s! {
    pub struct siginfo_t {
        pub si_signo: i32,
        pub si_errno: i32,
        pub si_code: i32,
        __pad: [u64; 8],
    }
}

s! {
    pub struct stack_t {
        pub ss_sp: *mut ::c_void,
        pub ss_flags: ::c_int,
        pub ss_size: ::size_t,
    }
}

extern "C" {
    pub fn sigaltstack(neu: *const ::stack_t, old: *mut ::stack_t) -> ::c_int;
}

s! {
    pub struct sigset_t {
        __bits: [u64; 2],
    }
}

s! {
    pub struct XmmRegister {
        pub u64_: [u64; 2usize],
    }

    pub struct FpuStackEntry {
        pub significand: [u16; 4usize],
        pub exponent: u16,
        pub padding: [u16; 3usize],
    }

    #[repr(packed)]
    pub struct FpuState {
        pub cwd: u16,
        pub swd: u16,
        pub ftw: u16,
        pub fop: u16,
        pub rip: u64,
        pub rdp: u64,
        pub mxcsr: u32,
        pub mxcr_mask: u32,
        pub st: [FpuStackEntry; 8usize],
        pub xmm: [XmmRegister; 16usize],
        __padding: [u32; 24usize],
    }
}

pub type greg_t = u64;
pub type gregset_t = [::greg_t; 23];
pub type fpregset_t = *mut ::FpuState;

s! {
    pub struct mcontext_t {
        pub gregs: ::gregset_t,
        pub fpregs: *mut ::FpuState,
        __pad1: [u64; 8],
    }

    pub struct ucontext_t {
        pub uc_flags: u64,
        pub uc_link: *mut ::ucontext_t,
        pub uc_stack: ::stack_t,
        pub uc_mcontext: ::mcontext_t,
        pub uc_sigmask: ::sigset_t,
        __fpustate: ::FpuState,
    }
}

extern "C" {
    pub fn sigsuspend(ignore: *const ::sigset_t) -> ::c_int;
}

extern "C" {
    pub fn getcontext(ucp: *mut ::ucontext_t) -> ::c_int;
    pub fn setcontext(ucp: *const ::ucontext_t) -> ::c_int;
}

// bpf

s! {
    pub struct bpf_insn {
        pub code: u8,
        pub dst_src_regs: u8,
        pub off: i16,
        pub imm: i32,
    }
}

//TODO

// dirs

s! {
    pub struct dirent {
        pub d_ino: u64,
        pub d_off: i64,
        pub d_reclen: u16,
        pub d_type: u8,
        pub d_name: [::c_char; 256],
    }
}

extern "C" {
    pub fn dirfd(dir: *mut ::DIR) -> ::c_int;
    pub fn telldir(dir: *mut ::DIR) -> ::c_long;
}

// filter

s! {
    pub struct sock_filter {
        pub code: u16,
        pub jt: u8,
        pub jf: u8,
        pub k: u32,
    }

    pub struct sock_fprog {
        pub len: ::c_ushort,
        pub filter: *mut ::sock_filter,
    }
}

// flock

s! {
    pub struct flock {
        pub l_type: i16,
        pub l_whence: i16,
        pub l_start: i64,
        pub l_len: i64,
        pub l_pid: i32,
        pub l_sysid: i32,
    }
}

// iovec

extern "C" {
    pub fn preadv(fd: ::c_int, iov: *mut ::iovec, iovlen: ::c_int, off: i64) -> ::ssize_t;
    pub fn pwritev(fd: ::c_int, iov: *const ::iovec, iovlen: ::c_int, off: i64) -> ::ssize_t;
    pub fn vmsplice(fd: ::c_int, chunks: *const ::iovec, count: i64, flags: u32) -> ::ssize_t;
}

// time

extern "C" {
    pub fn lutimes(filename: *const ::c_char, tv: *const ::timeval) -> ::c_int;
}

// rlimit

extern "C" {
    pub fn getrlimit(resource: ::c_int, rlim: *mut ::rlimit) -> ::c_int;
    pub fn setrlimit(resource: ::c_int, rlim: *const ::rlimit) -> ::c_int;
}

// rusage

extern "C" {
    pub fn wait3(
        opt_out_wstatus: *mut ::c_int,
        options: ::c_int,
        opt_out_rusage: *mut ::rusage,
    ) -> ::c_int;
    pub fn wait4(
        pid: ::c_int,
        opt_out_wstatus: *mut ::c_int,
        options: ::c_int,
        opt_out_rusage: *mut ::rusage,
    ) -> ::c_int;
}

// sched_param

s! {
    pub struct sched_param {
        pub sched_priority: i32,
    }
}

extern "C" {
    pub fn sched_get_priority_max(policy: ::c_int) -> ::c_int;
    pub fn sched_get_priority_min(policy: ::c_int) -> ::c_int;
    pub fn sched_getparam(pid: ::c_int, param: *mut ::sched_param) -> ::c_int;
    pub fn sched_getscheduler(pid: ::c_int) -> ::c_int;
    pub fn sched_setparam(pid: ::c_int, param: *const ::sched_param) -> ::c_int;
    pub fn sched_setscheduler(
        pid: ::c_int,
        policy: ::c_int,
        param: *const ::sched_param,
    ) -> ::c_int;
}

// seccomp

//TODO

// signals

extern "C" {
    pub static SIGABRT: ::c_long;
    pub static SIGALRM: ::c_long;
    pub static SIGBUS: ::c_long;
    pub static SIGCHLD: ::c_long;
    pub static SIGCONT: ::c_long;
    pub static SIGEMT: ::c_long;
    pub static SIGFPE: ::c_long;
    pub static SIGHUP: ::c_long;
    pub static SIGILL: ::c_long;
    pub static SIGINFO: ::c_long;
    pub static SIGINT: ::c_long;
    pub static SIGIO: ::c_long;
    pub static SIGIOT: ::c_long;
    pub static SIGKILL: ::c_long;
    pub static SIGPIPE: ::c_long;
    pub static SIGPOLL: ::c_long;
    pub static SIGPROF: ::c_long;
    pub static SIGPWR: ::c_long;
    pub static SIGQUIT: ::c_long;
    pub static SIGRTMAX: ::c_long;
    pub static SIGRTMIN: ::c_long;
    pub static SIGSEGV: ::c_long;
    pub static SIGSTKFLT: ::c_long;
    pub static SIGSTOP: ::c_long;
    pub static SIGSYS: ::c_long;
    pub static SIGTERM: ::c_long;
    pub static SIGTRAP: ::c_long;
    pub static SIGTSTP: ::c_long;
    pub static SIGTTIN: ::c_long;
    pub static SIGTTOU: ::c_long;
    pub static SIGUNUSED: ::c_long;
    pub static SIGURG: ::c_long;
    pub static SIGUSR1: ::c_long;
    pub static SIGUSR2: ::c_long;
    pub static SIGVTALRM: ::c_long;
    pub static SIGWINCH: ::c_long;
    pub static SIGXCPU: ::c_long;
    pub static SIGXFSZ: ::c_long;

    pub static SIG_ATOMIC_MIN: ::c_long;
    pub static SIG_BLOCK: ::c_long;
    pub static SIG_SETMASK: ::c_long;
    pub static SIG_UNBLOCK: ::c_long;
}

s! {
    pub struct sigaction {
        pub sa_handler: ::sighandler_t,
        pub sa_flags: u64,
        pub sa_restorer: ::Option<extern fn()>,
        pub sa_mask: ::sigset_t,
        __pad: i64,
    }
}

// TODO yoink macro

// sockaddr6

s! {
    pub struct sockaddr_in6 {
        pub sin6_family: u16,
        pub sin6_port: u16,
        pub sin6_flowinfo: u32,
        pub sin6_addr: ::in6_addr,
        pub sin6_scope_id: u32,
    }
}

// stat

s! {
    pub struct stat {
        pub st_dev: u64,
        pub st_ino: u64,
        pub st_nlink: u64,
        pub st_mode: u32,
        pub st_uid: u32,
        pub st_gid: u32,
        pub st_flags: u32,
        pub st_rdev: u64,
        pub st_size: i64,
        pub st_blksize: i64,
        pub st_blocks: i64,
        pub st_atim: ::timespec,
        pub st_mtim: ::timespec,
        pub st_ctim: ::timespec,
        pub st_birthtim: ::timespec,
        pub st_gen: u64,
    }
}

// sysinfo

s! {
    pub struct sysinfo {
        pub uptime: i64,
        pub loads: [u64; 3],
        pub totalram: u64,
        pub freeram: u64,
        pub sharedram: u64,
        pub bufferram: u64,
        pub totalswap: u64,
        pub freeswap: u64,
        pub procs: i16,
        __ignore: i16,
        pub totalhigh: u64,
        pub freehigh: u64,
        pub mem_unit: u32,
    }
}

// more types

pub type blkcnt_t = i64;
pub type blksize_t = i64;
pub type cc_t = u8;
pub type clock_t = i64;
pub type cpu_set_t = u64;
pub type dev_t = u64;
pub type fsblkcnt_t = i64;
pub type fsfilcnt_t = i64;
pub type gid_t = u32;
pub type id_t = u32;
pub type in_addr_t = u32;
pub type in_port_t = u16;
pub type ino_t = u64;
pub type key_t = i32;
pub type loff_t = i64;
pub type mode_t = u32;
pub type nfds_t = u64;
pub type off_t = i64;
pub type pid_t = i32;
pub type register_t = i64;
pub type sa_family_t = u16;
pub type socklen_t = u32;
pub type speed_t = u32;
pub type suseconds_t = i64;
pub type syscall_arg_t = i64;
pub type tcflag_t = u32;
pub type time_t = i64;
pub type timer_t = *mut ::c_void;
pub type uid_t = u32;
pub type rlim_t = u64;

extern "C" {
    pub fn sysinfo(info: *mut ::sysinfo) -> ::c_int;
}

// termios

s! {
    pub struct termios {
        pub c_iflag: u32,
        pub c_oflag: u32,
        pub c_cflag: u32,
        pub c_lflag: u32,
        pub c_cc: [u8; 20],
        pub c_ispeed: u32,
        pub c_ospeed: u32,
    }
}

// user_regs_struct

// TODO

// utsname
s! {
    pub struct utsname {
        pub sysname: [::c_char; 321],
        pub nodename: [::c_char; 321],
        pub release: [::c_char; 321],
        pub version: [::c_char; 321],
        pub machine: [::c_char; 321],
        pub domainname: [::c_char; 321],
    }
}

extern "C" {
    pub fn uname(lool: *mut utsname) -> ::c_int;
}

// system calls

type sig_atomic_t = ::c_int;

extern "C" {
    pub fn fileexists(path: *const ::c_char) -> bool;
    pub fn isdirectory(path: *const ::c_char) -> bool;
    pub fn isexecutable(path: *const ::c_char) -> bool;
    pub fn isregularfile(path: *const ::c_char) -> bool;
    pub fn issymlink(path: *const ::c_char) -> bool;
    pub fn ischardev(fd: ::c_int) -> i32;
    pub fn commandv(
        name: *const ::c_char,
        pathbuf: *mut ::c_char,
        pathbufsz: ::size_t,
    ) -> *mut ::c_char;
    pub fn get_current_dir_name() -> *mut ::c_char;
    pub fn replaceuser(path: *const ::c_char) -> *mut ::c_char;
    // arch_prctl
    pub fn clone(
        funk: *mut ::c_void,
        stk: *mut ::c_void,
        stksz: ::size_t,
        flags: ::c_int,
        arg: *mut ::c_void,
        ptid: *mut ::c_int,
        tls: *mut ::c_void,
        ctid: *mut ::c_int,
    ) -> ::c_int;
    pub fn close_range(first: ::c_uint, last: ::c_uint, flags: ::c_uint) -> ::c_int;
    pub fn closefrom(first: ::c_int) -> ::c_int;
    pub fn dup3(oldfd: ::c_int, newfd: ::c_int, flags: ::c_int) -> ::c_int;
    pub fn execvpe(
        prog: *const ::c_char,
        argv: *const *mut ::c_char,
        envp: *const *mut ::c_char,
    ) -> ::c_int;
    pub fn faccessat(dirfd: ::c_int, path: *const ::c_char, mode: ::c_int, flags: u32) -> ::c_int;
    pub fn fadvise(fd: ::c_int, offset: u64, len: u64, advice: ::c_int) -> ::c_int;
    pub fn fdatasync(fd: ::c_int) -> ::c_int;
    pub fn filecmp(pathname1: *const ::c_char, pathname2: *const ::c_char) -> ::c_int;
    // getdents
    pub fn getdomainname(name: *mut ::c_char, len: ::size_t) -> ::c_int;
    pub fn getloadavg(a: *mut ::c_double, n: ::c_int) -> ::c_int;
    pub fn getpriority(which: ::c_int, who: ::c_uint) -> ::c_int;
    pub fn getresgid(real: *mut u32, effective: *mut u32, saved: *mut u32) -> ::c_int;
    pub fn getresuid(real: *mut u32, effective: *mut u32, saved: *mut u32) -> ::c_int;
    pub fn gettid() -> ::c_int;
    //ioprio_get
    //ioprio_set
    pub fn madvise(addr: *mut ::c_void, length: ::size_t, advice: ::c_int) -> ::c_int;
    pub fn mincore(addr: *mut ::c_void, length: ::size_t, vec: *mut ::c_uchar) -> ::c_int;
    //mkfifoat
    //mknodat
    //mlock2
    // personality
    pub fn pipe2(pipefd: *mut ::c_int, flags: ::c_int) -> ::c_int;
    pub fn pledge(promises: *const ::c_char, execpromises: *const ::c_char) -> ::c_int;
    pub fn posix_fadvise(fd: ::c_int, offset: u64, len: u64, advice: ::c_int) -> ::c_int;
    pub fn posix_madvise(addr: *mut ::c_void, len: ::size_t, advice: ::c_int) -> ::c_int;
    //prctl
    pub fn reboot(howto: ::c_int) -> ::c_int;
    //renameat2
    pub fn sched_getaffinity(tid: ::c_int, size: ::size_t, arg3: *mut ::c_void) -> ::c_int;
    pub fn sched_setaffinity(
        tid: ::c_int,
        bitsetsize: ::size_t,
        bitset: *const ::c_void,
    ) -> ::c_int;
    pub fn seccomp(operation: ::c_uint, flags: ::c_uint, args: *mut ::c_void) -> ::c_int;
    pub fn setfsgid(gid: ::c_int) -> ::c_int;
    pub fn setfsuid(gid: ::c_int) -> ::c_int;
    pub fn setpgrp() -> ::c_int;
    pub fn setpriority(which: ::c_int, who: ::c_uint, value: ::c_int) -> ::c_int;
    pub fn setresgid(real: u32, effective: u32, saved: u32) -> ::c_int;
    pub fn setresuid(real: u32, effective: u32, saved: u32) -> ::c_int;
    pub fn sigignore(sig: ::c_int) -> ::c_int;
    pub fn siginterrupt(sig: ::c_int, flag: ::c_int) -> ::c_int;
    pub fn sync_file_range(fd: ::c_int, offset: i64, bytes: i64, flags: ::c_uint) -> ::c_int;
    //sysctl
    pub fn tgkill(tgid: ::c_int, tid: ::c_int, sig: ::c_int) -> ::c_int;
    pub fn tkill(tid: ::c_int, sig: ::c_int) -> ::c_int;
    pub fn touch(file: *const ::c_char, mode: u32) -> ::c_int;
    pub fn unlink_s(namep: *mut *const ::c_char) -> ::c_int;
    pub fn unveil(path: *const ::c_char, permissions: *const ::c_char) -> ::c_int;
    pub fn vfork() -> ::c_int;
    // TODO
}

// unicode

s! {
    pub struct lconv {
        pub decimal_point: *mut ::c_char,
        pub thousands_sep: *mut ::c_char,
        pub grouping: *mut ::c_char,
        pub int_curr_symbol: *mut ::c_char,
        pub currency_symbol: *mut ::c_char,
        pub mon_decimal_point: *mut ::c_char,
        pub mon_thousands_sep: *mut ::c_char,
        pub mon_grouping: *mut ::c_char,
        pub positive_sign: *mut ::c_char,
        pub negative_sign: *mut ::c_char,
        pub int_frac_digits: ::c_char,
        pub frac_digits: ::c_char,
        pub p_cs_precedes: ::c_char,
        pub p_sep_by_space: ::c_char,
        pub n_cs_precedes: ::c_char,
        pub n_sep_by_space: ::c_char,
        pub p_sign_posn: ::c_char,
        pub n_sign_posn: ::c_char,
        pub int_p_cs_precedes: ::c_char,
        pub int_n_cs_precedes: ::c_char,
        pub int_p_sep_by_space: ::c_char,
        pub int_n_sep_by_space: ::c_char,
        pub int_p_sign_posn: ::c_char,
        pub int_n_sign_posn: ::c_char,
    }
}

//TODO

// sockaddr

s! {
    pub struct sockaddr {
        pub sa_family: u16,
        pub sa_data: [::c_char; 14],
    }

    pub struct in_addr {
        pub s_addr: u32,
    }

    pub struct sockaddr_in {
        pub sin_family: u16,
        pub sin_port: u16,
        pub sin_addr: ::in_addr,
        pub sin_zero: [u8; 8],
    }
}

// TODO

// pthread

pub type pthread_t = *mut ::c_ulong;
pub type pthread_key_t = ::c_uint;

s! {
    pub struct pthread_mutex_t {
        attr: ::c_int,
        reent: ::c_int,
        lock: ::c_int,
        wait: ::c_int,
    }

    pub struct pthread_mutexattr_t{
        attr: ::c_int
    }

    pub struct pthread_condattr_t{
        attr: ::c_int
    }

    pub struct pthread_rwlockattr_t{
        attr: ::c_int
    }

    pub struct pthread_attr_t {
        __i: [::c_int; 9]
    }

    pub struct pthread_cond_t {
        __i: [::c_int; 12]
    }

    pub struct pthread_rwlock_t {
        __i: [::c_int; 8]
    }
}

// TODO

// io

s! {
    pub struct addrinfo {
        pub ai_flags: i32,
        pub ai_family: i32,
        pub ai_socktype: i32,
        pub ai_protocol: i32,
        pub ai_addrlen: u32,
        pub ai_addr: *mut ::sockaddr,
        pub ai_canonname: *mut ::c_char,
        pub ai_next: *mut ::addrinfo,
    }
}

// TODO

// select

pub const FD_SETSIZE: ::size_t = 1024;

s! {
    pub struct fd_set {
        fds_bits: [u64; ::FD_SETSIZE / 64]
    }
}

// TODO

// cthread

s! {
    pub struct sem_t {
        pub count: u64
    }
}

// TODO

// tm

s! {
    pub struct tm {
        pub tm_sec: i32,
        pub tm_min: i32,
        pub tm_hour: i32,
        pub tm_mday: i32,
        pub tm_mon: i32,
        pub tm_year: i32,
        pub tm_wday: i32,
        pub tm_yday: i32,
        pub tm_isdst: i32,
        pub tm_gmtoff: i64,
        pub tm_zone: *const ::c_char,
    }
}

// TODO

// passwd

s! {
    pub struct passwd {
        pub pw_name: *mut ::c_char,
        pub pw_passwd: *mut ::c_char,
        pub pw_uid: u32,
        pub pw_gid: u32,
        pub pw_gecos: *mut ::c_char,
        pub pw_dir: *mut ::c_char,
        pub pw_shell: *mut ::c_char,
    }
}

//TODO
