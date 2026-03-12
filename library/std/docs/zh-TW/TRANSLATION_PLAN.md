# Rust 標準函式庫文件翻譯計畫（zh-TW）

> std 文件網站的內容來自三個 crate：`std`、`core`、`alloc`
>
> - `library/std/`：已翻譯 ✅（P0-P8，157 個檔案）
> - `library/core/`：未翻譯（~70 個檔案，~67,000 doc lines）
> - `library/alloc/`：未翻譯（~28 個檔案，~20,000 doc lines）
> - `library/std/` 剩餘：未翻譯（~66 個小檔案）

## 使用方式

指定編號區間讓 Claude 翻譯，例如：「翻譯 P0-01 到 P0-03」

---

## P0：核心入口與最常用模組（約 8,400 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P0-01 | `src/lib.rs` | 220 | std 首頁 |
| P0-02 | `src/prelude/mod.rs` | 122 | Prelude 說明 |
| P0-03 | `src/collections/mod.rs` | 410 | Collections 總覽 |
| P0-04 | `src/collections/hash/map.rs` | 1578 | HashMap |
| P0-05 | `src/collections/hash/set.rs` | 1280 | HashSet |
| P0-06 | `src/fs.rs` | 2520 | 檔案系統 |
| P0-07 | `src/io/mod.rs` | 2086 | I/O 總覽 |
| P0-08 | `src/macros.rs` | 286 | 標準巨集 |

## P1：重要模組（約 8,800 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P1-01 | `src/path.rs` | 1814 | 路徑處理 |
| P1-02 | `src/process.rs` | 1671 | 行程管理 |
| P1-03 | `src/env.rs` | 731 | 環境變數 |
| P1-04 | `src/error.rs` | 405 | Error trait |
| P1-05 | `src/ffi/mod.rs` | 160 | FFI 總覽 |
| P1-06 | `src/ffi/os_str.rs` | 799 | OsStr/OsString |
| P1-07 | `src/time.rs` | 569 | 時間 |
| P1-08 | `src/keyword_docs.rs` | 2588 | 關鍵字文件 |
| P1-09 | `src/alloc.rs` | 168 | 記憶體配置 |

## P2：I/O 子模組（約 2,200 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P2-01 | `src/io/error.rs` | 579 | I/O 錯誤 |
| P2-02 | `src/io/stdio.rs` | 533 | 標準輸入/輸出 |
| P2-03 | `src/io/buffered/bufreader.rs` | 263 | BufReader |
| P2-04 | `src/io/buffered/bufwriter.rs` | 234 | BufWriter |
| P2-05 | `src/io/buffered/linewriter.rs` | 150 | LineWriter |
| P2-06 | `src/io/buffered/mod.rs` | 120 | Buffered 總覽 |
| P2-07 | `src/io/cursor.rs` | 218 | Cursor |
| P2-08 | `src/io/pipe.rs` | 165 | Pipe |
| P2-09 | `src/io/util.rs` | 77 | I/O 工具 |
| P2-10 | `src/io/copy.rs` | 56 | copy 函式 |
| P2-11 | `src/io/prelude.rs` | 9 | I/O prelude |

## P3：同步與執行緒（約 5,800 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P3-01 | `src/sync/mod.rs` | 217 | Sync 總覽 |
| P3-02 | `src/sync/poison/mutex.rs` | 551 | Mutex |
| P3-03 | `src/sync/poison/rwlock.rs` | 639 | RwLock |
| P3-04 | `src/sync/poison/condvar.rs` | 386 | Condvar |
| P3-05 | `src/sync/poison.rs` | 161 | Poison 機制 |
| P3-06 | `src/sync/nonpoison/mutex.rs` | 310 | NonPoison Mutex |
| P3-07 | `src/sync/nonpoison/rwlock.rs` | 541 | NonPoison RwLock |
| P3-08 | `src/sync/nonpoison/condvar.rs` | 345 | NonPoison Condvar |
| P3-09 | `src/sync/mpsc.rs` | 846 | 多生產者單消費者通道 |
| P3-10 | `src/sync/mpmc/mod.rs` | 952 | 多生產者多消費者通道 |
| P3-11 | `src/sync/once.rs` | 258 | Once |
| P3-12 | `src/sync/once_lock.rs` | 405 | OnceLock |
| P3-13 | `src/sync/lazy_lock.rs` | 199 | LazyLock |
| P3-14 | `src/sync/barrier.rs` | 93 | Barrier |
| P3-15 | `src/sync/oneshot.rs` | 300 | Oneshot 通道 |
| P3-16 | `src/sync/reentrant_lock.rs` | 133 | ReentrantLock |
| P3-17 | `src/thread/mod.rs` | 194 | Thread 總覽 |
| P3-18 | `src/thread/functions.rs` | 600 | Thread 函式 |
| P3-19 | `src/thread/builder.rs` | 203 | Thread Builder |
| P3-20 | `src/thread/scoped.rs` | 199 | Scoped Thread |
| P3-21 | `src/thread/local.rs` | 443 | Thread Local |
| P3-22 | `src/thread/thread.rs` | 175 | Thread 型別 |
| P3-23 | `src/thread/join_handle.rs` | 133 | JoinHandle |

