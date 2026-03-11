//! # Rust Prelude
//!
//! Rust 的標準函式庫中包含了各式各樣的東西。然而，如果你必須手動匯入
//! 每一個你使用的項目，那會非常冗長。但匯入一大堆程式從未使用的東西
//! 也不好。需要取得一個平衡。
//!
//! *Prelude* 是 Rust 自動匯入每個 Rust 程式的項目清單。它被保持得盡可能小，
//! 並專注於幾乎每個 Rust 程式都會使用的東西，特別是 trait。
//!
//! # 其他 prelude
//!
//! Prelude 可以被視為一種讓使用多種型別更方便的模式。因此，你會在標準函式庫中
//! 找到其他 prelude，例如 [`std::io::prelude`]。Rust 生態系中的各種函式庫
//! 也可能定義自己的 prelude。
//!
//! [`std::io::prelude`]: crate::io::prelude
//!
//! 「the prelude」和這些其他 prelude 的區別在於，它們不會自動被 `use`，
//! 必須手動匯入。不過這仍然比逐一匯入所有組成元件來得容易。
//!
//! # Prelude 內容
//!
//! Prelude 中包含的項目取決於 crate 的版本（edition）。
//! 第一版 prelude 用於 Rust 2015 和 Rust 2018，位於 [`std::prelude::v1`]。
//! [`std::prelude::rust_2015`] 和 [`std::prelude::rust_2018`] 重新匯出此 prelude。
//! 它重新匯出以下項目：
//!
//! * <code>[std::marker]::{[Copy], [Send], [Sized], [Sync], [Unpin]}</code>，
//!   表示型別基本屬性的標記 trait。
//! * <code>[std::ops]::{[Fn], [FnMut], [FnOnce]}</code>，以及它們對應的
//!   非同步 trait，<code>[std::ops]::{[AsyncFn], [AsyncFnMut], [AsyncFnOnce]}</code>。
//! * <code>[std::ops]::[Drop]</code>，用於實作解構式。
//! * <code>[std::mem]::[drop]</code>，一個明確丟棄值的便利函式。
//! * <code>[std::mem]::{[size_of], [size_of_val]}</code>，取得型別或值的大小。
//! * <code>[std::mem]::{[align_of], [align_of_val]}</code>，取得型別或值的對齊。
//! * <code>[std::boxed]::[Box]</code>，一種在堆積上配置值的方式。
//! * <code>[std::borrow]::[ToOwned]</code>，定義了 [`to_owned`] 的轉換 trait，
//!   這是從借用型別建立擁有所有權型別的通用方法。
//! * <code>[std::clone]::[Clone]</code>，無處不在的 trait，定義了
//!   [`clone`][Clone::clone]，用於產生值的副本。
//! * <code>[std::cmp]::{[PartialEq], [PartialOrd], [Eq], [Ord]}</code>，
//!   比較 trait，實作了比較運算子，常見於 trait 約束中。
//! * <code>[std::convert]::{[AsRef], [AsMut], [Into], [From]}</code>，通用轉換，
//!   精明的 API 作者用來建立多載方法。
//! * <code>[std::default]::[Default]</code>，具有預設值的型別。
//! * <code>[std::iter]::{[Iterator], [Extend], [IntoIterator], [DoubleEndedIterator],
//!   [ExactSizeIterator]}</code>，各種疊代器。
//! * 大多數標準巨集。
//! * <code>[std::option]::[Option]::{[self][Option], [Some], [None]}</code>，
//!   一種表示值存在或不存在的型別。這個型別非常常用，其變體也被匯出。
//! * <code>[std::result]::[Result]::{[self][Result], [Ok], [Err]}</code>，
//!   一種用於可能成功或失敗的函式的型別。如同 [`Option`]，其變體也被匯出。
//! * <code>[std::string]::{[String], [ToString]}</code>，堆積上配置的字串。
//! * <code>[std::vec]::[Vec]</code>，可增長的、堆積上配置的向量。
//!
//! Rust 2021 使用的 prelude [`std::prelude::rust_2021`] 包含以上所有內容，
//! 並額外重新匯出：
//!
//! * <code>[std::convert]::{[TryFrom], [TryInto]}</code>。
//! * <code>[std::iter]::[FromIterator]</code>。
//!
//! Rust 2024 使用的 prelude [`std::prelude::rust_2024`] 包含以上所有內容，
//! 並額外重新匯出：
//!
//! * <code>[std::future]::{[Future], [IntoFuture]}</code>。
//!
//! [std::borrow]: crate::borrow
//! [std::boxed]: crate::boxed
//! [std::clone]: crate::clone
//! [std::cmp]: crate::cmp
//! [std::convert]: crate::convert
//! [std::default]: crate::default
//! [std::future]: crate::future
//! [std::iter]: crate::iter
//! [std::marker]: crate::marker
//! [std::mem]: crate::mem
//! [std::ops]: crate::ops
//! [std::option]: crate::option
//! [`std::prelude::v1`]: v1
//! [`std::prelude::rust_2015`]: rust_2015
//! [`std::prelude::rust_2018`]: rust_2018
//! [`std::prelude::rust_2021`]: rust_2021
//! [`std::prelude::rust_2024`]: rust_2024
//! [std::result]: crate::result
//! [std::slice]: crate::slice
//! [std::string]: crate::string
//! [std::vec]: mod@crate::vec
//! [`to_owned`]: crate::borrow::ToOwned::to_owned
//! [book-closures]: ../../book/ch13-01-closures.html
//! [book-dtor]: ../../book/ch15-03-drop.html
//! [book-enums]: ../../book/ch06-01-defining-an-enum.html
//! [book-iter]: ../../book/ch13-02-iterators.html
//! [Future]: crate::future::Future
//! [IntoFuture]: crate::future::IntoFuture

