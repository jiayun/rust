use core::slice::memchr;

use crate::io::{self, BufWriter, IoSlice, Write};

/// 實作行緩衝寫入邏輯的私有輔助結構。
///
/// 此包裝層臨時包裝一個 BufWriter，並使用其內部機制來實作行緩衝寫入器
/// （具體是透過使用內部方法如 write_to_buf 和 flush_buf）。這樣可以建立比僅能存取
/// `write` 和 `flush` 更有效率的抽象，而不需要重複大量 BufWriter 的實作細節。
/// 這也允許現有的 `BufWriters` 臨時獲得行緩衝邏輯；這使得 Stdout 可以在行緩衝和
/// 區塊緩衝模式之間切換。
#[derive(Debug)]
pub struct LineWriterShim<'a, W: ?Sized + Write> {
    buffer: &'a mut BufWriter<W>,
}

impl<'a, W: ?Sized + Write> LineWriterShim<'a, W> {
    pub fn new(buffer: &'a mut BufWriter<W>) -> Self {
        Self { buffer }
    }

    /// 取得內部寫入器（即 BufWriter 所包裝的寫入器）的參考。
    fn inner(&self) -> &W {
        self.buffer.get_ref()
    }

    /// 取得內部寫入器（即 BufWriter 所包裝的寫入器）的可變參考。
    /// 使用此寫入器時請小心，因為對它的寫入將繞過緩衝區。
    fn inner_mut(&mut self) -> &mut W {
        self.buffer.get_mut()
    }

    /// 取得目前在 self.buffer 中緩衝的內容
    fn buffered(&self) -> &[u8] {
        self.buffer.buffer()
    }

    /// 若最後一個位元組是換行符，則刷新緩衝區（表示較早的寫入僅部分成功，
    /// 我們希望在繼續後續寫入之前重試刷新已緩衝的行）。
    fn flush_if_completed_line(&mut self) -> io::Result<()> {
        match self.buffered().last().copied() {
            Some(b'\n') => self.buffer.flush_buf(),
            _ => Ok(()),
        }
    }
}

impl<'a, W: ?Sized + Write> Write for LineWriterShim<'a, W> {
    /// 以行緩衝方式將一些資料寫入此 BufWriter。
    ///
    /// 這意味著，若資料中存在換行符，則最後一個換行符之前的資料將直接傳送給底層寫入器，
    /// 之後的資料則被緩衝。回傳已寫入的位元組數。
    ///
    /// 此函式以「盡力而為」的方式運作；按照 `Write::write` 的慣例，
    /// 它最多嘗試一次向底層寫入器寫入新資料。若該寫入只回報部分成功，剩餘資料將被緩衝。
    ///
    /// 由於此函式嘗試將完整的行傳送給底層寫入器，若現有緩衝區以換行符結尾，
    /// 即使傳入資料不含任何換行符，也會刷新現有緩衝區。
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let newline_idx = match memchr::memrchr(b'\n', buf) {
            // If there are no new newlines (that is, if this write is less than
            // one line), just do a regular buffered write (which may flush if
            // we exceed the inner buffer's size)
            None => {
                self.flush_if_completed_line()?;
                return self.buffer.write(buf);
            }
            // Otherwise, arrange for the lines to be written directly to the
            // inner writer.
            Some(newline_idx) => newline_idx + 1,
        };

        // Flush existing content to prepare for our write. We have to do this
        // before attempting to write `buf` in order to maintain consistency;
        // if we add `buf` to the buffer then try to flush it all at once,
        // we're obligated to return Ok(), which would mean suppressing any
        // errors that occur during flush.
        self.buffer.flush_buf()?;

        // This is what we're going to try to write directly to the inner
        // writer. The rest will be buffered, if nothing goes wrong.
        let lines = &buf[..newline_idx];

        // Write `lines` directly to the inner writer. In keeping with the
        // `write` convention, make at most one attempt to add new (unbuffered)
        // data. Because this write doesn't touch the BufWriter state directly,
        // and the buffer is known to be empty, we don't need to worry about
        // self.buffer.panicked here.
        let flushed = self.inner_mut().write(lines)?;

        // If buffer returns Ok(0), propagate that to the caller without
        // doing additional buffering; otherwise we're just guaranteeing
        // an "ErrorKind::WriteZero" later.
        if flushed == 0 {
            return Ok(0);
        }

        // Now that the write has succeeded, buffer the rest (or as much of
        // the rest as possible). If there were any unwritten newlines, we
        // only buffer out to the last unwritten newline that fits in the
        // buffer; this helps prevent flushing partial lines on subsequent
        // calls to LineWriterShim::write.

        // Handle the cases in order of most-common to least-common, under
        // the presumption that most writes succeed in totality, and that most
        // writes are smaller than the buffer.
        // - Is this a partial line (ie, no newlines left in the unwritten tail)
        // - If not, does the data out to the last unwritten newline fit in
        //   the buffer?
        // - If not, scan for the last newline that *does* fit in the buffer
        let tail = if flushed >= newline_idx {
            let tail = &buf[flushed..];
            // Avoid unnecessary short writes by not splitting the remaining
            // bytes if they're larger than the buffer.
            // They can be written in full by the next call to write.
            if tail.len() >= self.buffer.capacity() {
                return Ok(flushed);
            }
            tail
        } else if newline_idx - flushed <= self.buffer.capacity() {
            &buf[flushed..newline_idx]
        } else {
            let scan_area = &buf[flushed..];
            let scan_area = &scan_area[..self.buffer.capacity()];
            match memchr::memrchr(b'\n', scan_area) {
                Some(newline_idx) => &scan_area[..newline_idx + 1],
                None => scan_area,
            }
        };