## P4：網路（約 1,500 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P4-01 | `src/net/mod.rs` | 35 | Net 總覽 |
| P4-02 | `src/net/tcp.rs` | 712 | TCP |
| P4-03 | `src/net/udp.rs` | 636 | UDP |
| P4-04 | `src/net/socket_addr.rs` | 118 | Socket 位址 |
| P4-05 | `src/net/hostname.rs` | 16 | Hostname |

## P5：數值（約 3,400 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P5-01 | `src/num/f32.rs` | 892 | f32 |
| P5-02 | `src/num/f64.rs` | 892 | f64 |
| P5-03 | `src/num/f16.rs` | 793 | f16 |
| P5-04 | `src/num/f128.rs` | 820 | f128 |

## P6：其他公開模組（約 1,200 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P6-01 | `src/panic.rs` | 277 | Panic 處理 |
| P6-02 | `src/backtrace.rs` | 108 | Backtrace |
| P6-03 | `src/hash/mod.rs` | 82 | Hash 總覽 |
| P6-04 | `src/hash/random.rs` | 49 | RandomState |
| P6-05 | `src/random.rs` | 75 | Random |
| P6-06 | `src/ascii.rs` | 110 | ASCII |
| P6-07 | `src/bstr.rs` | 1 | BStr |

## P7：平台特定（os/ unix+windows）✅ 已完成

> unix 和 windows 主要部分已翻譯。

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P7-01 | `src/os/unix/fs.rs` | 863 | Unix 檔案系統 |
| P7-02 | `src/os/unix/net/datagram.rs` | 612 | Unix Datagram |
| P7-03 | `src/os/unix/net/stream.rs` | 396 | Unix Stream |
| P7-04 | `src/os/unix/net/listener.rs` | 222 | Unix Listener |
| P7-05 | `src/os/unix/process.rs` | 231 | Unix Process |
| P7-06 | `src/os/unix/io/mod.rs` | 140 | Unix I/O |
| P7-07 | `src/os/windows/fs.rs` | 499 | Windows 檔案系統 |
| P7-08 | `src/os/windows/process.rs` | 327 | Windows Process |
| P7-09 | `src/os/windows/io/handle.rs` | 159 | Windows Handle |
| P7-10 | `src/os/windows/ffi.rs` | 99 | Windows FFI |

## P8：內部實作（sys/）— ✅ 已完成

> 80 個 sys/ 檔案已翻譯並提交。

---

# Part 2：core 與 alloc crate 翻譯

> 以下檔案路徑相對於 `library/` 目錄

