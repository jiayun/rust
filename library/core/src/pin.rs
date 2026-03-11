//! 將資料釘選到記憶體中特定位置的型別。
//!
//! 有時候，能夠依賴某個值無法被*移動*是很有用的，
//! 即該值在記憶體中的位址無法改變。這在有一個或多個
//! [*指標*][pointer] 指向該值時特別有用。能夠依賴這項保證，
//! 即 [pointer] 所指向的值（其**被指物**）將會：
//!
//! 1. 不會從其記憶體位置被*移動*出去
//! 2. 更廣泛地說，在同一記憶體位置保持*有效*
//!
//! 這被稱為「釘選」。我們會說滿足這些保證的值已被「釘選」，
//! 因為它已永久（直到其生命週期結束）附著在記憶體中的位置，
//! 就像被釘在釘板上一樣。釘選一個值是 [`unsafe`] 程式碼能夠
//! 推理原始指標是否仍然有效的極其有用的基礎構建塊。
//! [正如我們稍後將看到的][drop-guarantee]，一旦值被釘選，
//! 它必然在其記憶體位置保持有效，直到其生命週期結束。
//! 「釘選」這個概念對於在自我參考型別和侵入式資料結構等
//! 目前無法在完全安全的 Rust 中僅使用借用檢查的[參考][reference]
//! 來建模的東西之上實作安全介面是必要的。
//!
//! 「釘選」讓我們能夠將存在於記憶體某個位置的*值*置於一種狀態，
//! 在這種狀態下，安全程式碼無法將該值*移動*到記憶體中的不同位置，
//! 或以其他方式在其當前位置使其失效（除非它實作了 [`Unpin`]，
//! 我們將[在下方討論][self#unpin]）。任何希望以可能違反這些保證的方式
//! 與釘選值互動的東西，都必須承諾實際上不會違反這些保證，
//! 使用 [`unsafe`] 關鍵字來標記此類承諾由使用者而非編譯器維護。
//! 這樣，我們可以允許其他 [`unsafe`] 程式碼依賴任何指向釘選值的指標，
//! 在其被釘選期間進行解參考是有效的。
//!
//! 請注意，只要你不使用 [`unsafe`]，就不可能以不健全的方式建立或濫用釘選值。
//! 有關如何釘選值以及如何在不使用 [`unsafe`] 的情況下從使用者角度使用釘選值的
//! 實際操作，請參閱 [`Pin<Ptr>`] 的文件。
//!
//! 本文件的其餘部分旨在作為實作依賴釘選以保證有效性的介面的 [`unsafe`] 部分的
//! [`Pin<Ptr>`] 使用者的參考依據；在安全程式碼中使用 [`Pin<Ptr>`] 的使用者
//! 不需要詳細閱讀。
//!
//! 本文件分為幾個部分：
//!
//! * [什麼是「*移動*」？][what-is-moving]
//! * [什麼是「釘選」？][what-is-pinning]
//! * [位址敏感性，即「我們何時需要釘選？」][address-sensitive-values]
//! * [具有位址敏感狀態的型別範例][address-sensitive-examples]
//!   * [自我參考結構體][self-ref]
//!   * [侵入式雙向鏈結串列][linked-list]
//! * [細微細節和 `Drop` 保證][subtle-details]
//!
//! # 什麼是「*移動*」？
//! [what-is-moving]: self#what-is-moving
//!
//! 當我們說一個值被*移動*時，我們的意思是編譯器將值從一個位置逐位元組地
//! 複製到另一個位置。從純機械的角度來看，這與在記憶體中 [`Copy`] 一個值
//! 從一個地方到另一個地方是相同的。在 Rust 中，「移動」帶有從一個變數到另一個變數
//! 的擁有權轉移語義，這是 [`Copy`] 和移動之間的關鍵差異。然而，就本模組文件的目的而言，
//! 當我們用斜體寫*移動*時，我們的意思是*具體地*指值在機械意義上已*移動*，
//! 即位於記憶體中的新位置。
//!
//! Rust 中的所有值都可以輕鬆地被*移動*。這意味著值所在的位址在借用之間
//! 不一定是穩定的。編譯器被允許在不執行任何程式碼通知該值其位址已更改的情況下
//! 將值*移動*到新位址。雖然編譯器不會在沒有發生語義移動的地方插入記憶體*移動*，
//! 但值*可能*被移動的情況有很多。例如，進行賦值或將值傳遞給函式時。
//!
//! ```
//! #[derive(Default)]
//! struct AddrTracker(Option<usize>);
//!
//! impl AddrTracker {
//!     // If we haven't checked the addr of self yet, store the current
//!     // address. If we have, confirm that the current address is the same
//!     // as it was last time, or else panic.
//!     fn check_for_move(&mut self) {
//!         let current_addr = self as *mut Self as usize;
//!         match self.0 {
//!             None => self.0 = Some(current_addr),
//!             Some(prev_addr) => assert_eq!(prev_addr, current_addr),
//!         }
//!     }
//! }
//!
//! // Create a tracker and store the initial address
//! let mut tracker = AddrTracker::default();
//! tracker.check_for_move();
//!
//! // Here we shadow the variable. This carries a semantic move, and may therefore also
//! // come with a mechanical memory *move*
//! let mut tracker = tracker;
//!
//! // May panic!
//! // tracker.check_for_move();
//! ```
//!
//! 從這個意義上說，Rust 不保證 `check_for_move()` 永遠不會 panic，因為編譯器
//! 被允許在許多情況下*移動* `tracker`。
//!
//! 常見的智慧指標型別，如 [`Box<T>`] 和 [`&mut T`]，也允許*移動*它們所指向的
//! 底層*值*：你可以從 [`Box<T>`] 中移動出來，或者可以使用 [`mem::replace`]
//! 從 [`&mut T`] 中移動一個 `T`。因此，將一個值（例如上面的 `tracker`）放在
//! 指標後面本身並不足以確保其位址不會改變。
//!
//! # 什麼是「釘選」？
//! [what-is-pinning]: self#what-is-pinning
//!
//! 當一個值被置於一種狀態，從被釘選時起直到其 [`drop`] 被呼叫，保證它
//! 保持*在記憶體中的同一位置*，我們就說該值已被*釘選*。
//!
//! ## 位址敏感值，即「我們何時需要釘選」
//! [address-sensitive-values]: self#address-sensitive-values-aka-when-we-need-pinning
//!
//! Rust 中大多數值完全可以隨意被*移動*。對於任何該型別的值都可以隨意被*移動*的型別，
//! 應該實作 [`Unpin`]，我們將在[下方][self#unpin]進一步討論。
//!
//! [`Pin`] 專門針對允許在具有某些狀態（在這些狀態期間它們變得「位址敏感」）的型別
//! 周圍實作*安全介面*。處於「位址敏感」狀態的值*不*適合隨意被*移動*。這樣的值
//! 必須在其生命週期的位址敏感部分保持*未移動*且有效，因為某些介面依賴這些不變量
//! 為真才能使其實作健全。
//!
//! 作為可能變得位址敏感的型別的激勵範例，考慮一個包含指向自身另一部分資料的指標的型別，
//! 即「自我參考」型別。為了使這樣的型別能夠健全地實作，指向 `self` 資料的指標必須在
//! 每次存取時都被證明是有效的。但如果該值被*移動*，指標仍將指向該值曾經所在的舊位址，
//! 而不是 `self` 的新位置，從而變得無效。此類自我參考型別的一個關鍵範例是
//! 編譯器生成的用於為 `async fn` 實作 [`Future`] 的狀態機。
//!
//! 具有*位址敏感*狀態的此類型別通常遵循如下所示的生命週期：
//!
//! 1. 建立一個可以自由移動的值。
//!     * 例如：呼叫一個回傳實作 [`Future`] 的狀態機的非同步函式
//! 2. 某個操作導致值依賴於自身位址不改變
//!     * 例如：第一次對產生的 [`Future`] 呼叫 [`poll`]
//! 3. 型別安全介面的進一步部分使用內部 [`unsafe`] 操作，這些操作假設值的位址是穩定的
//!     * 例如：後續對 [`poll`] 的呼叫
//! 4. 在值被失效（例如被釋放）之前，它被*丟棄*，給它一個機會通知任何持有指向自身指標的
//!    東西，這些指標將會失效
//!     * 例如：[`drop`]ping the [`Future`] [^pin-drop-future]
//!
//! 有兩種可能的方式確保上述第 2 和第 3 點所需的不變量（適用於任何位址敏感型別，
//! 而不僅僅是自我參考型別）不被破壞。
//!
//! 1. 讓值偵測到自身被移動時更新所有指向自身的指標。
//! 2. 保證值的位址在預期指向它的指標有效可解參考的期間不會改變
//!    （且記憶體不會被重新用於其他任何用途）。
//!
//! 正如我們討論的，由於 Rust 可以在不通知值已被移動的情況下移動值，
//! 第一個選項被排除了。
//!
//! 為了實作第二個選項，我們必須以某種方式強制執行其關鍵不變量，
//! 即防止值被*移動*或以其他方式失效（你可能注意到這聽起來非常像*釘選*值的定義）。
//! 在 Rust 中可以有幾種方式強制執行此不變量：
//!
//! 1. 提供完全 `unsafe` 的 API 與物件互動，從而要求每個呼叫者自行維護不變量
//! 2. 將不能被移動的值存儲在物件內部精心管理的指標後面
//! 3. 利用型別系統通過呈現受限的 API 介面來編碼和強制執行此不變量，
//!    以便與任何需要這些不變量的物件互動
//!
//! 第一個選項顯然是不可取的，因為介面的 [`unsafe`] 性會在所有與物件互動的程式碼中蔓延。
//!
//! 第二個選項對於某些使用案例來說是可行的解決方案，特別是對於自我參考型別。
//! 在這種模型下，任何具有位址敏感狀態的型別最終都會將其資料存儲在類似 [`Box<T>`]
//! 的東西中，小心管理對該資料的內部存取以確保不會發生*移動*或其他失效，
//! 最後在頂部提供安全介面。
//!
//! 使用此模型有幾個相互關聯的缺點。最重要的是，每個單獨的物件必須假設它是*獨立的*，
//! 以確保其資料不會被*移動*或以其他方式失效。由於不同型別的值之間沒有共享契約，
//! 物件不能假設與其互動的其他物件會正確地尊重與其資料互動的不變量，
//! 因此必須保護它不受所有人的影響。正因如此，位址敏感型別的*組合*每次在混合中
//! 添加新物件時都需要至少一層指標間接（實際上，還需要一次堆積分配）。
//!
//! 雖然還有其他原因，但這個昂貴組合的問題是驅使 Rust 採用不同模型的關鍵因素。
//! 當考慮到例如組合最終構成非同步任務的 [`Future`] 的含義時（包括位址敏感的
//! `async fn` 狀態機），這特別是個問題。可以想像，可能有許多層 [`Future`] 組合在一起，
//! 包括多層 `async fn` 處理任務的不同部分。在這種情況下，為每一層組合強制進行間接和分配
//! 被認為是不可接受的。
//!
//! [`Pin<Ptr>`] 是第三個選項的實作。它通過圍繞「釘選」資料的保證建立一種*共享契約語言*，
//! 讓我們能夠解決第二個選項所討論的問題。
//!
//! [^pin-drop-future]: Future 本身不需要通知其他程式碼它們正在被丟棄，
//! 然而，像基於堆疊的侵入式鏈結串列這樣的資料結構確實需要。
//!
//! ## 使用 [`Pin<Ptr>`] 釘選值
//!
//! 為了釘選一個值，我們將*指向該值的指標*（某種型別 `Ptr`）包裝在 [`Pin<Ptr>`] 中。
//! [`Pin<Ptr>`] 可以包裝任何指標型別，形成**被指物**不會被*移動*或
//! [以其他方式失效][subtle-details]的承諾。
//!
//! 我們稱這樣的 [`Pin`] 包裝指標為**釘選指標**（或釘選參考、釘選 `Box` 等），
//! 因為它的存在就是在概念上將底層被指物釘選到位的東西：它是將資料固定在
//! 釘板（記憶體）上的比喻性「釘子」。
//!
//! 請注意，[`Pin`] 包裝的東西不是我們想要釘選的值本身，而是指向該值的指標！
//! [`Pin<Ptr>`] 不是釘選 `Ptr`；而是釘選指標的***被指物**值*。
//!
//! ### 作為函式庫契約的釘選
//!
//! 釘選不需要也不使用任何編譯器「魔法」[^noalias]，只需要函式庫 API 的
//! [`unsafe`] 部分與其使用者之間的特定契約。
//!
//! 作為 [`Pin`] API 的 [`unsafe`] 部分的使用者，強調這一點非常重要。
//! 實際上，這意味著通過建立 [`Pin<Ptr>`] 來執行「釘選」值的機制，
//! 實際上*不會*改變編譯器對內部值的行為！有可能使用不正確的 [`unsafe`] 程式碼
//! 建立一個指向實際上不滿足釘選值必須滿足的不變量的值的 [`Pin<Ptr>`]，
//! 從而即使在（從此點開始的）完全安全的程式碼中也會導致未定義行為。同樣，
//! 使用 [`unsafe`]，可以從 [`Pin<Ptr>`] 獲得裸 [`&mut T`] 並使用它無效地
//! *移動*釘選值。確保不違反這些不變量是 [`Pin`] API 的 [`unsafe`] 部分使用者的責任。
//!
//! 這與例如 [`UnsafeCell`] 不同，後者會改變程式編譯輸出的語義。
//! [`Pin<Ptr>`] 是我們承諾不會移出的值的控制代碼，但 Rust 仍然認為所有值本身
//! 基本上可以通過*例如*賦值或 [`mem::replace`] 進行移動。
//!
//! [^noalias]: 這裡有一些細微差別，關於 `Pin<&mut T>` 的別名語義應該是什麼
//! 仍在決定中，但截至今日這是正確的。
//!
//! ### [`Pin`] 如何防止安全程式碼中的誤用
//!
//! 為了實現釘選被指物值的目標，[`Pin<Ptr>`] 在安全程式碼中限制對包裝的 `Ptr` 型別的存取。
//! 具體來說，[`Pin`] 不允許以允許使用者*移動*底層被指物值或在不使用 [`unsafe`] 的情況下
//! 以其他方式重新使用該記憶體的方式存取包裝的指標。例如，[`Pin<&mut T>`]
//! 使得無法安全地獲得包裝的 <code>[&mut] T</code>，因為通過那個 <code>[&mut] T</code>
//! 可以使用 [`mem::replace`] 等將底層值從指標中*移動*出去。
//!
//! 如上所述，此承諾必須由與 [`Pin<Ptr>`] 互動的 [`unsafe`] 程式碼手動維護，
//! 以便其他 [`unsafe`] 程式碼可以依賴被指物值是*未移動*且有效的。在位址敏感狀態下
//! 操作值的介面接受像 <code>[Pin]<[&mut] T></code> 或 <code>[Pin]<[Box]\<T>></code>
//! 這樣的參數，以向呼叫者表明此契約。
//!
//! [如下所述][drop-guarantee]，選擇在位址敏感型別的介面中使用釘選保證，
//! 也對該型別上某些安全特徵的實作有影響。
//!
//! ## [`Deref`] 和 [`Pin<Ptr>`] 之間的互動
//!
//! 由於 [`Pin<Ptr>`] 可以包裝任何指標型別，它使用 [`Deref`] 和 [`DerefMut`] 來
//! 識別釘選被指物資料的型別並提供（受限的）存取。
//!
//! [`Ptr: Deref`][Deref] 的 [`Pin<Ptr>`] 是指向釘選的 [`Ptr::Target`][Target]
//! 的「`Ptr` 風格釘選指標」——因此，<code>[Pin]<[Box]\<T>></code> 是指向
//! 釘選 `T` 的擁有的釘選指標，而 <code>[Pin]<[Rc]\<T>></code> 是指向
//! 釘選 `T` 的引用計數釘選指標。
//!
//! [`Pin<Ptr>`] 還使用 [`<Ptr as Deref>::Target`][Target] 型別資訊來修改
//! 它被允許提供的與該資料互動的介面（例如，當釘選指標指向實作了 [`Unpin`] 的
//! 釘選資料時，如[下方討論][self#unpin]）。
//!
//! [`Pin<Ptr>`] 要求 `Ptr` 上 [`Deref`] 和 [`DerefMut`] 的實作直接回傳指向
//! 釘選資料的指標，並且在其 [`DerefMut::deref_mut`] 的實作中不從 `self` 參數*移動*出去。
//! 對於 [`unsafe`] 程式碼來說，使用這種「惡意」的 [`Deref`] 實作包裝指標型別是不健全的；
//! 詳見 [`Pin<Ptr>::new_unchecked`]。
//!
//! ## 修復 `AddrTracker`
//!
//! 穩定位址的保證對於使我們的 `AddrTracker` 範例正常工作是必要的。當 `check_for_move`
//! 看到 <code>[Pin]<&mut AddrTracker></code> 時，它可以安全地假設該值將存在於
//! 同一位址，直到該值超出作用範圍，因此多次呼叫它*不可能*發生 panic。
//!
//! ```
//! use std::marker::PhantomPinned;
//! use std::pin::Pin;
//! use std::pin::pin;
//!
//! #[derive(Default)]
//! struct AddrTracker {
//!     prev_addr: Option<usize>,
//!     // remove auto-implemented `Unpin` bound to mark this type as having some
//!     // address-sensitive state. This is essential for our expected pinning
//!     // guarantees to work, and is discussed more below.
//!     _pin: PhantomPinned,
//! }
//!
//! impl AddrTracker {
//!     fn check_for_move(self: Pin<&mut Self>) {
//!         let current_addr = &*self as *const Self as usize;
//!         match self.prev_addr {
//!             None => {
//!                 // SAFETY: we do not move out of self
//!                 let self_data_mut = unsafe { self.get_unchecked_mut() };
//!                 self_data_mut.prev_addr = Some(current_addr);
//!             },
//!             Some(prev_addr) => assert_eq!(prev_addr, current_addr),
//!         }
//!     }
//! }
//!
//! // 1. Create the value, not yet in an address-sensitive state
//! let tracker = AddrTracker::default();
//!
//! // 2. Pin the value by putting it behind a pinning pointer, thus putting
//! // it into an address-sensitive state
//! let mut ptr_to_pinned_tracker: Pin<&mut AddrTracker> = pin!(tracker);
//! ptr_to_pinned_tracker.as_mut().check_for_move();
//!
//! // Trying to access `tracker` or pass `ptr_to_pinned_tracker` to anything that requires
//! // mutable access to a non-pinned version of it will no longer compile
//!
//! // 3. We can now assume that the tracker value will never be moved, thus
//! // this will never panic!
//! ptr_to_pinned_tracker.as_mut().check_for_move();
//! ```
//!
//! 請注意，這個不變量僅通過讓對釘選值執行移動的程式碼無法被呼叫來強制執行。
//! 這是因為存取釘選值的唯一方式是通過釘選的 <code>[Pin]<[&mut] T></code>，
//! 它反過來限制了我們的存取。
//!
//! ## [`Unpin`]
//!
//! 絕大多數 Rust 型別沒有位址敏感狀態。這些型別實作 [`Unpin`] 自動特徵，
//! 當*被指物*型別 `T` 是 [`Unpin`] 時，它會取消 [`Pin`] 的限制性效果。
//! 當 [`T: Unpin`][Unpin] 時，<code>[Pin]<[Box]\<T>></code> 的功能與
//! 非釘選的 [`Box<T>`] 完全相同；類似地，<code>[Pin]<[&mut] T></code>
//! 不會對普通的 [`&mut T`] 施加額外限制。
//!
//! 此特徵的想法是減輕對某些型別需要使用 [`Pin`] 以確保健全性的 API 的人體工程學降低，
//! 但這些 API 也希望被其他不關心釘選的型別使用。此類 API 的主要範例是 [`Future::poll`]。
//! 有許多不關心釘選的 [`Future`] 型別。這些 future 可以實作 [`Unpin`]，
//! 因此可以繞過 API 中的釘選相關限制，同時仍然允許*確實*需要釘選的 [`Future`] 子集
//! 能夠被健全地實作。
//!
//! 請注意，[`Pin<Ptr>`] 和 [`Unpin`] 之間的互動是通過**被指物**值的型別，
//! [`<Ptr as Deref>::Target`][Target]。`Ptr` 型別本身是否實作 [`Unpin`]
//! 不影響 [`Pin<Ptr>`] 的行為。例如，[`Box`] 是否是 [`Unpin`] 對
//! <code>[Pin]<[Box]\<T>></code> 的行為沒有影響，因為 `T` 是被指物值的型別，
//! 而不是 [`Box`]。因此，`T` 是否實作 [`Unpin`] 才是影響
//! <code>[Pin]<[Box]\<T>></code> 行為的因素。
//!
//! 內建的 [`Unpin`] 型別包括所有基本型別，如 [`bool`]、[`i32`] 和 [`f32`]，
//! 參考（<code>[&]T</code> 和 <code>[&mut] T</code>）等，以及許多核心和標準函式庫型別
//! 如 [`Box<T>`]、[`String`] 等。這些型別被標記為 [`Unpin`] 是因為它們沒有我們
//! 上面討論的那種位址敏感狀態。如果它們確實有這樣的狀態，那麼其介面的這些部分
//! 在不通過釘選表達的情況下將是不健全的，那時它們就需要不實作 [`Unpin`]。
//!
//! 只要組成其欄位的所有型別也是 [`Unpin`]，編譯器可以自由地採取保守立場將型別標記為
//! [`Unpin`]。這是因為如果一個型別實作了 [`Unpin`]，那麼該型別的實作依賴釘選相關保證
//! 以確保健全性是不健全的，*即使*通過「釘選」指標查看！依賴釘選以確保健全性的型別的
//! 實作者有責任確保該型別通過添加 [`PhantomPinned`] 欄位*不*被標記為 [`Unpin`]。
//! 這正是我們在上面的 `AddrTracker` 範例中所做的。如果不這樣做，你*絕對不能*
//! 依賴釘選相關保證適用於你的型別！
//!
//! 如果你真的需要釘選一個實作了 [`Unpin`] 的外部或內建型別的值，你需要在你想要
//! 釘選的 [`Unpin`] 型別周圍建立自己的包裝型別，然後使用 [`PhantomPinned`]
//! 選擇退出 [`Unpin`]。
//!
//! 還必須仔細考慮暴露對你想要保持釘選的內部欄位的存取！記住，暴露一個提供對
//! <code>[Pin]<[&mut] InnerT></code>（其中 <code>InnerT: [Unpin]</code>）存取的方法，
//! 將允許安全程式碼輕鬆地將內部值從那個釘選指標中移動出去，
//! 這正是你試圖防止的！通過釘選指標暴露釘選值的欄位被稱為「投影」一個 pin，
//! 而決定在哪些情況下 pin 應該能夠被投影或不能被投影的更一般情況
//! 被稱為「結構性釘選」。我們將在[下方][structural-pinning]詳細介紹。
//!
//! # 位址敏感型別的範例
//! [address-sensitive-examples]: #examples-of-address-sensitive-types
//!
//! ## 自我參考結構體
//! [self-ref]: #a-self-referential-struct
//! [`Unmovable`]: #a-self-referential-struct
//!
//! 自我參考結構體是最簡單的位址敏感型別。
//!
//! 讓結構體持有指向自身的指標通常很有用，這讓程式能夠高效地追蹤結構體的子部分。
//! 下面，`slice` 欄位是指向 `data` 欄位的指標，我們可以想像它被用於在
//! 解析器程式碼中追蹤 `data` 的滑動窗口。
//!
//! 如前所述，此模式也被編譯器生成的 [`Future`] 廣泛使用。
//!
//! ```rust
//! use std::pin::Pin;
//! use std::marker::PhantomPinned;
//! use std::ptr::NonNull;
//!
//! /// This is a self-referential struct because `self.slice` points into `self.data`.
//! struct Unmovable {
//!     /// Backing buffer.
//!     data: [u8; 64],
//!     /// Points at `self.data` which we know is itself non-null. Raw pointer because we can't do
//!     /// this with a normal reference.
//!     slice: NonNull<[u8]>,
//!     /// Suppress `Unpin` so that this cannot be moved out of a `Pin` once constructed.
//!     _pin: PhantomPinned,
//! }
//!
//! impl Unmovable {
//!     /// Creates a new `Unmovable`.
//!     ///
//!     /// To ensure the data doesn't move we place it on the heap behind a pinning Box.
//!     /// Note that the data is pinned, but the `Pin<Box<Self>>` which is pinning it can
//!     /// itself still be moved. This is important because it means we can return the pinning
//!     /// pointer from the function, which is itself a kind of move!
//!     fn new() -> Pin<Box<Self>> {
//!         let res = Unmovable {
//!             data: [0; 64],
//!             // We only create the pointer once the data is in place
//!             // otherwise it will have already moved before we even started.
//!             slice: NonNull::from(&[]),
//!             _pin: PhantomPinned,
//!         };
//!         // First we put the data in a box, which will be its final resting place
//!         let mut boxed = Box::new(res);
//!
//!         // Then we make the slice field point to the proper part of that boxed data.
//!         // From now on we need to make sure we don't move the boxed data.
//!         boxed.slice = NonNull::from(&boxed.data);
//!
//!         // To do that, we pin the data in place by pointing to it with a pinning
//!         // (`Pin`-wrapped) pointer.
//!         //
//!         // `Box::into_pin` makes existing `Box` pin the data in-place without moving it,
//!         // so we can safely do this now *after* inserting the slice pointer above, but we have
//!         // to take care that we haven't performed any other semantic moves of `res` in between.
//!         let pin = Box::into_pin(boxed);
//!
//!         // Now we can return the pinned (through a pinning Box) data
//!         pin
//!     }
//! }
//!
//! let unmovable: Pin<Box<Unmovable>> = Unmovable::new();
//!
//! // The inner pointee `Unmovable` struct will now never be allowed to move.
//! // Meanwhile, we are free to move the pointer around.
//! # #[allow(unused_mut)]
//! let mut still_unmoved = unmovable;
//! assert_eq!(still_unmoved.slice, NonNull::from(&still_unmoved.data));
//!
//! // We cannot mutably dereference a `Pin<Ptr>` unless the pointee is `Unpin` or we use unsafe.
//! // Since our type doesn't implement `Unpin`, this will fail to compile.
//! // let mut new_unmoved = Unmovable::new();
//! // std::mem::swap(&mut *still_unmoved, &mut *new_unmoved);
//! ```
//!
//! ## 侵入式雙向鏈結串列
//! [linked-list]: #an-intrusive-doubly-linked-list
//!
//! 在侵入式雙向鏈結串列中，集合本身不擁有儲存每個元素的記憶體。相反，每個客戶端
//! 可以自由地以任何方式為其添加到串列的元素分配空間，包括在堆疊上！元素可以存在於
//! 比集合生命週期更短的堆疊框架中，前提是存在於給定堆疊框架中的元素在超出作用範圍
//! 之前從串列中被移除。
//!
//! 要使這樣的侵入式資料結構工作，每個元素在其自身資料中儲存指向其前驅和後繼的指標，
//! 而不是讓串列結構本身管理這些指標。正是在這個意義上，該結構是「侵入式的」：
//! 元素如何存儲在更大結構中的細節「侵入」了元素型別本身的實作！
//!
//! 這種資料結構的完整實作細節超出了本文件的範圍，但我們將討論 [`Pin`] 如何幫助實現。
//!
//! 使用這種侵入式模式，元素只能在被釘選時才能被添加。如果我們考慮將未釘選值添加到
//! 這樣的串列中的後果，這就變得清晰了：
//!
//! *移動*或以其他方式使元素資料失效，將使存儲在其前後元素中指向它的指標失效。
//! 因此，為了健全地解參考存儲到下一個和前一個元素的指標，我們必須滿足沒有任何東西
//! 使這些指標失效（這些指標指向我們不擁有的資料）的保證。
//!
//! 此外，每個元素的 [`Drop`][Drop] 實作必須以某種方式通知其前驅和後繼元素，
//! 在其被完全銷毀之前應該從串列中移除，否則指向它的指標將再次變得無效。
//!
//! 至關重要的是，這意味著我們必須能夠依賴 [`drop`] 在元素失效之前總是被呼叫。
//! 如果一個元素可以在不呼叫 [`drop`] 的情況下被釋放或以其他方式失效，
//! 則儲存在其相鄰元素中指向它的指標將變得無效，這將破壞資料結構。
//!
//! 因此，釘選資料也伴隨著[「`Drop` 保證」][drop-guarantee]。
//!
//! # 細微細節和 `Drop` 保證
//! [subtle-details]: self#subtle-details-and-the-drop-guarantee
//! [drop-guarantee]: self#subtle-details-and-the-drop-guarantee
//!
//! 釘選的目的不*僅僅*是防止值被*移動*，更一般地說，是能夠依賴釘選值
//! *在記憶體中的**特定位置**保持有效*。
//!
//! 為此，釘選一個值添加了一個*額外的*不變量，必須維護這個不變量才能使釘選資料的使用
//! 有效，這是在必須維護的使同型別非釘選值有效的不變量之上的：
//!
//! 從通過建構指向它的 [`Pin`]ning 指標釘選一個值的那一刻起，該值必須
//! *保持，**有效***，在記憶體中的同一位址，*直到其 [`drop`] 處理器被呼叫。*
//!
//! 這其中有一些我們尚未詳細討論的細微之處。上述不變量意味著，是的，
//!
//! 1. 值不得從其記憶體位置被移動出去
//!
//! 但它也意味著，
//!
//! 2. 儲存該值的記憶體位置在釘選值的生命週期內，直到其 [`drop`] 回傳或 panic 為止，
//!    不得被失效或以其他方式被重新用於其他目的
//!
//! 這一點很微妙，但對於健全地實作侵入式資料結構是必要的。
//!
//! ## `Drop` 保證
//!
//! 需要一種方式讓釘選值通知任何依賴其釘選狀態的程式碼，它即將被銷毀。
//! 這樣，依賴程式碼可以從其資料結構中移除釘選值的位址，或以其他方式
//! 改變其行為，知道它不再能夠依賴那個值存在於它被釘選的位置。
//!
//! 因此，在任何我們可能想要覆寫釘選值的情況下，必須事先呼叫該值的 [`drop`]
//! （除非釘選值實作了 [`Unpin`]，在這種情況下我們可以像往常一樣忽略 [`Pin`] 的所有保證）。
//!
//! 最常見的儲存重用情況發生在堆疊上的值作為函式回傳的一部分被銷毀時，
//! 以及當堆積儲存被釋放時。在這兩種情況下，使用標準安全程式碼時，Rust 為我們執行 [`drop`]。
//! 然而，對於手動堆積分配或其他自訂分配的儲存，[`unsafe`] 程式碼必須確保在
//! 釋放和重新使用所述儲存之前呼叫 [`ptr::drop_in_place`]。
//!
//! 此外，即使沒有儲存被（取消）分配，儲存「重用」/失效也可能發生。
//! 例如，如果我們有一個 [`Option`] 包含一個 `Some(v)` 其中 `v` 被釘選，
//! 那麼將該選項設置為 `None` 將使 `v` 失效。
//!
//! 類似地，如果使用 [`Vec`] 儲存釘選值，並使用 [`Vec::set_len`] 手動「殺死」
//! 向量的某些元素，所有被「殺死」的項目都將變得無效，如果這些項目被釘選，
//! 這將是*未定義行為*。
//!
//! 這兩種情況都有些人為構造，但至關重要的是要記住，[`Pin`]ned 資料在失效之前
//! *必須*被 [`drop`]ped；不僅僅是為了防止記憶體洩漏，而是作為健全性的問題。
//! 作為推論，以下程式碼*永遠*無法被設為安全：
//!
//! ```rust
//! # use std::mem::ManuallyDrop;
//! # use std::pin::Pin;
//! # struct Type;
//! // Pin something inside a `ManuallyDrop`. This is fine on its own.
//! let mut pin: Pin<Box<ManuallyDrop<Type>>> = Box::pin(ManuallyDrop::new(Type));
//!
//! // However, creating a pinning mutable reference to the type *inside*
//! // the `ManuallyDrop` is not!
//! let inner: Pin<&mut Type> = unsafe {
//!     Pin::map_unchecked_mut(pin.as_mut(), |x| &mut **x)
//! };
//! ```
//!
//! 因為 [`mem::ManuallyDrop`] 抑制了 `Type` 的解構子，所以當
//! <code>[Box]<[ManuallyDrop]\<Type>></code> 被丟棄時，它不會被執行，
//! 從而違反了 <code>[Pin]<[&mut] Type>></code> 的丟棄保證。
//!
//! 當然，以這種方式*洩漏*記憶體使其底層儲存永遠不會被失效或重用仍然是可以的：
//! 對 [`Box<T>`] 使用 [`mem::forget`] 可以防止其儲存被重用，
//! 因此 [`drop`] 保證仍然得到滿足。
//!
//! # 實作位址敏感型別
//!
//! 本節詳細介紹了實作你自己的位址敏感型別的重要考慮因素，
//! 這與僅以通用方式使用 [`Pin<Ptr>`] 不同。
//!
//! ## 為具有位址敏感狀態的型別實作 [`Drop`]
//! [drop-impl]: self#implementing-drop-for-types-with-address-sensitive-states
//!
//! [`drop`] 函式接受 [`&mut self`]，但*即使 `self` 已被釘選*，它也會被呼叫！
//! 為具有位址敏感狀態的型別實作 [`Drop`] 需要一些注意，因為如果在呼叫 [`drop`] 之前
//! `self` 確實處於位址敏感狀態，就好像編譯器自動呼叫了 [`Pin::get_unchecked_mut`]。
//!
//! 這在純安全程式碼中永遠不會造成問題，因為建立指向具有位址敏感（因此不實作 `Unpin`）
//! 的型別的釘選指標需要 `unsafe`，但重要的是要注意，選擇利用釘選相關保證來
//! 證明你的型別實作的有效性也對該型別的 [`Drop`][Drop] 實作有影響：
//! 如果你的型別的元素可能已被釘選，你必須將 [`Drop`][Drop] 視為隱式接受
//! <code>self: [Pin]<[&mut] Self></code>。
//!
//! 你應該如下實作 [`Drop`]：
//!
//! ```rust,no_run
//! # use std::pin::Pin;
//! # struct Type;
//! impl Drop for Type {
//!     fn drop(&mut self) {
//!         // `new_unchecked` is okay because we know this value is never used
//!         // again after being dropped.
//!         inner_drop(unsafe { Pin::new_unchecked(self)});
//!         fn inner_drop(this: Pin<&mut Type>) {
//!             // Actual drop code goes here.
//!         }
//!     }
//! }
//! ```
//!
//! 函式 `inner_drop` 的簽名是在這種情況下 [`drop`] *應該*具有的簽名。
//! 這確保你不會以與釘選不變量衝突的方式意外使用 `self`/`this`。
//!
//! 此外，如果你的型別是 [`#[repr(packed)]`][packed]，編譯器將自動移動欄位以能夠丟棄它們。
//! 它甚至可能對碰巧對齊充分的欄位執行此操作。因此，你不能將釘選與
//! [`#[repr(packed)]`][packed] 型別一起使用。
//!
//! ### 為將用作 [`Pin`]ning 指標的指標型別實作 [`Drop`]
//!
//! 還應進一步注意，建立某種型別 `Ptr` 的釘選指標*也*對 `Ptr` 型別必須實作 [`Drop`]
//! 的方式（以及 [`Deref`] 和 [`DerefMut`]）有影響！在實作可能用作釘選指標的指標型別時，
//! 你還必須採取上述相同的注意事項，不要在 [`Drop`]、[`Deref`] 或 [`DerefMut`]
//! 的實作中從被指物*移動*出去或以其他方式使其失效。
//!
//! ## 「賦值」釘選資料
//!
//! 雖然一般來說，通過 [`Pin<Ptr>`] 交換資料或賦值是無效的（原因與重用釘選物件的記憶體
//! 無效相同），但在針對被修改的確切資料結構的需求進行特別小心地實作時，是可以有效完成的。
//! 例如，賦值函式必須知道如何更新釘選位址的所有使用（以及滿足該型別有效性所需的任何其他
//! 不變量）。對於 [`Unmovable`]（來自上面的範例），我們可以這樣寫一個賦值函式：
//!
//! ```
//! # use std::pin::Pin;
//! # use std::marker::PhantomPinned;
//! # use std::ptr::NonNull;
//! # struct Unmovable {
//! #     data: [u8; 64],
//! #     slice: NonNull<[u8]>,
//! #     _pin: PhantomPinned,
//! # }
//! #
//! impl Unmovable {
//!     // Copies the contents of `src` into `self`, fixing up the self-pointer
//!     // in the process.
//!     fn assign(self: Pin<&mut Self>, src: Pin<&mut Self>) {
//!         unsafe {
//!             let unpinned_self = Pin::into_inner_unchecked(self);
//!             let unpinned_src = Pin::into_inner_unchecked(src);
//!             *unpinned_self = Self {
//!                 data: unpinned_src.data,
//!                 slice: NonNull::from(&mut []),
//!                 _pin: PhantomPinned,
//!             };
//!
//!             let data_ptr = unpinned_src.data.as_ptr() as *const u8;
//!             let slice_ptr = unpinned_src.slice.as_ptr() as *const u8;
//!             let offset = slice_ptr.offset_from(data_ptr) as usize;
//!             let len = unpinned_src.slice.as_ptr().len();
//!
//!             unpinned_self.slice = NonNull::from(&mut unpinned_self.data[offset..offset+len]);
//!         }
//!     }
//! }
//! ```
//!
//! 即使我們無法讓編譯器為我們進行賦值，對於可能需要它的型別，還是可以寫這樣的特定函式。
//!
//! 請注意，通過 [`Pin::set()`] 確實可以泛型地通過 [`Pin<Ptr>`] 進行賦值。
//! 這不會違反任何保證，因為它在賦值新值之前會對被指物值執行 [`drop`]。
//! 因此，[`drop`] 實作仍然有機會在原始釘選值的記憶體位置被覆寫之前，
//! 對依賴值執行必要的通知。
//!
//! ## 投影和結構性釘選
//! [structural-pinning]: self#projections-and-structural-pinning
//!
//! 對於普通結構體，當呼叫者可以存取整個結構體的借用時，我們自然希望添加
//! 允許借用結構體一個或多個內部欄位的*投影*方法：
//!
//! ```
//! # struct Field;
//! struct Struct {
//!     field: Field,
//!     // ...
//! }
//!
//! impl Struct {
//!     fn field(&mut self) -> &mut Field { &mut self.field }
//! }
//! ```
//!
//! 當處理位址敏感型別時，這些函式的簽名應該是什麼並不明顯。如果 `field` 接受
//! <code>self: [Pin]<[&mut Struct][&mut]></code>，它應該回傳 [`&mut Field`] 還是
//! <code>[Pin]<[`&mut Field`]></code>？這個問題也出現在 `enum` 和包裝型別，
//! 如 [`Vec<T>`]、[`Box<T>`] 和 [`RefCell<T>`] 中。（這個問題同樣適用於共享參考，
//! 但我們將以更常見的可變參考情況進行說明）
//!
//! 事實證明，「投影」應該產生哪種型別由 `Struct` 的作者決定。但選擇必須是*一致的*：
//! 如果一個 pin 在一個地方被投影到某個欄位，那麼它在其他地方很可能不應該在不投影 pin
//! 的情況下被暴露出來。
//!
//! 作為資料結構的作者，你可以決定每個欄位是否「傳播」釘選。傳播的釘選也被稱為「結構性的」，
//! 因為它遵循型別的結構。
//!
//! 這個選擇取決於你的 [`unsafe`] 程式碼需要從欄位中獲得什麼保證。如果欄位本身是
//! 位址敏感的，或者參與父結構體的位址敏感性，它將需要被結構性地釘選。
//!
//! 一個有用的測試是：如果消耗 <code>[Pin]\<[&mut Struct][&mut]></code> 的 [`unsafe`]
//! 程式碼也需要注意欄位本身的位址，這可能是該欄位被結構性釘選的證據。
//! 不幸的是，沒有硬性規則。
//!
//! ### 為 `field` 選擇*不*結構性釘選...
//!
//! 雖然反直覺，但這通常是更容易的選擇：如果你不暴露 <code>[Pin]<[&mut] Field></code>，
//! 你就不需要擔心其他程式碼從該欄位移動出去，你只需確保你永遠不建立對該欄位的釘選參考。
//! 這當然也意味著，如果你決定某個欄位沒有結構性釘選，你絕對不能編寫（無效地）假設
//! 該欄位*是*結構性釘選的 [`unsafe`] 程式碼！
//!
//! 沒有結構性釘選的欄位可能有一個投影方法，將
//! <code>[Pin]<[&mut] Struct></code> 轉換為 [`&mut Field`]：
//!
//! ```rust,no_run
//! # use std::pin::Pin;
//! # type Field = i32;
//! # struct Struct { field: Field }
//! impl Struct {
//!     fn field(self: Pin<&mut Self>) -> &mut Field {
//!         // This is okay because `field` is never considered pinned, therefore we do not
//!         // need to uphold any pinning guarantees for this field in particular. Of course,
//!         // we must not elsewhere assume this field *is* pinned if we choose to expose
//!         // such a method!
//!         unsafe { &mut self.get_unchecked_mut().field }
//!     }
//! }
//! ```
//!
//! 在這種情況下，你也可以 <code>impl [Unpin] for Struct {}</code>，*即使* `field` 的型別
//! 不是 [`Unpin`]。由於我們已明確選擇不關心 `field` 的釘選保證，`field` 的型別與釘選的
//! 互動方式在其在 `Struct` 中的使用背景下不再相關。
//!
//! ### 為 `field` 選擇*是*結構性釘選...
//!
//! 另一個選項是決定釘選對 `field` 是「結構性的」，意味著如果結構體被釘選，
//! 則欄位也被釘選。
//!
//! 這允許編寫建立 <code>[Pin]<[`&mut Field`]></code> 的投影，從而見證欄位被釘選：
//!
//! ```rust,no_run
//! # use std::pin::Pin;
//! # type Field = i32;
//! # struct Struct { field: Field }
//! impl Struct {
//!     fn field(self: Pin<&mut Self>) -> Pin<&mut Field> {
//!         // This is okay because `field` is pinned when `self` is.
//!         unsafe { self.map_unchecked_mut(|s| &mut s.field) }
//!     }
//! }
//! ```
//!
//! 結構性釘選附帶了一些額外的要求：
//!
//! 1.  *結構性 [`Unpin`]。* 結構體只有在其所有結構性釘選欄位也都是 [`Unpin`] 的情況下，
//!     才可以是 [`Unpin`]。這是 [`Unpin`] 的預設行為。然而，作為函式庫作者，
//!     你有責任不要編寫像 <code>impl\<T> [Unpin] for Struct\<T> {}</code> 這樣的代碼，
//!     然後提供一個為 `T` 的內部欄位提供結構性釘選的方法，而 `T` 可能不是 [`Unpin`]！
//!     （添加*任何*投影操作都需要 unsafe 程式碼，所以 [`Unpin`] 是安全特徵這一事實
//!     並不打破只有在使用 [`unsafe`] 時才需要擔心這些的原則）
//!
//! 2.  *釘選銷毀。* 如[上述][drop-impl]討論，[`drop`] 接受 [`&mut self`]，
//!     但結構體（因此其欄位）之前可能已被釘選。解構子必須被寫作其參數為
//!     <code>self: [Pin]\<[`&mut Self`]></code> 的形式。
//!
//!     因此，結構體*絕對不能*是 [`#[repr(packed)]`][packed]。
//!
//! 3.  *結構性銷毀通知。* 你必須維護
//!     [`Drop` 保證][drop-guarantee]：一旦你的結構體被釘選，結構體的儲存也不能在
//!     不呼叫結構性釘選欄位的解構子的情況下被重用。
//!
//!     如 [`VecDeque<T>`] 所見，這可能很棘手：如果某個解構子 panic，
//!     [`VecDeque<T>`] 的解構子可能無法對所有元素呼叫 [`drop`]。這違反了
//!     [`Drop` 保證][drop-guarantee]，因為它可能導致元素在未呼叫其解構子的情況下被釋放。
//!
//!     [`VecDeque<T>`] 沒有釘選投影，所以其解構子是健全的。如果它想提供這樣的結構性釘選，
//!     其解構子在任何解構子 panic 時都需要中止進程。
//!
//! 4.  當你的型別被釘選時，你不得提供任何其他可能導致資料從結構性欄位*移動*出去的操作。
//!     例如，如果結構體包含一個 [`Option<T>`] 並且有一個型別為
//!     <code>fn([Pin]<[&mut Struct\<T>][&mut]>) -> [`Option<T>`]</code> 的
//!     類 [`take`][Option::take] 操作，那麼該操作可以用來從釘選的 `Struct<T>` 中
//!     移動出 `T` ——這意味著釘選對於持有此資料的欄位不能是結構性的。
//!
//!     對於從釘選型別移動資料的更複雜範例，想像如果 [`RefCell<T>`] 有一個方法
//!     <code>fn get_pin_mut(self: [Pin]<[`&mut Self`]>) -> [Pin]<[`&mut T`]></code>。
//!     那麼我們可以執行以下操作：
//!     ```compile_fail
//!     # use std::cell::RefCell;
//!     # use std::pin::Pin;
//!     fn exploit_ref_cell<T>(rc: Pin<&mut RefCell<T>>) {
//!         // Here we get pinned access to the `T`.
//!         let _: Pin<&mut T> = rc.as_mut().get_pin_mut();
//!
//!         // And here we have `&mut T` to the same data.
//!         let shared: &RefCell<T> = rc.into_ref().get_ref();
//!         let borrow = shared.borrow_mut();
//!         let content = &mut *borrow;
//!     }
//!     ```
//!     這是災難性的：這意味著我們可以先釘選 [`RefCell<T>`] 的內容
//!     （使用 <code>[RefCell]::get_pin_mut</code>），然後使用我們稍後獲得的可變參考
//!     移動該內容。
//!
//! ### 結構性釘選範例
//!
//! 對於像 [`Vec<T>`] 這樣的型別，兩種可能性（結構性釘選或不是）都有意義。
//! 具有結構性釘選的 [`Vec<T>`] 可以有 `get_pin`/`get_pin_mut` 方法來獲取元素的
//! 釘選參考。然而，它*不能*允許在釘選的 [`Vec<T>`] 上呼叫 [`pop`][Vec::pop]，
//! 因為那會移動（結構性釘選的）內容！也不能允許 [`push`][Vec::push]，
//! 它可能重新分配，從而也移動內容。
//!
//! 沒有結構性釘選的 [`Vec<T>`] 可以 <code>impl\<T> [Unpin] for [`Vec<T>`]</code>，
//! 因為內容從未被釘選，而 [`Vec<T>`] 本身也很好地被移動。此時釘選對向量完全沒有影響。
//!
//! 在標準函式庫中，指標型別通常沒有結構性釘選，因此它們不提供釘選投影。
//! 這就是為什麼 <code>[`Box<T>`]: [Unpin]</code> 對所有 `T` 都成立。對指標型別這樣做
//! 是有意義的，因為移動 [`Box<T>`] 實際上不移動 `T`：即使 `T` 不是，[`Box<T>`] 也可以
//! 自由移動（即 [`Unpin`]）。事實上，即使 <code>[Pin]<[`Box<T>`]></code> 和
//! <code>[Pin]<[`&mut T`]></code> 本身也總是 [`Unpin`]，原因相同：
//! 它們的內容（`T`）被釘選，但指標本身可以在不移動釘選資料的情況下被移動。
//! 對於 [`Box<T>`] 和 <code>[Pin]<[`Box<T>`]></code> 兩者，內容是否被釘選
//! 完全獨立於指標是否被釘選，這意味著釘選*不是*結構性的。
//!
//! 在實作 [`Future`] 組合子時，通常需要對巢套的 future 進行結構性釘選，
//! 因為需要獲取指向它們的釘選（[`Pin`] 包裝的）參考來呼叫 [`poll`]。
//! 但如果你的組合子包含任何其他不需要釘選的資料，你可以使這些欄位不是結構性的，
//! 因此即使你只有 <code>[Pin]<[`&mut Self`]></code> 時，也可以使用可變參考自由存取它們
//! （例如在你自己的 [`poll`] 實作中）。
//!
//! [`&mut T`]: &mut
//! [`&mut self`]: &mut
//! [`&mut Self`]: &mut
//! [`&mut Field`]: &mut
//! [Deref]: crate::ops::Deref "ops::Deref"
//! [`Deref`]: crate::ops::Deref "ops::Deref"
//! [Target]: crate::ops::Deref::Target "ops::Deref::Target"
//! [`DerefMut`]: crate::ops::DerefMut "ops::DerefMut"
//! [`mem::swap`]: crate::mem::swap "mem::swap"
//! [`mem::forget`]: crate::mem::forget "mem::forget"
//! [ManuallyDrop]: crate::mem::ManuallyDrop "ManuallyDrop"
//! [RefCell]: crate::cell::RefCell "cell::RefCell"
//! [`drop`]: Drop::drop
//! [`ptr::write`]: crate::ptr::write "ptr::write"
//! [`Future`]: crate::future::Future "future::Future"
//! [drop-impl]: #drop-implementation
//! [drop-guarantee]: #drop-guarantee
//! [`poll`]: crate::future::Future::poll "future::Future::poll"
//! [&]: reference "shared reference"
//! [&mut]: reference "mutable reference"
//! [`unsafe`]: ../../std/keyword.unsafe.html "keyword unsafe"
//! [packed]: https://doc.rust-lang.org/nomicon/other-reprs.html#reprpacked
//! [`std::alloc`]: ../../std/alloc/index.html
//! [`Box<T>`]: ../../std/boxed/struct.Box.html
//! [Box]: ../../std/boxed/struct.Box.html "Box"
//! [`Box`]: ../../std/boxed/struct.Box.html "Box"
//! [`Rc<T>`]: ../../std/rc/struct.Rc.html
//! [Rc]: ../../std/rc/struct.Rc.html "rc::Rc"
//! [`Vec<T>`]: ../../std/vec/struct.Vec.html
//! [Vec]: ../../std/vec/struct.Vec.html "Vec"
//! [`Vec`]: ../../std/vec/struct.Vec.html "Vec"
//! [`Vec::set_len`]: ../../std/vec/struct.Vec.html#method.set_len "Vec::set_len"
//! [Vec::pop]: ../../std/vec/struct.Vec.html#method.pop "Vec::pop"
//! [Vec::push]: ../../std/vec/struct.Vec.html#method.push "Vec::push"
//! [`Vec::set_len`]: ../../std/vec/struct.Vec.html#method.set_len
//! [`VecDeque<T>`]: ../../std/collections/struct.VecDeque.html
//! [VecDeque]: ../../std/collections/struct.VecDeque.html "collections::VecDeque"
//! [`String`]: ../../std/string/struct.String.html "String"

