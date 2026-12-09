// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:41.141681
//+ Revised: 	2026/11/29 22:38:41.141681
// -----------------------------------------------------------------------------

use super::*;
use proptest::prelude::*;

/// A real PNG of `width` x `height`, grey.
fn png_of(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![128; (width * height) as usize])
        .unwrap();
    writer.finish().unwrap();
    bytes
}

#[test]
fn unit_a_256_square_png_is_a_picture() {
    assert!(Picture::parse(png_of(256, 256)).is_ok());
}

#[test]
fn unit_any_other_size_is_refused() {
    assert_eq!(
        Picture::parse(png_of(255, 256)),
        Err(PictureError::WrongSize)
    );
    assert_eq!(
        Picture::parse(png_of(257, 257)),
        Err(PictureError::WrongSize)
    );
}

#[test]
fn unit_a_jpeg_named_png_and_a_cut_off_png_are_refused() {
    let jpeg = [
        0xff, 0xd8, 0xff, 0xe0, 0, 16, b'J', b'F', b'I', b'F', 0, 1, 1, 0, 0, 1, 0, 1, 0, 0, 0, 0,
        0, 0,
    ];
    assert_eq!(Picture::parse(jpeg.to_vec()), Err(PictureError::NotPng));
    let mut cut = png_of(256, 256);
    cut.truncate(cut.len() / 2);
    assert_eq!(Picture::parse(cut), Err(PictureError::NotPng));
}

#[test]
fn unit_a_huge_declared_size_is_refused_from_the_header_alone() {
    let mut huge = png_of(256, 256);
    huge[16..20].copy_from_slice(&60_000u32.to_be_bytes());
    huge[20..24].copy_from_slice(&60_000u32.to_be_bytes());
    assert_eq!(declared_size(&huge), Ok((60_000, 60_000)));
    assert_eq!(Picture::parse(huge), Err(PictureError::WrongSize));
}

#[test]
fn unit_a_file_over_128_kib_is_refused_before_reading() {
    assert_eq!(
        Picture::parse(vec![0; PICTURE_LIMIT + 1]),
        Err(PictureError::TooLarge)
    );
}

proptest! {
    #[test]
    fn property_random_bytes_never_panic_the_check(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = Picture::parse(bytes);
    }

    #[test]
    fn property_a_png_header_with_random_bytes_after_it_never_panics(tail in proptest::collection::vec(any::<u8>(), 0..512)) {
        let mut bytes = png_of(256, 256)[..33].to_vec();
        bytes.extend(tail);
        let _ = Picture::parse(bytes);
    }
}
