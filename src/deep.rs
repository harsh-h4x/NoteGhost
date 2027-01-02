// Offline NTFS partitions and read-only Windows volumes. Never resolve recovered names.
use crate::{
    scan::{decode, Content, Event, Row},
    Result, LIMIT,
};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
fn num(b: &[u8], p: usize, n: usize) -> Option<u64> {
    let mut a = [0; 8];
    a.get_mut(..n)?.copy_from_slice(b.get(p..p + n)?);
    Some(u64::from_le_bytes(a))
}
fn u(b: &[u8], p: usize, n: usize) -> usize {
    num(b, p, n).unwrap_or(0) as usize
}
struct Disk {
    f: File,
    c: usize,
    total: usize,
    rec: usize,
}
impl Disk {
    fn read(&mut self, start: usize, n: usize) -> Result<Vec<u8>> {
        if n == 0 || n > 128 * 1024 * 1024 || start.checked_add(n).is_none_or(|v| v > self.total) {
            return Err("Invalid extent".into());
        }
        // Sector-aligned offsets, lengths and buffers for direct volume handles.
        let base = start & !4095;
        let size = (start - base + n)
            .next_multiple_of(4096)
            .min(self.total - base);
        let mut b = vec![0u8; size + 4096];
        let pad = b.as_ptr().align_offset(4096);
        self.f
            .seek(SeekFrom::Start(base as u64))
            .and_then(|_| self.f.read_exact(&mut b[pad..pad + size]))
            .map_err(|e| format!("Read failed at {base}: {e}"))?;
        let p = pad + start - base;
        b.copy_within(p..p + n, 0);
        b.truncate(n);
        Ok(b)
    }
    fn stream(&mut self, r: &Runs, off: usize, n: usize) -> Result<Vec<u8>> {
        let mut pos = off;
        let mut out = Vec::new();
        for &(start, len) in &r.parts {
            if pos >= len {
                pos -= len;
                continue;
            }
            let take = (len - pos).min(n - out.len());
            if out.is_empty() && take == n {
                return self.read(start + pos, take);
            }
            out.extend(self.read(start + pos, take)?);
            pos = 0;
            if out.len() == n {
                return Ok(out);
            }
        }
        Err("Incomplete NTFS extent map".into())
    }
}
struct Runs {
    parts: Vec<(usize, usize)>,
    size: usize,
}
fn runs(a: &[u8], d: &Disk) -> Option<Runs> {
    if a.len() < 64 || a[8] != 1 || u(a, 12, 2) != 0 || u(a, 16, 8) != 0 {
        return None;
    }
    let size = u(a, 48, 8);
    if size == 0 || size > d.total || u(a, 56, 8) < size {
        return None;
    }
    let mut p = u(a, 32, 2);
    if p < 64 {
        return None;
    }
    let mut lcn = 0i64;
    let mut parts = vec![];
    while *a.get(p)? != 0 {
        let n = (a[p] & 15) as usize;
        let m = (a[p] >> 4) as usize;
        p += 1;
        if n == 0 || m == 0 || m > 8 || n > 8 {
            return None;
        }
        let len = (num(a, p, n)? as usize).checked_mul(d.c)?;
        p += n;
        let shift = 64 - m * 8;
        let diff = ((num(a, p, m)? << shift) as i64) >> shift;
        p += m;
        lcn = lcn.checked_add(diff)?;
        let start = usize::try_from(lcn).ok()?.checked_mul(d.c)?;
        if len == 0 || start.checked_add(len)? > d.total {
            return None;
        }
        parts.push((start, len))
    }
    Some(Runs { parts, size })
}
fn fix(b: &mut [u8]) -> Option<()> {
    if b.get(..4)? != b"FILE" {
        return None;
    }
    let p = u(b, 4, 2);
    let count = u(b, 6, 2);
    if count != b.len() / 512 + 1 || p + 2 * count > b.len() {
        return None;
    }
    for i in 1..count {
        let end = i * 512;
        if b[end - 2..end] != b[p..p + 2] {
            return None;
        }
        b.copy_within(p + 2 * i..p + 2 * i + 2, end - 2)
    }
    Some(())
}
fn attr(b: &[u8], kind: usize) -> Option<&[u8]> {
    let mut p = u(b, 20, 2);
    if p < 42 {
        return None;
    }
    let mut short = None;
    while p + 16 <= b.len() {
        let typ = u(b, p, 4);
        if typ == 0xffffffff {
            return short;
        }
        let n = u(b, p + 4, 4);
        if n < 16 {
            return None;
        }
        let a = b.get(p..p + n)?;
        if typ == kind && a[9] == 0 {
            if kind == 48 && value(a).and_then(|v| v.get(65)) == Some(&2) {
                short = Some(a)
            } else {
                return Some(a);
            }
        }
        p += n
    }
    None
}
fn value(a: &[u8]) -> Option<&[u8]> {
    if a.len() < 24 || a[8] != 0 || u(a, 12, 2) != 0 {
        return None;
    }
    let p = u(a, 20, 2);
    if p < 24 {
        return None;
    }
    a.get(p..p + u(a, 16, 4))
}
fn name(b: &[u8]) -> Option<String> {
    let v = value(attr(b, 48)?)?;
    let raw = v.get(66..66 + 2 * (*v.get(64)? as usize))?;
    let s = String::from_utf16(
        &raw.chunks_exact(2)
            .map(|x| u(x, 0, 2) as u16)
            .collect::<Vec<_>>(),
    )
    .ok()?;
    (!s.is_empty() && !s.contains(['/', '\\', '\0'])).then(|| crate::review::reveal(&s))
}
type Time = chrono::NaiveDateTime;
fn stamp(v: &[u8], p: usize) -> Option<Time> {
    let ticks = num(v, p, 8)?;
    if ticks == 0 || ticks >= 2650467744000000000 {
        return None;
    }
    Some(
        chrono::DateTime::from_timestamp((ticks / 10000000) as i64 - 11644473600, 0)?
            .with_timezone(&chrono::Local)
            .naive_local(),
    )
}
fn dates(b: &[u8], v: &[u8]) -> (Option<Time>, String) {
    let si = attr(b, 16).and_then(value);
    let get = |p| si.and_then(|x| stamp(x, p)).or_else(|| stamp(v, p + 8));
    let mut s = String::new();
    for (p, k) in [(0, "Created"), (8, "Modified"), (24, "Accessed")] {
        if let Some(t) = get(p) {
            s.push_str(&format!(
                " · {k} {t}{}",
                if si.and_then(|x| stamp(x, p)).is_none() {
                    " (name record)"
                } else {
                    ""
                }
            ))
        }
    }
    (get(8), s)
}
fn parent_path(d: &mut Disk, mft: &Runs, mut id: u64) -> Option<String> {
    let mut parts = Vec::new();
    for _ in 0..64 {
        let n = (id & 0xffffffffffff) as usize;
        if n == 5 {
            parts.reverse();
            return Some(parts.join("\\"));
        }
        let pos = n.checked_mul(d.rec)?;
        if pos >= mft.size {
            return None;
        }
        let mut b = d.stream(mft, pos, d.rec).ok()?;
        fix(&mut b)?;
        if u(&b, 22, 2) & 2 == 0 || u(&b, 16, 2) != (id >> 48) as usize {
            return None;
        }
        parts.push(name(&b)?);
        id = num(value(attr(&b, 48)?)?, 0, 8)?;
    }
    None
}
struct Entry {
    file: String,
    parent: u64,
    size: Option<u64>,
    time: Option<Time>,
    source: String,
    label: &'static str,
    data: Option<Vec<u8>>,
}
type Key = (u64, String, u64);
type Info = (String, String, usize);
fn resolve(
    e: &mut Entry,
    pairs: &std::collections::HashMap<Key, Option<Info>>,
    dir: Option<String>,
    root: &str,
) {
    let low = e.file.to_ascii_lowercase();
    if let Some(id) = low.strip_prefix("$r") {
        if let Some(Some((original, deleted, n))) = e
            .size
            .and_then(|size| pairs.get(&(e.parent, id.into(), size)))
        {
            e.source.push_str(&format!(
                " · {} matched $I record {n} · Recycled {deleted}",
                e.file
            ));
            e.file = crate::review::reveal(original);
            return;
        }
        e.source
            .push_str(" · Original path unknown (missing or ambiguous $I match)");
    }
    if let Some(dir) = dir {
        e.file = format!(
            "{}{}{}",
            root,
            if dir.is_empty() { dir } else { dir + "\\" },
            e.file
        );
        e.source.push_str(" · Reconstructed path");
    } else {
        e.source.push_str(" · Parent unavailable or reused")
    }
}
fn free(map: &[u8], i: usize) -> bool {
    map.get(i / 8).is_some_and(|v| v & (1 << (i % 8)) == 0)
}
fn raw_data(d: &mut Disk, b: &[u8], map: &[u8]) -> Result<Vec<u8>> {
    let a = attr(b, 128).ok_or("Missing data attribute")?;
    let bytes = if let Some(v) = value(a) {
        v.to_vec()
    } else {
        let r = runs(a, d)
            .ok_or("Invalid or unsupported data runs, compression, encryption or sparse data")?;
        if r.size > LIMIT {
            return Err("Exceeds 32 MiB limit".into());
        }
        let mut left = r.size;
        for &(p, n) in &r.parts {
            let k = n.min(left);
            if !(p / d.c..(p + k).div_ceil(d.c)).all(|i| free(map, i)) {
                return Err("At least one cluster has been reallocated".into());
            }
            left -= k;
            if left == 0 {
                break;
            }
        }
        d.stream(&r, 0, r.size)?
    };
    Ok(bytes)
}
fn fragment(b: &[u8], key: &str, wide: bool) -> Option<(usize, Vec<u8>)> {
    let needle = if wide {
        key.encode_utf16().flat_map(u16::to_le_bytes).collect()
    } else {
        key.as_bytes().to_vec()
    };
    let p = memchr::memmem::find(b, &needle)?;
    let step = if wide { 2 } else { 1 };
    let mut l = p;
    let mut h = p + needle.len();
    let printable = |i| {
        let x = u(b, i, step);
        x == 9 || x == 10 || x == 13 || x >= 32 && x != 127
    };
    while l >= step && p - l < 512 && printable(l - step) {
        l -= step
    }
    while h + step <= b.len() && h - p < 1024 && printable(h) {
        h += step
    }
    let s = if wide {
        String::from_utf16_lossy(
            &b[l..h]
                .chunks_exact(2)
                .map(|x| u(x, 0, 2) as u16)
                .collect::<Vec<_>>(),
        )
    } else {
        String::from_utf8_lossy(&b[l..h]).into_owned()
    };
    Some((p, s.into_bytes()))
}
pub fn run(
    path: &Path,
    key: &str,
    cancel: &AtomicBool,
    mut emit: impl FnMut(Event),
) -> Result<String> {
    if !key.is_empty() && !(4..=128).contains(&key.chars().count()) {
        return Err("Use 4–128 characters or leave the phrase empty.".into());
    }
    let f = File::open(path).map_err(|e| {
        format!("Cannot open source. {e} Try an NTFS partition image or run as administrator.")
    })?;
    let mut d = Disk {
        f,
        c: 0,
        total: 4096,
        rec: 0,
    };
    let boot = d.read(0, 4096)?;
    if &boot[3..11] != b"NTFS    " {
        return Err("Expected NTFS at offset zero. Choose a partition image or NTFS drive.".into());
    }
    let sector = u(&boot, 11, 2);
    d.c = sector * boot[13] as usize;
    if !sector.is_power_of_two()
        || !(512..=4096).contains(&sector)
        || !d.c.is_power_of_two()
        || !(512..=65536).contains(&d.c)
    {
        return Err("Unsupported cluster size".into());
    }
    d.total = u(&boot, 40, 8)
        .checked_mul(sector)
        .filter(|&n| n >= 65536 && n < usize::MAX / 2)
        .ok_or("Invalid volume size")?;
    let code = boot[64] as i8;
    d.rec = if code < 0 {
        1usize.checked_shl(code.unsigned_abs() as u32).unwrap_or(0)
    } else {
        code as usize * d.c
    };
    if !(512..=16384).contains(&d.rec) || !d.rec.is_power_of_two() {
        return Err("Unsupported record size".into());
    }
    let mut first = d.read(
        u(&boot, 48, 8).checked_mul(d.c).ok_or("Invalid MFT")?,
        d.rec,
    )?;
    fix(&mut first).ok_or("Damaged MFT header")?;
    let mft = attr(&first, 128)
        .and_then(|a| runs(a, &d))
        .ok_or("Unsupported MFT layout")?;
    let mut bm = d.stream(&mft, 6 * d.rec, d.rec)?;
    fix(&mut bm).ok_or("Invalid bitmap record")?;
    let br = attr(&bm, 128)
        .and_then(|a| runs(a, &d))
        .ok_or("Unsupported allocation bitmap")?;
    let clusters = d.total / d.c;
    let need = clusters.div_ceil(8);
    if need > 128 * 1024 * 1024 || need > br.size {
        return Err("Unsupported bitmap size".into());
    }
    let map = d.stream(&br, 0, need)?;
    let mut count = 0;
    let mut used = 0;
    let mut skipped = 0;
    let mut send = |emit: &mut dyn FnMut(Event),
                    label,
                    path,
                    source,
                    bytes: Option<Vec<u8>>,
                    time,
                    size: Option<u64>|
     -> Result<()> {
        used += bytes.as_ref().map_or(0, Vec::len);
        count += 1;
        if count > 10000 || used > 128 * 1024 * 1024 {
            return Err("Result limit reached. Showing partial results.".into());
        }
        emit(Event::Found(Row {
            label,
            path,
            source,
            time,
            size: size.or_else(|| bytes.as_ref().map(|v| v.len() as u64)),
            data: bytes.map_or(Content::Missing, |b| Content::Recovered(Arc::new(b))),
        }));
        Ok(())
    };
    let batch = 1024 * 1024;
    let mut entries = Vec::new();
    let mut pairs = std::collections::HashMap::new();
    let mut cached = 0;
    let mut limited = false;
    'records: for off in (0..mft.size).step_by(batch) {
        if cancel.load(Ordering::Relaxed) {
            return Ok("Cancelled · partial results".into());
        }
        if off % (16 * batch) == 0 {
            emit(Event::Status(format!(
                "Deleted records · {}%",
                off * 100 / mft.size
            )))
        }
        let mut buf = d.stream(&mft, off, batch.min(mft.size - off))?;
        for (i, b) in buf.chunks_exact_mut(d.rec).enumerate() {
            if u(b, 22, 2) & 3 != 0 || &b[..4] != b"FILE" {
                continue;
            }
            if fix(b).is_none() {
                skipped += 1;
                continue;
            }
            if let Some(file) = name(b).filter(|s| s.to_ascii_lowercase().ends_with(".txt")) {
                let v = value(attr(b, 48).unwrap()).unwrap();
                let parent = u(v, 0, 8) as u64;
                let record = off / d.rec + i;
                let low = file.to_ascii_lowercase();
                if let Some(id) = low.strip_prefix("$i") {
                    if let Ok(raw) = raw_data(&mut d, b, &map) {
                        if let Some((original, deleted)) =
                            crate::scan::original(&raw).filter(|(s, _)| {
                                s.to_ascii_lowercase().ends_with(".txt")
                                    && s.as_bytes().get(1) == Some(&b':')
                            })
                        {
                            let key = (parent, id.to_string(), u(&raw, 8, 8) as u64);
                            pairs
                                .entry(key)
                                .and_modify(|v| *v = None)
                                .or_insert(Some((original, deleted, record)));
                            continue;
                        }
                    }
                }
                let size = attr(b, 128).and_then(|a| {
                    if a[8] == 0 {
                        num(a, 16, 4)
                    } else {
                        num(a, 48, 8)
                    }
                });
                let (time, details) = dates(b, v);
                let result = raw_data(&mut d, b, &map).and_then(|data| {
                    if data.is_empty() {
                        return Err("Empty data stream".into());
                    }
                    if data.iter().all(|x| *x == 0) {
                        return Err("Only zero bytes remain".into());
                    }
                    decode(&data)?;
                    Ok(data)
                });
                let (label, quality) = match &result {
                    Err(reason) => ("Record only", reason.as_str()),
                    Ok(_) if attr(b, 128).unwrap()[8] == 0 => ("Deleted · inline", "Resident text"),
                    _ => ("Deleted · candidate", "Free clusters · contents unverified"),
                };
                let source = format!("{} · MFT {record} · {quality}{details}", path.display());
                let data = result.ok();
                cached += data.as_ref().map_or(0, Vec::len);
                if cached > 128 * 1024 * 1024 || entries.len() >= 10000 || pairs.len() > 20000 {
                    limited = true;
                    break 'records;
                }
                entries.push(Entry {
                    file,
                    parent,
                    size,
                    time,
                    source,
                    label,
                    data,
                });
            }
        }
    }
    let mount = path.to_string_lossy();
    let root = mount
        .strip_prefix(r"\\.\")
        .map(|s| format!("{s}\\"))
        .unwrap_or_else(|| "[image]\\".into());
    let mut dirs = std::collections::HashMap::new();
    for mut e in entries {
        if cancel.load(Ordering::Relaxed) {
            return Ok("Cancelled · partial results".into());
        }
        let dir = dirs
            .entry(e.parent)
            .or_insert_with(|| parent_path(&mut d, &mft, e.parent))
            .clone();
        resolve(&mut e, &pairs, dir, &root);
        send(&mut emit, e.label, e.file, e.source, e.data, e.time, e.size)?;
    }
    if limited {
        return Ok("Partial results · record or memory limit reached".into());
    }
    if !key.is_empty() {
        let mut i = 0;
        let mut next = 0;
        while i < clusters {
            if cancel.load(Ordering::Relaxed) {
                return Ok("Cancelled · partial results".into());
            }
            if i >= next {
                emit(Event::Status(format!(
                    "Free space · {}%",
                    i * 100 / clusters
                )));
                next = i + clusters / 500 + 1
            }
            if !free(&map, i) {
                i += 1;
                continue;
            }
            let start = i;
            while i < clusters && i - start < batch / d.c && free(&map, i) {
                i += 1
            }
            let extra = usize::from(i < clusters && free(&map, i));
            let buf = d.read(start * d.c, (i - start + extra) * d.c)?;
            for wide in [false, true] {
                let mut cursor = 0;
                while let Some((offset, text)) = fragment(&buf[cursor..], key, wide) {
                    let at = cursor + offset;
                    if at >= (i - start) * d.c {
                        break;
                    }
                    let enc = if wide { "UTF-16LE" } else { "UTF-8" };
                    send(
                        &mut emit,
                        "Fragment",
                        format!("{enc} · offset 0x{:X}", start * d.c + at),
                        format!(
                            "{} · free space · possible match, origin unknown",
                            path.display()
                        ),
                        Some(text),
                        None,
                        None,
                    )?;
                    cursor = at + 1;
                }
            }
        }
    }
    drop(send);
    Ok(format!(
        "Finished · {count} results · {skipped} damaged records"
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fragment_encodings() {
        let text = "Interesting text 1234";
        let w: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(fragment(&w, "text", true).unwrap().1, text.as_bytes());
        assert_eq!(
            fragment(text.as_bytes(), "1234", false).unwrap().1,
            text.as_bytes()
        );
        assert!(fragment(text.as_bytes(), "missing", false).is_none());
    }
    #[test]
    fn allocation() {
        assert!(free(&[0b10], 0));
        assert!(!free(&[0b10], 1));
        assert!(!free(&[], 0))
    }
    #[test]
    fn invalid_fixup() {
        let mut b = [0u8; 1024];
        b[..4].copy_from_slice(b"FILE");
        b[4] = 48;
        b[6] = 3;
        b[48] = 1;
        assert!(fix(&mut b).is_none());
        b[510] = 1;
        b[1022] = 1;
        assert!(fix(&mut b).is_some());
    }
}