#![stable(feature = "pin", since = "1.33.0")]

use crate::hash::{Hash, Hasher};
use crate::ops::{CoerceUnsized, Deref, DerefMut, DerefPure, DispatchFromDyn, LegacyReceiver};
#[allow(unused_imports)]
use crate::{
    cell::{RefCell, UnsafeCell},
    future::Future,
    marker::PhantomPinned,
    mem, ptr,
};
use crate::{cmp, fmt};

mod unsafe_pinned;

#[unstable(feature = "unsafe_pinned", issue = "125735")]
pub use self::unsafe_pinned::UnsafePinned;

/// 一個將其被指物釘選到位置的指標。
///
/// [`Pin`] 是對某種指標 `Ptr` 的包裝，使該指標將其被指物值「釘選」到位置，
/// 從而防止該指標所引用的值在記憶體中的那個位置被移動或以其他方式失效，
/// 除非它實作了 [`Unpin`]。
///
/// *請參閱 [`pin` 模組][`pin` module] 文件，以獲得關於釘選更徹底的探索。*
///
/// ## 使用 [`Pin<Ptr>`] 釘選值
///
/// 為了釘選一個值，我們將*指向該值的指標*（某種型別 `Ptr`）包裝在 [`Pin<Ptr>`] 中。
/// [`Pin<Ptr>`] 可以包裝任何指標型別，形成**被指物**不會被*移動*或
/// [以其他方式失效][subtle-details]的承諾。如果被指物值的型別實作了 [`Unpin`]，
/// 我們可以完全忽略這些要求，並可以通過 [`Pin::new`] 直接將指向該值的任何指標包裝在
/// [`Pin`] 中。如果被指物值的型別不實作 [`Unpin`]，那麼 Rust 將不允許我們直接使用
/// [`Pin::new`] 函式，我們需要以下面討論的更特殊的方式之一建構 [`Pin`] 包裝的指標。
///
/// 我們稱這樣的 [`Pin`] 包裝指標為**釘選指標**（或釘選 ref、釘選 [`Box`] 等），
/// 因為它的存在就是將底層被指物釘選到位的東西：它是將資料固定在釘板（記憶體）上的
/// 比喻性「釘子」。
///
/// 重要的是要強調 [`Pin`] 中的東西不是我們想要釘選的值本身，而是指向該值的指標！
/// [`Pin<Ptr>`] 不是釘選 `Ptr`，而是釘選指標的***被指物**值*。
///
/// 需要釘選相關保證以確保健全性的最常見型別集合，是編譯器生成的為 `async fn` 的
/// 回傳值實作 [`Future`] 的狀態機。這些編譯器生成的 [`Future`] 可能包含自我參考指標，
/// 這是 [`Pin`] 最常見的使用案例之一。關於這一點的更多細節在 [`pin` 模組][`pin` module]
/// 文件中提供，但足以說它們需要釘選提供的保證才能被健全地實作。
///
/// 對 `async fn` 實作的這個要求意味著 [`Future`] 特徵要求所有對 [`poll`] 的呼叫
/// 使用 <code>self: [Pin]\<&mut Self></code> 參數而不是通常的 `&mut self`。
/// 因此，在手動輪詢 future 時，你需要先釘選它。
///
/// 你可能注意到，來自 `async fn` 的 [`Future`] 只是所有存在的 [`Future`] 的一小部分，
/// 但我們必須修改所有 [`Future`] 的 [`poll`] 簽名來適應它們。這很遺憾，
/// 但語言試圖通過 [`Unpin`] 特徵來減輕這個 API 選擇帶來的額外摩擦。
///
/// 絕大多數 Rust 型別沒有理由關心是否被釘選。這些型別實作 [`Unpin`] 特徵，
/// 這完全使該型別的所有值退出釘選相關保證。對於這些型別的值，通過 [`Pin<Ptr>`]
/// 指向它們來釘選值不會有任何實際效果。
///
/// 這種區分存在的原因正是為了允許像 [`Future::poll`] 這樣的 API 對所有型別
/// 接受 [`Pin<Ptr>`] 作為參數，同時只迫使真正關心釘選保證的 [`Future`] 型別
/// 付出人體工程學成本。對於大多數沒有理由關心是否被釘選、因此實作了 [`Unpin`] 的
/// [`Future`] 型別，<code>[Pin]\<&mut Self></code> 將完全像普通的 `&mut Self` 一樣，
/// 允許直接存取底層值。只有*不*實作 [`Unpin`] 的型別才會受到限制。
///
/// ### 釘選實作了 [`Unpin`] 的型別的值
///
/// 如果你需要「釘選」的值的型別實作了 [`Unpin`]，你可以通過呼叫 [`Pin::new`]
/// 輕鬆地將指向該值的任何指標包裝在 [`Pin`] 中。
///
/// ```
/// use std::pin::Pin;
///
/// // Create a value of a type that implements `Unpin`
/// let mut unpin_future = std::future::ready(5);
///
/// // Pin it by creating a pinning mutable reference to it (ready to be `poll`ed!)
/// let my_pinned_unpin_future: Pin<&mut _> = Pin::new(&mut unpin_future);
/// ```
///
/// ### 在 [`Box`] 內部釘選值
///
/// 釘選不實作 [`Unpin`] 的值的最簡單且最靈活的方式是將該值放入 [`Box`] 中，
/// 然後通過將其包裝在 [`Pin`] 中將該 [`Box`] 轉換為「釘選 [`Box`]」。
/// 你可以使用 [`Box::pin`] 一步完成這兩件事。讓我們看一個使用此流程釘選
/// 呼叫 `async fn` 回傳的 [`Future`] 的範例，如上所述的常見使用案例。
///
/// ```
/// use std::pin::Pin;
///
/// async fn add_one(x: u32) -> u32 {
///     x + 1
/// }
///
/// // Call the async function to get a future back
/// let fut = add_one(42);
///
/// // Pin the future inside a pinning box
/// let pinned_fut: Pin<Box<_>> = Box::pin(fut);
/// ```
///
/// 如果你有一個已經裝箱的值，例如 [`Box<dyn Future>`][Box]，你可以使用 [`Box::into_pin`]
/// 在其當前記憶體位址就地釘選該值。
///
/// ```
/// use std::pin::Pin;
/// use std::future::Future;
///
/// async fn add_one(x: u32) -> u32 {
///     x + 1
/// }
///
/// fn boxed_add_one(x: u32) -> Box<dyn Future<Output = u32>> {
///     Box::new(add_one(x))
/// }
///
/// let boxed_fut = boxed_add_one(42);
///
/// // Pin the future inside the existing box
/// let pinned_fut: Pin<Box<_>> = Box::into_pin(boxed_fut);
/// ```
///
/// 在其他標準函式庫智慧指標型別上也提供了類似的釘選方法，例如 [`Rc`] 和 [`Arc`]。
///
/// ### 使用 [`pin!`] 在堆疊上釘選值
///
/// 在某些情況下，將不實作 [`Unpin`] 的值釘選到其在堆疊上的位置是可取的，
/// 甚至是必需的（例如，在無法存取標準函式庫或一般分配的 `#[no_std]` 環境中）。
/// 使用 [`pin!`] 巨集可以做到這一點。詳見其文件。
///
/// ## 記憶體佈局和 ABI
///
/// [`Pin<Ptr>`] 保證與 `Ptr` 具有相同的記憶體佈局和 ABI[^noalias]。
///
/// [^noalias]: 這裡有一些細微差別，關於 `Pin<&mut T>` 的別名語義是否應該與
/// `&mut T` 不同仍在決定中，但截至今日這是正確的。
///
/// [`pin!`]: crate::pin::pin "pin!"
/// [`Future`]: crate::future::Future "Future"
/// [`poll`]: crate::future::Future::poll "Future::poll"
/// [`Future::poll`]: crate::future::Future::poll "Future::poll"
/// [`pin` module]: self "pin module"
/// [`Rc`]: ../../std/rc/struct.Rc.html "Rc"
/// [`Arc`]: ../../std/sync/struct.Arc.html "Arc"
/// [Box]: ../../std/boxed/struct.Box.html "Box"
/// [`Box`]: ../../std/boxed/struct.Box.html "Box"
/// [`Box::pin`]: ../../std/boxed/struct.Box.html#method.pin "Box::pin"
/// [`Box::into_pin`]: ../../std/boxed/struct.Box.html#method.into_pin "Box::into_pin"
/// [subtle-details]: self#subtle-details-and-the-drop-guarantee "pin subtle details"
/// [`unsafe`]: ../../std/keyword.unsafe.html "keyword unsafe"
//
// Note: the `Clone` derive below causes unsoundness as it's possible to implement
// `Clone` for mutable references.
// See <https://internals.rust-lang.org/t/unsoundness-in-pin/11311> for more details.
#[stable(feature = "pin", since = "1.33.0")]
#[lang = "pin"]
#[fundamental]
#[repr(transparent)]
#[rustc_pub_transparent]
#[derive(Copy, Clone)]
pub struct Pin<Ptr> {
    pointer: Ptr,
}