## C0：core 基本型別與最常用 trait（約 18,000 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| C0-01 | `core/src/option.rs` | 1,169 | Option |
| C0-02 | `core/src/result.rs` | 838 | Result |
| C0-03 | `core/src/primitive_docs.rs` | 1,760 | 基本型別文件(bool,char,i32…) |
| C0-04 | `core/src/char/methods.rs` | 1,397 | char 方法 |
| C0-05 | `core/src/char/mod.rs` | 50+ | char 模組 |
| C0-06 | `core/src/char/convert.rs` | 50+ | char 轉換 |
| C0-07 | `core/src/char/decode.rs` | 50+ | char 解碼 |
| C0-08 | `core/src/cmp.rs` | 1,306 | 比較 trait (Ord, PartialEq…) |
| C0-09 | `core/src/clone.rs` | 442 | Clone trait |
| C0-10 | `core/src/marker.rs` | 837 | Marker traits (Send, Sync…) |
| C0-11 | `core/src/default.rs` | 128 | Default trait |
| C0-12 | `core/src/convert/mod.rs` | 680 | From/Into/TryFrom |
| C0-13 | `core/src/error.rs` | 711 | Error trait |
| C0-14 | `core/src/any.rs` | 677 | Any trait |
| C0-15 | `core/src/borrow.rs` | 190 | Borrow trait |
| C0-16 | `core/src/cell.rs` | 1,216 | Cell/RefCell |
| C0-17 | `core/src/fmt/mod.rs` | 1,468 | 格式化 |
| C0-18 | `core/src/fmt/builders.rs` | 688 | 格式化建構器 |
| C0-19 | `core/src/macros/mod.rs` | 1,309 | 核心巨集 |
| C0-20 | `core/src/bool.rs` | 102 | bool 方法 |

## C1：core 迭代器（約 5,500 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| C1-01 | `core/src/iter/traits/iterator.rs` | 2,979 | Iterator trait |
| C1-02 | `core/src/iter/mod.rs` | 354 | 迭代器模組總覽 |
| C1-03 | `core/src/iter/traits/collect.rs` | 357 | FromIterator/IntoIterator |
| C1-04 | `core/src/iter/traits/accum.rs` | 90 | Sum/Product |
| C1-05 | `core/src/iter/traits/marker.rs` | 80 | FusedIterator 等 |
| C1-06 | `core/src/iter/adapters/mod.rs` | 74 | 適配器總覽 |
| C1-07 | `core/src/iter/adapters/chain.rs` | 53 | Chain |
| C1-08 | `core/src/iter/adapters/enumerate.rs` | 50 | Enumerate |
| C1-09 | `core/src/iter/adapters/map.rs` | 50 | Map |
| C1-10 | `core/src/iter/adapters/zip.rs` | 101 | Zip |
| C1-11 | `core/src/iter/adapters/step_by.rs` | 54 | StepBy |
| C1-12 | `core/src/iter/sources/repeat.rs` | 60 | repeat |
| C1-13 | `core/src/iter/sources/repeat_with.rs` | 63 | repeat_with |
| C1-14 | `core/src/iter/sources/repeat_n.rs` | 56 | repeat_n |
| C1-15 | `core/src/iter/sources/once.rs` | 55 | once |
| C1-16 | `core/src/iter/sources/once_with.rs` | 60 | once_with |

## C2：core 記憶體與指標（約 9,000 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| C2-01 | `core/src/mem/mod.rs` | 1,118 | 記憶體操作 |
| C2-02 | `core/src/mem/maybe_uninit.rs` | 1,184 | MaybeUninit |
| C2-03 | `core/src/mem/maybe_dangling.rs` | 77 | MaybeDangling |
| C2-04 | `core/src/mem/drop_guard.rs` | 57 | DropGuard |
| C2-05 | `core/src/ptr/mod.rs` | 1,519 | 指標操作 |
| C2-06 | `core/src/ptr/const_ptr.rs` | 903 | 常量指標 |
| C2-07 | `core/src/ptr/mut_ptr.rs` | 1,209 | 可變指標 |
| C2-08 | `core/src/ptr/non_null.rs` | 991 | NonNull |
| C2-09 | `core/src/ptr/unique.rs` | 63 | Unique 指標 |
| C2-10 | `core/src/ptr/alignment.rs` | 72 | Alignment |
| C2-11 | `core/src/pin.rs` | 1,593 | Pin |
| C2-12 | `core/src/pin/unsafe_pinned.rs` | 63 | UnsafePinned |