// No formatting: this file is nothing but re-exports, and their order is worth preserving.
#![cfg_attr(rustfmt, rustfmt::skip)]

#![stable(feature = "rust1", since = "1.0.0")]

pub mod v1;

/// Rust 標準函式庫的 2015 版本 prelude。
///
/// 詳情請參閱[模組層級文件](self)。
#[stable(feature = "prelude_2015", since = "1.55.0")]
pub mod rust_2015 {
    #[stable(feature = "prelude_2015", since = "1.55.0")]
    #[doc(no_inline)]
    pub use super::v1::*;
}

/// Rust 標準函式庫的 2018 版本 prelude。
///
/// 詳情請參閱[模組層級文件](self)。
#[stable(feature = "prelude_2018", since = "1.55.0")]
pub mod rust_2018 {
    #[stable(feature = "prelude_2018", since = "1.55.0")]
    #[doc(no_inline)]
    pub use super::v1::*;
}

/// Rust 標準函式庫的 2021 版本 prelude。
///
/// 詳情請參閱[模組層級文件](self)。
#[stable(feature = "prelude_2021", since = "1.55.0")]
pub mod rust_2021 {
    #[stable(feature = "prelude_2021", since = "1.55.0")]
    #[doc(no_inline)]
    pub use super::v1::*;

    #[stable(feature = "prelude_2021", since = "1.55.0")]
    #[doc(no_inline)]
    pub use core::prelude::rust_2021::*;

    // There are two different panic macros, one in `core` and one in `std`. They are slightly
    // different. For `std` we explicitly want the one defined in `std`.
    #[stable(feature = "prelude_2021", since = "1.55.0")]
    pub use super::v1::panic;
}

/// Rust 標準函式庫的 2024 版本 prelude。
///
/// 詳情請參閱[模組層級文件](self)。
#[stable(feature = "prelude_2024", since = "1.85.0")]
pub mod rust_2024 {
    #[stable(feature = "rust1", since = "1.0.0")]
    #[doc(no_inline)]
    pub use super::v1::*;

    #[stable(feature = "prelude_2024", since = "1.85.0")]
    #[doc(no_inline)]
    pub use core::prelude::rust_2024::*;

    // There are two different panic macros, one in `core` and one in `std`. They are slightly
    // different. For `std` we explicitly want the one defined in `std`.
    #[stable(feature = "prelude_2024", since = "1.85.0")]
    pub use super::v1::panic;
}

/// Rust 標準函式庫的 Future 版本 prelude。
///
/// 詳情請參閱[模組層級文件](self)。
#[doc(hidden)]
#[unstable(feature = "prelude_future", issue = "none")]
pub mod rust_future {
    #[stable(feature = "rust1", since = "1.0.0")]
    #[doc(no_inline)]
    pub use super::v1::*;

    #[unstable(feature = "prelude_next", issue = "none")]
    #[doc(no_inline)]
    pub use core::prelude::rust_future::*;

    // There are two different panic macros, one in `core` and one in `std`. They are slightly
    // different. For `std` we explicitly want the one defined in `std`.
    #[unstable(feature = "prelude_next", issue = "none")]
    pub use super::v1::panic;
}