// The following implementations aren't derived in order to avoid soundness
// issues. `&self.pointer` should not be accessible to untrusted trait
// implementations.
//
// See <https://internals.rust-lang.org/t/unsoundness-in-pin/11311/73> for more details.

#[stable(feature = "pin_trait_impls", since = "1.41.0")]
impl<Ptr: Deref, Q: Deref> PartialEq<Pin<Q>> for Pin<Ptr>
where
    Ptr::Target: PartialEq<Q::Target>,
{
    fn eq(&self, other: &Pin<Q>) -> bool {
        Ptr::Target::eq(self, other)
    }

    fn ne(&self, other: &Pin<Q>) -> bool {
        Ptr::Target::ne(self, other)
    }
}

#[stable(feature = "pin_trait_impls", since = "1.41.0")]
impl<Ptr: Deref<Target: Eq>> Eq for Pin<Ptr> {}

#[stable(feature = "pin_trait_impls", since = "1.41.0")]
impl<Ptr: Deref, Q: Deref> PartialOrd<Pin<Q>> for Pin<Ptr>
where
    Ptr::Target: PartialOrd<Q::Target>,
{
    fn partial_cmp(&self, other: &Pin<Q>) -> Option<cmp::Ordering> {
        Ptr::Target::partial_cmp(self, other)
    }

    fn lt(&self, other: &Pin<Q>) -> bool {
        Ptr::Target::lt(self, other)
    }

    fn le(&self, other: &Pin<Q>) -> bool {
        Ptr::Target::le(self, other)
    }

    fn gt(&self, other: &Pin<Q>) -> bool {
        Ptr::Target::gt(self, other)
    }

    fn ge(&self, other: &Pin<Q>) -> bool {
        Ptr::Target::ge(self, other)
    }
}

