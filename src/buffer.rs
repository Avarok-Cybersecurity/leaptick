//! Text put together on the stack and written once: the formatting of every type goes through here.
use core::fmt;

/// "00", "01" ... "99"
const PAIRS: [[u8; 2]; 100] = {
    let mut pairs = [[0; 2]; 100];
    let mut i = 0;
    while i < 100 {
        pairs[i] = [b'0' + (i / 10) as u8, b'0' + (i % 10) as u8];
        i += 1;
    }
    pairs
};

/// Text of at most `N` bytes. Every caller's longest text is shorter than its `N`.
pub(crate) struct Buffer<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> Buffer<N> {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self { bytes: [0; N], len: 0 }
    }

    pub(crate) const fn room(&self) -> usize {
        N - self.len
    }

    #[inline]
    pub(crate) fn text(&mut self, text: &str) {
        self.raw(text.as_bytes());
    }

    #[inline]
    fn raw(&mut self, text: &[u8]) {
        let end = self.len + text.len();
        self.bytes[self.len..end].copy_from_slice(text);
        self.len = end;
    }

    #[inline]
    pub(crate) fn byte(&mut self, byte: u8) {
        self.bytes[self.len] = byte;
        self.len += 1;
    }

    /// Two digits; `value` is below 100.
    #[inline]
    pub(crate) fn two(&mut self, value: u32) {
        self.raw(&PAIRS[value as usize]);
    }

    /// Nine digits; `value` is below 1,000,000,000.
    #[inline]
    pub(crate) fn nine(&mut self, value: u32) {
        let (high, low) = (value / 10_000, value % 10_000);
        self.byte(b'0' + (high / 10_000) as u8);
        self.two(high / 100 % 100);
        self.two(high % 100);
        self.two(low / 100);
        self.two(low % 100);
    }

    /// The number without leading zeros.
    #[inline]
    pub(crate) fn number(&mut self, value: u64) {
        match value {
            0..=9 => self.byte(b'0' + value as u8),
            10..=99 => self.two(value as u32),
            100..=999 => {
                self.byte(b'0' + (value / 100) as u8);
                self.two((value % 100) as u32);
            }
            _ => self.padded(value, 1),
        }
    }

    /// The number with leading zeros up to `width` digits, at most 20.
    pub(crate) fn padded(&mut self, mut value: u64, width: usize) {
        let mut digits = [b'0'; 20];
        let mut start = digits.len();
        while value >= 100 {
            start -= 2;
            digits[start..start + 2].copy_from_slice(&PAIRS[(value % 100) as usize]);
            value /= 100;
        }
        if value >= 10 {
            start -= 2;
            digits[start..start + 2].copy_from_slice(&PAIRS[value as usize]);
        } else {
            start -= 1;
            digits[start] = b'0' + value as u8;
        }
        self.raw(&digits[start.min(digits.len() - width)..]);
    }

    /// A year as `{:04}` writes it: the sign is one of the four characters.
    #[inline]
    pub(crate) fn year(&mut self, year: i32) {
        if let 0..=9_999 = year {
            self.two(year as u32 / 100);
            self.two(year as u32 % 100);
        } else {
            if year < 0 {
                self.byte(b'-');
            }
            self.padded(year.unsigned_abs().into(), if year < 0 { 3 } else { 4 });
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        // Only whole `str`s and digits were put in.
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or_default()
    }

    /// Writes the text and starts again.
    pub(crate) fn flush(&mut self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let written = out.write_str(self.as_str());
        self.len = 0;
        written
    }

    pub(crate) fn write(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.as_str())
    }
}

impl<const N: usize> fmt::Write for Buffer<N> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.text(text);
        Ok(())
    }

    #[inline]
    fn write_char(&mut self, character: char) -> fmt::Result {
        if character.is_ascii() {
            self.byte(character as u8);
        } else {
            self.text(character.encode_utf8(&mut [0; 4]));
        }
        Ok(())
    }
}
