use std::io::{Read, Write};
use std::net::{TcpListener, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone)]
pub struct LanShareInfo {
    pub active: bool,
    pub url: String,
    pub file_name: String,
    pub qr_size: usize,
    pub qr_modules: Vec<bool>,
}

pub struct LanShareServer {
    stop_flag: Arc<AtomicBool>,
    pub info: Option<LanShareInfo>,
}

impl Default for LanShareServer {
    fn default() -> Self {
        Self {
            stop_flag: Arc::new(AtomicBool::new(true)),
            info: None,
        }
    }
}

fn local_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

impl LanShareServer {
    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        self.info = None;
    }

    pub fn start_for_file(&mut self, path_str: &str) -> Result<LanShareInfo, String> {
        self.stop();
        let path = PathBuf::from(path_str);
        if !path.is_file() {
            return Err("Tệp không tồn tại để chia sẻ".into());
        }
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("download.bin")
            .to_string();

        let listener = TcpListener::bind("0.0.0.0:0").map_err(|e| format!("Bind LAN lỗi: {e}"))?;
        listener.set_nonblocking(true).ok();
        let port = listener.local_addr().map_err(|e| format!("{e}"))?.port();
        let ip = local_lan_ip();
        let url = format!("http://{ip}:{port}/file");
        let (qr_size, qr_modules) = encode_qr_matrix(&url);

        let stop = Arc::new(AtomicBool::new(false));
        self.stop_flag = stop.clone();
        let serve_path = path.clone();
        let serve_name = file_name.clone();

        thread::Builder::new()
            .name("menotch-lan".into())
            .spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            let _ = stream.set_nonblocking(false);
                            let mut req_buf = [0u8; 1024];
                            let _ = stream.read(&mut req_buf);
                            if let Ok(mut f) = std::fs::File::open(&serve_path) {
                                let len = f.metadata().map(|m| m.len()).unwrap_or(0);
                                let ascii_name: String = serve_name
                                    .chars()
                                    .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
                                    .collect();
                                let utf8_encoded: String = serve_name
                                    .as_bytes()
                                    .iter()
                                    .map(|&b| {
                                        if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_') {
                                            (b as char).to_string()
                                        } else {
                                            format!("%{b:02X}")
                                        }
                                    })
                                    .collect();
                                let header = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{ascii_name}\"; filename*=UTF-8''{utf8_encoded}\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n"
                                );
                                if stream.write_all(header.as_bytes()).is_ok() {
                                    let _ = std::io::copy(&mut f, &mut stream);
                                }
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(std::time::Duration::from_millis(80));
                        }
                        Err(_) => break,
                    }
                }
            })
            .ok();

        let info = LanShareInfo {
            active: true,
            url,
            file_name,
            qr_size,
            qr_modules,
        };
        self.info = Some(info.clone());
        Ok(info)
    }
}

// ============================================================================
// Pure-Rust Byte-Mode QR Code Encoder (Version 3-L: 29x29, up to 53 bytes)
// Supports real scannable phone camera QR codes with ZERO external crates!
// ============================================================================

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1D;
        }
        b >>= 1;
    }
    p
}

fn rs_remainder(data: &[u8], ec_len: usize) -> Vec<u8> {
    let mut gen = vec![1u8];
    let mut root = 1u8;
    for _ in 0..ec_len {
        let mut next = vec![0u8; gen.len() + 1];
        for (i, &g) in gen.iter().enumerate() {
            next[i] ^= g;
            next[i + 1] ^= gf_mul(g, root);
        }
        gen = next;
        root = gf_mul(root, 2);
    }
    let mut rem = vec![0u8; ec_len];
    for &b in data {
        let factor = b ^ rem[0];
        rem.rotate_left(1);
        rem[ec_len - 1] = 0;
        for i in 0..ec_len {
            rem[i] ^= gf_mul(gen[i + 1], factor);
        }
    }
    rem
}