#[stable(feature = "pin_trait_impls", since = "1.41.0")]
impl<Ptr: Deref<Target: Ord>> Ord for Pin<Ptr> {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        Ptr::Target::cmp(self, other)
    }
}

#[stable(feature = "pin_trait_impls", since = "1.41.0")]
impl<Ptr: Deref<Target: Hash>> Hash for Pin<Ptr> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Ptr::Target::hash(self, state);
    }
}

impl<Ptr: Deref<Target: Unpin>> Pin<Ptr> {
    /// 建構一個新的 `Pin<Ptr>`，包裝指向實作了 [`Unpin`] 的型別的某些資料的指標。
    ///
    /// 與 `Pin::new_unchecked` 不同，此方法是安全的，因為指標 `Ptr` 解參考到一個
    /// [`Unpin`] 型別，這會取消釘選保證。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::pin::Pin;
    ///
    /// let mut val: u8 = 5;
    ///
    /// // Since `val` doesn't care about being moved, we can safely create a "facade" `Pin`
    /// // which will allow `val` to participate in `Pin`-bound apis  without checking that
    /// // pinning guarantees are actually upheld.
    /// let mut pinned: Pin<&mut u8> = Pin::new(&mut val);
    /// ```
    #[inline(always)]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    #[stable(feature = "pin", since = "1.33.0")]
    pub const fn new(pointer: Ptr) -> Pin<Ptr> {
        // SAFETY: the value pointed to is `Unpin`, and so has no requirements
        // around pinning.
        unsafe { Pin::new_unchecked(pointer) }
    }

