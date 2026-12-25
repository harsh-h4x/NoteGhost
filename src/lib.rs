type Result<T> = std::result::Result<T, String>;
const LIMIT: usize = 32 * 1024 * 1024;
struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.i.checked_add(n).ok_or("Size overflow")?;
        let v = self
            .b
            .get(self.i..end)
            .ok_or_else(|| format!("Truncated at offset {}", self.i))?;
        self.i = end;
        Ok(v)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn num(&mut self) -> Result<usize> {
        let mut v = 0;
        for shift in (0..64).step_by(7) {
            let c = self.byte()?;
            if shift == 63 && c > 1 {
                return Err("Number overflow".into());
            }
            v |= ((c & 127) as u64) << shift;
            if c < 128 {
                return usize::try_from(v).map_err(|_| "Value too large".into());
            }
        }
        Err("Bad number".into())
    }
    fn words(&mut self, n: usize) -> Result<Vec<u16>> {
        if n > LIMIT / 2 {
            return Err("Text exceeds limit".into());
        }
        Ok(self
            .take(2 * n)?
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect())
    }
    fn check(&mut self, start: usize) -> Result<()> {
        let expected = crc32fast::hash(&self.b[start..self.i]).to_be_bytes();
        if self.take(4)? != expected {
            return Err(format!("Checksum mismatch at offset {start}"));
        }
        Ok(())
    }
}
pub struct Change {
    pub pos: usize,
    pub removed: String,
    pub inserted: String,
}
pub struct Note {
    pub change: Option<Change>,
    pub text: String,
    pub original: String,
    pub edits: usize,
    pub warning: Option<String>,
}
pub fn parse(b: &[u8]) -> Result<Note> {
    at_step(b, usize::MAX)
}
pub fn at_step(b: &[u8], step: usize) -> Result<Note> {
    replay(b, step, |_, _, _, _, _| {})
}
pub mod scan;
fn replay(
    b: &[u8],
    step: usize,
    mut observe: impl FnMut(usize, &[u16], usize, usize, &[u16]),
) -> Result<Note> {
    let mut change = None;
    if b.len() > LIMIT {
        return Err("Over 32 MiB".into());
    }
    let mut r = Reader { b, i: 0 };
    if r.take(2)? != b"NP" {
        return Err("Not a supported NP buffer".into());
    }
    r.num()?;
    let base = r.i;
    let saved = r.byte()?;
    let n = r.num()?;
    let original = match saved {
        0 => String::from("Untitled"),
        1 if n <= 32768 => {
            let name = String::from_utf16_lossy(&r.words(n)?);
            r.num()?;
            r.take(2)?;
            r.num()?;
            r.take(34)?;
            name
        }
        _ => return Err("Unsupported file header".into()),
    };
    r.num()?;
    r.num()?;
    r.take(3)?;
    let version = r.num()?;
    match version {
        0..=2 => r.take(2)?,
        3 => r.take(3)?,
        _ => return Err(format!("Unsupported config {version}")),
    };
    let len = r.num()?;
    let mut words = r.words(len)?;
    r.byte()?;
    r.check(base)?;
    let mut edits = 0;
    let mut budget = 128 * 1024 * 1024usize;
    let status: Result<()> = (|| {
        while r.i < b.len() && edits < step {
            let start = r.i;
            let pos = r.num()?;
            let del = r.num()?;
            let add = r.num()?;
            if pos > words.len()
                || del > words.len() - pos
                || add > LIMIT / 2
                || words.len() - del + add > LIMIT / 2
            {
                return Err(format!("Invalid edit at {start}"));
            }
            budget = budget
                .checked_sub(words.len() - pos + add + 128)
                .ok_or("Replay limit reached")?;
            let insert = r.words(add)?;
            r.check(start)?;
            if edits + 1 == step || r.i == b.len() {
                change = Some(Change {
                    pos,
                    removed: String::from_utf16_lossy(&words[pos..pos + del]),
                    inserted: String::from_utf16_lossy(&insert),
                });
            }
            observe(edits, &words, pos, del, &insert);
            words.splice(pos..pos + del, insert);
            edits += 1;
        }
        Ok(())
    })();
    let mut warning = status.err();
    let text = String::from_utf16(&words).unwrap_or_else(|_| {
        warning = Some(format!(
            "{} Invalid Unicode replaced",
            warning.take().unwrap_or_default()
        ));
        String::from_utf16_lossy(&words)
    });
    if step != usize::MAX && step != edits {
        return Err("Step unavailable".into());
    }
    Ok(Note {
        change,
        text,
        original,
        edits,
        warning,
    })
}
pub mod case;
pub mod deep;
pub mod evidence;
pub mod review;
