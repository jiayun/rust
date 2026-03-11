//! 透過原始指標手動管理記憶體。
//!
//! *[另請參閱指標基本型別][pointer]。*
//!
//! # 安全性
//!
//! 此模組中許多函式接受原始指標作為參數，並從中讀取或寫入。為使這些操作
//! 安全，這些指標必須對給定的存取是*有效的*。指標是否有效取決於其用途
//!（讀取或寫入），以及所存取的記憶體範圍（即讀取/寫入多少位元組）——
//! 詢問「此指標是否有效」毫無意義；必須問「此指標對給定的存取是否有效」。
//! 大多數函式使用 `*mut T` 和 `*const T` 僅存取單一值，在這種情況下，
//! 文件省略大小並隱式假設為 `size_of::<T>()` 個位元組。
//!
//! 有效性的精確規則尚未確定。目前提供的保證非常有限：
//!
//! * 對於[零大小][zst]的記憶體存取，*每個*指標都是有效的，包括[空指標][null]。
//!   以下要點僅涉及非零大小的存取。
//! * [空指標][null]*永遠*無效。
//! * 要使指標有效，指標必須是*可解參考的*，但這是必要條件而非充分條件。
//!   指標的[來源][provenance]用於確定它衍生自哪個[配置][allocation]；
//!   若從指標開始的給定大小的記憶體範圍完全包含在該配置的邊界內，
//!   則指標是可解參考的。請注意，在 Rust 中，每個（堆疊配置的）變數
//!   都被視為獨立的配置。
//! * 此模組中函式執行的所有存取在[原子操作][atomic operations]用於執行緒間
//!   同步的意義上均為*非原子*的。這意味著從不同執行緒並發存取同一位置是
//!   未定義行為，除非兩次存取都只從記憶體讀取。請注意，這明確包括
//!   [`read_volatile`] 和 [`write_volatile`]：揮發性存取不能用於執行緒間同步，
//!   無論它們是否在 Rust 記憶體上操作。
//! * 將參考轉型為指標的結果，在底層配置存活且沒有參考（僅原始指標）
//!   用於存取相同記憶體的情況下有效。也就是說，參考和指標存取不能交錯。
//!
//! 這些公理，加上謹慎使用 [`offset`] 進行指標算術，
//! 足以在 unsafe 程式碼中正確實作許多有用的東西。隨著[別名][aliasing]規則的確定，
//! 最終將提供更強的保證。更多資訊請參閱[書籍][book]以及
//! 參考手冊中專門討論[未定義行為][ub]的章節。
//!
//! 若指標對任何非零大小的存取均無效，我們稱該指標為「懸垂」指標。
//! 這意味著越界指標、指向已釋放記憶體的指標、空指標，以及使用
//! [`NonNull::dangling`] 建立的指標都是懸垂指標。
//!
//! ## 對齊
//!
//! 如上定義的有效原始指標不一定是正確對齊的（「正確」對齊由被指向型別定義，
//! 即 `*const T` 必須對齊到 `align_of::<T>()`）。但是，大多數函式要求其
//! 參數正確對齊，並且會在文件中明確說明此要求。值得注意的例外是
//! [`read_unaligned`] 和 [`write_unaligned`]。
//!
//! 當函式要求正確對齊時，即使存取大小為 0（即即使實際上未碰觸記憶體），
//! 也需要如此。在這種情況下請考慮使用 [`NonNull::dangling`]。
//!
//! ## 指標到參考的轉換
//!
//! 將指標轉換為參考時（例如透過 `&*ptr` 或 `&mut *ptr`），
//! 必須遵守幾個規則：
//!
//! * 指標必須正確對齊。
//!
//! * 它必須是非空的。
//!
//! * 它必須在上述意義上是「可解參考的」。
//!
//! * 指標必須指向型別 `T` 的[有效值][valid value]。
//!
//! * 您必須執行 Rust 的別名規則。確切的別名規則尚未確定，所以我們
//!   在這裡只給出一個粗略的概述。規則還取決於是建立可變還是共享參考。
//!   * 建立可變參考時，在此參考存在期間，它所指向的記憶體不得透過
//!     任何不是從此參考衍生的其他指標或參考進行存取（讀取或寫入）。
//!   * 建立共享參考時，在此參考存在期間，它所指向的記憶體不得被修改
//!    （除非在 `UnsafeCell` 內部）。
//!
//! 若指標遵守所有這些規則，則稱其為
//! *可轉換為（可變或共享）參考的指標*。
// ^ we use this term instead of saying that the produced reference must
// be valid, as the validity of a reference is easily confused for the
// validity of the thing it refers to, and while the two concepts are
// closely related, they are not identical.
//!
//! 即使結果未被使用，這些規則也適用！
//!（關於已初始化的部分尚未完全確定，但在確定之前，唯一安全的方法是
//! 確保它們確實已初始化。）
//!
//! 上述規則的含義範例是，像 `unsafe { &*(0 as *const u8) }` 這樣的表達式
//! 是立即未定義行為。
//!
//! [valid value]: ../../reference/behavior-considered-undefined.html#invalid-values
//!
//! ## 配置
//!
//! <a id="allocated-object"></a> <!-- keep old URLs working -->
//!
//! *配置*是程式記憶體的一個子集，可以從 Rust 定址，並且可以在其中進行指標算術。
//! 配置的例子包括堆積配置、堆疊配置的變數、靜態變數和常數。某些 Rust 操作的
//! 安全性前置條件——如 `offset` 和欄位投影（`expr.field`）——
//! 是根據它們操作的配置來定義的。
//!
//! 配置有一個基底位址、一個大小和一組記憶體位址。配置可能有零大小，
//! 但這樣的配置仍然有基底位址。配置的基底位址不一定是唯一的。
//! 雖然目前配置的記憶體位址集合是完全連續的（即沒有「孔洞」），
//! 但不保證這在未來不會改變。
//!
//! 配置必須表現得像「正常」記憶體：特別是，讀取不得有副作用，
//! 寫入必須使用通常的同步原語對其他執行緒可見。
//!
//! 對於任何具有 `base` 位址、`size` 和一組 `addresses` 的配置，
//! 以下保證成立：
//! - 對於 `addresses` 中的所有位址 `a`，`a` 在 `base .. (base + size)` 範圍內
//!  （請注意，這要求 `a < base + size`，而非 `a <= base + size`）
//! - `base` 不等於 [`null()`]（即數值為 0 的位址）
//! - `base + size <= usize::MAX`
//! - `size <= isize::MAX`
//!
//! 作為這些保證的結果，給定配置位址集合中的任何位址 `a`：
//! - 保證 `a - base` 不會溢位 `isize`
//! - 保證 `a - base` 是非負的
//! - 保證，給定 `o = a - base`（即 `a` 在配置內的偏移量），
//!   `base + o` 不會環繞位址空間（換句話說，不會溢位 `usize`）
//!
//! [`null()`]: null
//!
//! # 來源
//!
//! 指標*不僅僅*是「整數」或「位址」。例如，眾所周知釋放後使用（Use After Free）
//! 明確是未定義行為，即使您「走運」而已釋放的記憶體在您讀取/寫入之前
//! 被重新配置（實際上這是最壞的情況，如果沒有發生這種情況，
//! UAF 的問題就會少得多！）。作為另一個例子，考慮到 [`wrapping_offset`]
//! 被記錄為「記住」原始指標指向的配置，即使它偏移到遠超出該配置
//! 佔用的記憶體範圍之外。為了使這些說法合理，指標需要在某種程度上
//! *超越*其位址：它們必須具有**來源**。
//!
//! Rust 中的指標值在語義上包含以下資訊：
//!
//! * 它指向的**位址**，可以用 `usize` 表示。
//! * 它擁有的**來源**，定義它有權存取的記憶體。來源可以不存在，
//!   在這種情況下指標沒有存取任何記憶體的權限。
//!
//! 來源的確切結構尚未指定，但指標來源定義的權限具有*空間*元件、
//! *時間*元件和*可變性*元件：
//!
//! * 空間：指標被允許存取的記憶體位址集合。
//! * 時間：指標被允許存取這些記憶體位址的時間跨度。
//! * 可變性：指標是否只能讀取記憶體存取，或者也可以寫入存取。
//!   請注意，這可以與其他元件互動，例如，指標可能只允許對部分位址
//!   進行修改，或只允許在其最大時間跨度的部分時間內進行修改。
//!
//! 建立[配置][allocation]時，它有一個唯一的原始指標。對於 alloc API，
//! 這字面上就是呼叫回傳的指標，對於本地變數和靜態變數，
//! 這是變數/靜態的名稱。（為了簡潔/說明，這在一定程度上過載了「指標」一詞。）
//!
//! 配置的原始指標具有將此指標的*空間*權限限制到配置記憶體範圍，
//! 以及將*時間*權限限制到配置生命週期的來源。來源被所有
//! 透過 [`offset`]、借用和指標轉型等操作從原始指標遞移衍生的指標隱式繼承。
//! 某些操作可能會*縮小*衍生來源的權限，限制它可以存取多少記憶體或
//! 有效多長時間（例如借用子欄位和子切片可以縮小來源的空間元件，
//! 所有借用都可以縮小來源的時間元件）。但是，沒有操作能*擴大*衍生來源的權限：
//! 即使您「知道」有更大的配置，也無法衍生出具有更大來源的指標。
//! 同樣，您無法將兩個連續的來源「重新合併」為一個
//!（即使用 `fn merge(&[T], &[T]) -> &[T]`）。
//!
//! 對一個位置的參考始終具有至少覆蓋該位置佔用記憶體的來源。
//! 對切片的參考始終具有至少覆蓋該切片描述範圍的來源。
//! 參考的來源是否以及何時確實被「縮小」到*恰好*符合它所指向的記憶體，
//! 尚未確定。
//!
//! *共享*參考只具有允許從記憶體讀取的來源，
//! 永遠不允許寫入，除非在 [`UnsafeCell`] 內部。
//!
//! 來源可以影響程式是否具有未定義行為：
//!
//! * 透過對某記憶體沒有來源的指標存取該記憶體是未定義行為。
//!   請注意，來源「末端」的指標實際上並不在其來源之外，
//!   它只是有 0 個可以載入/儲存的位元組。零大小存取不需要任何來源，
//!   因為它們存取空的記憶體範圍。
//!
//! * 對指標在其衍生的配置中未包含的記憶體範圍執行 [`offset`]，
//!   或對不是衍生自同一配置的兩個指標執行 [`offset_from`]，是未定義行為。
//!   來源用於說明「衍生自」確切意味著什麼：指標的血統可追溯到它所源自的
//!   原始指標，從而識別相關配置。特別是，對衍生自現已被釋放的東西的指標
//!   執行偏移操作始終是未定義行為，除非偏移量為 0。
//!
//! 但以下操作*仍然*是健全的：
//!
//! * 僅從位址建立不帶來源的指標（參見 [`without_provenance`]）。這樣的
//!   指標不能用於記憶體存取（零大小存取除外）。對於像 `null` 這樣的哨兵值，
//!   或者表示永遠不可解參考的標記指標，這仍然很有用。一般來說，
//!   只要您不對整數使用需要它有效的操作（非零大小偏移、讀取、寫入等），
//!   整數偽裝成指標「玩玩」永遠是健全的。
//!
//! * 在任何足夠對齊的非空位址偽造大小為零的配置。
//!   即通常的「ZST 是假的，隨意操作」規則適用。
//!
//! * 對指標在其來源之外執行 [`wrapping_offset`]。這包括「沒有」來源的指標。
//!   特別是，這使得執行指標標記技巧是健全的。
//!
//! * 按位址比較任意指標。指標比較忽略來源，位址*確實*只是整數，
//!   所以總有一個連貫的答案，即使指標是懸垂的或來自不同的來源。
//!   請注意，如果您「走運」並注意到一個配置末端的指標與另一個配置開頭
//!   的位址「相同」，您用這個事實做的任何事情*可能*都是無意義的。
//!   這種無意義的範圍被以下事實控制：兩個指標*仍然*不允許存取彼此的
//!   配置（位元組），因為它們仍然具有不同的來源。
//!
//! 請注意，Rust 中來源的完整定義尚未確定，因為這與尚未確定的[別名][aliasing]規則互動。
//!
//! ## 指標與整數的比較
//!
//! 從這個討論中，很清楚地可以看出 `usize` *無法*準確表示指標，
//! 從指標轉換為 `usize` 通常是*僅*提取位址的操作。將此位址轉換回指標
//! 需要以某種方式回答這個問題：結果指標應該具有哪種來源？
//!
//! Rust 提供了兩種處理這種情況的方法：*嚴格來源*和*公開來源*。
//!
//! 請注意，指標*可以*表示 `usize`（透過 [`without_provenance`]），
//! 因此在值「有時是指標，有時是裸 `usize`」的情況下，正確使用的型別是指標型別。
//!
//! ## 嚴格來源
//!
//! 「嚴格來源」是指一組旨在使來源操作更明確的 API。
//! 它們旨在替代將指標轉型為整數再轉回的操作。
//!
//! 完全避免整數到指標的轉型成功地回避了該操作的固有模糊性。
//! 這有利於編譯器最佳化，並且幾乎是使用像 [Miri] 這樣的工具和
//! 像 [CHERI] 這樣旨在偵測和診斷指標誤用的架構的要求。
//!
//! 使完全不使用整數到指標轉型的程式設計可行的關鍵洞察是 [`with_addr`] 方法：
//!
//! ```text
//!     /// Creates a new pointer with the given address.
//!     ///
//!     /// This performs the same operation as an `addr as ptr` cast, but copies
//!     /// the *provenance* of `self` to the new pointer.
//!     /// This allows us to dynamically preserve and propagate this important
//!     /// information in a way that is otherwise impossible with a unary cast.
//!     ///
//!     /// This is equivalent to using `wrapping_offset` to offset `self` to the
//!     /// given address, and therefore has all the same capabilities and restrictions.
//!     pub fn with_addr(self, addr: usize) -> Self;
//! ```
//!
//! 因此，您仍然可以降到位址表示並執行任何您想要的位元技巧，
//! *前提是*您能夠保留指向您所關心的配置的指標，使其可以「重建」來源。
//! 通常這非常容易，因為您只是取一個指標，修改位址，然後立即轉換回指標。
//! 為了使這個使用案例更符合人體工學，我們提供了 [`map_addr`] 方法。
//!
//! 為了清楚地表明程式碼「遵循」嚴格來源語義，我們還提供了一個
//! [`addr`] 方法，承諾回傳的位址不是指標-整數-指標往返的一部分。
//! 未來我們可能會為指標<->整數轉型提供 lint，以幫助您審計程式碼是否符合嚴格來源。
//!
//! ### 使用嚴格來源
//!
//! 大多數程式碼不需要任何更改就能符合嚴格來源，因為唯一真正令人擔憂的
//! 操作是從 `usize` 到指標的轉型。對於*確實*將 `usize` 轉型為指標的程式碼，
//! 更改的範圍取決於您究竟在做什麼。
//!
//! 一般來說，您只需確保如果您想將 `usize` 位址轉換為指標，
//! 然後使用該指標讀取/寫入記憶體，您需要保留一個具有足夠來源
//! 以執行該讀取/寫入本身的指標。這樣，您所有從位址到指標的轉型
//! 本質上只是應用偏移/索引。
//!
//! 對於像標記指標這樣的簡單情況，這通常很容易，
//! *前提是您將標記指標表示為實際指標而不是 `usize`*。例如：
//!
//! ```
//! unsafe {
//!     // A flag we want to pack into our pointer
//!     static HAS_DATA: usize = 0x1;
//!     static FLAG_MASK: usize = !HAS_DATA;
//!
//!     // Our value, which must have enough alignment to have spare least-significant-bits.
//!     let my_precious_data: u32 = 17;
//!     assert!(align_of::<u32>() > 1);
//!
//!     // Create a tagged pointer
//!     let ptr = &my_precious_data as *const u32;
//!     let tagged = ptr.map_addr(|addr| addr | HAS_DATA);
//!
//!     // Check the flag:
//!     if tagged.addr() & HAS_DATA != 0 {
//!         // Untag and read the pointer
//!         let data = *tagged.map_addr(|addr| addr & FLAG_MASK);
//!         assert_eq!(data, 17);
//!     } else {
//!         unreachable!()
//!     }
//! }
//! ```
//!
//!（是的，如果您一直在並發資料結構中使用 [`AtomicUsize`] 存放指標，
//! 您應該改用 [`AtomicPtr`]。如果這打亂了您以原子方式操作指標的方式，
//! 我們很想知道原因，以及需要做什麼來修復它。）
//!
//! 必須僅從位址建立有效指標的情況，例如在固定位址存取記憶體對映介面的
//! 裸機程式碼，目前無法使用嚴格來源 API 處理，應使用[公開來源](#exposed-provenance)。
//!
//! ## 公開來源
//!
//! 如上所討論，整數到指標的轉型在嚴格來源 API 中是不可能的。
//! 這是有意為之的：嚴格來源的目標是提供我們有信心可以無歧義地形式化
//! 並可以進行精確形式推理的清晰規範。整數到指標的轉型（目前）沒有這樣清晰的規範。
//!
//! 但是，存在無法避免整數到指標轉型的情況，或者避免它們需要大量重構。
//! 舊版平台 API 也定期假設 `usize` 可以捕獲組成指標的所有資訊。
//! 裸機平台也可能需要「憑空」合成指標，而無法從任何地方獲得適當的來源。
//!
//! Rust 處理整數到指標轉型的模型稱為*公開來源*。但是，公開來源的語義
//! 比嚴格來源的基礎要薄弱得多，目前尚不清楚是否可以為公開來源定義
//! 令人滿意的無歧義語義。（如果這聽起來很糟糕，請放心，其他提供整數到指標
//! 轉型的流行語言也好不到哪裡去。）此外，公開來源不會（很好地）與
//! 像 [Miri] 和 [CHERI] 這樣的工具配合使用。
//!
//! 公開來源由 [`expose_provenance`] 和 [`with_exposed_provenance`] 方法提供，
//! 這兩種方法等同於指標和整數之間的 `as` 轉型。
//! - [`expose_provenance`] 很像 [`addr`]，但另外將指標的來源添加到
//!   「已公開」來源的全域列表中。（此列表純屬概念性的，它的存在是為了
//!   規範 Rust，但不在實際執行中具體化，除了在像 [Miri] 這樣的工具中。）
//!   位於 Rust 抽象機器控制之外的記憶體（例如 MMIO 暫存器）始終被認為是已公開的，
//!   只要此記憶體與抽象機器將使用的記憶體（如堆疊、堆積和靜態變數）不相交。
//! - [`with_exposed_provenance`] 可以用來構造具有這些先前「已公開」來源之一的指標。
//!   [`with_exposed_provenance`] 只接受 `addr: usize` 作為參數，因此
//!   與 [`with_addr`] 不同，沒有指示回傳指標的正確來源是什麼——
//!   這正是使整數到指標轉型難以嚴格規範的原因！編譯器將盡力為您選擇
//!   正確的來源，但目前我們無法提供任何關於結果指標將具有哪種來源的保證。
//!   只有一件事是明確的：如果沒有先前「已公開」的來源能為回傳指標的使用方式
//!   提供依據，程式具有未定義行為。
//!
//! 如果可能，我們鼓勵將程式碼移植到[嚴格來源][Strict Provenance] API，
//! 從而避免對公開來源的需要。最大化此類程式碼的數量對於避免規範複雜性
//! 以及促進採用像 [CHERI] 和 [Miri] 這樣的工具是一大勝利，
//! 這些工具在增加對 unsafe Rust 程式碼的信心方面可以提供很大幫助。
//! 但是，我們承認這並不總是可能的，並提供公開來源作為一種明確
//! 「退出」嚴格來源的良好定義語義，並「進入」整數到指標轉型的不清晰語義的方式。
//!
//! [aliasing]: ../../nomicon/aliasing.html
//! [allocation]: #allocation
//! [provenance]: #provenance
//! [book]: ../../book/ch19-01-unsafe-rust.html#dereferencing-a-raw-pointer
//! [ub]: ../../reference/behavior-considered-undefined.html
//! [zst]: ../../nomicon/exotic-sizes.html#zero-sized-types-zsts
//! [atomic operations]: crate::sync::atomic
//! [`offset`]: pointer::offset
//! [`offset_from`]: pointer::offset_from
//! [`wrapping_offset`]: pointer::wrapping_offset
//! [`with_addr`]: pointer::with_addr
//! [`map_addr`]: pointer::map_addr
//! [`addr`]: pointer::addr
//! [`AtomicUsize`]: crate::sync::atomic::AtomicUsize
//! [`AtomicPtr`]: crate::sync::atomic::AtomicPtr
//! [`expose_provenance`]: pointer::expose_provenance
//! [`with_exposed_provenance`]: with_exposed_provenance
//! [Miri]: https://github.com/rust-lang/miri
//! [CHERI]: https://www.cl.cam.ac.uk/research/security/ctsrd/cheri/
//! [Strict Provenance]: #strict-provenance
//! [`UnsafeCell`]: core::cell::UnsafeCell

