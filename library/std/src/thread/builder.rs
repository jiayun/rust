use super::join_handle::JoinHandle;
use super::lifecycle::spawn_unchecked;
use crate::io;

/// 執行緒工廠，可用於設定新執行緒的屬性。
///
/// 可以在其上鏈接方法以進行設定。
///
/// 兩種可用的設定是：
///
/// - [`name`]：指定[執行緒的關聯名稱][naming-threads]
/// - [`stack_size`]：指定[執行緒所需的堆疊大小][stack-size]
///
/// [`spawn`] 方法將取得 builder 的所有權，並以給定的設定建立
/// 執行緒 handle 的 [`io::Result`]。
///
/// [`thread::spawn`] 自由函式使用具有預設設定的 `Builder`，
/// 並對其回傳值執行 [`unwrap`]。
///
/// 當你想從執行緒啟動失敗中恢復時，你可能需要使用 [`spawn`] 而非 [`thread::spawn`]，
/// 確實，自由函式會 panic，而 `Builder` 方法會回傳 [`io::Result`]。
///
/// # 範例
///
/// ```
/// use std::thread;
///
/// let builder = thread::Builder::new();
///
/// let handler = builder.spawn(|| {
///     // thread code
/// }).unwrap();
///
/// handler.join().unwrap();
/// ```
///
/// [`stack_size`]: Builder::stack_size
/// [`name`]: Builder::name
/// [`spawn`]: Builder::spawn
/// [`thread::spawn`]: super::spawn
/// [`unwrap`]: crate::result::Result::unwrap
/// [naming-threads]: ./index.html#naming-threads
/// [stack-size]: ./index.html#stack-size
#[must_use = "must eventually spawn the thread"]
#[stable(feature = "rust1", since = "1.0.0")]
#[derive(Debug)]
pub struct Builder {
    /// 待建立執行緒的名稱，用於 panic 訊息中的識別
    pub(super) name: Option<String>,
    /// 所建立執行緒的堆疊大小（以位元組為單位）
    pub(super) stack_size: Option<usize>,
    /// 跳過執行和繼承執行緒建立鉤子
    pub(super) no_hooks: bool,
}

impl Builder {
    /// 產生建立執行緒的基礎設定，可以在其上鏈接設定方法。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// let builder = thread::Builder::new()
    ///                               .name("foo".into())
    ///                               .stack_size(32 * 1024);
    ///
    /// let handler = builder.spawn(|| {
    ///     // thread code
    /// }).unwrap();
    ///
    /// handler.join().unwrap();
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn new() -> Builder {
        Builder { name: None, stack_size: None, no_hooks: false }
    }

    /// 為待建立的執行緒命名。目前名稱僅用於 panic 訊息中的識別。
    ///
    /// 名稱不得包含空位元組（`\0`）。
    ///
    /// 有關具名執行緒的更多資訊，請參閱
    /// [此模組層級文件][naming-threads]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// let builder = thread::Builder::new()
    ///     .name("foo".into());
    ///
    /// let handler = builder.spawn(|| {
    ///     assert_eq!(thread::current().name(), Some("foo"))
    /// }).unwrap();
    ///
    /// handler.join().unwrap();
    /// ```
    ///
    /// [naming-threads]: ./index.html#naming-threads
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn name(mut self, name: String) -> Builder {
        self.name = Some(name);
        self
    }

    /// 設定新執行緒的堆疊大小（以位元組為單位）。
    ///
    /// 實際的堆疊大小可能比此值更大，如果
    /// 平台指定了最小堆疊大小。
    ///
    /// 有關執行緒堆疊大小的更多資訊，請參閱
    /// [此模組層級文件][stack-size]。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// let builder = thread::Builder::new().stack_size(32 * 1024);
    /// ```
    ///
    /// [stack-size]: ./index.html#stack-size
    #[stable(feature = "rust1", since = "1.0.0")]
    pub fn stack_size(mut self, size: usize) -> Builder {
        self.stack_size = Some(size);
        self
    }

    /// 停用執行和繼承[建立鉤子][spawn hooks]。
    ///
    /// 當父執行緒與子執行緒完全無關時使用此方法。
    /// 例如，在為執行緒池懶惰地建立執行緒時。
    ///
    /// [spawn hooks]: super::add_spawn_hook
    #[unstable(feature = "thread_spawn_hook", issue = "132951")]
    pub fn no_hooks(mut self) -> Builder {
        self.no_hooks = true;
        self
    }