## C3：core 數值與切片（約 14,000 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| C3-01 | `core/src/slice/mod.rs` | 3,459 | 切片方法 |
| C3-02 | `core/src/slice/ascii.rs` | 108 | 切片 ASCII |
| C3-03 | `core/src/str/mod.rs` | 2,204 | 字串切片方法 |
| C3-04 | `core/src/str/lossy.rs` | 104 | Lossy UTF-8 |
| C3-05 | `core/src/str/error.rs` | 79 | str 錯誤 |
| C3-06 | `core/src/num/f32.rs` | 1,259 | f32 方法 |
| C3-07 | `core/src/num/f64.rs` | 1,251 | f64 方法 |
| C3-08 | `core/src/num/f16.rs` | 1,202 | f16 方法 |
| C3-09 | `core/src/num/f128.rs` | 1,194 | f128 方法 |
| C3-10 | `core/src/num/int_macros.rs` | 1,692 | 有符號整數方法 |
| C3-11 | `core/src/num/uint_macros.rs` | 1,756 | 無符號整數方法 |
| C3-12 | `core/src/num/nonzero.rs` | 900 | NonZero |
| C3-13 | `core/src/num/mod.rs` | 642 | 數值模組 |
| C3-14 | `core/src/num/error.rs` | 50 | 數值錯誤 |
| C3-15 | `core/src/num/dec2flt/mod.rs` | 63 | 十進位轉浮點 |
| C3-16 | `core/src/num/dec2flt/float.rs` | 75 | 浮點內部 |
| C3-17 | `core/src/num/int_sqrt.rs` | 66 | 整數平方根 |
| C3-18 | `core/src/array/mod.rs` | 447 | 陣列 |

## C4：core 並行、原子與其他（約 8,000 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| C4-01 | `core/src/sync/atomic.rs` | 2,463 | 原子操作 |
| C4-02 | `core/src/sync/exclusive.rs` | 83 | Exclusive |
| C4-03 | `core/src/hint.rs` | 753 | 編譯器提示 |
| C4-04 | `core/src/intrinsics/mod.rs` | 2,060 | 編譯器內建函式 |
| C4-05 | `core/src/ops/arith.rs` | 619 | 算術運算子 |
| C4-06 | `core/src/ops/bit.rs` | 621 | 位元運算子 |
| C4-07 | `core/src/ops/range.rs` | 642 | 範圍型別 |
| C4-08 | `core/src/ops/coroutine.rs` | 95 | 協程 |
| C4-09 | `core/src/ops/unsize.rs` | 77 | Unsize |
| C4-10 | `core/src/task/wake.rs` | 456 | Waker |
| C4-11 | `core/src/future/future.rs` | 90 | Future trait |
| C4-12 | `core/src/async_iter/async_iter.rs` | 74 | AsyncIterator |
| C4-13 | `core/src/time.rs` | 803 | Duration |
| C4-14 | `core/src/net/ip_addr.rs` | 1,361 | IP 位址 |
| C4-15 | `core/src/ascii/ascii_char.rs` | 690 | ASCII 字元 |
| C4-16 | `core/src/ascii.rs` | 66 | ASCII 模組 |
| C4-17 | `core/src/panic/panic_info.rs` | 85 | PanicInfo |
| C4-18 | `core/src/ub_checks.rs` | 67 | UB 檢查 |
| C4-19 | `core/src/ffi/va_list.rs` | 67 | VaList |
| C4-20 | `core/src/fmt/num.rs` | 93 | 數值格式化 |
| C4-21 | `core/src/wtf8.rs` | 96 | WTF-8 |
| C4-22 | `core/src/bstr/mod.rs` | 56 | BStr |
| C4-23 | `core/src/slice/rotate.rs` | 67 | 切片旋轉 |
| C4-24 | `core/src/slice/sort/shared/smallsort.rs` | 67 | 小排序 |

---

## A0：alloc 核心集合型別（約 15,000 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| A0-01 | `alloc/src/vec/mod.rs` | 2,610 | Vec |
| A0-02 | `alloc/src/string.rs` | 1,766 | String |
| A0-03 | `alloc/src/boxed.rs` | 1,130 | Box |
| A0-04 | `alloc/src/boxed/convert.rs` | 417 | Box 轉換 |
| A0-05 | `alloc/src/sync.rs` | 2,431 | Arc |
| A0-06 | `alloc/src/rc.rs` | 2,077 | Rc |
| A0-07 | `alloc/src/collections/vec_deque/mod.rs` | 1,691 | VecDeque |
| A0-08 | `alloc/src/collections/btree/map.rs` | 1,355 | BTreeMap |
| A0-09 | `alloc/src/collections/btree/set.rs` | 1,134 | BTreeSet |
| A0-10 | `alloc/src/collections/binary_heap/mod.rs` | 816 | BinaryHeap |
| A0-11 | `alloc/src/collections/linked_list.rs` | 739 | LinkedList |