#![stable(feature = "rust1", since = "1.0.0")]
// There are many unsafe functions taking pointers that don't dereference them.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use crate::cmp::Ordering;
use crate::intrinsics::const_eval_select;
use crate::marker::{Destruct, FnPtr, PointeeSized};
use crate::mem::{self, MaybeUninit, SizedTypeProperties};
use crate::num::NonZero;
use crate::{fmt, hash, intrinsics, ub_checks};

mod alignment;
#[unstable(feature = "ptr_alignment_type", issue = "102070")]
pub use alignment::Alignment;

mod metadata;
#[unstable(feature = "ptr_metadata", issue = "81513")]
pub use metadata::{DynMetadata, Pointee, Thin, from_raw_parts, from_raw_parts_mut, metadata};

mod non_null;
#[stable(feature = "nonnull", since = "1.25.0")]
pub use non_null::NonNull;

mod unique;
#[unstable(feature = "ptr_internals", issue = "none")]
pub use unique::Unique;

mod const_ptr;
mod mut_ptr;

// Some functions are defined here because they accidentally got made
// available in this module on stable. See <https://github.com/rust-lang/rust/issues/15702>.
// (`transmute` also falls into this category, but it cannot be wrapped due to the
// check that `T` and `U` have the same size.)

/// 從 `src` 複製 `count * size_of::<T>()` 個位元組到 `dst`。
/// 來源和目標**不得**重疊。
///
/// 對於可能重疊的記憶體區域，請改用 [`copy`]。
///
/// `copy_nonoverlapping` 在語義上等同於 C 的 [`memcpy`]，
/// 但來源和目標參數的順序相反，
/// 且 `count` 計算的是 `T` 的數量而非位元組數。
///
/// 複製是「無型別」的，意思是資料可能未初始化或以其他方式違反
/// `T` 的要求。初始化狀態被精確保留。
///
/// [`memcpy`]: https://en.cppreference.com/w/c/string/byte/memcpy
///
/// # 安全性
///
/// 若違反以下任何條件，行為是未定義的：
///
/// * `src` 必須對讀取 `count * size_of::<T>()` 個位元組[有效][valid]。
///
/// * `dst` 必須對寫入 `count * size_of::<T>()` 個位元組[有效][valid]。
///
/// * `src` 和 `dst` 都必須正確對齊。
///
/// * 從 `src` 開始大小為 `count * size_of::<T>()` 個位元組的記憶體區域，
///   **不得**與從 `dst` 開始相同大小的記憶體區域重疊。
///
/// 與 [`read`] 一樣，`copy_nonoverlapping` 建立 `T` 的逐位複製，
/// 無論 `T` 是否為 [`Copy`]。若 `T` 不是 [`Copy`]，同時使用
/// 從 `*src` 開始的區域和從 `*dst` 開始的區域中的值可能
/// [違反記憶體安全性][read-ownership]。
///
/// 請注意，即使有效複製大小（`count * size_of::<T>()`）為 `0`，
/// 指標也必須正確對齊。
///
/// [`read`]: crate::ptr::read
/// [read-ownership]: crate::ptr::read#ownership-of-the-returned-value
/// [valid]: crate::ptr#safety
///
/// # 範例
///
/// 手動實作 [`Vec::append`]：
///
/// ```
/// use std::ptr;
///
/// /// Moves all the elements of `src` into `dst`, leaving `src` empty.
/// fn append<T>(dst: &mut Vec<T>, src: &mut Vec<T>) {
///     let src_len = src.len();
///     let dst_len = dst.len();
///
///     // Ensure that `dst` has enough capacity to hold all of `src`.
///     dst.reserve(src_len);
///
///     unsafe {
///         // The call to add is always safe because `Vec` will never
///         // allocate more than `isize::MAX` bytes.
///         let dst_ptr = dst.as_mut_ptr().add(dst_len);
///         let src_ptr = src.as_ptr();
///
///         // Truncate `src` without dropping its contents. We do this first,
///         // to avoid problems in case something further down panics.
///         src.set_len(0);
///
///         // The two regions cannot overlap because mutable references do
///         // not alias, and two different vectors cannot own the same
///         // memory.
///         ptr::copy_nonoverlapping(src_ptr, dst_ptr, src_len);
///
///         // Notify `dst` that it now holds the contents of `src`.
///         dst.set_len(dst_len + src_len);
///     }
/// }
///
/// let mut a = vec!['r'];
/// let mut b = vec!['u', 's', 't'];
///
/// append(&mut a, &mut b);
///
/// assert_eq!(a, &['r', 'u', 's', 't']);
/// assert!(b.is_empty());
/// ```
///
/// [`Vec::append`]: ../../std/vec/struct.Vec.html#method.append
#[doc(alias = "memcpy")]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
#[inline(always)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
#[rustc_diagnostic_item = "ptr_copy_nonoverlapping"]
pub const unsafe fn copy_nonoverlapping<T>(src: *const T, dst: *mut T, count: usize) {
    ub_checks::assert_unsafe_precondition!(
        check_language_ub,
        "ptr::copy_nonoverlapping requires that both pointer arguments are aligned and non-null \
        and the specified memory ranges do not overlap",
        (
            src: *const () = src as *const (),
            dst: *mut () = dst as *mut (),
            size: usize = size_of::<T>(),
            align: usize = align_of::<T>(),
            count: usize = count,
        ) => {
            let zero_size = count == 0 || size == 0;
            ub_checks::maybe_is_aligned_and_not_null(src, align, zero_size)
                && ub_checks::maybe_is_aligned_and_not_null(dst, align, zero_size)
                && ub_checks::maybe_is_nonoverlapping(src, dst, size, count)
        }
    );

    // SAFETY: the safety contract for `copy_nonoverlapping` must be
    // upheld by the caller.
    unsafe { crate::intrinsics::copy_nonoverlapping(src, dst, count) }
}

/// 從 `src` 複製 `count * size_of::<T>()` 個位元組到 `dst`。
/// 來源和目標可能重疊。
///
/// 若來源和目標*永遠不會*重疊，可以改用 [`copy_nonoverlapping`]。
///
/// `copy` 在語義上等同於 C 的 [`memmove`]，
/// 但來源和目標參數的順序相反，
/// 且 `count` 計算的是 `T` 的數量而非位元組數。
/// 複製的進行方式如同位元組先從 `src` 複製到臨時陣列，
/// 再從陣列複製到 `dst`。
///
/// 複製是「無型別」的，意思是資料可能未初始化或以其他方式違反
/// `T` 的要求。初始化狀態被精確保留。
///
/// [`memmove`]: https://en.cppreference.com/w/c/string/byte/memmove
///
/// # 安全性
///
/// 若違反以下任何條件，行為是未定義的：
///
/// * `src` 必須對讀取 `count * size_of::<T>()` 個位元組[有效][valid]。
///
/// * `dst` 必須對寫入 `count * size_of::<T>()` 個位元組[有效][valid]，
///   且即使 `src` 被讀取 `count * size_of::<T>()` 個位元組時也必須保持有效。
///  （這意味著若記憶體範圍重疊，`dst` 指標不得因 `src` 的讀取而失效。）
///
/// * `src` 和 `dst` 都必須正確對齊。
///
/// 與 [`read`] 一樣，`copy` 建立 `T` 的逐位複製，無論 `T` 是否為 [`Copy`]。
/// 若 `T` 不是 [`Copy`]，同時使用從 `*src` 開始的區域和從 `*dst` 開始的區域中的值
/// 可能[違反記憶體安全性][read-ownership]。
///
/// 請注意，即使有效複製大小（`count * size_of::<T>()`）為 `0`，
/// 指標也必須正確對齊。
///
/// [`read`]: crate::ptr::read
/// [read-ownership]: crate::ptr::read#ownership-of-the-returned-value
/// [valid]: crate::ptr#safety
///
/// # 範例
///
/// 從 unsafe 緩衝區高效建立 Rust 向量：
///
/// ```
/// use std::ptr;
///
/// /// # Safety
/// ///
/// /// * `ptr` must be correctly aligned for its type and non-zero.
/// /// * `ptr` must be valid for reads of `elts` contiguous elements of type `T`.
/// /// * Those elements must not be used after calling this function unless `T: Copy`.
/// # #[allow(dead_code)]
/// unsafe fn from_buf_raw<T>(ptr: *const T, elts: usize) -> Vec<T> {
///     let mut dst = Vec::with_capacity(elts);
///
///     // SAFETY: Our precondition ensures the source is aligned and valid,
///     // and `Vec::with_capacity` ensures that we have usable space to write them.
///     unsafe { ptr::copy(ptr, dst.as_mut_ptr(), elts); }
///
///     // SAFETY: We created it with this much capacity earlier,
///     // and the previous `copy` has initialized these elements.
///     unsafe { dst.set_len(elts); }
///     dst
/// }
/// ```
#[doc(alias = "memmove")]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_intrinsic_copy", since = "1.83.0")]
#[inline(always)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
#[rustc_diagnostic_item = "ptr_copy"]
pub const unsafe fn copy<T>(src: *const T, dst: *mut T, count: usize) {
    // SAFETY: the safety contract for `copy` must be upheld by the caller.
    unsafe {
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::copy requires that both pointer arguments are aligned and non-null",
            (
                src: *const () = src as *const (),
                dst: *mut () = dst as *mut (),
                align: usize = align_of::<T>(),
                zero_size: bool = T::IS_ZST || count == 0,
            ) =>
            ub_checks::maybe_is_aligned_and_not_null(src, align, zero_size)
                && ub_checks::maybe_is_aligned_and_not_null(dst, align, zero_size)
        );
        crate::intrinsics::copy(src, dst, count)
    }
}