    /// 解包此 `Pin<Ptr>`，回傳底層指標。
    ///
    /// 安全地執行此操作要求此釘選指標所指向的資料實作了 [`Unpin`]，
    /// 這樣我們在解包時可以忽略釘選不變量。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::pin::Pin;
    ///
    /// let mut val: u8 = 5;
    /// let pinned: Pin<&mut u8> = Pin::new(&mut val);
    ///
    /// // Unwrap the pin to get the underlying mutable reference to the value. We can do
    /// // this because `val` doesn't care about being moved, so the `Pin` was just
    /// // a "facade" anyway.
    /// let r = Pin::into_inner(pinned);
    /// assert_eq!(*r, 5);
    /// ```
    #[inline(always)]
    #[rustc_allow_const_fn_unstable(const_precise_live_drops)]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    #[stable(feature = "pin_into_inner", since = "1.39.0")]
    pub const fn into_inner(pin: Pin<Ptr>) -> Ptr {
        pin.pointer
    }
}

impl<Ptr: Deref> Pin<Ptr> {
    /// 建構一個新的 `Pin<Ptr>`，包裝指向可能或可能不實作 [`Unpin`] 的型別的某些資料的參考。
    ///
    /// 如果 `pointer` 解參考到一個 [`Unpin`] 型別，應改用 [`Pin::new`]。
    ///
    /// # 安全性
    ///
    /// 此建構函式是不安全的，因為我們無法保證 `pointer` 所指向的資料已被釘選。
    /// 從本質上說，釘選一個值意味著保證該值的資料不會被移動，且其儲存不會被失效，
    /// 直到它被丟棄。有關釘選的更詳盡說明，請參閱 [`pin` 模組文件][`pin` module docs]。
    ///
    /// 如果建構此 `Pin<Ptr>` 的呼叫者不確保 `Ptr` 所指向的資料已被釘選，
    /// 那就是違反了 API 契約，可能會導致後續（甚至安全的）操作中的未定義行為。
    ///
    /// 通過使用此方法，你也在承諾 `Ptr` 的 [`Deref`]、[`DerefMut`] 和 [`Drop`] 的實作
    /// （如果它們存在）。最重要的是，它們不得從其 `self` 參數中移動出去：
    /// `Pin::as_mut` 和 `Pin::as_ref` 將*在指標型別 `Ptr` 上*呼叫 `DerefMut::deref_mut`
    /// 和 `Deref::deref`，並期望這些方法維護釘選不變量。此外，通過呼叫此方法，
    /// 你承諾 `Ptr` 解參考到的參考不會再被移動出去；特別是，不得可能獲得
    /// `&mut Ptr::Target`，然後從該參考移動出去（例如使用 [`mem::swap`]）。
    ///
    /// 例如，在 `&'a mut T` 上呼叫 `Pin::new_unchecked` 是不安全的，因為雖然你能夠
    /// 在給定的生命週期 `'a` 內釘選它，但你無法控制一旦 `'a` 結束後它是否保持釘選，
    /// 因此無法維護一個值一旦被釘選就保持釘選直到被丟棄的保證：
    ///
    /// ```
    /// use std::mem;
    /// use std::pin::Pin;
    ///
    /// fn move_pinned_ref<T>(mut a: T, mut b: T) {
    ///     unsafe {
    ///         let p: Pin<&mut T> = Pin::new_unchecked(&mut a);
    ///         // This should mean the pointee `a` can never move again.
    ///     }
    ///     mem::swap(&mut a, &mut b); // Potential UB down the road ⚠️
    ///     // The address of `a` changed to `b`'s stack slot, so `a` got moved even
    ///     // though we have previously pinned it! We have violated the pinning API contract.
    /// }
    /// ```
    /// 一個值一旦被釘選，必須保持釘選直到它被丟棄（除非其型別實作了 `Unpin`）。
    /// 因為 `Pin<&mut T>` 不擁有該值，丟棄 `Pin` 不會丟棄該值，也不會結束釘選契約。
    /// 因此，在丟棄 `Pin<&mut T>` 之後移動值仍然是違反 API 契約的。
    ///
    /// 類似地，在 `Rc<T>` 上呼叫 `Pin::new_unchecked` 是不安全的，
    /// 因為可能存在不受釘選限制的相同資料的別名：
    /// ```
    /// use std::rc::Rc;
    /// use std::pin::Pin;
    ///
    /// fn move_pinned_rc<T>(mut x: Rc<T>) {
    ///     // This should mean the pointee can never move again.
    ///     let pin = unsafe { Pin::new_unchecked(Rc::clone(&x)) };
    ///     {
    ///         let p: Pin<&T> = pin.as_ref();
    ///         // ...
    ///     }
    ///     drop(pin);
    ///
    ///     let content = Rc::get_mut(&mut x).unwrap(); // Potential UB down the road ⚠️
    ///     // Now, if `x` was the only reference, we have a mutable reference to
    ///     // data that we pinned above, which we could use to move it as we have
    ///     // seen in the previous example. We have violated the pinning API contract.
    /// }
    /// ```
    ///
    /// ## 閉包捕獲的釘選
    ///
    /// 在閉包中使用 `Pin::new_unchecked` 時需要特別注意：
    /// `Pin::new_unchecked(&mut var)` 其中 `var` 是按值（移動）的閉包捕獲，
    /// 隱式地承諾閉包本身已被釘選，且對此閉包捕獲的*所有*使用都尊重該釘選。
    /// ```
    /// use std::pin::Pin;
    /// use std::task::Context;
    /// use std::future::Future;
    ///
    /// fn move_pinned_closure(mut x: impl Future, cx: &mut Context<'_>) {
    ///     // Create a closure that moves `x`, and then internally uses it in a pinned way.
    ///     let mut closure = move || unsafe {
    ///         let _ignore = Pin::new_unchecked(&mut x).poll(cx);
    ///     };
    ///     // Call the closure, so the future can assume it has been pinned.
    ///     closure();
    ///     // Move the closure somewhere else. This also moves `x`!
    ///     let mut moved = closure;
    ///     // Calling it again means we polled the future from two different locations,
    ///     // violating the pinning API contract.
    ///     moved(); // Potential UB ⚠️
    /// }
    /// ```
    /// 當將閉包傳遞給另一個 API 時，它可能隨時移動閉包，因此在閉包捕獲上使用
    /// `Pin::new_unchecked` 只有在 API 明確記錄閉包已被釘選的情況下才可以使用。
    ///
    /// 更好的替代方案是避免所有這些麻煩，而是在外部函式中進行釘選
    /// （這裡使用 [`pin!`][crate::pin::pin] 巨集）：
    /// ```
    /// use std::pin::pin;
    /// use std::task::Context;
    /// use std::future::Future;
    ///
    /// fn move_pinned_closure(mut x: impl Future, cx: &mut Context<'_>) {
    ///     let mut x = pin!(x);
    ///     // Create a closure that captures `x: Pin<&mut _>`, which is safe to move.
    ///     let mut closure = move || {
    ///         let _ignore = x.as_mut().poll(cx);
    ///     };
    ///     // Call the closure, so the future can assume it has been pinned.
    ///     closure();
    ///     // Move the closure somewhere else.
    ///     let mut moved = closure;
    ///     // Calling it again here is fine (except that we might be polling a future that already
    ///     // returned `Poll::Ready`, but that is a separate problem).
    ///     moved();
    /// }
    /// ```
    ///
    /// [`mem::swap`]: crate::mem::swap
    /// [`pin` module docs]: self
    #[lang = "new_unchecked"]
    #[inline(always)]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    #[stable(feature = "pin", since = "1.33.0")]
    pub const unsafe fn new_unchecked(pointer: Ptr) -> Pin<Ptr> {
        Pin { pointer }
    }