## A1：alloc 其他模組（約 5,000 行）✅ 已完成

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| A1-01 | `alloc/src/ffi/c_str.rs` | 553 | CString 實作 |
| A1-02 | `alloc/src/slice.rs` | 346 | 切片擴充 |
| A1-03 | `alloc/src/str.rs` | 225 | str 擴充 |
| A1-04 | `alloc/src/borrow.rs` | 206 | Cow |
| A1-05 | `alloc/src/collections/btree/node.rs` | 361 | BTree 節點 |
| A1-06 | `alloc/src/collections/btree/map/entry.rs` | 306 | BTreeMap Entry |
| A1-07 | `alloc/src/collections/btree/set/entry.rs` | 260 | BTreeSet Entry |
| A1-08 | `alloc/src/raw_vec/mod.rs` | 218 | RawVec |
| A1-09 | `alloc/src/task.rs` | 217 | Task |
| A1-10 | `alloc/src/alloc.rs` | 119 | 配置器 |
| A1-11 | `alloc/src/collections/btree/navigate.rs` | 136 | BTree 導覽 |
| A1-12 | `alloc/src/collections/btree/search.rs` | 56 | BTree 搜尋 |
| A1-13 | `alloc/src/wtf8/mod.rs` | 129 | WTF-8 |
| A1-14 | `alloc/src/vec/into_iter.rs` | 70 | Vec IntoIter |
| A1-15 | `alloc/src/boxed/thin.rs` | 69 | ThinBox |
| A1-16 | `alloc/src/macros.rs` | 79 | alloc 巨集 |
| A1-17 | `alloc/src/fmt.rs` | 610 | 格式化 |
| A1-18 | `alloc/src/collections/vec_deque/iter_mut.rs` | 105 | VecDeque IterMut |

---

## S0：std 剩餘未翻譯檔案（約 3,500 行）✅ 已完成