/// 將從 `dst` 開始的 `count * size_of::<T>()` 個位元組的記憶體設定為 `val`。
///
/// `write_bytes` 類似於 C 的 [`memset`]，但設定 `count * size_of::<T>()` 個位元組為 `val`。
///
/// [`memset`]: https://en.cppreference.com/w/c/string/byte/memset
///
/// # 安全性
///
/// 若違反以下任何條件，行為是未定義的：
///
/// * `dst` 必須對寫入 `count * size_of::<T>()` 個位元組[有效][valid]。
///
/// * `dst` 必須正確對齊。
///
/// 請注意，即使有效複製大小（`count * size_of::<T>()`）為 `0`，
/// 指標也必須正確對齊。
///
/// 此外，請注意，若寫入的位元組不是某些 `T` 的有效表示，
/// 以這種方式更改 `*dst` 後續可能很容易導致未定義行為（UB）。
/// 例如，以下是此函式的**不正確**使用：
///
/// ```rust,no_run
/// unsafe {
///     let mut value: u8 = 0;
///     let ptr: *mut bool = &mut value as *mut u8 as *mut bool;
///     let _bool = ptr.read(); // This is fine, `ptr` points to a valid `bool`.
///     ptr.write_bytes(42u8, 1); // This function itself does not cause UB...
///     let _bool = ptr.read(); // ...but it makes this operation UB! ⚠️
/// }
/// ```
///
/// [valid]: crate::ptr#safety
///
/// # 範例
///
/// 基本用法：
///
/// ```
/// use std::ptr;
///
/// let mut vec = vec![0u32; 4];
/// unsafe {
///     let vec_ptr = vec.as_mut_ptr();
///     ptr::write_bytes(vec_ptr, 0xfe, 2);
/// }
/// assert_eq!(vec, [0xfefefefe, 0xfefefefe, 0, 0]);
/// ```
#[doc(alias = "memset")]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
#[inline(always)]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
#[rustc_diagnostic_item = "ptr_write_bytes"]
pub const unsafe fn write_bytes<T>(dst: *mut T, val: u8, count: usize) {
    // SAFETY: the safety contract for `write_bytes` must be upheld by the caller.
    unsafe {
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::write_bytes requires that the destination pointer is aligned and non-null",
            (
                addr: *const () = dst as *const (),
                align: usize = align_of::<T>(),
                zero_size: bool = T::IS_ZST || count == 0,
            ) => ub_checks::maybe_is_aligned_and_not_null(addr, align, zero_size)
        );
        crate::intrinsics::write_bytes(dst, val, count)
    }
}

/// 執行所指向值的解構子（若有的話）。
///
/// 這幾乎與呼叫 [`ptr::read`] 並捨棄結果相同，但具有以下優點：
// FIXME: say something more useful than "almost the same"?
// There are open questions here: `read` requires the value to be fully valid, e.g. if `T` is a
// `bool` it must be 0 or 1, if it is a reference then it must be dereferenceable. `drop_in_place`
// only requires that `*to_drop` be "valid for dropping" and we have not defined what that means. In
// Miri it currently (May 2024) requires nothing at all for types without drop glue.
///
/// * 必須使用 `drop_in_place` 來銷毀像特徵物件這樣的無大小型別，
///   因為它們無法讀出到堆疊然後正常銷毀。
///
/// * 在銷毀手動配置的記憶體時（例如在 `Box`/`Rc`/`Vec` 的實作中），
///   這比使用 [`ptr::read`] 對最佳化器更友好，因為編譯器不需要證明
///   省略複製是健全的。
///
/// * 當 `T` 不是 `repr(packed)` 時，可以用它來銷毀[固定][pinned]的資料
///  （固定的資料在被銷毀之前不得被移動）。
///
/// 未對齊的值無法就地銷毀，必須先使用 [`ptr::read_unaligned`]
/// 將其複製到對齊的位置。對於 packed 結構體，此移動操作由編譯器自動完成。
/// 這意味著 packed 結構體的欄位不是就地銷毀的。
///
/// [`ptr::read`]: self::read
/// [`ptr::read_unaligned`]: self::read_unaligned
/// [pinned]: crate::pin
///
/// # 安全性
///
/// 若違反以下任何條件，行為是未定義的：
///
/// * `to_drop` 必須對讀取和寫入都[有效][valid]。
///
/// * `to_drop` 必須正確對齊，即使 `T` 的大小為 0。
///
/// * `to_drop` 必須是非空的，即使 `T` 的大小為 0。
///
/// * `to_drop` 所指向的值必須對銷毀是有效的，這可能意味著
///   它必須保持額外的不變式。這些不變式取決於被銷毀值的型別。
///   例如，銷毀 Box 時，Box 指向堆積的指標必須有效。
///
/// * 在 `drop_in_place` 執行期間，存取 `to_drop` 各部分的唯一方法是
///   透過提供給 `drop_in_place` 所呼叫的 `Drop::drop` 方法的 `&mut self` 參考。
///
/// 此外，若 `T` 不是 [`Copy`]，在呼叫 `drop_in_place` 後使用所指向的值
/// 可能導致未定義行為。請注意，`*to_drop =
/// foo` 算作一次使用，因為它將導致該值再次被銷毀。
/// [`write()`] 可以用於覆寫資料而不導致其被銷毀。
///
/// [valid]: self#safety
///
/// # 範例
///
/// 手動從向量中移除最後一個項目：
///
/// ```
/// use std::ptr;
/// use std::rc::Rc;
///
/// let last = Rc::new(1);
/// let weak = Rc::downgrade(&last);
///
/// let mut v = vec![Rc::new(0), last];
///
/// unsafe {
///     // Get a raw pointer to the last element in `v`.
///     let ptr = &mut v[1] as *mut _;
///     // Shorten `v` to prevent the last item from being dropped. We do that first,
///     // to prevent issues if the `drop_in_place` below panics.
///     v.set_len(1);
///     // Without a call `drop_in_place`, the last item would never be dropped,
///     // and the memory it manages would be leaked.
///     ptr::drop_in_place(ptr);
/// }
///
/// assert_eq!(v, &[0.into()]);
///
/// // Ensure that the last item was dropped.
/// assert!(weak.upgrade().is_none());
/// ```
#[stable(feature = "drop_in_place", since = "1.8.0")]
#[lang = "drop_in_place"]
#[allow(unconditional_recursion)]
#[rustc_diagnostic_item = "ptr_drop_in_place"]
#[rustc_const_unstable(feature = "const_drop_in_place", issue = "109342")]
pub const unsafe fn drop_in_place<T: PointeeSized>(to_drop: *mut T)
where
    T: [const] Destruct,
{
    // Code here does not matter - this is replaced by the
    // real drop glue by the compiler.

    // SAFETY: see comment above
    unsafe { drop_in_place(to_drop) }
}

/// 建立一個空值（null）原始指標。
///
/// 此函式等同於對指標進行零初始化：
/// `MaybeUninit::<*const T>::zeroed().assume_init()`。
/// 所產生的指標位址為 0。
///
/// # 範例
///
/// ```
/// use std::ptr;
///
/// let p: *const i32 = ptr::null();
/// assert!(p.is_null());
/// assert_eq!(p as usize, 0); // this pointer has the address 0
/// ```
#[inline(always)]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_promotable]
#[rustc_const_stable(feature = "const_ptr_null", since = "1.24.0")]
#[rustc_diagnostic_item = "ptr_null"]
pub const fn null<T: PointeeSized + Thin>() -> *const T {
    from_raw_parts(without_provenance::<()>(0), ())
}

/// 建立一個空值（null）可變原始指標。
///
/// 此函式等同於對指標進行零初始化：
/// `MaybeUninit::<*mut T>::zeroed().assume_init()`。
/// 所產生的指標位址為 0。
///
/// # 範例
///
/// ```
/// use std::ptr;
///
/// let p: *mut i32 = ptr::null_mut();
/// assert!(p.is_null());
/// assert_eq!(p as usize, 0); // this pointer has the address 0
/// ```
#[inline(always)]
#[must_use]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_promotable]
#[rustc_const_stable(feature = "const_ptr_null", since = "1.24.0")]
#[rustc_diagnostic_item = "ptr_null_mut"]
pub const fn null_mut<T: PointeeSized + Thin>() -> *mut T {
    from_raw_parts_mut(without_provenance_mut::<()>(0), ())
}

/// 建立一個具有給定位址且沒有[來源出處（provenance）][crate::ptr#provenance]的指標。
///
/// 這等同於 `ptr::null().with_addr(addr)`。
///
/// 沒有來源出處，此指標不與任何實際配置相關聯。這樣的無來源出處指標可用於
/// 零大小記憶體存取（若對齊適當），但使用無來源出處指標進行非零大小記憶體存取是未定義行為。
/// 無來源出處指標本質上只是偽裝的 `usize` 位址。
///
/// 這與 `addr as *const T` 不同，後者建立一個撿拾先前已公開的來源出處的指標。
/// 有關該操作的更多詳細資訊，請參閱 [`with_exposed_provenance`]。
///
/// 這是一個[嚴格來源出處（Strict Provenance）][crate::ptr#strict-provenance] API。
#[inline(always)]
#[must_use]
#[stable(feature = "strict_provenance", since = "1.84.0")]
#[rustc_const_stable(feature = "strict_provenance", since = "1.84.0")]
#[rustc_diagnostic_item = "ptr_without_provenance"]
pub const fn without_provenance<T>(addr: usize) -> *const T {
    without_provenance_mut(addr)
}

/// 建立一個懸垂但非空且對齊良好的新指標。
///
/// 這適合用於初始化惰性配置的型別，例如 `Vec::new` 所做的事。
///
/// 請注意，回傳指標的位址可能恰好是某個有效指標的位址，
/// 這意味著它不應被用作「尚未初始化」的哨兵值。
/// 惰性配置的型別必須透過其他方式追蹤初始化狀態。
#[inline(always)]
#[must_use]
#[stable(feature = "strict_provenance", since = "1.84.0")]
#[rustc_const_stable(feature = "strict_provenance", since = "1.84.0")]
pub const fn dangling<T>() -> *const T {
    dangling_mut()
}

/// 建立一個具有給定位址且沒有[來源出處（provenance）][crate::ptr#provenance]的指標。
///
/// 這等同於 `ptr::null_mut().with_addr(addr)`。
///
/// 沒有來源出處，此指標不與任何實際配置相關聯。這樣的無來源出處指標可用於
/// 零大小記憶體存取（若對齊適當），但使用無來源出處指標進行非零大小記憶體存取是未定義行為。
/// 無來源出處指標本質上只是偽裝的 `usize` 位址。
///
/// 這與 `addr as *mut T` 不同，後者建立一個撿拾先前已公開的來源出處的指標。
/// 有關該操作的更多詳細資訊，請參閱 [`with_exposed_provenance_mut`]。
///
/// 這是一個[嚴格來源出處（Strict Provenance）][crate::ptr#strict-provenance] API。
#[inline(always)]
#[must_use]
#[stable(feature = "strict_provenance", since = "1.84.0")]
#[rustc_const_stable(feature = "strict_provenance", since = "1.84.0")]
#[rustc_diagnostic_item = "ptr_without_provenance_mut"]
#[allow(integer_to_ptr_transmutes)] // Expected semantics here.
pub const fn without_provenance_mut<T>(addr: usize) -> *mut T {
    // An int-to-pointer transmute currently has exactly the intended semantics: it creates a
    // pointer without provenance. Note that this is *not* a stable guarantee about transmute
    // semantics, it relies on sysroot crates having special status.
    // SAFETY: every valid integer is also a valid pointer (as long as you don't dereference that
    // pointer).
    unsafe { mem::transmute(addr) }
}

/// 建立一個懸垂但非空且對齊良好的新可變指標。
///
/// 這適合用於初始化惰性配置的型別，例如 `Vec::new` 所做的事。
///
/// 請注意，回傳指標的位址可能恰好是某個有效指標的位址，
/// 這意味著它不應被用作「尚未初始化」的哨兵值。
/// 惰性配置的型別必須透過其他方式追蹤初始化狀態。
#[inline(always)]
#[must_use]
#[stable(feature = "strict_provenance", since = "1.84.0")]
#[rustc_const_stable(feature = "strict_provenance", since = "1.84.0")]
pub const fn dangling_mut<T>() -> *mut T {
    NonNull::dangling().as_ptr()
}

