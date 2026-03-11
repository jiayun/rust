//! 集合型別。
//!
//! Rust 的標準集合函式庫提供了最常見通用程式設計資料結構的高效實作。
//! 透過使用標準實作，兩個函式庫應該能夠在不需要大量資料轉換的情況下進行溝通。
//!
//! 先說結論：你大概只需要用 [`Vec`] 或 [`HashMap`]。
//! 這兩個集合涵蓋了大多數通用資料儲存和處理的使用情境。
//! 它們在各自的工作上表現卓越。標準函式庫中的其他集合都有特定的使用情境，
//! 在那些情境下它們是最佳選擇，但相比之下這些情境幾乎可說是*小眾*的。
//! 即使 `Vec` 和 `HashMap` 在技術上不是最佳選擇，它們作為起步也足夠好了。
//!
//! Rust 的集合可以分為四大類：
//!
//! * 序列：[`Vec`]、[`VecDeque`]、[`LinkedList`]
//! * 映射：[`HashMap`]、[`BTreeMap`]
//! * 集合：[`HashSet`]、[`BTreeSet`]
//! * 其他：[`BinaryHeap`]
//!
//! # 何時該使用哪種集合？
//!
//! 以下是何時應考慮使用各集合的高階快速摘要。
//! 各集合的優缺點詳細討論可以在它們各自的文件頁面中找到。
//!
//! ### 使用 [`Vec`] 的時機：
//! * 你想收集項目以便稍後處理或傳送到其他地方，
//!   且不在意儲存的實際值有什麼屬性。
//! * 你想要一個特定順序的元素序列，且只會在尾端（或接近尾端）附加。
//! * 你想要一個堆疊。
//! * 你想要一個可調整大小的陣列。
//! * 你想要一個在堆積上配置的陣列。
//!
//! ### 使用 [`VecDeque`] 的時機：
//! * 你想要一個支援在序列兩端高效插入的 [`Vec`]。
//! * 你想要一個佇列。
//! * 你想要一個雙端佇列（deque）。
//!
//! ### 使用 [`LinkedList`] 的時機：
//! * 你想要一個大小未知的 [`Vec`] 或 [`VecDeque`]，且無法容忍攤銷成本。
//! * 你想要高效地分割和附加串列。
//! * 你*絕對*確定你*真的*、*確實*想要一個雙向連結串列。
//!
//! ### 使用 [`HashMap`] 的時機：
//! * 你想要將任意鍵與任意值關聯。
//! * 你想要一個快取。
//! * 你想要一個映射，不需要額外功能。
//!
//! ### 使用 [`BTreeMap`] 的時機：
//! * 你想要一個按鍵排序的映射。
//! * 你想要能夠按需取得一個範圍的項目。
//! * 你對最小或最大的鍵值對感興趣。
//! * 你想要找到比某值小或大的最大或最小鍵。
//!
//! ### 使用任何 `Map` 的 `Set` 變體的時機：
//! * 你只想記住你見過哪些鍵。
//! * 沒有有意義的值可以與你的鍵關聯。
//! * 你只想要一個集合。
//!
//! ### 使用 [`BinaryHeap`] 的時機：
//!
//! * 你想要儲存一堆元素，但在任何時候只想處理「最大」或「最重要」的那個。
//! * 你想要一個優先佇列。
//!
//! # 效能
//!
//! 為工作選擇正確的集合需要了解每個集合擅長什麼。在此我們簡要總結不同集合
//! 在某些重要操作上的效能。更多詳情請參閱各型別的文件，並注意實際方法名稱
//! 在某些集合上可能與下表不同。
//!
//! 在整份文件中，我們將遵循以下操作表示慣例：
//!
//! * 集合的大小以 `n` 表示。
//! * 如果涉及第二個集合，其大小以 `m` 表示。
//! * 項目索引以 `i` 表示。
//! * 具有*攤銷*成本的操作以 `*` 後綴標示。
//! * 具有*期望*成本的操作以 `~` 後綴標示。
//!
//! 呼叫向集合新增元素的操作偶爾會需要調整集合大小——
//! 一個額外的操作，耗時 *O*(*n*)。
//!
//! *攤銷*成本的計算考慮了*在足夠大量的操作序列中*此類調整大小操作的時間成本。
//! 由於集合調整大小的偶發性質，單一操作可能更快或更慢，
//! 但每次操作的平均成本將趨近於攤銷成本。
//!
//! Rust 的集合永遠不會自動縮小，因此移除操作不會被攤銷。
//!
//! [`HashMap`] 使用*期望*成本。理論上 [`HashMap`] 可能（儘管極不可能）
//! 經歷比期望成本差得多的效能。這是由於雜湊的機率性質——
//! 即有可能對某些輸入鍵產生重複的雜湊值，需要額外的計算來修正。
//!
//! ## 集合操作的成本
//!
//!
//! |                | get(i)                 | insert(i)               | remove(i)              | append(Vec(m))    | split_off(i)           | range           | append       |
//! |----------------|------------------------|-------------------------|------------------------|-------------------|------------------------|-----------------|--------------|
//! | [`Vec`]        | *O*(1)                 | *O*(*n*-*i*)*           | *O*(*n*-*i*)           | *O*(*m*)*         | *O*(*n*-*i*)           | N/A             | N/A          |
//! | [`VecDeque`]   | *O*(1)                 | *O*(min(*i*, *n*-*i*))* | *O*(min(*i*, *n*-*i*)) | *O*(*m*)*         | *O*(min(*i*, *n*-*i*)) | N/A             | N/A          |
//! | [`LinkedList`] | *O*(min(*i*, *n*-*i*)) | *O*(min(*i*, *n*-*i*))  | *O*(min(*i*, *n*-*i*)) | *O*(1)            | *O*(min(*i*, *n*-*i*)) | N/A             | N/A          |
//! | [`HashMap`]    | *O*(1)~                | *O*(1)~*                | *O*(1)~                | N/A               | N/A                    | N/A             | N/A          |
//! | [`BTreeMap`]   | *O*(log(*n*))          | *O*(log(*n*))           | *O*(log(*n*))          | N/A               | N/A                    | *O*(log(*n*))   | *O*(*n*+*m*) |
//!
//! 請注意，在效能相當的情況下，[`Vec`] 通常會比 [`VecDeque`] 快，
//! 而 [`VecDeque`] 通常會比 [`LinkedList`] 快。
//!
//! 對於集合（Set），所有操作的成本與對應的映射（Map）操作相同。
//!
//! # 正確且高效地使用集合
//!
//! 當然，知道哪個集合適合工作並不能立即讓你正確使用它。以下是一些關於
//! 高效且正確使用標準集合的快速提示。如果你對如何使用特定集合感興趣，
//! 請查閱其文件以獲得詳細討論和程式碼範例。
//!
//! ## 容量管理
//!
//! 許多集合提供了多個涉及「容量」的建構式和方法。這些集合通常建立在陣列之上。
//! 理想情況下，這個陣列的大小應該剛好能容納集合中儲存的元素，
//! 但讓集合這樣做會非常沒有效率。如果後備陣列始終是剛好的大小，
//! 那麼每次插入元素時，集合都必須增長陣列來容納它。
//! 由於大多數電腦上記憶體配置和管理的方式，這幾乎肯定需要配置一個全新的陣列，
//! 並將舊陣列中的每個元素都複製到新陣列中。
//! 希望你能看出在每次操作都這樣做是多麼沒有效率。
//!
//! 因此，大多數集合使用*攤銷*配置策略。它們通常讓自己保有相當多的未佔用空間，
//! 這樣只需要偶爾增長。當它們增長時，會配置一個大得多的陣列來移動元素，
//! 這樣需要再次增長的時間就會延後很多。雖然這個策略通常很好，
//! 但如果集合*永遠*不需要調整其後備陣列的大小會更好。
//! 不幸的是，集合本身沒有足夠的資訊來自行做到這一點。
//! 因此，需要我們程式設計師給它提示。
//!
//! 任何 `with_capacity` 建構式都會指示集合為指定數量的元素配置足夠的空間。
//! 理想情況下這會剛好是那麼多元素，但某些實作細節可能會阻止這一點。
//! 詳情請參閱特定集合的文件。一般來說，當你確切知道將插入多少元素，
//! 或至少有該數量的合理上界時，使用 `with_capacity`。
//!
//! 當預期會有大量元素湧入時，可以使用 `reserve` 系列方法來提示集合
//! 應該為即將到來的項目準備多少空間。與 `with_capacity` 一樣，
//! 這些方法的確切行為取決於特定的集合。
//!
//! 為了最佳效能，集合通常會避免自行縮小。如果你認為集合不會很快再包含更多元素，
//! 或者確實需要釋放記憶體，`shrink_to_fit` 方法會提示集合將後備陣列
//! 縮小到能容納其元素的最小大小。
//!
//! 最後，如果你對集合的實際容量感興趣，大多數集合提供了 `capacity` 方法
//! 來按需查詢此資訊。這對於除錯目的或搭配 `reserve` 方法使用都很有用。
//!
//! ## 疊代器
//!
//! [疊代器][crate::iter]是 Rust 標準函式庫中廣泛使用的強大且穩健的機制。
//! 疊代器以通用、安全、高效且方便的方式提供一系列的值。
//! 疊代器的內容通常是*惰性*求值的，因此只有實際需要的值才會被產生，
//! 且不需要配置記憶體來暫時儲存它們。疊代器主要透過 `for` 迴圈來消費，
//! 儘管許多函式也在需要集合或值序列的地方接受疊代器。
//!
//! 所有標準集合都提供了多個疊代器來對其內容進行批量操作。
//! 幾乎每個集合都應提供的三個主要疊代器是 `iter`、`iter_mut` 和 `into_iter`。
//! 在提供它們會不健全或不合理的集合上，某些疊代器不會被提供。
//!
//! `iter` 以最「自然」的順序提供集合所有內容的不可變參照疊代器。
//! 對於序列集合如 [`Vec`]，這意味著項目將按索引遞增順序產生，從 0 開始。
//! 對於有序集合如 [`BTreeMap`]，這意味著項目將按排序順序產生。
//! 對於無序集合如 [`HashMap`]，項目將按內部表示最方便的順序產生。
//! 這非常適合讀取集合的所有內容。
//!
//! ```
//! let vec = vec![1, 2, 3, 4];
//! for x in vec.iter() {
//!    println!("vec contained {x:?}");
//! }
//! ```
//!
//! `iter_mut` 以與 `iter` 相同的順序提供*可變*參照的疊代器。
//! 這非常適合修改集合的所有內容。
//!
//! ```
//! let mut vec = vec![1, 2, 3, 4];
//! for x in vec.iter_mut() {
//!    *x += 1;
//! }
//! ```
//!
//! `into_iter` 將實際集合轉換為按值疊代其內容的疊代器。
//! 這在不再需要集合本身，而在其他地方需要其值時非常有用。
//! 使用 `extend` 搭配 `into_iter` 是將一個集合的內容移動到另一個集合的主要方式。
//! `extend` 會自動呼叫 `into_iter`，並接受任何 <code>T: [IntoIterator]</code>。
//! 在疊代器上呼叫 `collect` 也是將一個集合轉換為另一個集合的好方法。
//! 這兩個方法都應在內部使用前一節討論的容量管理工具，以盡可能高效地完成操作。
//!
//! ```
//! let mut vec1 = vec![1, 2, 3, 4];
//! let vec2 = vec![10, 20, 30, 40];
//! vec1.extend(vec2);
//! ```
//!
//! ```
//! use std::collections::VecDeque;
//!
//! let vec = [1, 2, 3, 4];
//! let buf: VecDeque<_> = vec.into_iter().collect();
//! ```
//!
//! 疊代器還提供了一系列*轉接器*方法，用於對序列執行常見操作。
//! 轉接器中包括函式程式設計中常用的 `map`、`fold`、`skip` 和 `take`。
//! 對集合來說特別有用的是 `rev` 轉接器，它可以反轉任何支援此操作的疊代器。
//! 大多數集合提供可反轉的疊代器，作為以反向順序疊代它們的方式。
//!
//! ```
//! let vec = vec![1, 2, 3, 4];
//! for x in vec.iter().rev() {
//!    println!("vec contained {x:?}");
//! }
//! ```
//!
//! 其他一些集合方法也會回傳疊代器來產生一系列結果，
//! 但避免配置整個集合來儲存結果。這提供了最大的靈活性，
//! 因為可以呼叫 [`collect`][crate::iter::Iterator::collect] 或
//! [`extend`][crate::iter::Extend::extend] 來將序列「導入」到任何集合中。
//! 否則，也可以用 `for` 迴圈疊代序列。
//! 疊代器也可以在部分使用後被丟棄，防止計算未使用的項目。
//!
//! ## 項目（Entry）
//!
//! `entry` API 旨在提供一種高效的機制，根據鍵是否存在來有條件地操作映射的內容。
//! 其主要的使用情境是提供高效的累加器映射。例如，如果想要維護每個鍵被看到次數
//! 的計數，就需要根據這是否是第一次看到該鍵來執行一些條件邏輯。
//! 通常，這需要先 `find` 再 `insert`，實際上在每次插入時都重複了搜尋的工作。
//!
//! 當使用者呼叫 `map.entry(key)` 時，映射會搜尋該鍵，然後產生 `Entry` 列舉的
//! 一個變體。
//!
//! 如果產生了 `Vacant(entry)`，則該鍵*未被*找到。在這種情況下，
//! 唯一有效的操作是將一個值 `insert` 到該項目中。完成後，
//! 空項目會被消費並轉換為指向被插入值的可變參照。
//! 這允許在搜尋本身的生命週期之外進一步操作該值。
//! 如果無論值是否剛被插入都需要對值執行複雜邏輯，這就很有用。
//!
//! 如果產生了 `Occupied(entry)`，則該鍵*已被*找到。在這種情況下，
//! 使用者有幾個選項：可以 `get`、`insert` 或 `remove` 已佔用項目的值。
//! 此外，還可以將已佔用項目轉換為指向其值的可變參照，
//! 與空項目的 `insert` 情況形成對稱。
//!
//! ### 範例
//!
//! 以下是使用 `entry` 的兩種主要方式。首先，一個對值執行簡單邏輯的範例。
//!
//! #### 計算字串中每個字元出現的次數
//!
//! ```
//! use std::collections::btree_map::BTreeMap;
//!
//! let mut count = BTreeMap::new();
//! let message = "she sells sea shells by the sea shore";
//!
//! for c in message.chars() {
//!     *count.entry(c).or_insert(0) += 1;
//! }
//!
//! assert_eq!(count.get(&'s'), Some(&8));
//!
//! println!("Number of occurrences of each character");
//! for (char, count) in &count {
//!     println!("{char}: {count}");
//! }
//! ```
//!
//! 當要對值執行的邏輯更複雜時，我們可以簡單地使用 `entry` API
//! 來確保值已被初始化，然後再執行後續邏輯。
//!
//! #### 追蹤酒吧顧客的醉酒程度
//!
//! ```
//! use std::collections::btree_map::BTreeMap;
//!
//! // A client of the bar. They have a blood alcohol level.
//! struct Person { blood_alcohol: f32 }
//!
//! // All the orders made to the bar, by client ID.
//! let orders = vec![1, 2, 1, 2, 3, 4, 1, 2, 2, 3, 4, 1, 1, 1];
//!
//! // Our clients.
//! let mut blood_alcohol = BTreeMap::new();
//!
//! for id in orders {
//!     // If this is the first time we've seen this customer, initialize them
//!     // with no blood alcohol. Otherwise, just retrieve them.
//!     let person = blood_alcohol.entry(id).or_insert(Person { blood_alcohol: 0.0 });
//!
//!     // Reduce their blood alcohol level. It takes time to order and drink a beer!
//!     person.blood_alcohol *= 0.9;
//!
//!     // Check if they're sober enough to have another beer.
//!     if person.blood_alcohol > 0.3 {
//!         // Too drunk... for now.
//!         println!("Sorry {id}, I have to cut you off");
//!     } else {
//!         // Have another!
//!         person.blood_alcohol += 0.1;
//!     }
//! }
//! ```
//!
//! # 插入與複雜鍵
//!
//! 如果我們有一個更複雜的鍵，呼叫 `insert` 不會更新鍵的值。例如：
//!
//! ```
//! use std::cmp::Ordering;
//! use std::collections::BTreeMap;
//! use std::hash::{Hash, Hasher};
//!
//! #[derive(Debug)]
//! struct Foo {
//!     a: u32,
//!     b: &'static str,
//! }
//!
//! // we will compare `Foo`s by their `a` value only.
//! impl PartialEq for Foo {
//!     fn eq(&self, other: &Self) -> bool { self.a == other.a }
//! }
//!
//! impl Eq for Foo {}
//!
//! // we will hash `Foo`s by their `a` value only.
//! impl Hash for Foo {
//!     fn hash<H: Hasher>(&self, h: &mut H) { self.a.hash(h); }
//! }
//!
//! impl PartialOrd for Foo {
//!     fn partial_cmp(&self, other: &Self) -> Option<Ordering> { self.a.partial_cmp(&other.a) }
//! }
//!
//! impl Ord for Foo {
//!     fn cmp(&self, other: &Self) -> Ordering { self.a.cmp(&other.a) }
//! }
//!
//! let mut map = BTreeMap::new();
//! map.insert(Foo { a: 1, b: "baz" }, 99);
//!
//! // We already have a Foo with an a of 1, so this will be updating the value.
//! map.insert(Foo { a: 1, b: "xyz" }, 100);
//!
//! // The value has been updated...
//! assert_eq!(map.values().next().unwrap(), &100);
//!
//! // ...but the key hasn't changed. b is still "baz", not "xyz".
//! assert_eq!(map.keys().next().unwrap().b, "baz");
//! ```

