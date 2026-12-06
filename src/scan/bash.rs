pub struct Hit { pub off: usize, pub ts: u64, pub cmd: String }

pub fn bash_history(data: &[u8]) -> Vec<Hit> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = memchr::memchr(b'#', &data[i..]) {
        let s = i + p;
        i = s + 1;
        let Some(ts) = data.get(s + 1..s + 11) else { break };
        if ts[0] != b'1' || !ts.iter().all(u8::is_ascii_digit) || data.get(s + 11) != Some(&b'\n') {
            continue;
        }
        let Some(rest) = data.get(s + 12..(s + 12 + 512).min(data.len())) else { continue };
        let Some(nl) = memchr::memchr(b'\n', rest) else { continue };
        let line = &rest[..nl];
        if line.is_empty() || !line.iter().all(|&b| b == b'\t' || (0x20..0x7f).contains(&b)) {
            continue;
        }
        let ts: u64 = std::str::from_utf8(ts).unwrap().parse().unwrap();
        out.push(Hit { off: s, ts, cmd: String::from_utf8_lossy(line).into() });
    }
    out.sort_by_key(|h| (h.ts, h.cmd.clone()));
    out.dedup_by(|a, b| a.ts == b.ts && a.cmd == b.cmd);
    out
}