/// 將位址轉換回指標，撿拾先前「已公開」的
/// [來源出處（provenance）][crate::ptr#provenance]。
///
/// 這完全等同於 `addr as *const T`。回傳指標的來源出處是
/// *某個*先前透過傳遞給 [`expose_provenance`][pointer::expose_provenance] 或
/// `ptr as usize` 轉型而公開的指標的來源出處。此外，
/// 在 Rust 抽象機器控制之外的記憶體（例如 MMIO 暫存器）
/// 只要與抽象機器使用的記憶體（如堆疊、堆積和靜態資料）不重疊，
/// 就始終被視為可透過已公開的來源出處存取。
///
/// 被撿拾的確切來源出處未指定。編譯器會盡力為您選擇「正確的」
/// 來源出處（不管那意味著什麼），但目前我們無法提供任何關於
/// 結果指標將具有哪種來源出處的保證——因此對於結果指標可能存取
/// 哪些記憶體，也沒有確定的規格。
///
/// 若*沒有*先前「已公開」的來源出處能合理化回傳指標的使用方式，
/// 則程式具有未定義行為。特別是，別名規則仍然適用：
/// 因別名存取而失效的指標和參考不可再使用，即使它們已被公開！
///
/// 由於其固有的模糊性，此操作可能不被幫助您保持符合
/// Rust 記憶體模型的工具所支援。建議盡可能使用
/// [嚴格來源出處（Strict Provenance）][self#strict-provenance] API，
/// 例如 [`with_addr`][pointer::with_addr]。
///
/// 在大多數平台上，這會產生與位址位元組相同的值。
/// 需要在指標中儲存額外資訊的平台可能不支援此操作，
/// 因為通常無法實際*計算*回傳指標必須撿拾哪個來源出處。
///
/// 這是一個[已公開來源出處（Exposed Provenance）][crate::ptr#exposed-provenance] API。
#[must_use]
#[inline(always)]
#[stable(feature = "exposed_provenance", since = "1.84.0")]
#[rustc_const_stable(feature = "const_exposed_provenance", since = "1.91.0")]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
#[allow(fuzzy_provenance_casts)] // this *is* the explicit provenance API one should use instead
pub const fn with_exposed_provenance<T>(addr: usize) -> *const T {
    addr as *const T
}

/// 將位址轉換回可變指標，撿拾先前「已公開」的
/// [來源出處（provenance）][crate::ptr#provenance]。
///
/// 這完全等同於 `addr as *mut T`。回傳指標的來源出處是
/// *某個*先前透過傳遞給 [`expose_provenance`][pointer::expose_provenance] 或
/// `ptr as usize` 轉型而公開的指標的來源出處。此外，
/// 在 Rust 抽象機器控制之外的記憶體（例如 MMIO 暫存器）
/// 只要與抽象機器使用的記憶體（如堆疊、堆積和靜態資料）不重疊，
/// 就始終被視為可透過已公開的來源出處存取。
///
/// 被撿拾的確切來源出處未指定。編譯器會盡力為您選擇「正確的」
/// 來源出處（不管那意味著什麼），但目前我們無法提供任何關於
/// 結果指標將具有哪種來源出處的保證——因此對於結果指標可能存取
/// 哪些記憶體，也沒有確定的規格。
///
/// 若*沒有*先前「已公開」的來源出處能合理化回傳指標的使用方式，
/// 則程式具有未定義行為。特別是，別名規則仍然適用：
/// 因別名存取而失效的指標和參考不可再使用，即使它們已被公開！
///
/// 由於其固有的模糊性，此操作可能不被幫助您保持符合
/// Rust 記憶體模型的工具所支援。建議盡可能使用
/// [嚴格來源出處（Strict Provenance）][self#strict-provenance] API，
/// 例如 [`with_addr`][pointer::with_addr]。
///
/// 在大多數平台上，這會產生與位址位元組相同的值。
/// 需要在指標中儲存額外資訊的平台可能不支援此操作，
/// 因為通常無法實際*計算*回傳指標必須撿拾哪個來源出處。
///
/// 這是一個[已公開來源出處（Exposed Provenance）][crate::ptr#exposed-provenance] API。
#[must_use]
#[inline(always)]
#[stable(feature = "exposed_provenance", since = "1.84.0")]
#[rustc_const_stable(feature = "const_exposed_provenance", since = "1.91.0")]
#[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
#[allow(fuzzy_provenance_casts)] // this *is* the explicit provenance API one should use instead
pub const fn with_exposed_provenance_mut<T>(addr: usize) -> *mut T {
    addr as *mut T
}

/// 將參考轉換為原始指標。
///
/// 對於 `r: &T`，`from_ref(r)` 等同於 `r as *const T`（除了下面提到的注意事項），
/// 但稍微更安全，因為它不會悄悄地改變型別或可變性，特別是在程式碼被重構時。
///
/// 呼叫者必須確保被指向的值的生命週期比此函式回傳的指標更長，否則它將成為懸垂指標。
///
/// 呼叫者還必須確保指標（非遞移地）所指向的記憶體永遠不會使用此指標或從其衍生的任何指標
/// 進行寫入（除非在 `UnsafeCell` 內部）。若您需要修改被指向的值，
/// 請使用 [`from_mut`]。具體來說，若要將可變參考 `m: &mut T` 轉換為 `*const T`，
/// 建議使用 `from_mut(m).cast_const()` 來獲得一個之後可用於修改的指標。
///
/// ## 與生命週期延長的互動
///
/// 請注意，這與尾端表達式中臨時值生命週期延長規則有微妙的互動。
/// 下面這段程式碼是有效的，雖然方式不明顯：
/// ```rust
/// # type T = i32;
/// # fn foo() -> T { 42 }
/// // The temporary holding the return value of `foo` has its lifetime extended,
/// // because the surrounding expression involves no function call.
/// let p = &foo() as *const T;
/// unsafe { p.read() };
/// ```
/// 直覺地將轉型替換為 `from_ref` 是無效的：
/// ```rust,no_run
/// # use std::ptr;
/// # type T = i32;
/// # fn foo() -> T { 42 }
/// // The temporary holding the return value of `foo` does *not* have its lifetime extended,
/// // because the surrounding expression involves a function call.
/// let p = ptr::from_ref(&foo());
/// unsafe { p.read() }; // UB! Reading from a dangling pointer ⚠️
/// ```
/// 撰寫此程式碼的推薦方式是在涉及原始指標時避免依賴生命週期延長：
/// ```rust
/// # use std::ptr;
/// # type T = i32;
/// # fn foo() -> T { 42 }
/// let x = foo();
/// let p = ptr::from_ref(&x);
/// unsafe { p.read() };
/// ```
#[inline(always)]
#[must_use]
#[stable(feature = "ptr_from_ref", since = "1.76.0")]
#[rustc_const_stable(feature = "ptr_from_ref", since = "1.76.0")]
#[rustc_never_returns_null_ptr]
#[rustc_diagnostic_item = "ptr_from_ref"]
pub const fn from_ref<T: PointeeSized>(r: &T) -> *const T {
    r
}

/// 將可變參考轉換為原始指標。
///
/// 對於 `r: &mut T`，`from_mut(r)` 等同於 `r as *mut T`（除了下面提到的注意事項），
/// 但稍微更安全，因為它不會悄悄地改變型別或可變性，特別是在程式碼被重構時。
///
/// 呼叫者必須確保被指向的值的生命週期比此函式回傳的指標更長，否則它將成為懸垂指標。
///
/// ## 與生命週期延長的互動
///
/// 請注意，這與尾端表達式中臨時值生命週期延長規則有微妙的互動。
/// 下面這段程式碼是有效的，雖然方式不明顯：
/// ```rust
/// # type T = i32;
/// # fn foo() -> T { 42 }
/// // The temporary holding the return value of `foo` has its lifetime extended,
/// // because the surrounding expression involves no function call.
/// let p = &mut foo() as *mut T;
/// unsafe { p.write(T::default()) };
/// ```
/// 直覺地將轉型替換為 `from_mut` 是無效的：
/// ```rust,no_run
/// # use std::ptr;
/// # type T = i32;
/// # fn foo() -> T { 42 }
/// // The temporary holding the return value of `foo` does *not* have its lifetime extended,
/// // because the surrounding expression involves a function call.
/// let p = ptr::from_mut(&mut foo());
/// unsafe { p.write(T::default()) }; // UB! Writing to a dangling pointer ⚠️
/// ```
/// 撰寫此程式碼的推薦方式是在涉及原始指標時避免依賴生命週期延長：
/// ```rust
/// # use std::ptr;
/// # type T = i32;
/// # fn foo() -> T { 42 }
/// let mut x = foo();
/// let p = ptr::from_mut(&mut x);
/// unsafe { p.write(T::default()) };
/// ```
#[inline(always)]
#[must_use]
#[stable(feature = "ptr_from_ref", since = "1.76.0")]
#[rustc_const_stable(feature = "ptr_from_ref", since = "1.76.0")]
#[rustc_never_returns_null_ptr]
pub const fn from_mut<T: PointeeSized>(r: &mut T) -> *mut T {
    r
}

/// 從指標和長度建構原始切片。
///
/// `len` 引數是**元素**的數量，而非位元組數。
///
/// 此函式是安全的，但實際使用回傳值是不安全的。
/// 請參閱 [`slice::from_raw_parts`] 的文件了解切片安全要求。
///
/// [`slice::from_raw_parts`]: crate::slice::from_raw_parts
///
/// # 範例
///
/// ```rust
/// use std::ptr;
///
/// // create a slice pointer when starting out with a pointer to the first element
/// let x = [5, 6, 7];
/// let raw_pointer = x.as_ptr();
/// let slice = ptr::slice_from_raw_parts(raw_pointer, 3);
/// assert_eq!(unsafe { &*slice }[2], 7);
/// ```
///
/// 在解參考原始切片之前，您必須確保指標是有效且非空的。
/// 切片參考永遠不能有空指標，即使它是空的。
///
/// ```rust,should_panic
/// use std::ptr;
/// let danger: *const [u8] = ptr::slice_from_raw_parts(ptr::null(), 0);
/// unsafe {
///     danger.as_ref().expect("references must not be null");
/// }
/// ```
#[inline]
#[stable(feature = "slice_from_raw_parts", since = "1.42.0")]
#[rustc_const_stable(feature = "const_slice_from_raw_parts", since = "1.64.0")]
#[rustc_diagnostic_item = "ptr_slice_from_raw_parts"]
pub const fn slice_from_raw_parts<T>(data: *const T, len: usize) -> *const [T] {
    from_raw_parts(data, len)
}

/// 從指標和長度建構原始可變切片。
///
/// `len` 引數是**元素**的數量，而非位元組數。
///
/// 執行與 [`slice_from_raw_parts`] 相同的功能，但回傳的是原始可變切片，
/// 而不是原始不可變切片。
///
/// 此函式是安全的，但實際使用回傳值是不安全的。
/// 請參閱 [`slice::from_raw_parts_mut`] 的文件了解切片安全要求。
///
/// [`slice::from_raw_parts_mut`]: crate::slice::from_raw_parts_mut
///
/// # 範例
///
/// ```rust
/// use std::ptr;
///
/// let x = &mut [5, 6, 7];
/// let raw_pointer = x.as_mut_ptr();
/// let slice = ptr::slice_from_raw_parts_mut(raw_pointer, 3);
///
/// unsafe {
///     (*slice)[2] = 99; // assign a value at an index in the slice
/// };
///
/// assert_eq!(unsafe { &*slice }[2], 99);
/// ```
///
/// 在解參考原始切片之前，您必須確保指標是有效且非空的。
/// 切片參考永遠不能有空指標，即使它是空的。
///
/// ```rust,should_panic
/// use std::ptr;
/// let danger: *mut [u8] = ptr::slice_from_raw_parts_mut(ptr::null_mut(), 0);
/// unsafe {
///     danger.as_mut().expect("references must not be null");
/// }
/// ```
#[inline]
#[stable(feature = "slice_from_raw_parts", since = "1.42.0")]
#[rustc_const_stable(feature = "const_slice_from_raw_parts_mut", since = "1.83.0")]
#[rustc_diagnostic_item = "ptr_slice_from_raw_parts_mut"]
pub const fn slice_from_raw_parts_mut<T>(data: *mut T, len: usize) -> *mut [T] {
    from_raw_parts_mut(data, len)
}

/// 交換相同型別兩個可變位置的值，不對任何一個進行反初始化。
///
/// 除了以下例外情況外，此函式在語義上等同於 [`mem::swap`]：
///
/// * 它操作原始指標而非參考。當參考可用時，應優先使用 [`mem::swap`]。
///
/// * 兩個被指向的值可能重疊。若值確實重疊，則將使用來自 `x` 的重疊記憶體區域。
///   這在下面第二個範例中有說明。
///
/// * 此操作是「無型別」的，即資料可能未初始化或以其他方式違反 `T` 的要求。
///   初始化狀態被精確保留。
///
/// # 安全性
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `x` 和 `y` 都必須對讀取和寫入都是[有效的][valid]。
///   即使另一個指標被寫入，它們也必須保持有效。
///   （這意味著若記憶體範圍重疊，兩個指標相對於彼此不得受到別名限制。）
///
/// * `x` 和 `y` 都必須正確對齊。
///
/// 請注意，即使 `T` 的大小為 `0`，指標也必須正確對齊。
///
/// [valid]: self#safety
///
/// # 範例
///
/// 交換兩個不重疊的區域：
///
/// ```
/// use std::ptr;
///
/// let mut array = [0, 1, 2, 3];
///
/// let (x, y) = array.split_at_mut(2);
/// let x = x.as_mut_ptr().cast::<[u32; 2]>(); // this is `array[0..2]`
/// let y = y.as_mut_ptr().cast::<[u32; 2]>(); // this is `array[2..4]`
///
/// unsafe {
///     ptr::swap(x, y);
///     assert_eq!([2, 3, 0, 1], array);
/// }
/// ```
///
/// 交換兩個重疊的區域：
///
/// ```
/// use std::ptr;
///
/// let mut array: [i32; 4] = [0, 1, 2, 3];
///
/// let array_ptr: *mut i32 = array.as_mut_ptr();
///
/// let x = array_ptr as *mut [i32; 3]; // this is `array[0..3]`
/// let y = unsafe { array_ptr.add(1) } as *mut [i32; 3]; // this is `array[1..4]`
///
/// unsafe {
///     ptr::swap(x, y);
///     // The indices `1..3` of the slice overlap between `x` and `y`.
///     // Reasonable results would be for to them be `[2, 3]`, so that indices `0..3` are
///     // `[1, 2, 3]` (matching `y` before the `swap`); or for them to be `[0, 1]`
///     // so that indices `1..4` are `[0, 1, 2]` (matching `x` before the `swap`).
///     // This implementation is defined to make the latter choice.
///     assert_eq!([1, 0, 1, 2], array);
/// }
/// ```
#[inline]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_swap", since = "1.85.0")]
#[rustc_diagnostic_item = "ptr_swap"]
pub const unsafe fn swap<T>(x: *mut T, y: *mut T) {
    // Give ourselves some scratch space to work with.
    // We do not have to worry about drops: `MaybeUninit` does nothing when dropped.
    let mut tmp = MaybeUninit::<T>::uninit();

    // Perform the swap
    // SAFETY: the caller must guarantee that `x` and `y` are
    // valid for writes and properly aligned. `tmp` cannot be
    // overlapping either `x` or `y` because `tmp` was just allocated
    // on the stack as a separate allocation.
    unsafe {
        copy_nonoverlapping(x, tmp.as_mut_ptr(), 1);
        copy(y, x, 1); // `x` and `y` may overlap
        copy_nonoverlapping(tmp.as_ptr(), y, 1);
    }
}

