//! 一般 I/O 基本型別的 SOLID 特定擴充
//!
//! 如同原始指標，原始 SOLID Sockets 檔案描述符指向具有動態生命週期的資源，
//! 若其存活時間超過所指向的資源，可能懸空；若從無效值建立，則可能偽造。
//!
//! 本模組提供三種型別，以不同的所有權屬性來表示原始檔案描述符：
//! 原始、借用和擁有，它們類似於用於表示指標的型別：
//!
//! | 型別               | 類似於       |
//! | ------------------ | ------------ |
//! | [`RawFd`]          | `*const _`   |
//! | [`BorrowedFd<'a>`] | `&'a _`      |
//! | [`OwnedFd`]        | `Box<_>`     |
//!
//! 如同原始指標，`RawFd` 值是基本型別的值。在新程式碼中，
//! 對其進行 I/O 操作應被視為不安全的（類似於解引用它們）。
//! Rust 並非一直都提供此指導方針，因此 Rust 生態系統中的現有程式碼
//! 通常不將 `RawFd` 的使用標記為 unsafe。一旦 `io_safety` 功能穩定，
//! 將鼓勵程式庫進行遷移，方法是對解引用 `RawFd` 值的 API 新增 `unsafe`，
//! 或改用 `BorrowedFd` 或 `OwnedFd`。
//!
//! 如同參考，`BorrowedFd` 值與生命週期綁定，以確保它們不會
//! 比其所指向的資源存活更久。這些是安全的。`BorrowedFd` 值可用於
//! 提供對任何系統呼叫的安全存取的 API，但以下情況除外：
//!
//!  - `close`，因為這會結束資源的動態生命週期，
//!    而不結束檔案描述符的生命週期。
//!
//!  - `dup2`/`dup3` 的第二個參數，因為此參數會被關閉並分配新的資源，
//!    這可能會破壞其他使用該檔案描述符的程式碼的假設。
//!
//! `BorrowedFd` 值可用於提供對 `dup` 系統呼叫的安全存取的 API，
//! 因此實作 `AsFd` 或 `From<OwnedFd>` 的型別不應假設它們始終
//! 對底層檔案描述具有獨佔存取權。
//!
//! 如同 box，`OwnedFd` 值在概念上擁有它們所指向的資源，
//! 並在 drop 時釋放（關閉）它。
//!
//! [`BorrowedFd<'a>`]: crate::os::solid::io::BorrowedFd

#![unstable(feature = "solid_ext", issue = "none")]

use crate::marker::PhantomData;
use crate::mem::ManuallyDrop;
use crate::sys::{AsInner, FromInner, IntoInner};
use crate::{fmt, io, net, sys};

/// 原始檔案描述符。
pub type RawFd = i32;

// The max of this is -2, in two's complement. -1 is `SOLID_NET_INVALID_FD`.
type ValidRawFd = core::num::niche_types::NotAllOnes<RawFd>;

/// 借用的 SOLID Sockets 檔案描述符。
///
/// 此型別具有生命週期參數，用於將其與擁有該 socket 的某物之生命週期綁定。
///
/// 此型別使用 `repr(transparent)` 並具有主機檔案描述符的表示形式，
/// 因此可在 FFI 中作為 socket 參數傳遞的地方使用，它不會被捕獲或消耗，
/// 且其值永遠不為 `SOLID_NET_INVALID_FD`。
///
/// 此型別的 `.to_owned()` 實作回傳另一個 `BorrowedFd` 而非 `OwnedFd`。
/// 它只是對原始 socket 進行簡單複製，然後在相同生命週期下借用。
#[derive(Copy, Clone)]
#[repr(transparent)]
#[rustc_nonnull_optimization_guaranteed]
pub struct BorrowedFd<'socket> {
    fd: ValidRawFd,
    _phantom: PhantomData<&'socket OwnedFd>,
}

/// 擁有的 SOLID Sockets 檔案描述符。
///
/// 此型別在 drop 時關閉檔案描述符。
///
/// 此型別使用 `repr(transparent)` 並具有主機檔案描述符的表示形式，
/// 因此可在 FFI 中作為 socket 參數傳遞的地方使用，它不會被捕獲或消耗，
/// 且其值永遠不為 `SOLID_NET_INVALID_FD`。
#[repr(transparent)]
#[rustc_nonnull_optimization_guaranteed]
pub struct OwnedFd {
    fd: ValidRawFd,
}