#![stable(feature = "rust1", since = "1.0.0")]

#[stable(feature = "try_reserve", since = "1.57.0")]
pub use alloc_crate::collections::TryReserveError;
#[unstable(
    feature = "try_reserve_kind",
    reason = "Uncertain how much info should be exposed",
    issue = "48043"
)]
pub use alloc_crate::collections::TryReserveErrorKind;
#[stable(feature = "rust1", since = "1.0.0")]
pub use alloc_crate::collections::{BTreeMap, BTreeSet, BinaryHeap};
#[stable(feature = "rust1", since = "1.0.0")]
pub use alloc_crate::collections::{LinkedList, VecDeque};
#[stable(feature = "rust1", since = "1.0.0")]
pub use alloc_crate::collections::{binary_heap, btree_map, btree_set};
#[stable(feature = "rust1", since = "1.0.0")]
pub use alloc_crate::collections::{linked_list, vec_deque};

#[stable(feature = "rust1", since = "1.0.0")]
#[doc(inline)]
pub use self::hash_map::HashMap;
#[stable(feature = "rust1", since = "1.0.0")]
#[doc(inline)]
pub use self::hash_set::HashSet;
#[stable(feature = "rust1", since = "1.0.0")]
// FIXME(#82080) The deprecation here is only theoretical, and does not actually produce a warning.
#[deprecated(note = "moved to `std::ops::Bound`", since = "1.26.0")]
#[doc(hidden)]
pub use crate::ops::Bound;

mod hash;

#[stable(feature = "rust1", since = "1.0.0")]
pub mod hash_map {
    //! 使用二次探測和 SIMD 查找實作的雜湊映射。
    #[stable(feature = "rust1", since = "1.0.0")]
    pub use super::hash::map::*;
    #[stable(feature = "hashmap_build_hasher", since = "1.7.0")]
    pub use crate::hash::random::DefaultHasher;
    #[stable(feature = "hashmap_build_hasher", since = "1.7.0")]
    pub use crate::hash::random::RandomState;
}

#[stable(feature = "rust1", since = "1.0.0")]
pub mod hash_set {
    //! 以 `HashMap`（值為 `()`）實作的雜湊集合。
    #[stable(feature = "rust1", since = "1.0.0")]
    pub use super::hash::set::*;
}