/// 交換從 `x` 和 `y` 開始的兩個記憶體區域之間的 `count * size_of::<T>()` 個位元組。
/// 這兩個區域*不得*重疊。
///
/// 此操作是「無型別」的，即資料可能未初始化或以其他方式違反 `T` 的要求。
/// 初始化狀態被精確保留。
///
/// # 安全性
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `x` 和 `y` 都必須對 `count * size_of::<T>()` 個位元組的讀取和寫入都是[有效的][valid]。
///
/// * `x` 和 `y` 都必須正確對齊。
///
/// * 從 `x` 開始大小為 `count * size_of::<T>()` 個位元組的記憶體區域*不得*與
///   從 `y` 開始相同大小的記憶體區域重疊。
///
/// 請注意，即使有效複製大小（`count * size_of::<T>()`）為 `0`，指標也必須正確對齊。
///
/// [valid]: self#safety
///
/// # 範例
///
/// 基本用法：
///
/// ```
/// use std::ptr;
///
/// let mut x = [1, 2, 3, 4];
/// let mut y = [7, 8, 9];
///
/// unsafe {
///     ptr::swap_nonoverlapping(x.as_mut_ptr(), y.as_mut_ptr(), 2);
/// }
///
/// assert_eq!(x, [7, 8, 3, 4]);
/// assert_eq!(y, [1, 2, 9]);
/// ```
#[inline]
#[stable(feature = "swap_nonoverlapping", since = "1.27.0")]
#[rustc_const_stable(feature = "const_swap_nonoverlapping", since = "1.88.0")]
#[rustc_diagnostic_item = "ptr_swap_nonoverlapping"]
#[rustc_allow_const_fn_unstable(const_eval_select)] // both implementations behave the same
#[track_caller]
pub const unsafe fn swap_nonoverlapping<T>(x: *mut T, y: *mut T, count: usize) {
    ub_checks::assert_unsafe_precondition!(
        check_library_ub,
        "ptr::swap_nonoverlapping requires that both pointer arguments are aligned and non-null \
        and the specified memory ranges do not overlap",
        (
            x: *mut () = x as *mut (),
            y: *mut () = y as *mut (),
            size: usize = size_of::<T>(),
            align: usize = align_of::<T>(),
            count: usize = count,
        ) => {
            let zero_size = size == 0 || count == 0;
            ub_checks::maybe_is_aligned_and_not_null(x, align, zero_size)
                && ub_checks::maybe_is_aligned_and_not_null(y, align, zero_size)
                && ub_checks::maybe_is_nonoverlapping(x, y, size, count)
        }
    );

    const_eval_select!(
        @capture[T] { x: *mut T, y: *mut T, count: usize }:
        if const {
            // At compile-time we don't need all the special code below.
            // SAFETY: Same preconditions as this function
            unsafe { swap_nonoverlapping_const(x, y, count) }
        } else {
            // Going though a slice here helps codegen know the size fits in `isize`
            let slice = slice_from_raw_parts_mut(x, count);
            // SAFETY: This is all readable from the pointer, meaning it's one
            // allocation, and thus cannot be more than isize::MAX bytes.
            let bytes = unsafe { mem::size_of_val_raw::<[T]>(slice) };
            if let Some(bytes) = NonZero::new(bytes) {
                // SAFETY: These are the same ranges, just expressed in a different
                // type, so they're still non-overlapping.
                unsafe { swap_nonoverlapping_bytes(x.cast(), y.cast(), bytes) };
            }
        }
    )
}

/// 與 [`swap_nonoverlapping`] 具有相同的行為和安全條件
#[inline]
const unsafe fn swap_nonoverlapping_const<T>(x: *mut T, y: *mut T, count: usize) {
    let mut i = 0;
    while i < count {
        // SAFETY: By precondition, `i` is in-bounds because it's below `n`
        let x = unsafe { x.add(i) };
        // SAFETY: By precondition, `i` is in-bounds because it's below `n`
        // and it's distinct from `x` since the ranges are non-overlapping
        let y = unsafe { y.add(i) };

        // SAFETY: we're only ever given pointers that are valid to read/write,
        // including being aligned, and nothing here panics so it's drop-safe.
        unsafe {
            // Note that it's critical that these use `copy_nonoverlapping`,
            // rather than `read`/`write`, to avoid #134713 if T has padding.
            let mut temp = MaybeUninit::<T>::uninit();
            copy_nonoverlapping(x, temp.as_mut_ptr(), 1);
            copy_nonoverlapping(y, x, 1);
            copy_nonoverlapping(temp.as_ptr(), y, 1);
        }

        i += 1;
    }
}

// Don't let MIR inline this, because we really want it to keep its noalias metadata
#[rustc_no_mir_inline]
#[inline]
fn swap_chunk<const N: usize>(x: &mut MaybeUninit<[u8; N]>, y: &mut MaybeUninit<[u8; N]>) {
    let a = *x;
    let b = *y;
    *x = b;
    *y = a;
}

#[inline]
unsafe fn swap_nonoverlapping_bytes(x: *mut u8, y: *mut u8, bytes: NonZero<usize>) {
    // Same as `swap_nonoverlapping::<[u8; N]>`.
    unsafe fn swap_nonoverlapping_chunks<const N: usize>(
        x: *mut MaybeUninit<[u8; N]>,
        y: *mut MaybeUninit<[u8; N]>,
        chunks: NonZero<usize>,
    ) {
        let chunks = chunks.get();
        for i in 0..chunks {
            // SAFETY: i is in [0, chunks) so the adds and dereferences are in-bounds.
            unsafe { swap_chunk(&mut *x.add(i), &mut *y.add(i)) };
        }
    }

    // Same as `swap_nonoverlapping_bytes`, but accepts at most 1+2+4=7 bytes
    #[inline]
    unsafe fn swap_nonoverlapping_short(x: *mut u8, y: *mut u8, bytes: NonZero<usize>) {
        // Tail handling for auto-vectorized code sometimes has element-at-a-time behaviour,
        // see <https://github.com/rust-lang/rust/issues/134946>.
        // By swapping as different sizes, rather than as a loop over bytes,
        // we make sure not to end up with, say, seven byte-at-a-time copies.

        let bytes = bytes.get();
        let mut i = 0;
        macro_rules! swap_prefix {
            ($($n:literal)+) => {$(
                if (bytes & $n) != 0 {
                    // SAFETY: `i` can only have the same bits set as those in bytes,
                    // so these `add`s are in-bounds of `bytes`.  But the bit for
                    // `$n` hasn't been set yet, so the `$n` bytes that `swap_chunk`
                    // will read and write are within the usable range.
                    unsafe { swap_chunk::<$n>(&mut*x.add(i).cast(), &mut*y.add(i).cast()) };
                    i |= $n;
                }
            )+};
        }
        swap_prefix!(4 2 1);
        debug_assert_eq!(i, bytes);
    }

    const CHUNK_SIZE: usize = size_of::<*const ()>();
    let bytes = bytes.get();

    let chunks = bytes / CHUNK_SIZE;
    let tail = bytes % CHUNK_SIZE;
    if let Some(chunks) = NonZero::new(chunks) {
        // SAFETY: this is bytes/CHUNK_SIZE*CHUNK_SIZE bytes, which is <= bytes,
        // so it's within the range of our non-overlapping bytes.
        unsafe { swap_nonoverlapping_chunks::<CHUNK_SIZE>(x.cast(), y.cast(), chunks) };
    }
    if let Some(tail) = NonZero::new(tail) {
        const { assert!(CHUNK_SIZE <= 8) };
        let delta = chunks * CHUNK_SIZE;
        // SAFETY: the tail length is below CHUNK SIZE because of the remainder,
        // and CHUNK_SIZE is at most 8 by the const assert, so tail <= 7
        unsafe { swap_nonoverlapping_short(x.add(delta), y.add(delta), tail) };
    }
}

/// 將 `src` 移入 `dst` 所指向的位置，回傳先前的 `dst` 值。
///
/// 兩個值都不會被丟棄。
///
/// 此函式在語義上等同於 [`mem::replace`]，但它操作原始指標而非參考。
/// 當參考可用時，應優先使用 [`mem::replace`]。
///
/// # 安全性
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `dst` 必須對讀取和寫入都是[有效的][valid]。
///
/// * `dst` 必須正確對齊。
///
/// * `dst` 必須指向型別 `T` 的正確初始化值。
///
/// 請注意，即使 `T` 的大小為 `0`，指標也必須正確對齊。
///
/// [valid]: self#safety
///
/// # 範例
///
/// ```
/// use std::ptr;
///
/// let mut rust = vec!['b', 'u', 's', 't'];
///
/// // `mem::replace` would have the same effect without requiring the unsafe
/// // block.
/// let b = unsafe {
///     ptr::replace(&mut rust[0], 'r')
/// };
///
/// assert_eq!(b, 'b');
/// assert_eq!(rust, &['r', 'u', 's', 't']);
/// ```
#[inline]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_replace", since = "1.83.0")]
#[rustc_diagnostic_item = "ptr_replace"]
#[track_caller]
pub const unsafe fn replace<T>(dst: *mut T, src: T) -> T {
    // SAFETY: the caller must guarantee that `dst` is valid to be
    // cast to a mutable reference (valid for writes, aligned, initialized),
    // and cannot overlap `src` since `dst` must point to a distinct
    // allocation.
    unsafe {
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::replace requires that the pointer argument is aligned and non-null",
            (
                addr: *const () = dst as *const (),
                align: usize = align_of::<T>(),
                is_zst: bool = T::IS_ZST,
            ) => ub_checks::maybe_is_aligned_and_not_null(addr, align, is_zst)
        );
        mem::replace(&mut *dst, src)
    }
}

/// 從 `src` 讀取值而不移動它。這使 `src` 中的記憶體保持不變。
///
/// # 安全性
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `src` 必須對讀取是[有效的][valid]。
///
/// * `src` 必須正確對齊。若不是這種情況，請使用 [`read_unaligned`]。
///
/// * `src` 必須指向型別 `T` 的正確初始化值。
///
/// 請注意，即使 `T` 的大小為 `0`，指標也必須正確對齊。
///
/// # 範例
///
/// 基本用法：
///
/// ```
/// let x = 12;
/// let y = &x as *const i32;
///
/// unsafe {
///     assert_eq!(std::ptr::read(y), 12);
/// }
/// ```
///
/// 手動實作 [`mem::swap`]：
///
/// ```
/// use std::ptr;
///
/// fn swap<T>(a: &mut T, b: &mut T) {
///     unsafe {
///         // Create a bitwise copy of the value at `a` in `tmp`.
///         let tmp = ptr::read(a);
///
///         // Exiting at this point (either by explicitly returning or by
///         // calling a function which panics) would cause the value in `tmp` to
///         // be dropped while the same value is still referenced by `a`. This
///         // could trigger undefined behavior if `T` is not `Copy`.
///
///         // Create a bitwise copy of the value at `b` in `a`.
///         // This is safe because mutable references cannot alias.
///         ptr::copy_nonoverlapping(b, a, 1);
///
///         // As above, exiting here could trigger undefined behavior because
///         // the same value is referenced by `a` and `b`.
///
///         // Move `tmp` into `b`.
///         ptr::write(b, tmp);
///
///         // `tmp` has been moved (`write` takes ownership of its second argument),
///         // so nothing is dropped implicitly here.
///     }
/// }
///
/// let mut foo = "foo".to_owned();
/// let mut bar = "bar".to_owned();
///
/// swap(&mut foo, &mut bar);
///
/// assert_eq!(foo, "bar");
/// assert_eq!(bar, "foo");
/// ```
///
/// ## 回傳值的擁有權
///
/// `read` 會建立 `T` 的位元組複製，不論 `T` 是否為 [`Copy`]。
/// 若 `T` 不是 [`Copy`]，同時使用回傳值和 `*src` 的值可能違反記憶體安全性。
/// 請注意，對 `*src` 賦值算作一次使用，因為它會嘗試丟棄 `*src` 的值。
///
/// [`write()`] 可用於覆寫資料而不導致其被丟棄。
///
/// ```
/// use std::ptr;
///
/// let mut s = String::from("foo");
/// unsafe {
///     // `s2` now points to the same underlying memory as `s`.
///     let mut s2: String = ptr::read(&s);
///
///     assert_eq!(s2, "foo");
///
///     // Assigning to `s2` causes its original value to be dropped. Beyond
///     // this point, `s` must no longer be used, as the underlying memory has
///     // been freed.
///     s2 = String::default();
///     assert_eq!(s2, "");
///
///     // Assigning to `s` would cause the old value to be dropped again,
///     // resulting in undefined behavior.
///     // s = String::from("bar"); // ERROR
///
///     // `ptr::write` can be used to overwrite a value without dropping it.
///     ptr::write(&mut s, String::from("bar"));
/// }
///
/// assert_eq!(s, "bar");
/// ```
///
/// [valid]: self#safety
#[inline]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_ptr_read", since = "1.71.0")]
#[track_caller]
#[rustc_diagnostic_item = "ptr_read"]
pub const unsafe fn read<T>(src: *const T) -> T {
    // It would be semantically correct to implement this via `copy_nonoverlapping`
    // and `MaybeUninit`, as was done before PR #109035. Calling `assume_init`
    // provides enough information to know that this is a typed operation.

    // However, as of March 2023 the compiler was not capable of taking advantage
    // of that information. Thus, the implementation here switched to an intrinsic,
    // which lowers to `_0 = *src` in MIR, to address a few issues:
    //
    // - Using `MaybeUninit::assume_init` after a `copy_nonoverlapping` was not
    //   turning the untyped copy into a typed load. As such, the generated
    //   `load` in LLVM didn't get various metadata, such as `!range` (#73258),
    //   `!nonnull`, and `!noundef`, resulting in poorer optimization.
    // - Going through the extra local resulted in multiple extra copies, even
    //   in optimized MIR.  (Ignoring StorageLive/Dead, the intrinsic is one
    //   MIR statement, while the previous implementation was eight.)  LLVM
    //   could sometimes optimize them away, but because `read` is at the core
    //   of so many things, not having them in the first place improves what we
    //   hand off to the backend.  For example, `mem::replace::<Big>` previously
    //   emitted 4 `alloca` and 6 `memcpy`s, but is now 1 `alloc` and 3 `memcpy`s.
    // - In general, this approach keeps us from getting any more bugs (like
    //   #106369) that boil down to "`read(p)` is worse than `*p`", as this
    //   makes them look identical to the backend (or other MIR consumers).
    //
    // Future enhancements to MIR optimizations might well allow this to return
    // to the previous implementation, rather than using an intrinsic.

    // SAFETY: the caller must guarantee that `src` is valid for reads.
    unsafe {
        #[cfg(debug_assertions)] // Too expensive to always enable (for now?)
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::read requires that the pointer argument is aligned and non-null",
            (
                addr: *const () = src as *const (),
                align: usize = align_of::<T>(),
                is_zst: bool = T::IS_ZST,
            ) => ub_checks::maybe_is_aligned_and_not_null(addr, align, is_zst)
        );
        crate::intrinsics::read_via_copy(src)
    }
}