    /// 取得此 [`Pin`] 所指向的釘選值的共享參考。
    ///
    /// 這是一個從 `&Pin<Pointer<T>>` 到 `Pin<&T>` 的泛型方法。
    /// 它是安全的，因為作為 `Pin::new_unchecked` 契約的一部分，
    /// 被指物在 `Pin<Pointer<T>>` 建立後無法移動。
    /// `Pointer::Deref` 的「惡意」實作同樣被 `Pin::new_unchecked` 的契約所排除。
    #[stable(feature = "pin", since = "1.33.0")]
    #[inline(always)]
    #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
    pub const fn as_ref(&self) -> Pin<&Ptr::Target>
    where
        Ptr: [const] Deref,
    {
        // SAFETY: see documentation on this function
        unsafe { Pin::new_unchecked(&*self.pointer) }
    }
}

// These methods being in a `Ptr: DerefMut` impl block concerns semver stability.
// Currently, calling e.g. `.set()` on a `Pin<&T>` sees that `Ptr: DerefMut`
// doesn't hold, and goes to check for a `.set()` method on `T`. But, if the
// `where Ptr: DerefMut` bound is moved to the method, rustc sees the impl block
// as a valid candidate, and doesn't go on to check other candidates when it
// sees that the bound on the method.
impl<Ptr: DerefMut> Pin<Ptr> {
    /// 取得此 `Pin<Ptr>` 所指向的釘選值的可變參考。
    ///
    /// 這是一個從 `&mut Pin<Pointer<T>>` 到 `Pin<&mut T>` 的泛型方法。
    /// 它是安全的，因為作為 `Pin::new_unchecked` 契約的一部分，
    /// 被指物在 `Pin<Pointer<T>>` 建立後無法移動。
    /// `Pointer::DerefMut` 的「惡意」實作同樣被 `Pin::new_unchecked` 的契約所排除。
    ///
    /// 此方法在多次呼叫消耗釘選指標的函式時很有用。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::pin::Pin;
    ///
    /// # struct Type {}
    /// impl Type {
    ///     fn method(self: Pin<&mut Self>) {
    ///         // do something
    ///     }
    ///
    ///     fn call_method_twice(mut self: Pin<&mut Self>) {
    ///         // `method` consumes `self`, so reborrow the `Pin<&mut Self>` via `as_mut`.
    ///         self.as_mut().method();
    ///         self.as_mut().method();
    ///     }
    /// }
    /// ```
    #[stable(feature = "pin", since = "1.33.0")]
    #[inline(always)]
    #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
    pub const fn as_mut(&mut self) -> Pin<&mut Ptr::Target>
    where
        Ptr: [const] DerefMut,
    {
        // SAFETY: see documentation on this function
        unsafe { Pin::new_unchecked(&mut *self.pointer) }
    }

