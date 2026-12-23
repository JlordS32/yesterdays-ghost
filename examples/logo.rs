use ghost::settings::Look;
use ghost::sprite;
use std::io::Write;

fn main() {
    let scale = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(8.0);
    let image = sprite::ghost(scale, sprite::tint(Look::Frost), true);
    let mut out = format!(
        "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        image.w, image.h
    )
    .into_bytes();
    for p in image.px {
        let a = p >> 24;
        let full = |shift: u32| ((p >> shift & 255) * 255 / a.max(1)).min(255) as u8;
        out.extend([full(16), full(8), full(0), a as u8]);
    }
    std::io::stdout().write_all(&out).unwrap();
}