    /// 取得 `Builder` 的所有權並建立新執行緒，回傳其 [`JoinHandle`] 的
    /// [`io::Result`]。
    ///
    /// 所建立的執行緒可能比呼叫者存活更久（除非呼叫者執行緒
    /// 是主執行緒；當主執行緒完成時整個行程終止）。join handle 可用於
    /// 阻塞等待所建立的執行緒終止，包括恢復其 panic。
    ///
    /// 有關更完整的文件，請參閱 [`thread::spawn`]。
    ///
    /// # 錯誤
    ///
    /// 與 [`spawn`] 自由函式不同，此方法回傳
    /// [`io::Result`] 以捕獲在作業系統層面建立執行緒失敗的情況。
    ///
    /// # Panics
    ///
    /// 如果設定了執行緒名稱且包含空位元組，則 panic。
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// let builder = thread::Builder::new();
    ///
    /// let handler = builder.spawn(|| {
    ///     // thread code
    /// }).unwrap();
    ///
    /// handler.join().unwrap();
    /// ```
    ///
    /// [`thread::spawn`]: super::spawn
    /// [`spawn`]: super::spawn
    #[stable(feature = "rust1", since = "1.0.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    pub fn spawn<F, T>(self, f: F) -> io::Result<JoinHandle<T>>
    where
        F: FnOnce() -> T,
        F: Send + 'static,
        T: Send + 'static,
    {
        unsafe { self.spawn_unchecked(f) }
    }

    /// 取得 `Builder` 的所有權並建立沒有任何生命週期限制的新執行緒，
    /// 回傳其 [`JoinHandle`] 的 [`io::Result`]。
    ///
    /// 所建立的執行緒可能比呼叫者存活更久（除非呼叫者執行緒
    /// 是主執行緒；當主執行緒完成時整個行程終止）。join handle 可用於
    /// 阻塞等待所建立的執行緒終止，包括恢復其 panic。
    ///
    /// 此方法與 [`thread::Builder::spawn`][`Builder::spawn`] 相同，
    /// 除了放寬了生命週期限制，這使它變得不安全。
    /// 有關更完整的文件，請參閱 [`thread::spawn`]。
    ///
    /// # 錯誤
    ///
    /// 與 [`spawn`] 自由函式不同，此方法回傳
    /// [`io::Result`] 以捕獲在作業系統層面建立執行緒失敗的情況。
    ///
    /// # Panics
    ///
    /// 如果設定了執行緒名稱且包含空位元組，則 panic。
    ///
    /// # Safety
    ///
    /// 呼叫者必須確保所建立的執行緒不會比
    /// 提供的執行緒閉包及其回傳型別中的任何參照存活更久。
    /// 這可以透過兩種方式保證：
    ///
    /// - 確保在任何參照資料被丟棄之前呼叫 [`join`][`JoinHandle::join`]
    /// - 只使用具有 `'static` 生命週期限制的型別，即那些沒有或只有
    ///   `'static` 參照的型別（[`thread::Builder::spawn`][`Builder::spawn`]
    ///   和 [`thread::spawn`] 都靜態地強制執行此屬性）
    ///
    /// # 範例
    ///
    /// ```
    /// use std::thread;
    ///
    /// let builder = thread::Builder::new();
    ///
    /// let x = 1;
    /// let thread_x = &x;
    ///
    /// let handler = unsafe {
    ///     builder.spawn_unchecked(move || {
    ///         println!("x = {}", *thread_x);
    ///     }).unwrap()
    /// };
    ///
    /// // caller has to ensure `join()` is called, otherwise
    /// // it is possible to access freed memory if `x` gets
    /// // dropped before the thread closure is executed!
    /// handler.join().unwrap();
    /// ```
    ///
    /// [`thread::spawn`]: super::spawn
    /// [`spawn`]: super::spawn
    #[stable(feature = "thread_spawn_unchecked", since = "1.82.0")]
    #[cfg_attr(miri, track_caller)] // even without panics, this helps for Miri backtraces
    pub unsafe fn spawn_unchecked<F, T>(self, f: F) -> io::Result<JoinHandle<T>>
    where
        F: FnOnce() -> T,
        F: Send,
        T: Send,
    {
        let Builder { name, stack_size, no_hooks } = self;
        Ok(JoinHandle(unsafe { spawn_unchecked(name, stack_size, no_hooks, None, f) }?))
    }
}