/// 從 `src` 讀取值而不移動它。這使 `src` 中的記憶體保持不變。
///
/// 與 [`read`] 不同，`read_unaligned` 可以與未對齊的指標一起使用。
///
/// # 安全性
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `src` 必須對讀取是[有效的][valid]。
///
/// * `src` 必須指向型別 `T` 的正確初始化值。
///
/// 與 [`read`] 一樣，`read_unaligned` 會建立 `T` 的位元組複製，不論 `T` 是否為 [`Copy`]。
/// 若 `T` 不是 [`Copy`]，同時使用回傳值和 `*src` 的值可能[違反記憶體安全性][read-ownership]。
///
/// [read-ownership]: read#ownership-of-the-returned-value
/// [valid]: self#safety
///
/// ## 關於 `packed` 結構體
///
/// 嘗試使用像 `&packed.unaligned as *const FieldType` 這樣的表達式建立指向 `unaligned` 結構體欄位的
/// 原始指標，會在轉換為原始指標之前建立一個未對齊的中間參考。
/// 該參考是臨時的且立即轉型並不重要，因為編譯器始終期望參考被正確對齊。
/// 因此，使用 `&packed.unaligned as *const FieldType` 會在您的程式中立即引發
/// *未定義行為*。
///
/// 您必須改用 `&raw const` 語法來建立指標。
/// 您可以將該構造的指標與此函式一起使用。
///
/// 以下是不應做的事情以及它與 `read_unaligned` 的關係的範例：
///
/// ```
/// #[repr(packed, C)]
/// struct Packed {
///     _padding: u8,
///     unaligned: u32,
/// }
///
/// let packed = Packed {
///     _padding: 0x00,
///     unaligned: 0x01020304,
/// };
///
/// // Take the address of a 32-bit integer which is not aligned.
/// // In contrast to `&packed.unaligned as *const _`, this has no undefined behavior.
/// let unaligned = &raw const packed.unaligned;
///
/// let v = unsafe { std::ptr::read_unaligned(unaligned) };
/// assert_eq!(v, 0x01020304);
/// ```
///
/// 但是直接存取未對齊欄位，例如 `packed.unaligned`，是安全的。
///
/// # 範例
///
/// 從位元組緩衝區讀取 `usize` 值：
///
/// ```
/// fn read_usize(x: &[u8]) -> usize {
///     assert!(x.len() >= size_of::<usize>());
///
///     let ptr = x.as_ptr() as *const usize;
///
///     unsafe { ptr.read_unaligned() }
/// }
/// ```
#[inline]
#[stable(feature = "ptr_unaligned", since = "1.17.0")]
#[rustc_const_stable(feature = "const_ptr_read", since = "1.71.0")]
#[track_caller]
#[rustc_diagnostic_item = "ptr_read_unaligned"]
pub const unsafe fn read_unaligned<T>(src: *const T) -> T {
    let mut tmp = MaybeUninit::<T>::uninit();
    // SAFETY: the caller must guarantee that `src` is valid for reads.
    // `src` cannot overlap `tmp` because `tmp` was just allocated on
    // the stack as a separate allocation.
    //
    // Also, since we just wrote a valid value into `tmp`, it is guaranteed
    // to be properly initialized.
    unsafe {
        copy_nonoverlapping(src as *const u8, tmp.as_mut_ptr() as *mut u8, size_of::<T>());
        tmp.assume_init()
    }
}

/// 用給定值覆寫記憶體位置，而不讀取或丟棄舊值。
///
/// `write` 不會丟棄 `dst` 的內容。這是安全的，但可能導致配置或資源洩漏，
/// 因此應注意不要覆寫應該被丟棄的物件。
///
/// 此外，它不會丟棄 `src`。在語義上，`src` 被移動到 `dst` 所指向的位置。
///
/// 這適用於初始化未初始化的記憶體，或覆寫之前已 [`read`] 過的記憶體。
///
/// # 安全性
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `dst` 必須對寫入是[有效的][valid]。
///
/// * `dst` 必須正確對齊。若不是這種情況，請使用 [`write_unaligned`]。
///
/// 請注意，即使 `T` 的大小為 `0`，指標也必須正確對齊。
///
/// [valid]: self#safety
///
/// # 範例
///
/// 基本用法：
///
/// ```
/// let mut x = 0;
/// let y = &mut x as *mut i32;
/// let z = 12;
///
/// unsafe {
///     std::ptr::write(y, z);
///     assert_eq!(std::ptr::read(y), 12);
/// }
/// ```
///
/// 手動實作 [`mem::swap`]：
///
/// ```
/// use std::ptr;
///
/// fn swap<T>(a: &mut T, b: &mut T) {
///     unsafe {
///         // Create a bitwise copy of the value at `a` in `tmp`.
///         let tmp = ptr::read(a);
///
///         // Exiting at this point (either by explicitly returning or by
///         // calling a function which panics) would cause the value in `tmp` to
///         // be dropped while the same value is still referenced by `a`. This
///         // could trigger undefined behavior if `T` is not `Copy`.
///
///         // Create a bitwise copy of the value at `b` in `a`.
///         // This is safe because mutable references cannot alias.
///         ptr::copy_nonoverlapping(b, a, 1);
///
///         // As above, exiting here could trigger undefined behavior because
///         // the same value is referenced by `a` and `b`.
///
///         // Move `tmp` into `b`.
///         ptr::write(b, tmp);
///
///         // `tmp` has been moved (`write` takes ownership of its second argument),
///         // so nothing is dropped implicitly here.
///     }
/// }
///
/// let mut foo = "foo".to_owned();
/// let mut bar = "bar".to_owned();
///
/// swap(&mut foo, &mut bar);
///
/// assert_eq!(foo, "bar");
/// assert_eq!(bar, "foo");
/// ```
#[inline]
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
#[rustc_diagnostic_item = "ptr_write"]
#[track_caller]
pub const unsafe fn write<T>(dst: *mut T, src: T) {
    // Semantically, it would be fine for this to be implemented as a
    // `copy_nonoverlapping` and appropriate drop suppression of `src`.

    // However, implementing via that currently produces more MIR than is ideal.
    // Using an intrinsic keeps it down to just the simple `*dst = move src` in
    // MIR (11 statements shorter, at the time of writing), and also allows
    // `src` to stay an SSA value in codegen_ssa, rather than a memory one.

    // SAFETY: the caller must guarantee that `dst` is valid for writes.
    // `dst` cannot overlap `src` because the caller has mutable access
    // to `dst` while `src` is owned by this function.
    unsafe {
        #[cfg(debug_assertions)] // Too expensive to always enable (for now?)
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::write requires that the pointer argument is aligned and non-null",
            (
                addr: *mut () = dst as *mut (),
                align: usize = align_of::<T>(),
                is_zst: bool = T::IS_ZST,
            ) => ub_checks::maybe_is_aligned_and_not_null(addr, align, is_zst)
        );
        intrinsics::write_via_move(dst, src)
    }
}

/// 用給定值覆寫記憶體位置，而不讀取或丟棄舊值。
///
/// 與 [`write()`] 不同，指標可以是未對齊的。
///
/// `write_unaligned` 不會丟棄 `dst` 的內容。這是安全的，但可能導致配置或資源洩漏，
/// 因此應注意不要覆寫應該被丟棄的物件。
///
/// 此外，它不會丟棄 `src`。在語義上，`src` 被移動到 `dst` 所指向的位置。
///
/// 這適用於初始化未初始化的記憶體，或覆寫之前已用 [`read_unaligned`] 讀取過的記憶體。
///
/// # 安全性
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `dst` 必須對寫入是[有效的][valid]。
///
/// [valid]: self#safety
///
/// ## 關於 `packed` 結構體
///
/// 嘗試使用像 `&packed.unaligned as *const FieldType` 這樣的表達式建立指向 `unaligned` 結構體欄位的
/// 原始指標，會在轉換為原始指標之前建立一個未對齊的中間參考。
/// 該參考是臨時的且立即轉型並不重要，因為編譯器始終期望參考被正確對齊。
/// 因此，使用 `&packed.unaligned as *const FieldType` 會在您的程式中立即引發
/// *未定義行為*。
///
/// 您必須改用 `&raw mut` 語法來建立指標。
/// 您可以將該構造的指標與此函式一起使用。
///
/// 以下是如何操作及其與 `write_unaligned` 關係的範例：
///
/// ```
/// #[repr(packed, C)]
/// struct Packed {
///     _padding: u8,
///     unaligned: u32,
/// }
///
/// let mut packed: Packed = unsafe { std::mem::zeroed() };
///
/// // Take the address of a 32-bit integer which is not aligned.
/// // In contrast to `&packed.unaligned as *mut _`, this has no undefined behavior.
/// let unaligned = &raw mut packed.unaligned;
///
/// unsafe { std::ptr::write_unaligned(unaligned, 42) };
///
/// assert_eq!({packed.unaligned}, 42); // `{...}` forces copying the field instead of creating a reference.
/// ```
///
/// 但是直接存取未對齊欄位，例如 `packed.unaligned`，是安全的（如上面的 `assert_eq!` 所示）。
///
/// # 範例
///
/// 向位元組緩衝區寫入 `usize` 值：
///
/// ```
/// fn write_usize(x: &mut [u8], val: usize) {
///     assert!(x.len() >= size_of::<usize>());
///
///     let ptr = x.as_mut_ptr() as *mut usize;
///
///     unsafe { ptr.write_unaligned(val) }
/// }
/// ```
#[inline]
#[stable(feature = "ptr_unaligned", since = "1.17.0")]
#[rustc_const_stable(feature = "const_ptr_write", since = "1.83.0")]
#[rustc_diagnostic_item = "ptr_write_unaligned"]
#[track_caller]
pub const unsafe fn write_unaligned<T>(dst: *mut T, src: T) {
    // SAFETY: the caller must guarantee that `dst` is valid for writes.
    // `dst` cannot overlap `src` because the caller has mutable access
    // to `dst` while `src` is owned by this function.
    unsafe {
        copy_nonoverlapping((&raw const src) as *const u8, dst as *mut u8, size_of::<T>());
        // We are calling the intrinsic directly to avoid function calls in the generated code.
        intrinsics::forget(src);
    }
}

/// 對 `src` 的值執行揮發性讀取而不移動它。
///
/// 揮發性操作的目的是作用於 I/O 記憶體。因此，它們被視為外部可觀察的事件
/// （就像系統呼叫，但更不透明），並保證不會被編譯器跨其他外部可觀察事件消除或重新排序。
/// 考慮到這一點，有兩種使用情況需要區分：
///
/// - 當揮發性操作用於[配置][allocation]內的記憶體時，它的行為完全與
///   [`read`] 相同，但有額外保證不會被消除或重新排序（見上文）。
///   這意味著操作將實際存取記憶體，而不是例如被降低為重用先前讀取的資料。
///   除此之外，所有通常的記憶體存取規則都適用（包括來源出處）。
///   特別是，就像在 C 中一樣，操作是否揮發性對於涉及多執行緒並發存取的問題
///   沒有任何影響。揮發性存取在這方面的行為與非原子存取完全相同。
///
/// - 然而，揮發性操作也可用於存取任何 Rust 配置*外部*的記憶體。
///   在這種使用情況下，指標*不必*對讀取是[有效的][valid]。
///   這通常用於必須透過 I/O 記憶體映射存取的 CPU 和外設暫存器，
///   最常見的是在硬體保留的固定位址。這些通常具有與其操作相關的特殊語義，
///   不能用作通用記憶體。在此，任何位址值都是可能的，包括 0 和 [`usize::MAX`]，
///   只要此類讀取的語義由目標硬體明確定義即可。指標的來源出處無關緊要，
///   可以使用 [`without_provenance`] 建立。存取不得觸發陷阱。它可能會產生副作用，
///   但這些副作用不得以任何方式影響 Rust 分配的記憶體。
///   此存取仍然不被視為[原子的][atomic]，因此不能用於執行緒間同步。
///
/// 請注意，T 是零大小型別的揮發性記憶體操作是空操作，可能被忽略。
///
/// [allocation]: crate::ptr#allocated-object
/// [atomic]: crate::sync::atomic#memory-model-for-atomic-accesses
///
/// # 安全性
///
/// 與 [`read`] 一樣，`read_volatile` 會建立 `T` 的位元組複製，不論 `T` 是否為 [`Copy`]。
/// 若 `T` 不是 [`Copy`]，同時使用回傳值和 `*src` 的值可能[違反記憶體安全性][read-ownership]。
/// 然而，在揮發性記憶體中儲存非 [`Copy`] 型別幾乎肯定是不正確的。
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `src` 必須對讀取是[有效的][valid]，或者它必須指向所有 Rust 配置之外的記憶體，
///   且從該記憶體讀取必須：
///   - 不觸發陷阱，且
///   - 不導致 Rust 配置內的任何記憶體被修改。
///
/// * `src` 必須正確對齊。
///
/// * 從 `src` 讀取必須產生型別 `T` 的正確初始化值。
///
/// 請注意，即使 `T` 的大小為 `0`，指標也必須正確對齊。
///
/// [valid]: self#safety
/// [read-ownership]: read#ownership-of-the-returned-value
///
/// # 範例
///
/// 基本用法：
///
/// ```
/// let x = 12;
/// let y = &x as *const i32;
///
/// unsafe {
///     assert_eq!(std::ptr::read_volatile(y), 12);
/// }
/// ```
#[inline]
#[stable(feature = "volatile", since = "1.9.0")]
#[track_caller]
#[rustc_diagnostic_item = "ptr_read_volatile"]
pub unsafe fn read_volatile<T>(src: *const T) -> T {
    // SAFETY: the caller must uphold the safety contract for `volatile_load`.
    unsafe {
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::read_volatile requires that the pointer argument is aligned",
            (
                addr: *const () = src as *const (),
                align: usize = align_of::<T>(),
            ) => ub_checks::maybe_is_aligned(addr, align)
        );
        intrinsics::volatile_load(src)
    }
}