    /// 從此巢套 `Pin` 指標取得底層釘選值的 `Pin<&mut T>`。
    ///
    /// 這是一個從 `Pin<&mut Pin<Pointer<T>>>` 到 `Pin<&mut T>` 的泛型方法。
    /// 它是安全的，因為 `Pin<Pointer<T>>` 的存在確保了被指物 `T` 在未來無法移動，
    /// 而此方法不允許被指物移動。`Ptr::DerefMut` 的「惡意」實作同樣被
    /// `Pin::new_unchecked` 的契約所排除。
    #[stable(feature = "pin_deref_mut", since = "1.84.0")]
    #[must_use = "`self` will be dropped if the result is not used"]
    #[inline(always)]
    #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
    pub const fn as_deref_mut(self: Pin<&mut Self>) -> Pin<&mut Ptr::Target>
    where
        Ptr: [const] DerefMut,
    {
        // SAFETY: What we're asserting here is that going from
        //
        //     Pin<&mut Pin<Ptr>>
        //
        // to
        //
        //     Pin<&mut Ptr::Target>
        //
        // is safe.
        //
        // We need to ensure that two things hold for that to be the case:
        //
        // 1) Once we give out a `Pin<&mut Ptr::Target>`, a `&mut Ptr::Target` will not be given out.
        // 2) By giving out a `Pin<&mut Ptr::Target>`, we do not risk violating
        // `Pin<&mut Pin<Ptr>>`
        //
        // The existence of `Pin<Ptr>` is sufficient to guarantee #1: since we already have a
        // `Pin<Ptr>`, it must already uphold the pinning guarantees, which must mean that
        // `Pin<&mut Ptr::Target>` does as well, since `Pin::as_mut` is safe. We do not have to rely
        // on the fact that `Ptr` is _also_ pinned.
        //
        // For #2, we need to ensure that code given a `Pin<&mut Ptr::Target>` cannot cause the
        // `Pin<Ptr>` to move? That is not possible, since `Pin<&mut Ptr::Target>` no longer retains
        // any access to the `Ptr` itself, much less the `Pin<Ptr>`.
        unsafe { self.get_unchecked_mut() }.as_mut()
    }

    /// 將新值賦給 `Pin<Ptr>` 所指向的記憶體位置。
    ///
    /// 這會覆寫釘選資料，但這是可以的：原始釘選值的解構子在被覆寫之前執行，
    /// 而新值也是相同型別的有效值，因此不違反釘選不變量。有關這如何維護釘選不變量的
    /// 更多資訊，請參閱 [`pin` 模組文件][subtle-details]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::pin::Pin;
    ///
    /// let mut val: u8 = 5;
    /// let mut pinned: Pin<&mut u8> = Pin::new(&mut val);
    /// println!("{}", pinned); // 5
    /// pinned.set(10);
    /// println!("{}", pinned); // 10
    /// ```
    ///
    /// [subtle-details]: self#subtle-details-and-the-drop-guarantee
    #[stable(feature = "pin", since = "1.33.0")]
    #[inline(always)]
    pub fn set(&mut self, value: Ptr::Target)
    where
        Ptr::Target: Sized,
    {
        *(self.pointer) = value;
    }
}

impl<Ptr: Deref> Pin<Ptr> {
    /// 解包此 `Pin<Ptr>`，回傳底層 `Ptr`。
    ///
    /// # 安全性
    ///
    /// 此函式是不安全的。在呼叫此函式後，你必須保證繼續將指標 `Ptr` 視為已釘選，
    /// 這樣 `Pin` 型別的不變量才能被維護。如果使用結果 `Ptr` 的程式碼沒有繼續維護
    /// 釘選不變量，那就是違反了 API 契約，可能會導致後續（安全的）操作中的未定義行為。
    ///
    /// 請注意，你必須能夠保證 `Ptr` 所指向的資料將一直被視為已釘選，
    /// 直到其 `drop` 處理器完成！
    ///
    /// *有關更多資訊，請參閱 [`pin` 模組文件][self]*
    ///
    /// 如果底層資料是 [`Unpin`]，應改用 [`Pin::into_inner`]。
    #[inline(always)]
    #[rustc_allow_const_fn_unstable(const_precise_live_drops)]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    #[stable(feature = "pin_into_inner", since = "1.39.0")]
    pub const unsafe fn into_inner_unchecked(pin: Pin<Ptr>) -> Ptr {
        pin.pointer
    }
}

impl<'a, T: ?Sized> Pin<&'a T> {
    /// 通過映射內部值建構一個新的 pin。
    ///
    /// 例如，如果你想獲取某個東西的欄位的 `Pin`，可以使用它在一行程式碼中
    /// 存取該欄位。然而，這些「釘選投影」有幾個陷阱；有關該主題的更多詳細資訊，
    /// 請參閱 [`pin` 模組][`pin` module] 文件。
    ///
    /// # 安全性
    ///
    /// 此函式是不安全的。你必須保證只要參數值不移動，你回傳的資料就不會移動
    /// （例如，因為它是該值的欄位之一），並且你不從接收到的參數中移動到內部函式。
    ///
    /// [`pin` module]: self#projections-and-structural-pinning
    #[stable(feature = "pin", since = "1.33.0")]
    pub unsafe fn map_unchecked<U, F>(self, func: F) -> Pin<&'a U>
    where
        U: ?Sized,
        F: FnOnce(&T) -> &U,
    {
        let pointer = &*self.pointer;
        let new_pointer = func(pointer);

        // SAFETY: the safety contract for `new_unchecked` must be
        // upheld by the caller.
        unsafe { Pin::new_unchecked(new_pointer) }
    }

    /// 從 pin 中取得共享參考。
    ///
    /// 這是安全的，因為不可能從共享參考中移動出去。這裡可能看起來存在內部可變性的問題：
    /// 事實上，*確實*可以從 `&RefCell<T>` 中移動出 `T`。然而，只要不存在指向
    /// `RefCell` 內部 `T` 的 `Pin<&T>`，這就不是問題，而 `RefCell<T>` 不允許你
    /// 獲取指向其內容的 `Pin<&T>` 指標。有關更多詳細資訊，請參閱
    /// [「釘選投影」]["pinning projections"] 的討論。
    ///
    /// 注意：`Pin` 也實作了 `Deref` 到目標，可用於存取內部值。然而，`Deref` 只提供
    /// 一個與 `Pin` 的借用一樣長的參考，而不是 `Pin` 中包含的參考的生命週期。
    /// 此方法允許將 `Pin` 轉換為與其所包裝的參考具有相同生命週期的參考。
    ///
    /// ["pinning projections"]: self#projections-and-structural-pinning
    #[inline(always)]
    #[must_use]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    #[stable(feature = "pin", since = "1.33.0")]
    pub const fn get_ref(self) -> &'a T {
        self.pointer
    }
}

impl<'a, T: ?Sized> Pin<&'a mut T> {
    /// 將此 `Pin<&mut T>` 轉換為具有相同生命週期的 `Pin<&T>`。
    #[inline(always)]
    #[must_use = "`self` will be dropped if the result is not used"]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    #[stable(feature = "pin", since = "1.33.0")]
    pub const fn into_ref(self) -> Pin<&'a T> {
        Pin { pointer: self.pointer }
    }

    /// 取得此 `Pin` 內部資料的可變參考。
    ///
    /// 這要求此 `Pin` 內的資料是 `Unpin`。
    ///
    /// 注意：`Pin` 也實作了 `DerefMut` 到資料，可用於存取內部值。然而，`DerefMut` 只提供
    /// 一個與 `Pin` 的借用一樣長的參考，而不是 `Pin` 本身的生命週期。此方法允許將
    /// `Pin` 轉換為與原始 `Pin` 具有相同生命週期的參考。
    #[inline(always)]
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "pin", since = "1.33.0")]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    pub const fn get_mut(self) -> &'a mut T
    where
        T: Unpin,
    {
        self.pointer
    }

    /// 取得此 `Pin` 內部資料的可變參考。
    ///
    /// # 安全性
    ///
    /// 此函式是不安全的。你必須保證永遠不會將資料從你呼叫此函式時收到的可變參考中
    /// 移動出去，這樣 `Pin` 型別的不變量才能被維護。
    ///
    /// 如果底層資料是 `Unpin`，應改用 `Pin::get_mut`。
    #[inline(always)]
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "pin", since = "1.33.0")]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    pub const unsafe fn get_unchecked_mut(self) -> &'a mut T {
        self.pointer
    }

    /// 通過映射內部值建構一個新的 pin。
    ///
    /// 例如，如果你想獲取某個東西的欄位的 `Pin`，可以使用它在一行程式碼中
    /// 存取該欄位。然而，這些「釘選投影」有幾個陷阱；有關該主題的更多詳細資訊，
    /// 請參閱 [`pin` 模組][`pin` module] 文件。
    ///
    /// # 安全性
    ///
    /// 此函式是不安全的。你必須保證只要參數值不移動，你回傳的資料就不會移動
    /// （例如，因為它是該值的欄位之一），並且你不從接收到的參數中移動到內部函式。
    ///
    /// [`pin` module]: self#projections-and-structural-pinning
    #[must_use = "`self` will be dropped if the result is not used"]
    #[stable(feature = "pin", since = "1.33.0")]
    pub unsafe fn map_unchecked_mut<U, F>(self, func: F) -> Pin<&'a mut U>
    where
        U: ?Sized,
        F: FnOnce(&mut T) -> &mut U,
    {
        // SAFETY: the caller is responsible for not moving the
        // value out of this reference.
        let pointer = unsafe { Pin::get_unchecked_mut(self) };
        let new_pointer = func(pointer);
        // SAFETY: as the value of `this` is guaranteed to not have
        // been moved out, this call to `new_unchecked` is safe.
        unsafe { Pin::new_unchecked(new_pointer) }
    }
}

impl<T: ?Sized> Pin<&'static T> {
    /// 從 `&'static` 參考取得釘選參考。
    ///
    /// 這是安全的，因為 `T` 在永不結束的 `'static` 生命週期內被不可變地借用。
    #[stable(feature = "pin_static_ref", since = "1.61.0")]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    pub const fn static_ref(r: &'static T) -> Pin<&'static T> {
        // SAFETY: The 'static borrow guarantees the data will not be
        // moved/invalidated until it gets dropped (which is never).
        unsafe { Pin::new_unchecked(r) }
    }
}

impl<T: ?Sized> Pin<&'static mut T> {
    /// 從靜態可變參考取得釘選可變參考。
    ///
    /// 這是安全的，因為 `T` 在永不結束的 `'static` 生命週期內被借用。
    #[stable(feature = "pin_static_ref", since = "1.61.0")]
    #[rustc_const_stable(feature = "const_pin", since = "1.84.0")]
    pub const fn static_mut(r: &'static mut T) -> Pin<&'static mut T> {
        // SAFETY: The 'static borrow guarantees the data will not be
        // moved/invalidated until it gets dropped (which is never).
        unsafe { Pin::new_unchecked(r) }
    }
}

#[stable(feature = "pin", since = "1.33.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
impl<Ptr: [const] Deref> const Deref for Pin<Ptr> {
    type Target = Ptr::Target;
    fn deref(&self) -> &Ptr::Target {
        Pin::get_ref(Pin::as_ref(self))
    }
}

mod helper {
    /// 阻止下游 crate 為 `Pin` 實作 `DerefMut` 的輔助工具。
    ///
    /// `Pin` 型別實作了 unsafe 特徵 `PinCoerceUnsized`，這基本上要求
    /// 該型別不具有惡意的 `Deref` 或 `DerefMut` 實作。然而，沒有這個輔助模組，
    /// 下游 crate 可以編寫 `impl DerefMut for Pin<LocalType>`，只要它不與
    /// stdlib 提供的實作重疊。這是因為 `Pin` 是 `#[fundamental]`，
    /// 所以 stdlib 承諾永遠不會為 `Pin` 實作它今天沒有實作的特徵。
    ///
    /// 然而，這是有問題的。下游 crate 可以為 `Pin<&LocalType>` 實作 `DerefMut`，
    /// 並且可以惡意地這樣做。為了防止這種情況，`Pin` 的實作委託給這個輔助模組。
    /// 由於 `helper::Pin` 不是 `#[fundamental]`，孤兒規則假設 stdlib 未來可能
    /// 為 `helper::Pin<&_>` 實作 `helper::DerefMut`。因此，下游 crate 無法再提供
    /// `DerefMut` for `Pin<&_>` 的實作，因為它可能與 stdlib 根據孤兒規則可以在
    /// 未來版本中引入而不造成重大更改的特徵實作重疊。
    ///
    /// 請參閱 <https://github.com/rust-lang/rust/issues/85099> 以了解此修復的問題。
    #[repr(transparent)]
    #[unstable(feature = "pin_derefmut_internals", issue = "none")]
    #[allow(missing_debug_implementations)]
    pub struct PinHelper<Ptr> {
        pointer: Ptr,
    }

