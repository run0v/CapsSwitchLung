use resvg::{tiny_skia, usvg};
use std::{env, fs, path::PathBuf};

const FLAG_WIDTH: u32 = 192;
const FLAG_HEIGHT: u32 = 144;
const FLAG_IMAGE_BYTES: usize = (FLAG_WIDTH * FLAG_HEIGHT * 4) as usize;

fn render(bytes: &[u8]) -> Vec<u8> {
    let tree = usvg::Tree::from_data(
        bytes,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )
    .unwrap();
    let scale_x = FLAG_WIDTH as f32 / tree.size().width();
    let scale_y = FLAG_HEIGHT as f32 / tree.size().height();
    let mut pixmap = tiny_skia::Pixmap::new(FLAG_WIDTH, FLAG_HEIGHT).unwrap();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale_x, scale_y),
        &mut pixmap.as_mut(),
    );
    let mut pixels = pixmap.take_demultiplied();
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    assert_eq!(pixels.len(), FLAG_IMAGE_BYTES);
    pixels
}

fn encode_rle(pixels: &[u8]) -> Vec<u8> {
    let mut encoded = Vec::new();
    let mut offset = 0;
    while offset < pixels.len() {
        let pixel = &pixels[offset..offset + 4];
        let mut count = 1usize;
        while offset + (count + 1) * 4 <= pixels.len()
            && &pixels[offset + count * 4..offset + (count + 1) * 4] == pixel
        {
            count += 1;
        }
        encoded.extend_from_slice(&(count as u32).to_le_bytes());
        encoded.extend_from_slice(pixel);
        offset += count * 4;
    }
    encoded
}

fn decode_rle(bytes: &[u8]) -> Vec<u8> {
    assert_eq!(bytes.len() % 8, 0);
    let mut pixels = Vec::with_capacity(FLAG_IMAGE_BYTES);
    for run in bytes.chunks_exact(8) {
        let count = u32::from_le_bytes(run[..4].try_into().unwrap()) as usize;
        assert!(count > 0);
        assert!(pixels.len() + count * 4 <= FLAG_IMAGE_BYTES);
        for _ in 0..count {
            pixels.extend_from_slice(&run[4..]);
        }
    }
    pixels
}

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for name in ["ru", "us"] {
        let source = format!("assets/flags/4x3/{name}.svg");
        println!("cargo:rerun-if-changed={source}");
        let pixels = render(&fs::read(&source).unwrap());
        let encoded = encode_rle(&pixels);
        assert_eq!(decode_rle(&encoded), pixels);
        fs::write(output.join(format!("{name}.rle")), encoded).unwrap();
    }
}