        let buffered = self.buffer.write_to_buf(tail);
        Ok(flushed + buffered)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.buffer.flush()
    }

    /// 以行緩衝方式將一些向量化資料寫入此 BufWriter。
    ///
    /// 這意味著，若資料中存在換行符，則包含最後一個換行符的緩衝區（含）之前的所有資料
    /// 將直接傳送給內部寫入器，之後的資料則被緩衝。回傳已寫入的位元組數。
    ///
    /// 此函式以「盡力而為」的方式運作；按照 `Write::write` 的慣例，
    /// 它最多嘗試一次向底層寫入器寫入新資料。
    ///
    /// 由於此函式嘗試將完整的行傳送給底層寫入器，若現有緩衝區包含任何換行符，也會刷新它。
    ///
    /// 由於遍歷 `IoSlice` 陣列可能有些複雜，此方法與 write 的差異如下：
    ///
    /// - 它嘗試寫入所有緩衝區的完整內容，直到並包括含有最後一個換行符的那個。
    ///   這意味著它可能嘗試寫入部分行，即該緩衝區在換行符之後還有資料。
    /// - 若寫入只回報部分成功，它不會嘗試找出已寫入位元組的精確位置並緩衝剩餘部分。
    ///
    /// 若底層向量不支援向量化寫入，我們則直接用 `write` 寫入第一個非空緩衝區。
    /// 這樣我們可以獲得更精細的部分行處理優勢，而不失效率。
    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        // If there's no specialized behavior for write_vectored, just use
        // write. This has the benefit of more granular partial-line handling.
        if !self.is_write_vectored() {
            return match bufs.iter().find(|buf| !buf.is_empty()) {
                Some(buf) => self.write(buf),
                None => Ok(0),
            };
        }

        // Find the buffer containing the last newline
        // FIXME: This is overly slow if there are very many bufs and none contain
        // newlines. e.g. writev() on Linux only writes up to 1024 slices, so
        // scanning the rest is wasted effort. This makes write_all_vectored()
        // quadratic.
        let last_newline_buf_idx = bufs
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, buf)| memchr::memchr(b'\n', buf).map(|_| i));

        // If there are no new newlines (that is, if this write is less than
        // one line), just do a regular buffered write
        let last_newline_buf_idx = match last_newline_buf_idx {
            // No newlines; just do a normal buffered write
            None => {
                self.flush_if_completed_line()?;
                return self.buffer.write_vectored(bufs);
            }
            Some(i) => i,
        };

        // Flush existing content to prepare for our write
        self.buffer.flush_buf()?;

        // This is what we're going to try to write directly to the inner
        // writer. The rest will be buffered, if nothing goes wrong.
        let (lines, tail) = bufs.split_at(last_newline_buf_idx + 1);

        // Write `lines` directly to the inner writer. In keeping with the
        // `write` convention, make at most one attempt to add new (unbuffered)
        // data. Because this write doesn't touch the BufWriter state directly,
        // and the buffer is known to be empty, we don't need to worry about
        // self.panicked here.
        let flushed = self.inner_mut().write_vectored(lines)?;

        // If inner returns Ok(0), propagate that to the caller without
        // doing additional buffering; otherwise we're just guaranteeing
        // an "ErrorKind::WriteZero" later.
        if flushed == 0 {
            return Ok(0);
        }

        // Don't try to reconstruct the exact amount written; just bail
        // in the event of a partial write
        let mut lines_len: usize = 0;
        for buf in lines {
            // With overlapping/duplicate slices the total length may in theory
            // exceed usize::MAX
            lines_len = lines_len.saturating_add(buf.len());
            if flushed < lines_len {
                return Ok(flushed);
            }
        }

        // Now that the write has succeeded, buffer the rest (or as much of the
        // rest as possible)
        let buffered: usize = tail
            .iter()
            .filter(|buf| !buf.is_empty())
            .map(|buf| self.buffer.write_to_buf(buf))
            .take_while(|&n| n > 0)
            .sum();

        Ok(flushed + buffered)
    }

    fn is_write_vectored(&self) -> bool {
        self.inner().is_write_vectored()
    }

    /// 以行緩衝方式將一些資料寫入此 BufWriter。
    ///
    /// 這意味著，若資料中存在換行符，則最後一個換行符之前的資料將直接傳送給底層寫入器，
    /// 之後的資料則被緩衝。
    ///
    /// 由於此函式嘗試將完整的行傳送給底層寫入器，若現有緩衝區包含任何換行符，
    /// 即使傳入資料不含任何換行符，也會刷新現有緩衝區。
    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        match memchr::memrchr(b'\n', buf) {
            // If there are no new newlines (that is, if this write is less than
            // one line), just do a regular buffered write (which may flush if
            // we exceed the inner buffer's size)
            None => {
                self.flush_if_completed_line()?;
                self.buffer.write_all(buf)
            }
            Some(newline_idx) => {
                let (lines, tail) = buf.split_at(newline_idx + 1);

                if self.buffered().is_empty() {
                    self.inner_mut().write_all(lines)?;
                } else {
                    // If there is any buffered data, we add the incoming lines
                    // to that buffer before flushing, which saves us at least
                    // one write call. We can't really do this with `write`,
                    // since we can't do this *and* not suppress errors *and*
                    // report a consistent state to the caller in a return
                    // value, but here in write_all it's fine.
                    self.buffer.write_all(lines)?;
                    self.buffer.flush_buf()?;
                }

                self.buffer.write_all(tail)
            }
        }
    }
}
