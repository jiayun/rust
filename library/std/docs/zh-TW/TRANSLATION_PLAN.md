# std 文件翻譯計畫

> 總計：419 個檔案，約 44,915 行 doc comments

## 使用方式

指定編號區間讓 Claude 翻譯，例如：「翻譯 P0-01 到 P0-03」

---

## P0：核心入口與最常用模組（約 8,400 行）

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

## P1：重要模組（約 8,800 行）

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

## P2：I/O 子模組（約 2,200 行）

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

## P3：同步與執行緒（約 5,800 行）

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

## P4：網路（約 1,500 行）

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P4-01 | `src/net/mod.rs` | 35 | Net 總覽 |
| P4-02 | `src/net/tcp.rs` | 712 | TCP |
| P4-03 | `src/net/udp.rs` | 636 | UDP |
| P4-04 | `src/net/socket_addr.rs` | 118 | Socket 位址 |
| P4-05 | `src/net/hostname.rs` | 16 | Hostname |

## P5：數值（約 3,400 行）

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P5-01 | `src/num/f32.rs` | 892 | f32 |
| P5-02 | `src/num/f64.rs` | 892 | f64 |
| P5-03 | `src/num/f16.rs` | 793 | f16 |
| P5-04 | `src/num/f128.rs` | 820 | f128 |

## P6：其他公開模組（約 1,200 行）

| 編號 | 檔案 | 行數 | 說明 |
|------|------|------|------|
| P6-01 | `src/panic.rs` | 277 | Panic 處理 |
| P6-02 | `src/backtrace.rs` | 108 | Backtrace |
| P6-03 | `src/hash/mod.rs` | 82 | Hash 總覽 |
| P6-04 | `src/hash/random.rs` | 49 | RandomState |
| P6-05 | `src/random.rs` | 75 | Random |
| P6-06 | `src/ascii.rs` | 110 | ASCII |
| P6-07 | `src/bstr.rs` | 1 | BStr |

## P7：平台特定（os/）— 按需翻譯

> `src/os/` 底下有大量平台特定檔案（unix, windows, wasi 等），
> 建議只翻譯 unix 和 windows 的主要部分，其餘按需處理。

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

## P8：內部實作（sys/）— 可選

> `src/sys/` 底下是內部實作，一般使用者不會直接閱讀，優先度最低。