/// 對記憶體位置執行揮發性寫入給定值，而不讀取或丟棄舊值。
///
/// 揮發性操作的目的是作用於 I/O 記憶體。因此，它們被視為外部可觀察的事件
/// （就像系統呼叫），並保證不會被編譯器跨其他外部可觀察事件消除或重新排序。
/// 考慮到這一點，有兩種使用情況需要區分：
///
/// - 當揮發性操作用於[配置][allocation]內的記憶體時，它的行為完全與
///   [`write`][write()] 相同，但有額外保證不會被消除或重新排序（見上文）。
///   這意味著操作將實際存取記憶體，而不是例如被降低為暫存器存取。
///   除此之外，所有通常的記憶體存取規則都適用（包括來源出處）。
///   特別是，就像在 C 中一樣，操作是否揮發性對於涉及多執行緒並發存取的問題
///   沒有任何影響。揮發性存取在這方面的行為與非原子存取完全相同。
///
/// - 然而，揮發性操作也可用於存取任何 Rust 配置*外部*的記憶體。
///   在這種使用情況下，指標*不必*對寫入是[有效的][valid]。
///   這通常用於必須透過 I/O 記憶體映射存取的 CPU 和外設暫存器，
///   最常見的是在硬體保留的固定位址。這些通常具有與其操作相關的特殊語義，
///   不能用作通用記憶體。在此，任何位址值都是可能的，包括 0 和 [`usize::MAX`]，
///   只要此類寫入的語義由目標硬體明確定義即可。指標的來源出處無關緊要，
///   可以使用 [`without_provenance`] 建立。存取不得觸發陷阱。它可能會產生副作用，
///   但這些副作用不得以任何方式影響 Rust 分配的記憶體。
///   此存取仍然不被視為[原子的][atomic]，因此不能用於執行緒間同步。
///
/// 請注意，零大小型別上的揮發性記憶體操作（例如，若將零大小型別傳遞給 `write_volatile`）
/// 是空操作，可能被忽略。
///
/// `write_volatile` 不會丟棄 `dst` 的內容。這是安全的，但可能導致配置或資源洩漏，
/// 因此在操作 Rust 記憶體時，應注意不要覆寫應該被丟棄的物件。此外，它不會丟棄 `src`。
/// 在語義上，`src` 被移動到 `dst` 所指向的位置。
///
/// [allocation]: crate::ptr#allocated-object
/// [atomic]: crate::sync::atomic#memory-model-for-atomic-accesses
///
/// # 安全性
///
/// 若違反以下任何條件，則行為未定義：
///
/// * `dst` 必須對寫入是[有效的][valid]，或者它必須指向所有 Rust 配置之外的記憶體，
///   且向該記憶體寫入必須：
///   - 不觸發陷阱，且
///   - 不導致 Rust 配置內的任何記憶體被修改。
///
/// * `dst` 必須正確對齊。
///
/// 請注意，即使 `T` 的大小為 `0`，指標也必須正確對齊。
///
/// [valid]: self#safety
///
/// # 範例
///
/// 基本用法：
///
/// ```
/// let mut x = 0;
/// let y = &mut x as *mut i32;
/// let z = 12;
///
/// unsafe {
///     std::ptr::write_volatile(y, z);
///     assert_eq!(std::ptr::read_volatile(y), 12);
/// }
/// ```
#[inline]
#[stable(feature = "volatile", since = "1.9.0")]
#[rustc_diagnostic_item = "ptr_write_volatile"]
#[track_caller]
pub unsafe fn write_volatile<T>(dst: *mut T, src: T) {
    // SAFETY: the caller must uphold the safety contract for `volatile_store`.
    unsafe {
        ub_checks::assert_unsafe_precondition!(
            check_language_ub,
            "ptr::write_volatile requires that the pointer argument is aligned",
            (
                addr: *mut () = dst as *mut (),
                align: usize = align_of::<T>(),
            ) => ub_checks::maybe_is_aligned(addr, align)
        );
        intrinsics::volatile_store(dst, src);
    }
}

/// 計算可增加指標對齊的元素偏移量。
///
/// 計算一個元素偏移量（而非位元組偏移量），當其加到給定指標 `p` 時，
/// 會將 `p` 的對齊增加到至少給定的對齊 `a`。
///
/// # 安全性
/// `a` 必須是二的冪次。
///
/// # 注意事項
/// 此實作已謹慎設計以避免恐慌。此函式發生恐慌是未定義行為。
/// 此處唯一可做的實際變更是更改 `INV_TABLE_MOD_16` 及相關常數。
///
/// 若我們決定允許使用非二的冪次的 `a` 呼叫此內建函式，
/// 可能更明智的做法是改為簡單實作，而不是嘗試調整此實作以適應該變更。
///
/// 如有任何問題請聯繫 @nagisa。
#[allow(ptr_to_integer_transmute_in_consts)]
pub(crate) unsafe fn align_offset<T: Sized>(p: *const T, a: usize) -> usize {
    // FIXME(#75598): Direct use of these intrinsics improves codegen significantly at opt-level <=
    // 1, where the method versions of these operations are not inlined.
    use intrinsics::{
        assume, cttz_nonzero, exact_div, mul_with_overflow, unchecked_rem, unchecked_shl,
        unchecked_shr, unchecked_sub, wrapping_add, wrapping_mul, wrapping_sub,
    };

    /// 計算 `x` 對模 `m` 的乘法模反元素。
    ///
    /// 此實作針對 `align_offset` 進行了調整，具有以下前置條件：
    ///
    /// * `m` 是二的冪次；
    /// * `x < m`；（若 `x ≥ m`，請傳入 `x % m`）
    ///
    /// 此函式的實作永遠不得恐慌。
    #[inline]
    const unsafe fn mod_inv(x: usize, m: usize) -> usize {
        /// 模 2⁴ = 16 的乘法模反元素表。
        ///
        /// 請注意，此表不包含反元素不存在的值（即，對於
        /// `0⁻¹ mod 16`、`2⁻¹ mod 16` 等）
        const INV_TABLE_MOD_16: [u8; 8] = [1, 11, 13, 7, 9, 3, 5, 15];
        /// `INV_TABLE_MOD_16` 所適用的模數。
        const INV_TABLE_MOD: usize = 16;

        // SAFETY: `m` is required to be a power-of-two, hence non-zero.
        let m_minus_one = unsafe { unchecked_sub(m, 1) };
        let mut inverse = INV_TABLE_MOD_16[(x & (INV_TABLE_MOD - 1)) >> 1] as usize;
        let mut mod_gate = INV_TABLE_MOD;
        // We iterate "up" using the following formula:
        //
        // $$ xy ≡ 1 (mod 2ⁿ) → xy (2 - xy) ≡ 1 (mod 2²ⁿ) $$
        //
        // This application needs to be applied at least until `2²ⁿ ≥ m`, at which point we can
        // finally reduce the computation to our desired `m` by taking `inverse mod m`.
        //
        // This computation is `O(log log m)`, which is to say, that on 64-bit machines this loop
        // will always finish in at most 4 iterations.
        loop {
            // y = y * (2 - xy) mod n
            //
            // Note, that we use wrapping operations here intentionally – the original formula
            // uses e.g., subtraction `mod n`. It is entirely fine to do them `mod
            // usize::MAX` instead, because we take the result `mod n` at the end
            // anyway.
            if mod_gate >= m {
                break;
            }
            inverse = wrapping_mul(inverse, wrapping_sub(2usize, wrapping_mul(x, inverse)));
            let (new_gate, overflow) = mul_with_overflow(mod_gate, mod_gate);
            if overflow {
                break;
            }
            mod_gate = new_gate;
        }
        inverse & m_minus_one
    }

    let stride = size_of::<T>();

    let addr: usize = p.addr();

    // SAFETY: `a` is a power-of-two, therefore non-zero.
    let a_minus_one = unsafe { unchecked_sub(a, 1) };

    if stride == 0 {
        // SPECIAL_CASE: handle 0-sized types. No matter how many times we step, the address will
        // stay the same, so no offset will be able to align the pointer unless it is already
        // aligned. This branch _will_ be optimized out as `stride` is known at compile-time.
        let p_mod_a = addr & a_minus_one;
        return if p_mod_a == 0 { 0 } else { usize::MAX };
    }

    // SAFETY: `stride == 0` case has been handled by the special case above.
    let a_mod_stride = unsafe { unchecked_rem(a, stride) };
    if a_mod_stride == 0 {
        // SPECIAL_CASE: In cases where the `a` is divisible by `stride`, byte offset to align a
        // pointer can be computed more simply through `-p (mod a)`. In the off-chance the byte
        // offset is not a multiple of `stride`, the input pointer was misaligned and no pointer
        // offset will be able to produce a `p` aligned to the specified `a`.
        //
        // The naive `-p (mod a)` equation inhibits LLVM's ability to select instructions
        // like `lea`. We compute `(round_up_to_next_alignment(p, a) - p)` instead. This
        // redistributes operations around the load-bearing, but pessimizing `and` instruction
        // sufficiently for LLVM to be able to utilize the various optimizations it knows about.
        //
        // LLVM handles the branch here particularly nicely. If this branch needs to be evaluated
        // at runtime, it will produce a mask `if addr_mod_stride == 0 { 0 } else { usize::MAX }`
        // in a branch-free way and then bitwise-OR it with whatever result the `-p mod a`
        // computation produces.

        let aligned_address = wrapping_add(addr, a_minus_one) & wrapping_sub(0, a);
        let byte_offset = wrapping_sub(aligned_address, addr);
        // FIXME: Remove the assume after <https://github.com/llvm/llvm-project/issues/62502>
        // SAFETY: Masking by `-a` can only affect the low bits, and thus cannot have reduced
        // the value by more than `a-1`, so even though the intermediate values might have
        // wrapped, the byte_offset is always in `[0, a)`.
        unsafe { assume(byte_offset < a) };

        // SAFETY: `stride == 0` case has been handled by the special case above.
        let addr_mod_stride = unsafe { unchecked_rem(addr, stride) };

        return if addr_mod_stride == 0 {
            // SAFETY: `stride` is non-zero. This is guaranteed to divide exactly as well, because
            // addr has been verified to be aligned to the original type’s alignment requirements.
            unsafe { exact_div(byte_offset, stride) }
        } else {
            usize::MAX
        };
    }

    // GENERAL_CASE: From here on we’re handling the very general case where `addr` may be
    // misaligned, there isn’t an obvious relationship between `stride` and `a` that we can take an
    // advantage of, etc. This case produces machine code that isn’t particularly high quality,
    // compared to the special cases above. The code produced here is still within the realm of
    // miracles, given the situations this case has to deal with.

    // SAFETY: a is power-of-two hence non-zero. stride == 0 case is handled above.
    // FIXME(const-hack) replace with min
    let gcdpow = unsafe {
        let x = cttz_nonzero(stride);
        let y = cttz_nonzero(a);
        if x < y { x } else { y }
    };
    // SAFETY: gcdpow has an upper-bound that’s at most the number of bits in a `usize`.
    let gcd = unsafe { unchecked_shl(1usize, gcdpow) };
    // SAFETY: gcd is always greater or equal to 1.
    if addr & unsafe { unchecked_sub(gcd, 1) } == 0 {
        // This branch solves for the following linear congruence equation:
        //
        // ` p + so = 0 mod a `
        //
        // `p` here is the pointer value, `s` - stride of `T`, `o` offset in `T`s, and `a` - the
        // requested alignment.
        //
        // With `g = gcd(a, s)`, and the above condition asserting that `p` is also divisible by
        // `g`, we can denote `a' = a/g`, `s' = s/g`, `p' = p/g`, then this becomes equivalent to:
        //
        // ` p' + s'o = 0 mod a' `
        // ` o = (a' - (p' mod a')) * (s'^-1 mod a') `
        //
        // The first term is "the relative alignment of `p` to `a`" (divided by the `g`), the
        // second term is "how does incrementing `p` by `s` bytes change the relative alignment of
        // `p`" (again divided by `g`). Division by `g` is necessary to make the inverse well
        // formed if `a` and `s` are not co-prime.
        //
        // Furthermore, the result produced by this solution is not "minimal", so it is necessary
        // to take the result `o mod lcm(s, a)`. This `lcm(s, a)` is the same as `a'`.

        // SAFETY: `gcdpow` has an upper-bound not greater than the number of trailing 0-bits in
        // `a`.
        let a2 = unsafe { unchecked_shr(a, gcdpow) };
        // SAFETY: `a2` is non-zero. Shifting `a` by `gcdpow` cannot shift out any of the set bits
        // in `a` (of which it has exactly one).
        let a2minus1 = unsafe { unchecked_sub(a2, 1) };
        // SAFETY: `gcdpow` has an upper-bound not greater than the number of trailing 0-bits in
        // `a`.
        let s2 = unsafe { unchecked_shr(stride & a_minus_one, gcdpow) };
        // SAFETY: `gcdpow` has an upper-bound not greater than the number of trailing 0-bits in
        // `a`. Furthermore, the subtraction cannot overflow, because `a2 = a >> gcdpow` will
        // always be strictly greater than `(p % a) >> gcdpow`.
        let minusp2 = unsafe { unchecked_sub(a2, unchecked_shr(addr & a_minus_one, gcdpow)) };
        // SAFETY: `a2` is a power-of-two, as proven above. `s2` is strictly less than `a2`
        // because `(s % a) >> gcdpow` is strictly less than `a >> gcdpow`.
        return wrapping_mul(minusp2, unsafe { mod_inv(s2, a2) }) & a2minus1;
    }

    // Cannot be aligned at all.
    usize::MAX
}