    #[unstable(feature = "pin_derefmut_internals", issue = "none")]
    #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
    #[rustc_diagnostic_item = "PinDerefMutHelper"]
    pub const trait PinDerefMutHelper {
        type Target: ?Sized;
        fn deref_mut(&mut self) -> &mut Self::Target;
    }

    #[unstable(feature = "pin_derefmut_internals", issue = "none")]
    #[rustc_const_unstable(feature = "const_convert", issue = "143773")]
    impl<Ptr: [const] super::DerefMut> const PinDerefMutHelper for PinHelper<Ptr>
    where
        Ptr::Target: crate::marker::Unpin,
    {
        type Target = Ptr::Target;

        #[inline(always)]
        fn deref_mut(&mut self) -> &mut Ptr::Target {
            &mut self.pointer
        }
    }
}

#[stable(feature = "pin", since = "1.33.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
#[cfg(not(doc))]
impl<Ptr> const DerefMut for Pin<Ptr>
where
    Ptr: [const] Deref,
    helper::PinHelper<Ptr>: [const] helper::PinDerefMutHelper<Target = Self::Target>,
{
    #[inline]
    fn deref_mut(&mut self) -> &mut Ptr::Target {
        // SAFETY: Pin and PinHelper have the same layout, so this is equivalent to
        // `&mut self.pointer` which is safe because `Target: Unpin`.
        helper::PinDerefMutHelper::deref_mut(unsafe {
            &mut *(self as *mut Pin<Ptr> as *mut helper::PinHelper<Ptr>)
        })
    }
}

/// `Target` 型別被限制為 `Unpin` 型別，因為獲取釘選值的可變參考是不安全的。
///
/// 出於健全性原因，即使 `T` 是此 impl 區塊未涵蓋的本地型別，
/// `Pin<T>` 的 `DerefMut` 實作也會被拒絕。（由於 `Pin` 是[基礎的][fundamental]，
/// 這樣的實作通常是可能的。）
///
/// [fundamental]: ../../reference/items/implementations.html#r-items.impl.trait.fundamental
#[stable(feature = "pin", since = "1.33.0")]
#[rustc_const_unstable(feature = "const_convert", issue = "143773")]
#[cfg(doc)]
impl<Ptr> const DerefMut for Pin<Ptr>
where
    Ptr: [const] DerefMut,
    <Ptr as Deref>::Target: Unpin,
{
    fn deref_mut(&mut self) -> &mut Ptr::Target {
        Pin::get_mut(Pin::as_mut(self))
    }
}

#[unstable(feature = "deref_pure_trait", issue = "87121")]
unsafe impl<Ptr: DerefPure> DerefPure for Pin<Ptr> {}

#[unstable(feature = "legacy_receiver_trait", issue = "none")]
impl<Ptr: LegacyReceiver> LegacyReceiver for Pin<Ptr> {}

#[stable(feature = "pin", since = "1.33.0")]
impl<Ptr: fmt::Debug> fmt::Debug for Pin<Ptr> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.pointer, f)
    }
}

#[stable(feature = "pin", since = "1.33.0")]
impl<Ptr: fmt::Display> fmt::Display for Pin<Ptr> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.pointer, f)
    }
}

#[stable(feature = "pin", since = "1.33.0")]
impl<Ptr: fmt::Pointer> fmt::Pointer for Pin<Ptr> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Pointer::fmt(&self.pointer, f)
    }
}

// Note: this means that any impl of `CoerceUnsized` that allows coercing from
// a type that impls `Deref<Target=impl !Unpin>` to a type that impls
// `Deref<Target=Unpin>` is unsound. Any such impl would probably be unsound
// for other reasons, though, so we just need to take care not to allow such
// impls to land in std.
#[stable(feature = "pin", since = "1.33.0")]
impl<Ptr, U> CoerceUnsized<Pin<U>> for Pin<Ptr>
where
    Ptr: CoerceUnsized<U> + PinCoerceUnsized,
    U: PinCoerceUnsized,
{
}

#[stable(feature = "pin", since = "1.33.0")]
impl<Ptr, U> DispatchFromDyn<Pin<U>> for Pin<Ptr>
where
    Ptr: DispatchFromDyn<U> + PinCoerceUnsized,
    U: PinCoerceUnsized,
{
}

#[unstable(feature = "pin_coerce_unsized_trait", issue = "150112")]
/// 一個特徵，表示這是一個指標或其包裝器，其中當被指物被釘選時可以對其執行大小轉換。
///
/// # 安全性
///
/// 如果此型別實作了 `Deref`，那麼 `deref` 和 `deref_mut` 回傳的具體型別
/// 在不修改的情況下不得改變。以下操作不被視為修改：
///
/// * 移動指標。
/// * 對指標執行大小轉換強制轉型。
/// * 使用指標執行動態分派。
/// * 對指標呼叫 `deref` 或 `deref_mut`。
///
/// 特徵物件的具體型別是虛擬函式表對應的型別。切片的具體型別是具有相同元素型別
/// 和元資料中指定長度的陣列。大小型別的具體型別是型別本身。
pub unsafe trait PinCoerceUnsized {}

#[stable(feature = "pin", since = "1.33.0")]
unsafe impl<'a, T: ?Sized> PinCoerceUnsized for &'a T {}

#[stable(feature = "pin", since = "1.33.0")]
unsafe impl<'a, T: ?Sized> PinCoerceUnsized for &'a mut T {}

#[stable(feature = "pin", since = "1.33.0")]
unsafe impl<T: PinCoerceUnsized> PinCoerceUnsized for Pin<T> {}

#[stable(feature = "pin", since = "1.33.0")]
unsafe impl<T: ?Sized> PinCoerceUnsized for *const T {}

#[stable(feature = "pin", since = "1.33.0")]
unsafe impl<T: ?Sized> PinCoerceUnsized for *mut T {}

/// 通過在本地釘選一個 `value: T` 來建構 <code>[Pin]<[&mut] T></code>。
///
/// 與 [`Box::pin`] 不同，這不會建立新的堆積分配。然而，如下所述，
/// 元素仍然可能最終出現在堆積上。
///
/// 此巨集執行的本地釘選通常被稱為「堆疊」釘選。在 `async` 上下文之外，
/// 局部變數確實儲存在堆疊上。但在 `async` 函式或區塊中，任何跨越 `.await`
/// 點的局部變數都是 `Future` 捕獲狀態的一部分，並將使用那些儲存。
/// 該儲存可以在堆積上或堆疊上。因此，本地釘選是更準確的術語。
///
/// 如果給定值的型別不實作 [`Unpin`]，則此巨集以防止移動的方式將值釘選在記憶體中。
/// 另一方面，如果型別確實實作了 [`Unpin`]，<code>[Pin]<[&mut] T></code> 的行為
/// 像 <code>[&mut] T</code>，而像 [`mem::replace()`][crate::mem::replace]
/// 或 [`mem::take()`](crate::mem::take) 這樣的操作將允許移動該值。
/// 詳見 [`pin` 模組的 `Unpin` 部分][self#unpin]。
///
/// ## 範例
///
/// ### 基本使用
///
/// ```rust
/// # use core::marker::PhantomPinned as Foo;
/// use core::pin::{pin, Pin};
///
/// fn stuff(foo: Pin<&mut Foo>) {
///     // …
///     # let _ = foo;
/// }
///
/// let pinned_foo = pin!(Foo { /* … */ });
/// stuff(pinned_foo);
/// // or, directly:
/// stuff(pin!(Foo { /* … */ }));
/// ```
///
/// ### 手動輪詢 `Future`（不含 `Unpin` 約束）
///
/// ```rust
/// use std::{
///     future::Future,
///     pin::pin,
///     task::{Context, Poll},
///     thread,
/// };
/// # use std::{sync::Arc, task::Wake, thread::Thread};
///
/// # /// A waker that wakes up the current thread when called.
/// # struct ThreadWaker(Thread);
/// #
/// # impl Wake for ThreadWaker {
/// #     fn wake(self: Arc<Self>) {
/// #         self.0.unpark();
/// #     }
/// # }
/// #
/// /// Runs a future to completion.
/// fn block_on<Fut: Future>(fut: Fut) -> Fut::Output {
///     let waker_that_unparks_thread = // …
///         # Arc::new(ThreadWaker(thread::current())).into();
///     let mut cx = Context::from_waker(&waker_that_unparks_thread);
///     // Pin the future so it can be polled.
///     let mut pinned_fut = pin!(fut);
///     loop {
///         match pinned_fut.as_mut().poll(&mut cx) {
///             Poll::Pending => thread::park(),
///             Poll::Ready(res) => return res,
///         }
///     }
/// }
/// #
/// # assert_eq!(42, block_on(async { 42 }));
/// ```
///
/// ### 與 `Coroutine` 一起使用
///
/// ```rust
/// #![feature(coroutines)]
/// #![feature(coroutine_trait)]
/// use core::{
///     ops::{Coroutine, CoroutineState},
///     pin::pin,
/// };
///
/// fn coroutine_fn() -> impl Coroutine<Yield = usize, Return = ()> /* not Unpin */ {
///  // Allow coroutine to be self-referential (not `Unpin`)
///  // vvvvvv        so that locals can cross yield points.
///     #[coroutine] static || {
///         let foo = String::from("foo");
///         let foo_ref = &foo; // ------+
///         yield 0;                  // | <- crosses yield point!
///         println!("{foo_ref}"); // <--+
///         yield foo.len();
///     }
/// }
///
/// fn main() {
///     let mut coroutine = pin!(coroutine_fn());
///     match coroutine.as_mut().resume(()) {
///         CoroutineState::Yielded(0) => {},
///         _ => unreachable!(),
///     }
///     match coroutine.as_mut().resume(()) {
///         CoroutineState::Yielded(3) => {},
///         _ => unreachable!(),
///     }
///     match coroutine.resume(()) {
///         CoroutineState::Yielded(_) => unreachable!(),
///         CoroutineState::Complete(()) => {},
///     }
/// }
/// ```
///
/// ## 備註
///
/// 正是因為值被釘選到本地儲存，結果的 <code>[Pin]<[&mut] T></code> 參考
/// 最終借用了與該區塊綁定的本地：它無法逃逸出去。
///
/// 例如，以下程式碼無法編譯：
///
/// ```rust,compile_fail
/// use core::pin::{pin, Pin};
/// # use core::{marker::PhantomPinned as Foo, mem::drop as stuff};
///
/// let x: Pin<&mut Foo> = {
///     let x: Pin<&mut Foo> = pin!(Foo { /* … */ });
///     x
/// }; // <- Foo is dropped
/// stuff(x); // Error: use of dropped value
/// ```
///
/// <details><summary>錯誤訊息</summary>
///
/// ```console
/// error[E0716]: temporary value dropped while borrowed
///   --> src/main.rs:9:28
///    |
/// 8  | let x: Pin<&mut Foo> = {
///    |     - borrow later stored here
/// 9  |     let x: Pin<&mut Foo> = pin!(Foo { /* … */ });
///    |                            ^^^^^^^^^^^^^^^^^^^^^ creates a temporary value which is freed while still in use
/// 10 |     x
/// 11 | }; // <- Foo is dropped
///    | - temporary value is freed at the end of this statement
///    |
///    = note: consider using a `let` binding to create a longer lived value
/// ```
///
/// </details>
///
/// 這使得 [`pin!`] **不適合在打算_回傳_值時釘選它們**。相反，
/// 預期值以_未釘選_的方式傳遞，直到要被消耗的時刻，在那時使用 [`pin!`]
/// 在本地釘選值才是有用的甚至合理的。
///
/// 如果你真的需要回傳一個釘選值，考慮改用 [`Box::pin`]。
///
/// 另一方面，使用 [`pin!`] 進行本地釘選可能比使用 [`Box::pin`] 釘選到
/// 新的堆積分配更廉價。此外，由於不需要分配器，[`pin!`] 是主要的非 `unsafe`
/// 且與 `#![no_std]` 相容的 [`Pin`] 建構函式。
///
/// [`Box::pin`]: ../../std/boxed/struct.Box.html#method.pin
#[stable(feature = "pin_macro", since = "1.68.0")]
#[rustc_macro_transparency = "semiopaque"]
#[allow_internal_unstable(super_let)]
#[rustc_diagnostic_item = "pin_macro"]
// `super` gets removed by rustfmt
#[rustfmt::skip]
pub macro pin($value:expr $(,)?) {
    {
        super let mut pinned = $value;
        // SAFETY: The value is pinned: it is the local above which cannot be named outside this macro.
        unsafe { $crate::pin::Pin::new_unchecked(&mut pinned) }
    }
}