### S0-a：os/ 平台特定

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| S0-01 | `std/src/os/linux/fs.rs` | 274 | Linux fs |
| S0-02 | `std/src/os/redox/fs.rs` | 274 | Redox fs |
| S0-03 | `std/src/os/l4re/fs.rs` | 274 | L4Re fs |
| S0-04 | `std/src/os/hurd/fs.rs` | 252 | Hurd fs |
| S0-05 | `std/src/os/rtems/fs.rs` | 252 | RTEMS fs |
| S0-06 | `std/src/os/aix/fs.rs` | 252 | AIX fs |
| S0-07 | `std/src/os/wasi/fs.rs` | 152 | WASI fs |
| S0-08 | `std/src/os/unix/net/ancillary.rs` | 198 | Unix ancillary |
| S0-09 | `std/src/os/unix/net/addr.rs` | 102 | Unix addr |
| S0-10 | `std/src/os/fd/raw.rs` | 109 | Raw fd |
| S0-11 | `std/src/os/fd/owned.rs` | 101 | Owned fd |
| S0-12 | `std/src/os/linux/process.rs` | 106 | Linux process |
| S0-13 | `std/src/os/windows/io/raw.rs` | 98 | Windows raw IO |
| S0-14 | `std/src/os/windows/io/socket.rs` | 50 | Windows socket |
| S0-15 | `std/src/os/solid/io.rs` | 88 | SOLID IO |
| S0-16 | `std/src/os/net/linux_ext/tcp.rs` | 84 | Linux TCP ext |
| S0-17 | `std/src/os/net/linux_ext/addr.rs` | 55 | Linux addr ext |
| S0-18 | `std/src/os/net/linux_ext/socket.rs` | 29 | Linux socket ext |
| S0-19 | `std/src/os/unix/ffi/os_str.rs` | 20 | Unix OsStr |
| S0-20 | `std/src/os/xous/ffi.rs` | 45 | Xous FFI |
| S0-21 | `std/src/os/fortanix_sgx/io.rs` | 45 | SGX IO |
| S0-22 | `std/src/os/uefi/env.rs` | 34 | UEFI env |
| S0-23 | `std/src/os/netbsd/net.rs` | 29 | NetBSD net |
| S0-24 | `std/src/os/freebsd/net.rs` | 29 | FreeBSD net |
| S0-25 | `std/src/os/xous/ffi/definitions/memoryflags.rs` | 19 | Xous flags |
| S0-26 | `std/src/os/xous/services.rs` | 16 | Xous services |
| S0-27 | `std/src/os/motor/ffi.rs` | 14 | Motor FFI |
| S0-28 | `std/src/os/xous/services/log.rs` | 12 | Xous log |
| S0-29 | `std/src/os/fortanix_sgx/mod.rs` | 9 | SGX mod |
| S0-30 | `std/src/os/fortanix_sgx/arch.rs` | 9 | SGX arch |
| S0-31 | `std/src/os/darwin/fs.rs` | 11 | Darwin fs |
| S0-32 | `std/src/os/solaris/fs.rs` | 9 | Solaris fs |
| S0-33 | `std/src/os/openbsd/fs.rs` | 9 | OpenBSD fs |
| S0-34 | `std/src/os/netbsd/fs.rs` | 9 | NetBSD fs |
| S0-35 | `std/src/os/illumos/fs.rs` | 9 | Illumos fs |
| S0-36 | `std/src/os/haiku/fs.rs` | 9 | Haiku fs |
| S0-37 | `std/src/os/freebsd/fs.rs` | 9 | FreeBSD fs |
| S0-38 | `std/src/os/emscripten/fs.rs` | 9 | Emscripten fs |
| S0-39 | `std/src/os/dragonfly/fs.rs` | 9 | DragonFly fs |
| S0-40 | `std/src/os/android/fs.rs` | 9 | Android fs |
| S0-41 | `std/src/os/solaris/net.rs` | 11 | Solaris net |
| S0-42 | `std/src/os/illumos/net.rs` | 11 | Illumos net |
| S0-43 | `std/src/os/wasi/net/mod.rs` | 6 | WASI net |
| S0-44 | `std/src/os/unix/net/ucred.rs` | 9 | Unix ucred |
| S0-45 | `std/src/os/unix/thread.rs` | 7 | Unix thread |

### S0-b：std 內部模組

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| S0-46 | `std/src/panicking.rs` | 121 | 恐慌處理內部 |
| S0-47 | `std/src/thread/spawnhook.rs` | 69 | Spawn hook |
| S0-48 | `std/src/thread/current.rs` | 65 | 當前執行緒 |
| S0-49 | `std/src/thread/id.rs` | 33 | 執行緒 ID |
| S0-50 | `std/src/thread/lifecycle.rs` | 7 | 生命週期 |
| S0-51 | `std/src/io/buffered/linewritershim.rs` | 71 | LineWriter 內部 |
| S0-52 | `std/src/io/error/repr_bitpacked.rs` | 112 | 錯誤表示 |
| S0-53 | `std/src/io/impls.rs` | 24 | IO impls |
| S0-54 | `std/src/io/buffered/tests.rs` | 59 | 測試 |
| S0-55 | `std/src/sync/mpmc/array.rs` | 65 | MPMC 陣列 |
| S0-56 | `std/src/sync/mpmc/list.rs` | 52 | MPMC 鏈表 |
| S0-57 | `std/src/sync/mpmc/zero.rs` | 29 | MPMC zero |
| S0-58 | `std/src/sync/mpmc/waker.rs` | 28 | MPMC waker |
| S0-59 | `std/src/sync/mpmc/context.rs` | 24 | MPMC context |
| S0-60 | `std/src/sync/mpmc/counter.rs` | 18 | MPMC counter |
| S0-61 | `std/src/sync/mpmc/select.rs` | 15 | MPMC select |
| S0-62 | `std/src/sync/mpmc/utils.rs` | 11 | MPMC utils |
| S0-63 | `std/src/sync/mpmc/error.rs` | 10 | MPMC error |
| S0-64 | `std/src/test_helpers.rs` | 12 | 測試輔助 |