pub fn encode_qr_matrix(text: &str) -> (usize, Vec<bool>) {
    // Version 3-L: 29x29, 55 data codewords, 15 EC codewords, total 70 bytes
    const SIZE: usize = 29;
    const DATA_CW: usize = 55;
    const EC_CW: usize = 15;

    let bytes = text.as_bytes();
    let payload_len = bytes.len().min(53);

    // Build bitstream: mode 0100 (Byte) + 8-bit length + bytes + terminator + pad
    let mut bits: Vec<bool> = Vec::with_capacity(DATA_CW * 8);
    let push_bits = |v: &mut Vec<bool>, val: u32, count: usize| {
        for i in (0..count).rev() {
            v.push(((val >> i) & 1) != 0);
        }
    };
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, payload_len as u32, 8);
    for &b in &bytes[..payload_len] {
        push_bits(&mut bits, b as u32, 8);
    }
    let rem_cap = (DATA_CW * 8).saturating_sub(bits.len());
    push_bits(&mut bits, 0, rem_cap.min(4));
    while bits.len() % 8 != 0 {
        bits.push(false);
    }
    let mut codewords = Vec::with_capacity(DATA_CW + EC_CW);
    for chunk in bits.chunks_exact(8) {
        let mut byte = 0u8;
        for &bit in chunk {
            byte = (byte << 1) | (bit as u8);
        }
        codewords.push(byte);
    }
    let pads = [0xECu8, 0x11u8];
    let mut pi = 0usize;
    while codewords.len() < DATA_CW {
        codewords.push(pads[pi & 1]);
        pi += 1;
    }
    let ec = rs_remainder(&codewords, EC_CW);
    codewords.extend_from_slice(&ec);

    let mut grid = vec![false; SIZE * SIZE];
    let mut is_func = vec![false; SIZE * SIZE];
    let set = |g: &mut [bool], f: &mut [bool], x: usize, y: usize, val: bool| {
        g[y * SIZE + x] = val;
        f[y * SIZE + x] = true;
    };

    // Finder patterns + separators
    for &(fx, fy) in &[(0usize, 0usize), (SIZE - 7, 0), (0, SIZE - 7)] {
        for dy in 0..7 {
            for dx in 0..7 {
                let border = dx == 0 || dx == 6 || dy == 0 || dy == 6;
                let center = (2..=4).contains(&dx) && (2..=4).contains(&dy);
                set(&mut grid, &mut is_func, fx + dx, fy + dy, border || center);
            }
        }
    }
    for i in 0..8 {
        set(&mut grid, &mut is_func, 7, i, false);
        set(&mut grid, &mut is_func, i, 7, false);
        set(&mut grid, &mut is_func, SIZE - 8, i, false);
        set(&mut grid, &mut is_func, SIZE - 1 - i, 7, false);
        set(&mut grid, &mut is_func, 7, SIZE - 1 - i, false);
        set(&mut grid, &mut is_func, i, SIZE - 8, false);
    }
    // Timing patterns
    for i in 8..(SIZE - 8) {
        let dark = i % 2 == 0;
        set(&mut grid, &mut is_func, i, 6, dark);
        set(&mut grid, &mut is_func, 6, i, dark);
    }
    // Alignment pattern for Version 3 at (22, 22)
    for dy in 0..5 {
        for dx in 0..5 {
            let x = 20 + dx;
            let y = 20 + dy;
            let dark = dx == 0 || dx == 4 || dy == 0 || dy == 4 || (dx == 2 && dy == 2);
            set(&mut grid, &mut is_func, x, y, dark);
        }
    }
    // Reserve format info + dark module
    for i in 0..9 {
        if i != 6 {
            set(&mut grid, &mut is_func, 8, i, false);
            set(&mut grid, &mut is_func, i, 8, false);
        }
    }
    for i in 0..8 {
        set(&mut grid, &mut is_func, SIZE - 1 - i, 8, false);
        set(&mut grid, &mut is_func, 8, SIZE - 1 - i, false);
    }
    set(&mut grid, &mut is_func, 8, SIZE - 8, true);

    // Place data bits (Mask 0: (r + c) % 2 == 0)
    let mut bit_idx = 0usize;
    let total_bits = codewords.len() * 8;
    let mut right = SIZE as i32 - 1;
    let mut upward = true;
    while right >= 1 {
        if right == 6 {
            right -= 1;
        }
        for step in 0..SIZE {
            let y = if upward { SIZE - 1 - step } else { step };
            for dx in 0..2 {
                let x = (right - dx) as usize;
                if !is_func[y * SIZE + x] {
                    let mut dark = false;
                    if bit_idx < total_bits {
                        dark = ((codewords[bit_idx / 8] >> (7 - (bit_idx % 8))) & 1) != 0;
                        bit_idx += 1;
                    }
                    if (x + y) % 2 == 0 {
                        dark = !dark;
                    }
                    grid[y * SIZE + x] = dark;
                }
            }
        }
        right -= 2;
        upward = !upward;
    }

    // Format info for EC Level L (01) + Mask 0 (000) -> 0b01000 -> BCH+XOR = 0x77C4 (15 bits)
    let fmt: u16 = 0x77C4;
    let get_fmt = |i: usize| ((fmt >> (14 - i)) & 1) != 0;
    let coords1 = [
        (0, 8), (1, 8), (2, 8), (3, 8), (4, 8), (5, 8), (7, 8), (8, 8),
        (8, 7), (8, 5), (8, 4), (8, 3), (8, 2), (8, 1), (8, 0),
    ];
    for (i, &(x, y)) in coords1.iter().enumerate() {
        grid[y * SIZE + x] = get_fmt(i);
    }
    for i in 0..7 {
        grid[(SIZE - 1 - i) * SIZE + 8] = get_fmt(i);
    }
    for i in 0..8 {
        grid[8 * SIZE + (SIZE - 8 + i)] = get_fmt(7 + i);
    }

    (SIZE, grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_encoder_produces_valid_29x29_matrix_with_finders() {
        let (sz, mat) = encode_qr_matrix("http://192.168.1.5:8080/file");
        assert_eq!(sz, 29);
        assert_eq!(mat.len(), 29 * 29);
        assert!(mat[0]); // Top-left finder corner
        assert!(mat[2 * 29 + 2]); // Center of top-left finder
    }
}
