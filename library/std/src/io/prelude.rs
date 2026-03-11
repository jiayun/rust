//! I/O 預導入模組。
//!
//! 此模組的目的是透過在大量使用 I/O 的模組頂端加入萬用字元導入，
//! 來減少許多常用 I/O traits 的導入：
//!
//! ```
//! # #![allow(unused_imports)]
//! use std::io::prelude::*;
//! ```

#![stable(feature = "rust1", since = "1.0.0")]

#[stable(feature = "rust1", since = "1.0.0")]
pub use super::{BufRead, Read, Seek, Write};