impl BorrowedFd<'_> {
    /// 回傳持有給定原始檔案描述符的 `BorrowedFd`。
    ///
    /// # 安全性
    ///
    /// `fd` 所指向的資源必須在回傳的 `BorrowedFd` 的整個生命週期內保持開啟，
    /// 且其值不得為 `SOLID_NET_INVALID_FD`。
    #[inline]
    #[track_caller]
    pub const unsafe fn borrow_raw(fd: RawFd) -> Self {
        Self { fd: ValidRawFd::new(fd).expect("fd != -1"), _phantom: PhantomData }
    }
}

impl OwnedFd {
    /// 建立一個新的 `OwnedFd` 實例，與現有的 `OwnedFd` 實例共享相同的底層檔案描述。
    pub fn try_clone(&self) -> io::Result<Self> {
        self.as_fd().try_clone_to_owned()
    }
}

impl BorrowedFd<'_> {
    /// 建立一個新的 `OwnedFd` 實例，與現有的 `BorrowedFd` 實例共享相同的底層檔案描述。
    pub fn try_clone_to_owned(&self) -> io::Result<OwnedFd> {
        let fd = sys::net::cvt(unsafe { crate::sys::abi::sockets::dup(self.as_raw_fd()) })?;
        Ok(unsafe { OwnedFd::from_raw_fd(fd) })
    }
}

impl AsRawFd for BorrowedFd<'_> {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        self.fd.as_inner()
    }
}

impl AsRawFd for OwnedFd {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        self.fd.as_inner()
    }
}

impl IntoRawFd for OwnedFd {
    #[inline]
    fn into_raw_fd(self) -> RawFd {
        ManuallyDrop::new(self).fd.as_inner()
    }
}

impl FromRawFd for OwnedFd {
    /// 從給定的原始檔案描述符構造 `Self` 的新實例。
    ///
    /// # 安全性
    ///
    /// `fd` 所指向的資源必須是已開啟的，且適合承擔所有權。
    /// 該資源除了 `close` 之外不得需要任何清理工作。
    #[inline]
    #[track_caller]
    unsafe fn from_raw_fd(fd: RawFd) -> Self {
        Self { fd: ValidRawFd::new(fd).expect("fd != -1") }
    }
}

impl Drop for OwnedFd {
    #[inline]
    fn drop(&mut self) {
        unsafe { crate::sys::abi::sockets::close(self.fd.as_inner()) };
    }
}

impl fmt::Debug for BorrowedFd<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BorrowedFd").field("fd", &self.fd).finish()
    }
}

impl fmt::Debug for OwnedFd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnedFd").field("fd", &self.fd).finish()
    }
}

macro_rules! impl_is_terminal {
    ($($t:ty),*$(,)?) => {$(
        #[unstable(feature = "sealed", issue = "none")]
        impl crate::sealed::Sealed for $t {}

        #[stable(feature = "is_terminal", since = "1.70.0")]
        impl io::IsTerminal for $t {
            #[inline]
            fn is_terminal(&self) -> bool {
                crate::sys::io::is_terminal(self)
            }
        }
    )*}
}

impl_is_terminal!(BorrowedFd<'_>, OwnedFd);

/// 從底層物件借用 SOLID Sockets 檔案描述符的特徵。
pub trait AsFd {
    /// 借用檔案描述符。
    fn as_fd(&self) -> BorrowedFd<'_>;
}

impl<T: AsFd> AsFd for &T {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        T::as_fd(self)
    }
}

impl<T: AsFd> AsFd for &mut T {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        T::as_fd(self)
    }
}

impl AsFd for BorrowedFd<'_> {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        *self
    }
}

impl AsFd for OwnedFd {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        // Safety: `OwnedFd` and `BorrowedFd` have the same validity
        // invariants, and the `BorrowedFd` is bounded by the lifetime
        // of `&self`.
        unsafe { BorrowedFd::borrow_raw(self.as_raw_fd()) }
    }
}

macro_rules! impl_owned_fd_traits {
    ($($t:ident)*) => {$(
        impl AsFd for net::$t {
            #[inline]
            fn as_fd(&self) -> BorrowedFd<'_> {
                self.as_inner().socket().as_fd()
            }
        }

        impl From<net::$t> for OwnedFd {
            #[inline]
            fn from(socket: net::$t) -> OwnedFd {
                socket.into_inner().into_socket().into_inner()
            }
        }

        impl From<OwnedFd> for net::$t {
            #[inline]
            fn from(owned_fd: OwnedFd) -> Self {
                Self::from_inner(FromInner::from_inner(FromInner::from_inner(owned_fd)))
            }
        }
    )*};
}
impl_owned_fd_traits! { TcpStream TcpListener UdpSocket }

