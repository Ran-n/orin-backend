// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 22:38:41.338453
//+ Revised: 	2026/11/29 22:38:41.338453
// -----------------------------------------------------------------------------

//! A profile picture: a PNG of exactly 256 x 256, at most 128 KiB. The size is read from the
//! header before anything is decoded, so a small file can't declare a huge image and make the
//! server allocate for it.

use std::io::Cursor;

/// The picture's width and height.
pub const SIDE: u32 = 256;
/// The largest picture file.
pub const PICTURE_LIMIT: usize = 128 * 1024;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
/// The signature, the IHDR chunk's length and type, then width and height.
const HEADER: usize = 8 + 8 + 8;
/// Decoding a 256 x 256 RGBA image at 16 bits per channel needs at most this.
const DECODE_LIMIT: usize = 2 * 1024 * 1024;

/// A PNG that passed the checks.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture(Vec<u8>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PictureError {
    #[error("A picture is at most 128 KiB.")]
    TooLarge,
    #[error("A picture is a PNG file.")]
    NotPng,
    #[error("A picture is exactly 256 x 256 pixels.")]
    WrongSize,
}

impl Picture {
    pub fn parse(bytes: Vec<u8>) -> Result<Self, PictureError> {
        if bytes.len() > PICTURE_LIMIT {
            return Err(PictureError::TooLarge);
        }
        let (width, height) = declared_size(&bytes)?;
        if (width, height) != (SIDE, SIDE) {
            return Err(PictureError::WrongSize);
        }
        decode(&bytes)?;
        Ok(Self(bytes))
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Picture({} bytes)", self.0.len())
    }
}

/// The width and height the IHDR chunk declares, without decoding.
fn declared_size(bytes: &[u8]) -> Result<(u32, u32), PictureError> {
    if bytes.len() < HEADER || bytes[..8] != SIGNATURE || &bytes[12..16] != b"IHDR" {
        return Err(PictureError::NotPng);
    }
    let number =
        |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    Ok((number(16), number(20)))
}

/// Decodes the whole image once, so a cut-off or corrupt file is refused.
fn decode(bytes: &[u8]) -> Result<(), PictureError> {
    let limits = png::Limits {
        bytes: DECODE_LIMIT,
    };
    let decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
    let mut reader = decoder.read_info().map_err(|_| PictureError::NotPng)?;
    let size = reader.output_buffer_size().ok_or(PictureError::NotPng)?;
    let mut buffer = vec![0; size];
    reader
        .next_frame(&mut buffer)
        .map_err(|_| PictureError::NotPng)?;
    Ok(())
}

#[cfg(test)]
mod tests;