/// 比較原始指標是否相等。
///
/// 這與使用 `==` 運算子相同，但泛型性更低：
/// 引數必須是 `*const T` 原始指標，
/// 而不是任何實作了 `PartialEq` 的東西。
///
/// 這可用於透過位址比較 `&T` 參考（它們隱式強制轉型為 `*const T`），
/// 而不是比較它們所指向的值
/// （這是 `PartialEq for &T` 實作所做的事）。
///
/// 在比較寬指標時，位址和元資料都會被測試是否相等。
/// 然而，請注意比較特徵物件指標（`*const dyn Trait`）是不可靠的：
/// 指向相同底層型別的值的指標可能比較不相等（因為 vtable 在多個程式碼生成單元中被複製），
/// 而指向*不同*底層型別的值的指標可能比較相等
/// （因為相同的 vtable 可以在程式碼生成單元中被去重複）。
///
/// # 範例
///
/// ```
/// use std::ptr;
///
/// let five = 5;
/// let other_five = 5;
/// let five_ref = &five;
/// let same_five_ref = &five;
/// let other_five_ref = &other_five;
///
/// assert!(five_ref == same_five_ref);
/// assert!(ptr::eq(five_ref, same_five_ref));
///
/// assert!(five_ref == other_five_ref);
/// assert!(!ptr::eq(five_ref, other_five_ref));
/// ```
///
/// 切片也透過長度進行比較（胖指標）：
///
/// ```
/// let a = [1, 2, 3];
/// assert!(std::ptr::eq(&a[..3], &a[..3]));
/// assert!(!std::ptr::eq(&a[..2], &a[..3]));
/// assert!(!std::ptr::eq(&a[0..2], &a[1..3]));
/// ```
#[stable(feature = "ptr_eq", since = "1.17.0")]
#[inline(always)]
#[must_use = "pointer comparison produces a value"]
#[rustc_diagnostic_item = "ptr_eq"]
#[allow(ambiguous_wide_pointer_comparisons)] // it's actually clear here
pub fn eq<T: PointeeSized>(a: *const T, b: *const T) -> bool {
    a == b
}

/// 比較兩個指標的*位址*是否相等，忽略胖指標中的任何元資料。
///
/// 若引數是相同型別的細指標，則這與 [`eq`] 相同。
///
/// # 範例
///
/// ```
/// use std::ptr;
///
/// let whole: &[i32; 3] = &[1, 2, 3];
/// let first: &i32 = &whole[0];
///
/// assert!(ptr::addr_eq(whole, first));
/// assert!(!ptr::eq::<dyn std::fmt::Debug>(whole, first));
/// ```
#[stable(feature = "ptr_addr_eq", since = "1.76.0")]
#[inline(always)]
#[must_use = "pointer comparison produces a value"]
pub fn addr_eq<T: PointeeSized, U: PointeeSized>(p: *const T, q: *const U) -> bool {
    (p as *const ()) == (q as *const ())
}

/// 比較兩個函式指標的*位址*是否相等。
///
/// 這與 `f == g` 相同，但使用此函式明確表明涉及函式指標比較可能令人意外的語義。
///
/// 關於函式如何編譯，保證**非常少**，它們沒有固有的「身份」；特別是，此比較：
///
/// * 在函式等效的情況下，可能意外地回傳 `true`。
///
///   例如，以下程式在以優化編譯時可能（但不保證）印出 `(true, true)`：
///
///   ```
///   let f: fn(i32) -> i32 = |x| x;
///   let g: fn(i32) -> i32 = |x| x + 0;  // different closure, different body
///   let h: fn(u32) -> u32 = |x| x + 0;  // different signature too
///   dbg!(std::ptr::fn_addr_eq(f, g), std::ptr::fn_addr_eq(f, h)); // not guaranteed to be equal
///   ```
///
/// * 在任何情況下都可能回傳 `false`。
///
///   這對泛型函式特別可能，但也可能發生在任何函式上。
///   （從實作角度來看，這是可能的，因為函式有時可能被編譯器處理多次，
///   導致重複的機器碼。）
///
/// 儘管有這些假陽性和假陰性，此比較仍然可能有用。
/// 具體而言，若
///
/// * `T` 與 `U` 是相同型別，`T` 是 `U` 的[子型別][subtype]，或 `U` 是 `T` 的[子型別][subtype]，且
/// * `ptr::fn_addr_eq(f, g)` 回傳 true，
///
/// 則呼叫 `f` 和呼叫 `g` 將是等效的。
///
///
/// # 範例
///
/// ```
/// use std::ptr;
///
/// fn a() { println!(“a”); }
/// fn b() { println!(“b”); }
/// assert!(!ptr::fn_addr_eq(a as fn(), b as fn()));
/// ```
///
/// [subtype]: https://doc.rust-lang.org/reference/subtyping.html
#[stable(feature = "ptr_fn_addr_eq", since = "1.85.0")]
#[inline(always)]
#[must_use = "function pointer comparison produces a value"]
pub fn fn_addr_eq<T: FnPtr, U: FnPtr>(f: T, g: U) -> bool {
    f.addr() == g.addr()
}

/// 對原始指標進行雜湊。
///
/// 這可用於透過位址對 `&T` 參考（它們隱式強制轉型為 `*const T`）進行雜湊，
/// 而不是對它所指向的值進行雜湊
/// （這是 `Hash for &T` 實作所做的事）。
///
/// # 範例
///
/// ```
/// use std::hash::{DefaultHasher, Hash, Hasher};
/// use std::ptr;
///
/// let five = 5;
/// let five_ref = &five;
///
/// let mut hasher = DefaultHasher::new();
/// ptr::hash(five_ref, &mut hasher);
/// let actual = hasher.finish();
///
/// let mut hasher = DefaultHasher::new();
/// (five_ref as *const i32).hash(&mut hasher);
/// let expected = hasher.finish();
///
/// assert_eq!(actual, expected);
/// ```
#[stable(feature = "ptr_hash", since = "1.35.0")]
pub fn hash<T: PointeeSized, S: hash::Hasher>(hashee: *const T, into: &mut S) {
    use crate::hash::Hash;
    hashee.hash(into);
}

#[stable(feature = "fnptr_impls", since = "1.4.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<F: FnPtr> PartialEq for F {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.addr() == other.addr()
    }
}
#[stable(feature = "fnptr_impls", since = "1.4.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<F: FnPtr> Eq for F {}

#[stable(feature = "fnptr_impls", since = "1.4.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<F: FnPtr> PartialOrd for F {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.addr().partial_cmp(&other.addr())
    }
}
#[stable(feature = "fnptr_impls", since = "1.4.0")]
#[diagnostic::on_const(
    message = "pointers cannot be reliably compared during const eval",
    note = "see issue #53020 <https://github.com/rust-lang/rust/issues/53020> for more information"
)]
impl<F: FnPtr> Ord for F {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.addr().cmp(&other.addr())
    }
}

#[stable(feature = "fnptr_impls", since = "1.4.0")]
impl<F: FnPtr> hash::Hash for F {
    fn hash<HH: hash::Hasher>(&self, state: &mut HH) {
        state.write_usize(self.addr() as _)
    }
}

#[stable(feature = "fnptr_impls", since = "1.4.0")]
impl<F: FnPtr> fmt::Pointer for F {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::pointer_fmt_inner(self.addr() as _, f)
    }
}

#[stable(feature = "fnptr_impls", since = "1.4.0")]
impl<F: FnPtr> fmt::Debug for F {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::pointer_fmt_inner(self.addr() as _, f)
    }
}

/// 建立指向某個位置的 `const` 原始指標，而不建立中間參考。
///
/// `addr_of!(expr)` 等同於 `&raw const expr`。此巨集已*軟棄用*；
/// 請改用 `&raw const`。
///
/// 在哪些條件下允許透過 `addr_of!` 建立的指標寫入，仍是一個開放的問題。
/// 若 `expr` 求值的位置是基於原始指標，則 `addr_of!` 的結果繼承該原始指標的所有權限。
/// 然而，若位置是基於參考、區域變數或 `static`，則在所有細節決定之前，
/// 與共享參考相同的規則適用：透過此操作建立的指標寫入是未定義行為，
/// 但位於 `UnsafeCell` 內的位元組除外。
/// 使用 `&raw mut`（或 [`addr_of_mut`]）來建立肯定允許修改的原始指標。
///
/// 使用 `&`/`&mut` 建立參考只有在指標正確對齊且指向已初始化資料時才允許。
/// 對於這些要求不成立的情況，應改用原始指標。
/// 然而，`&expr as *const _` 在轉型為原始指標之前會建立一個參考，
/// 該參考受到與所有其他參考相同的規則約束。
/// 此巨集可以在*不*先建立參考的情況下建立原始指標。
///
/// 請參閱 [`addr_of_mut`] 了解如何建立指向未初始化資料的指標。
/// 使用 `addr_of` 這樣做沒有太大意義，因為只能讀取資料，
/// 而那將是未定義行為。
///
/// # 安全性
///
/// `addr_of!(expr)` 中的 `expr` 作為位置表達式求值，但不會從該位置載入，
/// 也不要求該位置可解參考。這意味著 `addr_of!((*ptr).field)` 仍然要求
/// 對 `field` 的投影是在界的，使用與 [`offset`] 相同的規則。
/// 然而，即使 `ptr` 是空值、懸垂或未對齊的，`addr_of!(*ptr)` 是已定義的行為。
///
/// 請注意，`Deref`/`Index` 強制轉換（及其可變版本）在 `addr_of!` 內部
/// 像其他地方一樣被應用，在這種情況下會建立一個參考來分別呼叫
/// `Deref::deref` 或 `Index::index`。上述語句只有在沒有應用此類強制轉換時才適用。
///
/// [`offset`]: pointer::offset
///
/// # 範例
///
/// **正確用法：建立指向未對齊資料的指標**
///
/// ```
/// use std::ptr;
///
/// #[repr(packed)]
/// struct Packed {
///     f1: u8,
///     f2: u16,
/// }
///
/// let packed = Packed { f1: 1, f2: 2 };
/// // `&packed.f2` would create an unaligned reference, and thus be Undefined Behavior!
/// let raw_f2 = ptr::addr_of!(packed.f2);
/// assert_eq!(unsafe { raw_f2.read_unaligned() }, 2);
/// ```
///
/// **錯誤用法：越界欄位投影**
///
/// ```rust,no_run
/// use std::ptr;
///
/// #[repr(C)]
/// struct MyStruct {
///     field1: i32,
///     field2: i32,
/// }
///
/// let ptr: *const MyStruct = ptr::null();
/// let fieldptr = unsafe { ptr::addr_of!((*ptr).field2) }; // Undefined Behavior ⚠️
/// ```
///
/// 欄位投影 `.field2` 會將指標偏移 4 個位元組，
/// 但指標不在 4 個位元組的配置範圍內，
/// 所以此偏移是未定義行為。
/// 請參閱 [`offset`] 文件了解界內指標算術的完整要求列表；
/// 相同要求適用於欄位投影，即使在 `addr_of!` 內部也是如此。
/// （特別是，指標是空值還是懸垂並沒有區別。）
#[stable(feature = "raw_ref_macros", since = "1.51.0")]
#[rustc_macro_transparency = "semiopaque"]
pub macro addr_of($place:expr) {
    &raw const $place
}

/// 建立指向某個位置的 `mut` 原始指標，而不建立中間參考。
///
/// `addr_of_mut!(expr)` 等同於 `&raw mut expr`。此巨集已*軟棄用*；
/// 請改用 `&raw mut`。
///
/// 使用 `&`/`&mut` 建立參考只有在指標正確對齊且指向已初始化資料時才允許。
/// 對於這些要求不成立的情況，應改用原始指標。
/// 然而，`&mut expr as *mut _` 在轉型為原始指標之前會建立一個參考，
/// 該參考受到與所有其他參考相同的規則約束。
/// 此巨集可以在*不*先建立參考的情況下建立原始指標。
///
/// # 安全性
///
/// `addr_of_mut!(expr)` 中的 `expr` 作為位置表達式求值，但不會從該位置載入，
/// 也不要求該位置可解參考。這意味著 `addr_of_mut!((*ptr).field)` 仍然要求
/// 對 `field` 的投影是在界的，使用與 [`offset`] 相同的規則。
/// 然而，即使 `ptr` 是空值、懸垂或未對齊的，`addr_of_mut!(*ptr)` 是已定義的行為。
///
/// 請注意，`Deref`/`Index` 強制轉換（及其可變版本）在 `addr_of_mut!` 內部
/// 像其他地方一樣被應用，在這種情況下會建立一個參考來分別呼叫
/// `Deref::deref` 或 `Index::index`。上述語句只有在沒有應用此類強制轉換時才適用。
///
/// [`offset`]: pointer::offset
///
/// # 範例
///
/// **正確用法：建立指向未對齊資料的指標**
///
/// ```
/// use std::ptr;
///
/// #[repr(packed)]
/// struct Packed {
///     f1: u8,
///     f2: u16,
/// }
///
/// let mut packed = Packed { f1: 1, f2: 2 };
/// // `&mut packed.f2` would create an unaligned reference, and thus be Undefined Behavior!
/// let raw_f2 = ptr::addr_of_mut!(packed.f2);
/// unsafe { raw_f2.write_unaligned(42); }
/// assert_eq!({packed.f2}, 42); // `{...}` forces copying the field instead of creating a reference.
/// ```
///
/// **正確用法：建立指向未初始化資料的指標**
///
/// ```rust
/// use std::{ptr, mem::MaybeUninit};
///
/// struct Demo {
///     field: bool,
/// }
///
/// let mut uninit = MaybeUninit::<Demo>::uninit();
/// // `&uninit.as_mut().field` would create a reference to an uninitialized `bool`,
/// // and thus be Undefined Behavior!
/// let f1_ptr = unsafe { ptr::addr_of_mut!((*uninit.as_mut_ptr()).field) };
/// unsafe { f1_ptr.write(true); }
/// let init = unsafe { uninit.assume_init() };
/// ```
///
/// **錯誤用法：越界欄位投影**
///
/// ```rust,no_run
/// use std::ptr;
///
/// #[repr(C)]
/// struct MyStruct {
///     field1: i32,
///     field2: i32,
/// }
///
/// let ptr: *mut MyStruct = ptr::null_mut();
/// let fieldptr = unsafe { ptr::addr_of_mut!((*ptr).field2) }; // Undefined Behavior ⚠️
/// ```
///
/// 欄位投影 `.field2` 會將指標偏移 4 個位元組，
/// 但指標不在 4 個位元組的配置範圍內，
/// 所以此偏移是未定義行為。
/// 請參閱 [`offset`] 文件了解界內指標算術的完整要求列表；
/// 相同要求適用於欄位投影，即使在 `addr_of_mut!` 內部也是如此。
/// （特別是，指標是空值還是懸垂並沒有區別。）
#[stable(feature = "raw_ref_macros", since = "1.51.0")]
#[rustc_macro_transparency = "semiopaque"]
pub macro addr_of_mut($place:expr) {
    &raw mut $place
}