/// 此實作允許在 Arc 上實作需要 `AsFd` 的特徵。
/// ```
/// # #[cfg(target_os = "solid_asp3")] mod group_cfg {
/// # use std::os::solid::io::AsFd;
/// use std::net::UdpSocket;
/// use std::sync::Arc;
///
/// trait MyTrait: AsFd {}
/// impl MyTrait for Arc<UdpSocket> {}
/// impl MyTrait for Box<UdpSocket> {}
/// # }
/// ```
impl<T: AsFd> AsFd for crate::sync::Arc<T> {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        (**self).as_fd()
    }
}

impl<T: AsFd> AsFd for crate::rc::Rc<T> {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        (**self).as_fd()
    }
}

impl<T: AsFd> AsFd for Box<T> {
    #[inline]
    fn as_fd(&self) -> BorrowedFd<'_> {
        (**self).as_fd()
    }
}

/// 從底層物件提取原始 SOLID Sockets 檔案描述符的特徵。
pub trait AsRawFd {
    /// 提取原始檔案描述符。
    ///
    /// 此方法**不會**將原始檔案描述符的所有權轉移給呼叫者。
    /// 描述符僅在原始物件尚未被銷毀時才保證有效。
    fn as_raw_fd(&self) -> RawFd;
}

/// 表達從原始檔案描述符構造物件能力的特徵。
pub trait FromRawFd {
    /// 從給定的原始檔案描述符構造 `Self` 的新實例。
    ///
    /// 此函式通常用於**消耗**指定檔案描述符的所有權。
    /// 以此方式使用時，回傳的物件將負責在其離開作用域時關閉該描述符。
    ///
    /// 不過，消耗所有權並非嚴格必要。請使用
    /// [`From<OwnedFd>::from`][From<OwnedFd>::from] 實作以取得嚴格消耗所有權的 API。
    ///
    /// # 安全性
    ///
    /// 傳入的 `fd` 必須是[擁有的檔案描述符][io-safety]；
    /// 特別地，它必須是已開啟的。
    ///
    /// [io-safety]: io#io-safety
    unsafe fn from_raw_fd(fd: RawFd) -> Self;
}

/// 表達消耗物件並取得其原始檔案描述符所有權能力的特徵。
pub trait IntoRawFd {
    /// 消耗此物件，回傳底層的原始檔案描述符。
    ///
    /// 此函式將底層檔案描述符的**所有權轉移**給呼叫者。
    /// 呼叫者將成為該檔案描述符的唯一擁有者，
    /// 並必須在不再需要時將其關閉。
    #[must_use = "losing the raw file descriptor may leak resources"]
    fn into_raw_fd(self) -> RawFd;
}

#[stable(feature = "raw_fd_reflexive_traits", since = "1.48.0")]
impl AsRawFd for RawFd {
    #[inline]
    fn as_raw_fd(&self) -> RawFd {
        *self
    }
}
#[stable(feature = "raw_fd_reflexive_traits", since = "1.48.0")]
impl IntoRawFd for RawFd {
    #[inline]
    fn into_raw_fd(self) -> RawFd {
        self
    }
}
#[stable(feature = "raw_fd_reflexive_traits", since = "1.48.0")]
impl FromRawFd for RawFd {
    #[inline]
    unsafe fn from_raw_fd(fd: RawFd) -> RawFd {
        fd
    }
}

macro_rules! impl_as_raw_fd {
    ($($t:ident)*) => {$(
        #[stable(feature = "rust1", since = "1.0.0")]
        impl AsRawFd for net::$t {
            #[inline]
            fn as_raw_fd(&self) -> RawFd {
                self.as_inner().socket().as_raw_fd()
            }
        }
    )*};
}
impl_as_raw_fd! { TcpStream TcpListener UdpSocket }

macro_rules! impl_from_raw_fd {
    ($($t:ident)*) => {$(
        #[stable(feature = "from_raw_os", since = "1.1.0")]
        impl FromRawFd for net::$t {
            #[inline]
            unsafe fn from_raw_fd(fd: RawFd) -> net::$t {
                let socket = unsafe { sys::net::Socket::from_raw_fd(fd) };
                net::$t::from_inner(sys::net::$t::from_inner(socket))
            }
        }
    )*};
}
impl_from_raw_fd! { TcpStream TcpListener UdpSocket }

macro_rules! impl_into_raw_fd {
    ($($t:ident)*) => {$(
        #[stable(feature = "into_raw_os", since = "1.4.0")]
        impl IntoRawFd for net::$t {
            #[inline]
            fn into_raw_fd(self) -> RawFd {
                self.into_inner().into_socket().into_raw_fd()
            }
        }
    )*};
}
impl_into_raw_fd! { TcpStream TcpListener UdpSocket }
